param(
    [string]$Output = (Join-Path (Resolve-Path (Join-Path $PSScriptRoot '..\..\..\..')).Path 'windows-runtime\receiver'),
    [string]$InputLocale
)

$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Windows.Forms
Add-Type -AssemblyName System.Drawing
Add-Type -AssemblyName UIAutomationClient,UIAutomationTypes
$script:receiverScript = $PSCommandPath
Add-Type -Path (Join-Path $PSScriptRoot 'windows-key-trace.cs') -ReferencedAssemblies 'System.dll', 'System.Core.dll', 'System.Windows.Forms.dll'
function Set-ReceiverLanguage([string]$Locale) {
    $language = [System.Windows.Forms.InputLanguage]::InstalledInputLanguages |
        Where-Object { $_.Culture.Name -eq $Locale } | Select-Object -First 1
    if (-not $language) {
        # Load the built-in test layout while the receiver owns keyboard focus.
        $identifier = switch ($Locale) {
            'en-US' { '00000409' }
            'ru-RU' { '00000419' }
            'de-DE' { '00000407' }
            default { throw "Unsupported test input language: $Locale" }
        }
        $layout = [tecloidKeyTrace]::LoadKeyboardLayoutW($identifier, 1)
        if ($layout -eq [IntPtr]::Zero) { throw "Could not load input language: $Locale" }
        $language = [System.Windows.Forms.InputLanguage]::InstalledInputLanguages |
            Where-Object { $_.Handle -eq $layout } | Select-Object -First 1
        if (-not $language) { throw "Loaded input language is unavailable: $Locale" }
    }
    if ($language.Culture.Name -ne $Locale) { throw "Unexpected input language: $($language.Culture.Name), expected $Locale" }
    [System.Windows.Forms.InputLanguage]::CurrentInputLanguage = $language
}
if ($InputLocale) {
    Set-ReceiverLanguage $InputLocale
}

New-Item -ItemType Directory -Force -Path $Output | Out-Null
$eventsPath = Join-Path $Output 'events.jsonl'
$snapshotPath = Join-Path $Output 'snapshot.json'
Remove-Item $eventsPath -ErrorAction SilentlyContinue
Remove-Item $snapshotPath -ErrorAction SilentlyContinue

$form = New-Object System.Windows.Forms.Form
$form.Text = 'Tecloid Unicode Receiver'
$form.StartPosition = 'CenterScreen'
$form.ClientSize = New-Object System.Drawing.Size(760, 420)
$form.Font = New-Object System.Drawing.Font('Segoe UI', 12)

$status = New-Object System.Windows.Forms.Label
$status.Dock = 'Top'
$status.Height = 42
$status.Padding = New-Object System.Windows.Forms.Padding(8)
$status.Text = 'Focus this editor, invoke a popup, then select an item.'

$editor = New-Object System.Windows.Forms.TextBox
$editor.Name = 'ReceiverEditor'
$editor.Dock = 'Fill'
$editor.Multiline = $true
$editor.AcceptsReturn = $true
$editor.AcceptsTab = $true
$editor.ScrollBars = 'Both'
$editor.WordWrap = $false

$form.Controls.Add($editor)
$form.Controls.Add($status)

$peer = $null
$script:formActive = $false
$script:editorFocused = $false
$script:lastCommand = $null
$script:receiverElevated = ([Security.Principal.WindowsPrincipal][Security.Principal.WindowsIdentity]::GetCurrent()).IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)
$script:hideOnInput = $false

