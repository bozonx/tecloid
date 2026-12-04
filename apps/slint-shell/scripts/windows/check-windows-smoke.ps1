# Fast desktop smoke suite. Run as the logged-in Windows test user, not via SSH.
param([switch]$SkipBuild, [switch]$AllUi, [switch]$UiOnly)
$ErrorActionPreference = 'Stop'
trap { Write-Host $_.ToString(); Write-Host $_.InvocationInfo.PositionMessage; exit 1 }
if ([System.Diagnostics.Process]::GetCurrentProcess().SessionId -eq 0) {
    throw 'Run smoke in the interactive desktop session.'
}
$principal = [Security.Principal.WindowsPrincipal][Security.Principal.WindowsIdentity]::GetCurrent()
if ($principal.IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)) {
    throw 'Run smoke without elevation so it exercises ordinary application permissions.'
}
$root = (Resolve-Path (Join-Path $PSScriptRoot '..\..\..\..')).Path
$output = Join-Path $root 'windows-runtime\smoke'
$exe = Join-Path $root 'target\debug\tecloid.exe'
. (Join-Path $PSScriptRoot 'windows-test-lib.ps1')
$server = $null
$second = $null
$peer = $null
$variables = @('TECLOID_DEV_DIR', 'TECLOID_PORT', 'TECLOID_HOTKEYS', 'TECLOID_POPUPS', 'TECLOID_METRICS', 'SLINT_BACKEND', 'TECLOID_EDITOR_SNAPSHOTS', 'TECLOID_SMALL_LANGUAGE', 'TECLOID_SMALL_TEXT_SCALE')
$saved = @{}
foreach ($name in $variables) { $saved[$name] = [Environment]::GetEnvironmentVariable($name, 'Process') }

function Invoke-Checked([string]$Command, [string[]]$Arguments) {
    Get-Command $Command -ErrorAction Stop | Out-Null
    # Windows PowerShell 5.1 treats native stderr as errors; Cargo uses it for progress.
    $ErrorActionPreference = 'Continue'
    & $Command @Arguments
    $code = $LASTEXITCODE
    $ErrorActionPreference = 'Stop'
    if ($code -ne 0) { throw "$Command $($Arguments -join ' ') exited with $code" }
}

function Invoke-UiScenario([string]$Name, [string[]]$Arguments = @()) {
    $path = Join-Path $root "target\debug\examples\$Name.exe"
    $logName = if ($env:TECLOID_SMALL_LANGUAGE) { "$Name-pseudo" } else { $Name }
    $options = @{
        FilePath = $path
        WorkingDirectory = $root
        PassThru = $true
        RedirectStandardOutput = Join-Path $output "$logName.stdout.log"
        RedirectStandardError = Join-Path $output "$logName.stderr.log"
    }
    if ($Arguments.Count) { $options.ArgumentList = $Arguments }
    $process = Start-Process @options
    try {
        $null = $process.Handle
        $exited = $process.WaitForExit(90000)
        if (-not $exited -or $process.ExitCode -ne 0) {
            Get-Content $options.RedirectStandardOutput, $options.RedirectStandardError | Write-Host
            if (-not $exited) { throw "UI scenario $logName timed out" }
            throw "UI scenario $logName exited with $($process.ExitCode)"
        }
        Write-Host "UI scenario $logName passed"
    } finally {
        Stop-WindowsTestProcess $process
    }
}

function Wait-Until([string]$Description, [scriptblock]$Condition) {
    $deadline = (Get-Date).AddSeconds(60)
    do {
        if (& $Condition) { return }
        if ($server -and $server.HasExited) { throw "Server exited while waiting for $Description" }
        Start-Sleep -Milliseconds 100
    } while ((Get-Date) -lt $deadline)
    throw "Timed out waiting for $Description"
}

