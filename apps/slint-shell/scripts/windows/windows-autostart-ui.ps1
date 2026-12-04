# Runs in the autologon user's interactive session on the disposable VM.
param(
    [Parameter(Mandatory = $true)][string]$Exe,
    [Parameter(Mandatory = $true)][string]$Result
)
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName UIAutomationClient,UIAutomationTypes

function Find-ByName($Parent, [string]$Name, $ControlType) {
    $condition = [Windows.Automation.AndCondition]::new(
        [Windows.Automation.PropertyCondition]::new([Windows.Automation.AutomationElement]::NameProperty, $Name),
        [Windows.Automation.PropertyCondition]::new([Windows.Automation.AutomationElement]::ControlTypeProperty, $ControlType))
    return $Parent.FindFirst([Windows.Automation.TreeScope]::Descendants, $condition)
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
    $session = [Diagnostics.Process]::GetCurrentProcess().SessionId
    if ($session -eq 0) { throw 'The startup checkbox requires the interactive desktop' }
    $process = Get-Process tecloid -ErrorAction SilentlyContinue |
        Where-Object { $_.SessionId -eq $session -and $_.Path -eq $Exe } | Select-Object -First 1
    if (-not $process) { $process = Start-Process $Exe -PassThru }
    $deadline = (Get-Date).AddSeconds(30)
    do {
        $ErrorActionPreference = 'Continue'
        & $Exe show settings 2>$null | Out-Null
        $ready = $LASTEXITCODE -eq 0
        $ErrorActionPreference = 'Stop'
        if (-not $ready) { Start-Sleep -Milliseconds 200 }
    } until ($ready -or (Get-Date) -ge $deadline)
    if (-not $ready) { throw 'Could not open Tecloid settings' }

    $window = Wait-Ui 'Tecloid window' {
        $process.Refresh()
        if ($process.MainWindowHandle -ne 0) {
            [Windows.Automation.AutomationElement]::FromHandle($process.MainWindowHandle)
        }
    }
    $checkboxType = [Windows.Automation.ControlType]::CheckBox
    $checkbox = Find-ByName $window 'Launch on startup' $checkboxType
    if (-not $checkbox) {
        $settings = Wait-Ui 'Settings navigation' {
            Find-ByName $window 'Settings' ([Windows.Automation.ControlType]::TabItem)
        }
        $settings.GetCurrentPattern([Windows.Automation.SelectionItemPattern]::Pattern).Select()
        $checkbox = Wait-Ui 'Launch on startup checkbox' {
            Find-ByName $window 'Launch on startup' $checkboxType
        }
    }
    $checkbox.GetCurrentPattern([Windows.Automation.TogglePattern]::Pattern).Toggle()
    Set-Content -LiteralPath $Result -Value 'toggled' -Encoding utf8
} catch {
    Set-Content -LiteralPath $Result -Value "FAILED: $_" -Encoding utf8
    throw
}