function Write-ReceiverState {
    param([string]$Event, $KeyEvent = $null, $MouseEvent = $null)

    $text = $editor.Text
    $units = [System.Collections.Generic.List[int]]::new()
    foreach ($unit in $text.ToCharArray()) {
        $units.Add([int]$unit)
    }
    $codePoints = [System.Collections.Generic.List[int]]::new()
    for ($index = 0; $index -lt $text.Length; $index++) {
        $first = $text[$index]
        if ([char]::IsHighSurrogate($first) -and $index + 1 -lt $text.Length -and [char]::IsLowSurrogate($text[$index + 1])) {
            $codePoints.Add([char]::ConvertToUtf32($first, $text[$index + 1]))
            $index++
        } else {
            $codePoints.Add([int]$first)
        }
    }
    $peerOpen = [bool]($script:peer -and -not $script:peer.IsDisposed)
    $peerActive = $peerOpen -and ([tecloidKeyTrace]::GetForegroundWindow() -eq $script:peer.Handle)
    $peerState = $null
    $peerMonitor = $null
    if ($peerOpen) {
        $peerState = $script:peer.WindowState.ToString()
        $peerMonitor = [System.Windows.Forms.Screen]::FromControl($script:peer).DeviceName
    }
    $state = [ordered]@{
        timestamp = [DateTimeOffset]::Now.ToString('o')
        event = $Event
        elevated = $script:receiverElevated
        window_state = $form.WindowState.ToString()
        window_monitor = [System.Windows.Forms.Screen]::FromControl($form).DeviceName
        monitor_count = [System.Windows.Forms.Screen]::AllScreens.Count
        peer_open = $peerOpen
        peer_active = $peerActive
        peer_state = $peerState
        peer_monitor = $peerMonitor
        input_locale = [System.Windows.Forms.InputLanguage]::CurrentInputLanguage.Culture.Name
        form_active = ([tecloidKeyTrace]::GetForegroundWindow() -eq $form.Handle)
        editor_focused = $script:editorFocused
        modifiers_down = @(160, 161, 162, 163, 164, 165, 91, 92 | Where-Object { [tecloidKeyTrace]::IsKeyDown($_) })
        key_code = if ($KeyEvent) { [int]$KeyEvent.KeyCode } else { $null }
        modifiers = if ($KeyEvent) { [int]$KeyEvent.Modifiers } else { $null }
        mouse_button = if ($MouseEvent) { $MouseEvent.Button.ToString() } else { $null }
        wheel_delta = if ($MouseEvent) { $MouseEvent.Delta } else { $null }
        text = $text
        utf16 = $units
        code_points = $codePoints
    }
    $json = $state | ConvertTo-Json -Compress
    [System.IO.File]::WriteAllText("$snapshotPath.tmp", $json, [System.Text.UTF8Encoding]::new($false))
    if (Test-Path $snapshotPath) {
        # PowerShell 5.1 otherwise coerces $null to an invalid empty backup path.
        [System.IO.File]::Replace("$snapshotPath.tmp", $snapshotPath, [NullString]::Value)
    } else {
        [System.IO.File]::Move("$snapshotPath.tmp", $snapshotPath)
    }
    [System.IO.File]::AppendAllText($eventsPath, "$json`n", [System.Text.UTF8Encoding]::new($false))
    $status.Text = "Event: $Event | UTF-16 units: $($units.Count) | Code points: $($state.code_points.Count)"
}

$form.Add_Shown({
    $editor.Focus() | Out-Null
    $script:editorFocused = $editor.Focused
    Write-ReceiverState 'shown'
})
$form.Add_Activated({
    $script:formActive = $true
    $script:editorFocused = $editor.Focused
    Write-ReceiverState 'form-activated'
})
$form.Add_Deactivate({
    $script:formActive = $false
    $script:editorFocused = $false
    Write-ReceiverState 'form-deactivated'
})
$editor.Add_Enter({
    $script:editorFocused = $true
    Write-ReceiverState 'editor-focus'
})
$editor.Add_Leave({
    $script:editorFocused = $false
    Write-ReceiverState 'editor-blur'
})
$editor.Add_KeyDown({ param($sender, $eventArgs) Write-ReceiverState 'key-down' $eventArgs })
$editor.Add_KeyUp({ param($sender, $eventArgs) Write-ReceiverState 'key-up' $eventArgs })
$editor.Add_MouseDown({ param($sender, $eventArgs) Write-ReceiverState 'mouse-down' -MouseEvent $eventArgs })
$editor.Add_MouseUp({ param($sender, $eventArgs) Write-ReceiverState 'mouse-up' -MouseEvent $eventArgs })
$editor.Add_MouseWheel({ param($sender, $eventArgs) Write-ReceiverState 'mouse-wheel' -MouseEvent $eventArgs })
$editor.Add_TextChanged({
    Write-ReceiverState 'text-changed'
    if ($script:hideOnInput -and $editor.Text.Length -gt 0) {
        $script:hideOnInput = $false
        $form.Hide()
    }
})
$form.Add_FormClosed({ Write-ReceiverState 'closed' })