New-Item -ItemType Directory -Force -Path $output | Out-Null
$env:TECLOID_DEV_DIR = Join-Path $output ([guid]::NewGuid().ToString())
$env:TECLOID_HOTKEYS = 'off'
$env:TECLOID_POPUPS = 'winit'
$env:SLINT_BACKEND = 'winit-skia-software'
# Select an unused loopback port so another running instance cannot satisfy ping.
$listener = New-Object System.Net.Sockets.TcpListener([System.Net.IPAddress]::Loopback, 0)
$listener.Start()
$env:TECLOID_PORT = [string]$listener.LocalEndpoint.Port
$listener.Stop()
$env:TECLOID_EDITOR_SNAPSHOTS = Join-Path $output 'snapshots'
New-Item -ItemType Directory -Force -Path $env:TECLOID_EDITOR_SNAPSHOTS | Out-Null
$env:TECLOID_METRICS = Join-Path $output 'metrics.csv'
Remove-Item $env:TECLOID_METRICS -ErrorAction SilentlyContinue
Push-Location $root
try {
    Enable-WindowsTestDevelopment
    & (Join-Path $PSScriptRoot 'check-windows-syntax.ps1')
    # Keep in sync with the Linux CI list. Windows has a keyboard seat, so
    # undo-redo also exercises the native clipboard.
    $examples = @('editor', 'interactions')
    if ($AllUi -or $UiOnly) {
        $examples += @('rules', 'macros', 'library', 'keyboard-navigation', 'accessibility',
            'contrast-scaling', 'small-window', 'menus', 'layer-keys', 'undo-redo',
            'drag-scroll', 'popup-grid', 'inline-edit', 'notifications')
    }
    if (-not $SkipBuild) {
        # Resolve the Windows feature union once: separate core/shell builds
        # otherwise invalidate each other's core dependency and Slint output.
        $build = @('build', '--locked', '-p', 'tecloid-core', '-p', 'slint-shell')
        if (-not $UiOnly) { $build += @('--bin', 'tecloid', '--example', 'windows-mapper-stand') }
        foreach ($example in $examples) { $build += @('--example', $example) }
        Invoke-Checked 'cargo' $build
        # The full suite runs these tests as part of cargo test --all-targets.
        if (-not ($AllUi -or $UiOnly)) {
            Invoke-Checked 'cargo' @('test', '--locked', '-p', 'tecloid-core', '-p', 'slint-shell', '--lib', '--test', 'ipc')
        }
    }
    Remove-Item Env:TECLOID_SMALL_LANGUAGE, Env:TECLOID_SMALL_TEXT_SCALE -ErrorAction SilentlyContinue
    $uiFailures = @()
    foreach ($example in $examples) {
        try {
            if ($example -eq 'editor') { Invoke-UiScenario $example @('--smoke') }
            else { Invoke-UiScenario $example }
        } catch {
            $uiFailures += $_.ToString()
            Write-Host $_
        }
    }
    if ($AllUi -or $UiOnly) {
        $env:TECLOID_SMALL_LANGUAGE = 'qps-ploc'
        $env:TECLOID_SMALL_TEXT_SCALE = '1.3'
        try { Invoke-UiScenario 'small-window' }
        catch {
            $uiFailures += $_.ToString()
            Write-Host $_
        } finally {
            Remove-Item Env:TECLOID_SMALL_LANGUAGE, Env:TECLOID_SMALL_TEXT_SCALE
        }
    }
    if ($uiFailures.Count) { throw "UI failures: $($uiFailures -join ' | ')" }
    if ($AllUi -or $UiOnly) { Write-Host 'WINDOWS UI SCENARIOS PASSED' }
    if ($UiOnly) { return }
    Invoke-Checked $exe @('--version')
    Invoke-Checked $exe @('--help')
    $server = Start-Process $exe -WorkingDirectory $root -PassThru `
        -RedirectStandardOutput (Join-Path $output 'stdout.log') `
        -RedirectStandardError (Join-Path $output 'stderr.log')
    # Keep a process handle open: Windows PowerShell 5.1 can otherwise lose
    # ExitCode when the process exits before WaitForExit acquires the handle.
    $null = $server.Handle
    Wait-Until 'IPC readiness' {
        $ErrorActionPreference = 'Continue'
        & $exe ping 2>$null | Out-Null
        return $LASTEXITCODE -eq 0
    }
    Assert-WindowsTestOwner $server
    # Independent keymaps must not overwrite each other's authentication token.
    $peerSaved = Initialize-WindowsTest (Join-Path $output 'peer')
    try {
        $peer = Start-Process $exe -WorkingDirectory $root -PassThru `
            -RedirectStandardOutput (Join-Path $output 'peer-stdout.log') `
            -RedirectStandardError (Join-Path $output 'peer-stderr.log')
        $null = $peer.Handle
        Wait-Until 'isolated peer readiness' {
            if ($peer.HasExited) { throw 'Isolated peer exited during startup' }
            $ErrorActionPreference = 'Continue'
            & $exe ping 2>$null | Out-Null
            return $LASTEXITCODE -eq 0
        }
        Assert-WindowsTestOwner $peer
        Invoke-Checked $exe @('quit')
        if (-not $peer.WaitForExit(20000) -or $peer.ExitCode -ne 0) { throw 'Isolated peer did not quit cleanly' }
    } finally {
        try { Stop-WindowsTestProcess $peer } finally { Restore-WindowsTest $peerSaved }
    }
    Invoke-Checked $exe @('ping')
    Assert-WindowsTestOwner $server
    # Second launch must delegate to the existing process and terminate.
    $second = Start-Process $exe -WorkingDirectory $root -PassThru
    $null = $second.Handle
    if (-not $second.WaitForExit(20000)) {
        Stop-Process -Id $second.Id -Force -ErrorAction SilentlyContinue
        throw 'Second instance did not delegate'
    }
    if ($second.ExitCode -ne 0) { throw "Second instance exited with $($second.ExitCode)" }
    Invoke-Checked $exe @('hide')
    foreach ($popup in @('emoji', 'quick')) {
        for ($cycle = 1; $cycle -le 3; $cycle++) {
            $before = 0
            if (Test-Path $env:TECLOID_METRICS) {
                $before = @(Import-Csv $env:TECLOID_METRICS | Where-Object { $_.event -eq 'hidden' -and $_.window -eq $popup }).Count
            }
            Invoke-Checked $exe @('show', $popup)
            # queued alone is insufficient: wait until the UI processed the trigger.
            Wait-Until "$popup shown" {
                $rows = @(Import-Csv $env:TECLOID_METRICS)
                @($rows | Where-Object { $_.event -eq 't2_shown' -and $_.window -eq $popup }).Count -ge $cycle
            }
            Invoke-Checked $exe @('hide')
            Wait-Until "$popup hide" {
                @(Import-Csv $env:TECLOID_METRICS | Where-Object { $_.event -eq 'hidden' -and $_.window -eq $popup }).Count -gt $before
            }
        }
    }
    Invoke-Checked $exe @('show', 'settings')
    Invoke-Checked $exe @('preferences', 'dark', 'ru')
    Invoke-Checked $exe @('preferences', 'light', 'en')
    Invoke-Checked $exe @('quit')
    if (-not $server.WaitForExit(20000)) { throw 'Server did not exit after quit' }
    if ($server.ExitCode -ne 0) { throw "Server exited with $($server.ExitCode)" }
    if (Get-NetTCPConnection -LocalPort ([int]$env:TECLOID_PORT) -State Listen -ErrorAction SilentlyContinue) {
        throw 'IPC listener leaked after quit'
    }
    if ((Get-Content (Join-Path $output 'stderr.log') -Raw) -match 'panicked at') {
        throw 'Server log contains a panic'
    }
    Write-Host 'WINDOWS SMOKE PASSED: editor, interactions, CLI, second instance, popups, preferences, quit'
} finally {
    try {
        Stop-WindowsTestProcess $peer
        Stop-WindowsTestProcess $second
        Stop-WindowsTestProcess $server
    } finally {
        foreach ($name in $variables) { [Environment]::SetEnvironmentVariable($name, $saved[$name], 'Process') }
        Pop-Location
    }
}
