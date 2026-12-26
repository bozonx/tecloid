"""Windows session startup acceptance; runs only inside a disposable VM overlay.

Toggles startup through Tecloid settings, checks the Run value and reboots.
With a previous ZIP, replaces the executable in place before a second login.
"""

import json
from pathlib import Path
import subprocess
import time

from vmlib import StepFailed, wait_for
from windows_mapper import WindowsMapper


APP_ID = 'dev.bozonx.tecloid'
RUN = r'HKCU:\Software\Microsoft\Windows\CurrentVersion\Run'
APPROVED = r'HKCU:\Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run'


def boot_id(ps):
    return ps('(Get-CimInstance Win32_OperatingSystem).LastBootUpTime.ToFileTimeUtc()', timeout=20).strip()


def wait_for_reboot(vm, ps, before):
    multiplex = vm.ssh_multiplex
    vm.close_ssh_master()
    vm.ssh_multiplex = False

    def ready():
        try:
            return boot_id(ps) != before
        except (StepFailed, subprocess.SubprocessError, OSError):
            return False

    def desktop_ready():
        try:
            return 'True' in ps('[bool](Get-Process explorer -ErrorAction SilentlyContinue)', timeout=20)
        except (StepFailed, subprocess.SubprocessError, OSError):
            return False

    try:
        # Pending Windows updates can keep shutdown/boot busy for several minutes.
        wait_for('Windows reboot (including OS updates)', 900, ready, interval=3)
        wait_for('interactive desktop after reboot', 900, desktop_ready, interval=3)
    finally:
        vm.ssh_multiplex = multiplex


def reboot(vm, ps):
    before = boot_id(ps)
    ps("shutdown.exe /r /t 3; if ($LASTEXITCODE) { throw 'Windows restart request failed' }")
    wait_for_reboot(vm, ps, before)