function Write-NotepadState {
    if (-not $script:notepad -or $script:notepad.HasExited) { return }
    try {
        $script:notepad.Refresh()
        $handle = $script:notepad.MainWindowHandle
        $element = [Windows.Automation.AutomationElement]::FromHandle($handle)
        $condition = [Windows.Automation.OrCondition]::new(
            [Windows.Automation.PropertyCondition]::new([Windows.Automation.AutomationElement]::ControlTypeProperty, [Windows.Automation.ControlType]::Document),
            [Windows.Automation.PropertyCondition]::new([Windows.Automation.AutomationElement]::ControlTypeProperty, [Windows.Automation.ControlType]::Edit))
        $control = $element.FindFirst([Windows.Automation.TreeScope]::Descendants, $condition)
        if (-not $control) { throw 'No Notepad text control' }
        $pattern = $control.GetCurrentPattern([Windows.Automation.TextPattern]::Pattern)
        $range = $pattern.DocumentRange
        $size = $range.GetAttributeValue([Windows.Automation.TextPattern]::FontSizeAttribute)
        $value = @{
            pid=$script:notepad.Id
            text=$range.GetText(-1)
            active=([tecloidKeyTrace]::GetForegroundWindow() -eq $handle)
            font_size=if ($size -is [double]) { $size } else { $null }
            modifiers_down=@(160, 161, 162, 163, 164, 165, 91, 92 | Where-Object { [tecloidKeyTrace]::IsKeyDown($_) })
        }
    } catch { $value = @{ error="$_"; active=$false } }
    $path = Join-Path $Output 'notepad.json'
    [IO.File]::WriteAllText("$path.tmp", ($value | ConvertTo-Json -Compress), [Text.UTF8Encoding]::new($false))
    if (Test-Path $path) { [IO.File]::Replace("$path.tmp", $path, [NullString]::Value) } else { [IO.File]::Move("$path.tmp", $path) }
}

