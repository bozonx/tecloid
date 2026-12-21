. (Join-Path $PSScriptRoot 'test-ipc-client.ps1')

# Shared isolation and process ownership checks for native Windows acceptance.
function Initialize-WindowsTest([string]$Output) {
    if ([System.Diagnostics.Process]::GetCurrentProcess().SessionId -eq 0) {
        throw 'Run acceptance in the interactive desktop session.'
    }
    $principal = [Security.Principal.WindowsPrincipal][Security.Principal.WindowsIdentity]::GetCurrent()
    if ($principal.IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)) {
        throw 'Run acceptance without elevation.'
    }
    $saved = @{}
    foreach ($name in @('TECLOID_DEV_DIR', 'TECLOID_PIPE', 'TECLOID_POPUPS', 'TECLOID_METRICS', 'SLINT_BACKEND')) {
        $saved[$name] = [Environment]::GetEnvironmentVariable($name, 'Process')
    }
    New-Item -ItemType Directory -Force -Path $Output | Out-Null
    $env:TECLOID_DEV_DIR = Join-Path $Output ([guid]::NewGuid().ToString())
    $env:TECLOID_POPUPS = 'winit'
    $env:SLINT_BACKEND = 'winit-skia-software'
    Remove-Item Env:TECLOID_METRICS -ErrorAction SilentlyContinue
    $env:TECLOID_PIPE = "tecloid-test-$([guid]::NewGuid().ToString('N'))"
    return $saved
}

# Popup scenarios explicitly opt in; ordinary keymaps keep the product default.
function Enable-WindowsTestDevelopment {
    $keymapRoot = Join-Path $env:TECLOID_DEV_DIR 'windows\AppData\Roaming\dev.bozonx.tecloid'
    New-Item -ItemType Directory -Force -Path $keymapRoot | Out-Null
    [IO.File]::WriteAllText((Join-Path $keymapRoot 'config.json'), '{"version":1,"settings":{"experimental":true,"startMapperOnLaunch":false}}', [Text.UTF8Encoding]::new($false))
}

function Restore-WindowsTest($Saved) {
    foreach ($name in $Saved.Keys) {
        [Environment]::SetEnvironmentVariable($name, $Saved[$name], 'Process')
    }
}

function Assert-WindowsTestOwner([System.Diagnostics.Process]$Process) {
    if ($Process.HasExited) { throw "Test process exited with code $($Process.ExitCode)" }
    if (-not (Test-IpcPipePresent)) {
        throw 'IPC pipe is not present for the test process'
    }
}

function Stop-WindowsTestProcess([System.Diagnostics.Process]$Process) {
    if ($Process -and -not $Process.HasExited) {
        Stop-Process -Id $Process.Id -Force -ErrorAction SilentlyContinue
        if (-not $Process.WaitForExit(10000)) { throw "Could not stop test process $($Process.Id)" }
    }
}