def cycle(vm, ps, work, previous=None):
    # Release startup must use the guest's session directories; this VM is disposable.
    # Complete setup so showing settings at first run is not mistaken for a bug.
    config = json.dumps({"version": 1, "settings": {
        "devices": {"keyboards": ["windows:keyboard"]},
        "keymaps": {"manualKeymap": "user:Autostart"},
        "startMapperOnLaunch": True, "interface": {"locale": "en"}}})
    keymap = json.dumps({"version": 1, "rules": [{"key": "KeyA", "tap": "KeyB"}]})
    ps("$ErrorActionPreference='Stop'; $dir=Join-Path $env:APPDATA 'dev.bozonx.tecloid'; "
       "New-Item -ItemType Directory -Force (Join-Path $dir 'keymaps') | Out-Null; "
       "$encoding=[Text.UTF8Encoding]::new($false); "
       f"[IO.File]::WriteAllText((Join-Path $dir 'config.json'), '{config}', $encoding); "
       f"[IO.File]::WriteAllText((Join-Path $dir 'keymaps\\Autostart.tecloid-keymap'), '{keymap}', $encoding)")
    current = work + r'\src\target\release\tecloid.exe'
    executable = current
    previous_version = None
    if previous is not None:
        previous = previous.replace("'", "''")
        executable = work + r'\autostart-install\tecloid.exe'
        previous_version = ps(
            f"$ErrorActionPreference='Stop'; $stage='{work}\\autostart-previous'; "
            "Remove-Item $stage -Recurse -Force -ErrorAction SilentlyContinue; "
            f"Expand-Archive '{previous}' -DestinationPath $stage; "
            "$files=@(Get-ChildItem $stage -Recurse -Filter tecloid.exe -File); "
            "if ($files.Count -ne 1) { throw 'Previous ZIP needs exactly one tecloid.exe' }; "
            f"New-Item -ItemType Directory -Force '{work}\\autostart-install' | Out-Null; "
            f"Copy-Item $files[0].FullName '{executable}' -Force; & '{executable}' --version").strip()
        current_version = ps(f"& '{current}' --version").strip()
        if previous_version == current_version:
            raise StepFailed('Previous and current versions must differ for startup upgrade coverage')
    ps(f"$ErrorActionPreference='Stop'; if (!(Test-Path '{executable}')) {{ throw 'Release shell missing' }}; "
       "if (Test-Path Env:TECLOID_DEV_DIR) { throw 'Startup requires non-isolated release build' }; "
       f"New-Item -Force '{RUN}' | Out-Null; "
       f"foreach ($key in @('{APPROVED}', '{RUN}')) {{ "
       f"if ((Test-Path -LiteralPath $key) -and ((Get-Item -LiteralPath $key).GetValueNames() -contains '{APP_ID}')) {{ "
       f"Remove-ItemProperty -LiteralPath $key -Name '{APP_ID}' }} }}")

    def toggle_startup(enable, expect_background=True):
        task = 'Tecloid-Autostart-Settings'
        result = work + r'\out\autostart-ui.txt'
        script = work + r'\src\apps\slint-shell\scripts\windows\windows-autostart-ui.ps1'
        ps(f"$ErrorActionPreference='Stop'; Remove-Item '{result}' -ErrorAction SilentlyContinue; "
           "$principal=(Get-ScheduledTask -TaskName Tecloid-E2E).Principal; "
           f"$action=New-ScheduledTaskAction -Execute powershell -Argument "
           f"'-NoProfile -ExecutionPolicy Bypass -File {script} -Exe {executable} -Result {result}'; "
           f"Register-ScheduledTask -TaskName {task} -Action $action -Principal $principal -Force | Out-Null; "
           f"Start-ScheduledTask -TaskName {task}")
        try:
            verdict = wait_for('startup checkbox UI Automation', 100, lambda: ps(
                f"if (Test-Path '{result}') {{ Get-Content -Raw -Encoding utf8 '{result}' }}",
                timeout=20).lstrip("\ufeff").strip())
            if verdict != 'toggled':
                raise StepFailed(verdict)

            expected = (
                (f'"{executable}" --minimized',)
                if enable and expect_background
                else (f'"{executable}"', f'"{executable}" --minimized')
                if enable
                else ('',)
            )

            def registered():
                value = ps(
                    f"(Get-Item -LiteralPath '{RUN}').GetValue('{APP_ID}', '')",
                    timeout=20).strip()
                return value in expected
            wait_for(f'Run value after setting startup to {enable}', 15, registered)
        finally:
            ps(f"Stop-ScheduledTask -TaskName {task}; "
               f"Unregister-ScheduledTask -TaskName {task} -Confirm:$false")

    def running():
        return 'True' in ps("[bool](Get-Process tecloid -ErrorAction SilentlyContinue)")

    ipc_script = (Path(__file__).resolve().parents[1] / "windows" /
                  "test-ipc-client.ps1").read_text(encoding="utf-8")

    def shell_command(command):
        ps("$ErrorActionPreference='Stop'; "
           "$sid = [Security.Principal.WindowsIdentity]::GetCurrent().User.Value; "
           "$env:TECLOID_PIPE = 'tecloid-slint-shell-' + $sid; "
           + ipc_script + f"\nSend-TestIpc '{command}'", timeout=30)

    def quit_shell():
        shell_command('quit')
        wait_for('settings shell to exit', 30, lambda: not running())

    def enabled(expect_hidden=True):
        reboot(vm, ps)
        wait_for('autostarted release shell', 120, running)
        # IPC distinguishes a usable shell from a hung process.
        shell_command('ping')
        time.sleep(2)
        if expect_hidden:
            ps("if (Get-Process tecloid -ErrorAction SilentlyContinue | "
               "Where-Object { $_.MainWindowHandle -ne 0 }) { throw 'Unexpected startup window' }")
        # Run the existing native receiver in the autologon user's desktop.
        receiver = work + r'\out\receiver'
        script = work + r'\src\apps\slint-shell\scripts\windows\windows-receiver.ps1'
        ps("$ErrorActionPreference='Stop'; "
           "Stop-ScheduledTask -TaskName Tecloid-Autostart-Receiver -ErrorAction SilentlyContinue; "
           f"Remove-Item '{receiver}' -Recurse -Force -ErrorAction SilentlyContinue; "
           "$principal=(Get-ScheduledTask -TaskName Tecloid-E2E).Principal; "
           f"$action=New-ScheduledTaskAction -Execute powershell -Argument '-NoProfile -STA -ExecutionPolicy Bypass -File {script} -Output {receiver} -InputLocale en-US'; "
           "Register-ScheduledTask -TaskName Tecloid-Autostart-Receiver -Action $action "
           "-Principal $principal -Force | Out-Null; "
           "Start-ScheduledTask -TaskName Tecloid-Autostart-Receiver")
        try:
            wait_for('startup mapper input receiver', 60, lambda: 'True' in ps(
                f"Test-Path '{receiver}\\snapshot.json'", timeout=20))
            probe = WindowsMapper(vm, ps, None)
            probe.receiver("tray")
            probe.reset()
            vm.qmp.tap('a')
            probe.text('b')
        finally:
            ps('Stop-ScheduledTask -TaskName Tecloid-Autostart-Receiver')

    toggle_startup(True, expect_background=previous is None)
    quit_shell()
    enabled()
    if previous is not None:
        quit_shell()
        registration = ps(f"(Get-ItemProperty '{RUN}').'{APP_ID}'").strip()
        ps(f"$ErrorActionPreference='Stop'; Copy-Item '{current}' '{executable}' -Force")
        if ps(f"(Get-ItemProperty '{RUN}').'{APP_ID}'").strip() != registration:
            raise StepFailed('Portable executable replacement changed startup registration')
        enabled(expect_hidden='--minimized' in registration)
    toggle_startup(False)
    quit_shell()
    reboot(vm, ps)
    deadline = time.monotonic() + 120
    while time.monotonic() < deadline:
        if running():
            raise StepFailed('Tecloid launched with Windows startup disabled')
        time.sleep(2)
    # Re-enable and verify a second login, catching stale StartupApproved state.
    toggle_startup(True)
    quit_shell()
    enabled()
    quit_shell()
    return ('Settings checkbox and Run entry: enabled login, disabled login (120s), re-enabled login, IPC, tray and QEMU A -> B mapper input'
            + (f'; upgraded from {previous_version}' if previous is not None else '; version upgrade NOT RUN'))