# Host control changes the receiver itself; keyboard scenarios still use QMP.
$timer = New-Object System.Windows.Forms.Timer
$timer.Interval = 50
$timer.Add_Tick({
    Write-NotepadState
    if ($script:suspendPending -and (Get-Date) -ge $script:suspendAt) {
        $script:suspendPending = $false
        if (-not [Windows.Forms.Application]::SetSuspendState('Suspend', $false, $false)) {
            [IO.File]::WriteAllText((Join-Path $Output 'suspend-error.txt'), 'SetSuspendState failed')
        }
    }
    $raw = [tecloidKeyTrace]::Drain()
    if ($raw.Count) {
        [IO.File]::AppendAllText((Join-Path $Output 'raw-keys.jsonl'), (($raw -join "`n") + "`n"), [Text.UTF8Encoding]::new($false))
    }
    $path = Join-Path $Output 'command.json'
    if (-not (Test-Path $path)) { return }
    try {
        $stream = [IO.File]::Open($path, 'Open', 'Read', ([IO.FileShare]::ReadWrite -bor [IO.FileShare]::Delete))
        $reader = [IO.StreamReader]::new($stream, [Text.Encoding]::UTF8)
        try { $rawCommand = $reader.ReadToEnd() } finally { $reader.Dispose() }
        $command = $rawCommand | ConvertFrom-Json
    } catch { return }
    if ($command.id -eq $script:lastCommand) { return }
    $script:lastCommand = $command.id
    try {
        switch ($command.op) {
            'freeze-crash-tree' {
                $directory = Split-Path $Output
                $owner = [int](Get-Content (Join-Path $directory 'mapper\crash\ready') -Raw)
                $tree = @($owner)
                $processes = @(Get-CimInstance Win32_Process)
                do {
                    $children = @($processes | Where-Object { $_.ParentProcessId -in $tree -and $_.ProcessId -notin $tree } | ForEach-Object { [int]$_.ProcessId })
                    $tree += $children
                } while ($children.Count)
                if (-not $command.guard_pid -or [int]$command.guard_pid -in $tree) { throw 'Input guard must survive outside the live owner tree' }
                foreach ($pidToFreeze in $tree) {
                    if ([tecloidKeyTrace]::SuspendProcess($pidToFreeze) -ne 0) { throw "Cannot suspend owner tree PID $pidToFreeze" }
                }
            }
            'notepad' {
                Remove-Item (Join-Path $Output 'notepad.json') -ErrorAction SilentlyContinue
                $before = @(Get-Process notepad -ErrorAction SilentlyContinue | ForEach-Object Id)
                if ($command.fresh_document) {
                    $document = Join-Path $Output ("notepad-" + [guid]::NewGuid() + ".txt")
                    [IO.File]::WriteAllText($document, '')
                    Start-Process notepad -ArgumentList ('"{0}"' -f $document)
                } else {
                    Start-Process notepad
                }
                $deadline = (Get-Date).AddSeconds(30)
                do {
                    $script:notepad = Get-Process notepad -ErrorAction SilentlyContinue | Where-Object {
                        $_.Id -notin $before -and $_.SessionId -eq [Diagnostics.Process]::GetCurrentProcess().SessionId -and $_.MainWindowHandle -ne 0
                    } | Select-Object -First 1
                    if ((Get-Date) -gt $deadline) { throw 'No owned interactive Notepad' }
                    Start-Sleep -Milliseconds 100
                } until ($script:notepad)
            }
            'notepad-close' {
                if ($script:notepad -and -not $script:notepad.HasExited) { $script:notepad.Kill(); $script:notepad.WaitForExit() }
            }
            'clipboard-formats' {
                if ($command.seed) {
                    $image = [Drawing.Bitmap]::new(5, 3)
                    try {
                        $image.SetPixel(2, 1, [Drawing.Color]::Purple)
                        $data = [Windows.Forms.DataObject]::new()
                        $data.SetText('clipboard before Tecloid')
                        $data.SetData('HTML Format', '<b>clipboard before Tecloid</b>')
                        $data.SetImage($image)
                        [Windows.Forms.Clipboard]::SetDataObject($data, $true, 10, 50)
                    } finally { $image.Dispose() }
                }
                $data = [Windows.Forms.Clipboard]::GetDataObject()
                $image = [Windows.Forms.Clipboard]::GetImage()
                $clipboard = @{
                    text=[Windows.Forms.Clipboard]::GetText()
                    html=$data.GetData('HTML Format')
                    bitmap=if ($image) { "$($image.Width)x$($image.Height):$($image.GetPixel(2, 1).ToArgb())" }
                }
                if ($image) { $image.Dispose() }
            }
            'elevate' {
                $elevatedOutput = Join-Path (Split-Path $Output) 'elevated'
                Remove-Item $elevatedOutput -Recurse -Force -ErrorAction SilentlyContinue
                New-Item -ItemType Directory -Force $elevatedOutput | Out-Null
                Start-Process powershell -Verb RunAs -ArgumentList @('-NoProfile', '-STA', '-ExecutionPolicy', 'Bypass', '-File', $script:receiverScript, '-Output', $elevatedOutput)
            }
            'close' { $script:closePending = $true }
            'restart-explorer' {
                $session = [Diagnostics.Process]::GetCurrentProcess().SessionId
                $shells = @(Get-Process explorer | Where-Object SessionId -eq $session)
                if (-not $shells.Count) { throw 'No Explorer in this desktop session' }
                $shells | Stop-Process -Force
                foreach ($shell in $shells) {
                    if (-not $shell.WaitForExit(10000)) { throw 'Explorer did not exit' }
                }
                if (-not (Get-Process explorer -ErrorAction SilentlyContinue | Where-Object SessionId -eq $session)) {
                    Start-Process (Join-Path $env:WINDIR 'explorer.exe')
                }
            }
            'settings-window' {
                $settingsHandle = if ($command.hwnd) {
                    [IntPtr]([long]$command.hwnd)
                } else {
                    (Get-Process -Id ([int]$command.pid)).MainWindowHandle
                }
            }
            'tray' {
                # Restrict UIA to Explorer's notification surfaces, avoiding our own UI thread.
                $root = [System.Windows.Automation.AutomationElement]::RootElement
                $surfaces = @($root.FindAll([System.Windows.Automation.TreeScope]::Children,
                    [System.Windows.Automation.Condition]::TrueCondition) | Where-Object {
                        $_.Current.ClassName -in @('Shell_TrayWnd', 'NotifyIconOverflowWindow', 'TopLevelWindowForOverflowXamlIsland')
                    })
                function Find-TecloidTrayIcons {
                    foreach ($surface in $surfaces) {
                        $handle = [IntPtr]$surface.Current.NativeWindowHandle
                        if ($surface.Current.IsOffscreen -or
                            ($handle -ne [IntPtr]::Zero -and -not [tecloidKeyTrace]::IsWindowVisible($handle))) { continue }
                        foreach ($element in $surface.FindAll([System.Windows.Automation.TreeScope]::Descendants,
                            [System.Windows.Automation.Condition]::TrueCondition)) {
                            if ($element.Current.IsOffscreen -or $element.Current.Name.Trim() -notlike 'Tecloid*') { continue }
                            $node = $element
                            for ($depth = 0; $node -and $depth -lt 12; $depth++) {
                                if ($node.Current.AutomationId -like 'SystemTray*' -or
                                    $node.Current.ClassName -like '*SystemTray*' -or
                                    $node.Current.ClassName -in @('TrayNotifyWnd', 'NotifyIconOverflowWindow', 'TopLevelWindowForOverflowXamlIsland')) {
                                    # UIA can expose the same tooltip on a child and its icon.
                                    $walker = [System.Windows.Automation.TreeWalker]::RawViewWalker
                                    $parent = $walker.GetParent($element)
                                    if (-not $parent -or $parent.Current.Name.Trim() -notlike 'Tecloid*') {
                                        $element
                                    }
                                    break
                                }
                                $node = [System.Windows.Automation.TreeWalker]::RawViewWalker.GetParent($node)
                            }
                        }
                    }
                }
                $icons = @(Find-TecloidTrayIcons)
                if (-not $icons.Count) {
                    $condition = [System.Windows.Automation.OrCondition]::new(
                        [System.Windows.Automation.PropertyCondition]::new(
                            [System.Windows.Automation.AutomationElement]::AutomationIdProperty, 'SystemTrayOverflowButton'),
                        [System.Windows.Automation.PropertyCondition]::new(
                            [System.Windows.Automation.AutomationElement]::NameProperty, 'Show hidden icons',
                            [System.Windows.Automation.PropertyConditionFlags]::IgnoreCase))
                    foreach ($surface in $surfaces) {
                        $overflow = $surface.FindFirst([System.Windows.Automation.TreeScope]::Descendants, $condition)
                        if ($overflow) {
                            $overflow.GetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern).Invoke()
                            Start-Sleep -Milliseconds 500
                            break
                        }
                    }
                    # Opening overflow creates a new top-level notification surface.
                    $surfaces = @($root.FindAll([System.Windows.Automation.TreeScope]::Children,
                        [System.Windows.Automation.Condition]::TrueCondition) | Where-Object {
                            $_.Current.ClassName -in @('Shell_TrayWnd', 'NotifyIconOverflowWindow', 'TopLevelWindowForOverflowXamlIsland')
                        })
                    $icons = @(Find-TecloidTrayIcons)
                }
                if (-not $icons.Count) {
                    $tree = @(foreach ($surface in $surfaces) {
                        foreach ($element in $surface.FindAll([System.Windows.Automation.TreeScope]::Descendants,
                            [System.Windows.Automation.Condition]::TrueCondition)) {
                            @{ name=$element.Current.Name; class=$element.Current.ClassName;
                               id=$element.Current.AutomationId; type=$element.Current.ControlType.ProgrammaticName }
                        }
                    })
                    [IO.File]::WriteAllText((Join-Path $Output 'tray-tree.json'),
                        ($tree | ConvertTo-Json -Depth 4), [Text.UTF8Encoding]::new($false))
                    throw 'Tecloid notification icon not found; see tray-tree.json'
                }
                $iconCount = $icons.Count
                $rect = $icons[0].Current.BoundingRectangle
                $screen = [System.Windows.Forms.Screen]::PrimaryScreen.Bounds
                $trayX = ($rect.X + $rect.Width / 2 - $screen.X) / $screen.Width
                $trayY = ($rect.Y + $rect.Height / 2 - $screen.Y) / $screen.Height
            }
            'popup-message' {
                $process = [Windows.Automation.PropertyCondition]::new(
                    [Windows.Automation.AutomationElement]::ProcessIdProperty, [int]$command.pid)
                $name = [Windows.Automation.PropertyCondition]::new(
                    [Windows.Automation.AutomationElement]::NameProperty, [string]$command.message)
                $root = [Windows.Automation.AutomationElement]::RootElement
                $messagePosition = $null
                $deadline = (Get-Date).AddMilliseconds([int]$command.wait_ms)
                do {
                    foreach ($window in $root.FindAll([Windows.Automation.TreeScope]::Children, $process)) {
                        if ($window.Current.IsOffscreen) { continue }
                        $message = $window.FindFirst([Windows.Automation.TreeScope]::Descendants, $name)
                        if ($message -and -not $message.Current.IsOffscreen) {
                            $bounds = $message.Current.BoundingRectangle
                            $screen = [System.Windows.Forms.Screen]::FromControl($form).Bounds
                            $messagePosition = @{
                                x = ($bounds.X + $bounds.Width / 2 - $screen.X) / $screen.Width
                                y = ($bounds.Y + $bounds.Height / 2 - $screen.Y) / $screen.Height
                            }
                            break
                        }
                    }
                    if ($messagePosition -or (Get-Date) -ge $deadline) { break }
                    Start-Sleep -Milliseconds 50
                } while ($true)
            }
            'window-state' { }
            'maximize-receiver' { $form.WindowState = 'Maximized' }
            'restore-receiver' { $form.WindowState = 'Normal' }
            'layout-list' { }
            'volume' {
                if (-not ('TecloidAudio' -as [type])) {
                    Add-Type -Path (Join-Path $PSScriptRoot 'windows-audio.cs')
                }
                $volume = [TecloidAudio]::ReadOrSet($null -ne $command.level, [float]$command.level, [bool]$command.muted)
            }
            'peer-show' {
                if (-not $script:peer -or $script:peer.IsDisposed) {
                    $script:peer = New-Object System.Windows.Forms.Form
                    $script:peer.Text = 'Tecloid Secondary Window'
                    $script:peer.StartPosition = 'CenterScreen'
                    $script:peer.ClientSize = New-Object System.Drawing.Size(500, 300)
                }
                $script:peer.WindowState = 'Normal'
                $script:peer.Show()
                $script:peer.Activate()
            }
            'peer-close' {
                if ($script:peer -and -not $script:peer.IsDisposed) { $script:peer.Close() }
            }
            'session-state' { }
            'lock' {
                if (-not [tecloidKeyTrace]::LockWorkStation()) { throw 'LockWorkStation failed' }
            }
            'suspend' { $script:suspendAt = (Get-Date).AddSeconds(2); $script:suspendPending = $true }
            'trace' { [tecloidKeyTrace]::Stop(); [tecloidKeyTrace]::Start() }
            'reset' { $script:hideOnInput = $false; $editor.Clear() }
            'hide-on-input' { $script:hideOnInput = $true }
            'focus' { $form.Activate(); $editor.Focus() | Out-Null }
            'blur' { $status.Focus() | Out-Null; $form.Hide() }
            'locale' {
                Set-ReceiverLanguage $command.locale
            }
            'show' {
                $form.Show()
                $form.TopMost = $true
                $form.Activate()
                $editor.Focus() | Out-Null
            }
            'unpin' { $form.TopMost = $false }
            default { throw "Unknown receiver operation: $($command.op)" }
        }
        Write-ReceiverState 'command'
        $response = @{ id = $command.id; ok = $true }
        if ($command.op -eq 'layout-list') {
            $response.layouts = @([System.Windows.Forms.InputLanguage]::InstalledInputLanguages |
                ForEach-Object { $_.Culture.Name })
        }
        if ($command.op -eq 'volume') { $response.volume = $volume }
        if ($command.op -eq 'clipboard-formats') { $response.clipboard = $clipboard }
        if ($command.op -eq 'popup-message') {
            $response.visible = $null -ne $messagePosition
            $response.position = $messagePosition
        }
        if ($command.op -eq 'settings-window') {
            $response.hwnd = $settingsHandle.ToInt64()
            $response.visible = [tecloidKeyTrace]::IsWindowVisible($settingsHandle)
            $response.active = $response.visible -and ([tecloidKeyTrace]::GetForegroundWindow() -eq $settingsHandle)
        }
        if ($command.op -eq 'tray') {
            $response.icon_count = $iconCount
            $response.x = $trayX
            $response.y = $trayY
        }
        if ($command.op -eq 'session-state') { $response.locked = [tecloidKeyTrace]::IsSessionLocked() }
    } catch { $response = @{ id = $command.id; ok = $false; error = "$_" } }
    $json = $response | ConvertTo-Json -Compress
    [IO.File]::WriteAllText((Join-Path $Output 'response.json'), $json, [Text.UTF8Encoding]::new($false))
    if ($script:closePending) { $form.Close() }

})
$timer.Start()
try { [System.Windows.Forms.Application]::Run($form) } finally { $timer.Stop(); [tecloidKeyTrace]::Stop(); $timer.Dispose() }
