# Runs in the autologon user's interactive session on the disposable VM.
param(
    [Parameter(Mandatory = $true)][string]$Exe,
    [Parameter(Mandatory = $true)][string]$Result
)
$ErrorActionPreference = 'Stop'

function Find-ByName($Windows, [string]$Name, $ControlType) {
    $condition = [Windows.Automation.AndCondition]::new(
        [Windows.Automation.PropertyCondition]::new([Windows.Automation.AutomationElement]::NameProperty, $Name),
        [Windows.Automation.PropertyCondition]::new([Windows.Automation.AutomationElement]::ControlTypeProperty, $ControlType))
    foreach ($window in $Windows) {
        $element = $window.FindFirst([Windows.Automation.TreeScope]::Descendants, $condition)
        if ($element) { return $element }
    }
}

function Wait-Ui([string]$Description, [scriptblock]$Probe) {
    $deadline = (Get-Date).AddSeconds(30)
    do {
        $element = & $Probe
        if ($element) { return $element }
        Start-Sleep -Milliseconds 200
    } while ((Get-Date) -lt $deadline)
    throw "Timed out waiting for $Description"
}

try {
    Add-Type -AssemblyName UIAutomationClient,UIAutomationTypes
    $session = [Diagnostics.Process]::GetCurrentProcess().SessionId
    if ($session -eq 0) { throw 'The startup checkbox requires the interactive desktop' }
    # Let the existing instance handle launch after sign-in. The launcher
    # may exit, so resolve the actual GUI window each time UIA polls.
    Start-Process $Exe
    function Get-ShellWindows {
        Get-Process tecloid -ErrorAction SilentlyContinue |
            Where-Object { $_.SessionId -eq $session -and $_.MainWindowHandle -ne 0 } |
            ForEach-Object {
                [Windows.Automation.AutomationElement]::FromHandle($_.MainWindowHandle)
            }
    }
    $checkbox = Wait-Ui 'Settings page or navigation' {
        $windows = @(Get-ShellWindows)
        $toggle = Find-ByName $windows 'Launch at login' ([Windows.Automation.ControlType]::CheckBox)
        if ($toggle) { return $toggle }
        $settings = Find-ByName $windows 'Settings' ([Windows.Automation.ControlType]::TabItem)
        if ($settings) {
            $settings.GetCurrentPattern([Windows.Automation.SelectionItemPattern]::Pattern).Select()
        }
    }
    $checkbox.GetCurrentPattern([Windows.Automation.TogglePattern]::Pattern).Toggle()
    Set-Content -LiteralPath $Result -Value 'toggled' -Encoding utf8
} catch {
    $failure = $_
    try {
        if ($session) {
            foreach ($window in Get-ShellWindows) {
                $window.FindAll([Windows.Automation.TreeScope]::Descendants,
                    [Windows.Automation.Condition]::TrueCondition) | ForEach-Object {
                        "{0} {1}" -f $_.Current.ControlType.ProgrammaticName, $_.Current.Name
                    } | Add-Content -LiteralPath "$Result.tree" -Encoding utf8
            }
        }
    } finally {
        Set-Content -LiteralPath $Result -Value "FAILED: $failure" -Encoding utf8
    }
    throw $failure
}
