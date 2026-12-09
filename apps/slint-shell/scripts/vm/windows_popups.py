"""Native hotkey -> popup selection -> foreground editor acceptance."""

import json
import subprocess
import time

from vmlib import StepFailed, wait_for
from windows_mapper import WindowsMapper, WORK


def check_popups(vm, ps, report, extended=False):
    probe = WindowsMapper(vm, ps, report)
    ready = f"{WORK}\\popups\\ready.json"
    wait_for("popup shell", 45, lambda: "True" in probe.ps(f"Test-Path '{ready}'", timeout=30))

    def metrics():
        return probe.read(f"{WORK}\\popups\\metrics.csv").splitlines()

    def count(stage, popup=None, source=None):
        rows = (line.split(",") for line in metrics())
        return sum(len(row) == 6 and row[3] == stage and (popup is None or row[1] == popup)
                   and (source is None or row[2] == source) for row in rows)

    def select(popup, key, expected):
        probe.reset()
        before = count("t2_shown", popup)
        vm.qmp.tap("ctrl-alt-f11" if popup == "emoji" else "ctrl-alt-f12")
        wait_for("popup shown", 10, lambda: count("t2_shown", popup) > before)
        wait_for("popup owns focus", 10, lambda: not probe.state()["form_active"])
        vm.qmp.screendump(vm.logs / f"popup-{popup}-{key}-shown.png")
        vm.qmp.tap(key)
        vm.qmp.screendump(vm.logs / f"popup-{popup}-{key}-selected.png")
        probe.text(expected)
        state = probe.state()
        if not state["form_active"] or not state["editor_focused"]:
            raise StepFailed(f"Text arrived without restoring editor focus: {state}")
        if state["code_points"] != [ord(character) for character in expected]:
            raise StepFailed(f"Unexpected Unicode code points: {state}")
        vm.qmp.tap("a")
        probe.text(expected + "a")
        return "physical hotkey and cell key; exact Unicode once; focus restored; modifiers released"

    def emoji_then_snippet():
        probe.reset()
        expected = ""
        for popup, key, piece in (
            ("emoji", "r", "🤨"),
            ("emoji", "t", "💪"),
            ("emoji", "a", "👀"),
            ("quick", "e", "Have a nice day!"),
        ):
            before = count("t2_shown", popup)
            vm.qmp.tap("ctrl-alt-f11" if popup == "emoji" else "ctrl-alt-f12")
            wait_for("popup shown", 10, lambda: count("t2_shown", popup) > before)
            wait_for("popup owns focus", 10, lambda: not probe.state()["form_active"])
            vm.qmp.tap(key)
            expected += piece
            probe.text(expected)
        vm.qmp.screendump(vm.logs / "popup-receiver-snippet.png")

        # Also test in Windows 11 Notepad (WinUI 3), which is where partial
        # insertion of "Have a nice day!" after emojis was observed.
        ps("Stop-Process -Name Notepad -Force -ErrorAction SilentlyContinue; "
           "Set-Clipboard -Value ''", timeout=30)
        ps("Start-Process notepad.exe", timeout=30)
        try:
            wait_for(
                "Notepad foreground",
                20,
                lambda: "notepad" in probe.ps(
                    "Add-Type -MemberDefinition '[DllImport(\"user32.dll\")] public static extern IntPtr GetForegroundWindow(); "
                    "[DllImport(\"user32.dll\")] public static extern uint GetWindowThreadProcessId(IntPtr h, out uint p);' "
                    "-Name WinFg -Namespace TecloidTest -ErrorAction SilentlyContinue; "
                    "$fg = [TecloidTest.WinFg]::GetForegroundWindow(); $p = 0; "
                    "[void][TecloidTest.WinFg]::GetWindowThreadProcessId($fg, [ref]$p); "
                    "(Get-Process -Id $p -ErrorAction SilentlyContinue).ProcessName",
                    timeout=15,
                ).lower(),
            )
            time.sleep(0.5)
            for popup, key in (("emoji", "r"), ("emoji", "t"), ("emoji", "a"), ("quick", "e")):
                before = count("t2_shown", popup)
                vm.qmp.tap("ctrl-alt-f11" if popup == "emoji" else "ctrl-alt-f12")
                wait_for("popup shown over Notepad", 10, lambda: count("t2_shown", popup) > before)
                time.sleep(0.2)
                vm.qmp.tap(key)
                # 300 ms close delay + 30 ms per UTF-16 unit + margin.
                time.sleep(1.5 if popup == "quick" else 0.7)
            vm.qmp.screendump(vm.logs / "popup-notepad-snippet.png")
            vm.qmp.tap("ctrl-a")
            time.sleep(0.2)
            vm.qmp.tap("ctrl-c")
            time.sleep(0.3)
            actual = probe.ps("Get-Clipboard -Raw", timeout=15).strip("\r\n")
            if actual != expected:
                raise StepFailed(
                    f"Notepad snippet mismatch: expected {expected!r}, got {actual!r}"
                )
        finally:
            ps("Stop-Process -Name Notepad -Force -ErrorAction SilentlyContinue", timeout=30)
            probe.receiver("focus")
        return "three emojis + 'Have a nice day!' intact in both receiver and Notepad"

    def keymap_remap_restart():
        metadata = json.loads(probe.read(ready))
        environment = (f"$env:TECLOID_DEV_DIR = '{metadata['keymap']}'; "
                       f"$env:TECLOID_PORT = '{metadata['port']}'; ")

        def command(*arguments):
            probe.ps(environment + f"& '{metadata['exe']}' " + " ".join(arguments) +
                     "; if ($LASTEXITCODE -ne 0) { throw 'Shell command failed' }", timeout=30)

        command("game", "off")
        command("toggle-mapper")
        probe.reset()
        vm.qmp.tap("a")
        probe.text("b")
        command("game", "on")
        probe.reset()
        vm.qmp.tap("a")
        probe.text("c")
        old_pid = metadata["pid"]
        probe.ps(f"Set-Content '{WORK}\\popups\\restart-request' -Value 1", timeout=30)

        def restarted():
            current = json.loads(probe.read(ready))
            return current if current["pid"] != old_pid else None

        metadata = wait_for("same-keymap shell restart", 45, restarted)
        command("toggle-mapper")
        probe.reset()
        vm.qmp.tap("a")
        probe.text("c")
        command("game", "off")
        probe.reset()
        vm.qmp.tap("a")
        probe.text("b")
        command("toggle-mapper")
        probe.reset()
        vm.qmp.tap("a")
        probe.text("a")
        return "application keymap -> mapper -> receiver: b; persisted game setting -> c across restart; off -> b; stopped -> a"

    def explorer_restart():
        metadata = json.loads(probe.read(ready))

        def shell_command(arguments):
            ps(f"$env:TECLOID_DEV_DIR = '{metadata['keymap']}'; "
               f"$env:TECLOID_PORT = '{metadata['port']}'; & '{metadata['exe']}' {arguments}; "
               "if ($LASTEXITCODE) { throw 'Shell command failed' }", timeout=30)

        shell_command("toggle-mapper")
        try:
            probe.receiver("tray")
            probe.receiver("restart-explorer")

            def tray_ready():
                result = probe.command("receiver", "tray")
                return result if result["ok"] else None

            tray = wait_for("Tecloid notification icon after Explorer restart", 60, tray_ready)
            if tray["icon_count"] != 1 or not all(0 < tray[axis] < 1 for axis in ("x", "y")):
                raise StepFailed(f"Expected one clickable Tecloid tray icon, got {tray}")
            before = count("t2_shown", "settings", source="tray")
            vm.qmp.click(tray["x"], tray["y"], button="right")
            vm.qmp.screendump(vm.logs / "explorer-restored-tray-menu.png")
            # Settings is the first item. The metric must come from the tray.
            vm.qmp.tap("home", "down", "ret")
            wait_for("Settings from the restored tray menu", 10,
                     lambda: count("t2_shown", "settings", source="tray") > before)
            shell_command("toggle-settings")
            probe.reset()
            vm.qmp.tap("a")
            probe.text("b")
        finally:
            shell_command("toggle-mapper")
        before = count("t2_shown")
        select("emoji", "q", "☕")
        if count("t2_shown") != before + 1:
            raise StepFailed("A single global hotkey opened more than one popup after Explorer restart")
        return "one tray icon, menu opens Settings, A -> B still works, one popup per global hotkey"

    def elevated_popup():
        since = probe.reset()
        error_log = f"{WORK}\\popups\\stderr.log"
        refusal = "[native text] the text destination has higher Windows integrity than Tecloid"
        before_errors = probe.read(error_log).count(refusal)
        probe.command("receiver", "elevate", wait_response=False)
        try:
            # The prepared VM grants consent on the real UAC desktop.
            def elevated_state():
                return json.loads(probe.read(f"{WORK}\\elevated\\snapshot.json"))

            time.sleep(3)
            vm.qmp.tap("alt-y")
            wait_for("elevated popup receiver", 45, lambda: "True" in probe.ps(
                f"Test-Path '{WORK}\\elevated\\snapshot.json'", timeout=30))
            probe.command("elevated", "show")
            vm.qmp.click(0.5, 0.5)
            wait_for("elevated editor focus", 10, lambda: elevated_state()["form_active"])
            if not elevated_state()["elevated"]:
                raise StepFailed("Popup target is not elevated")
            shown = count("t2_shown", "quick")
            vm.qmp.tap("ctrl-alt-f12")
            wait_for("Quick actions over elevated editor", 10, lambda: count("t2_shown", "quick") > shown)
            wait_for("popup takes focus", 10, lambda: not elevated_state()["form_active"])
            vm.qmp.tap("q")
            wait_for("native injection refusal", 10,
                     lambda: probe.read(error_log).count(refusal) > before_errors)
            message = ("The text was not typed: native input failed. "
                       "Check accessibility permissions and the destination app's privileges.")
            pid = json.loads(probe.read(ready))["pid"]
            wait_for("visible popup refusal", 10, lambda: probe.receiver(
                "popup-message", pid=pid, message=message)["visible"])
            hidden = count("hidden", "quick")
            vm.qmp.tap("esc")
            wait_for("dismissed refusal", 10, lambda: count("hidden", "quick") > hidden)
            probe.command("elevated", "window-state")
            if elevated_state()["text"] or probe.state()["text"]:
                raise StepFailed("Denied popup selection reached an editor")
        finally:
            probe.command("elevated", "close", wait_response=False)
        probe.reset()
        probe.text("")
        if any(event["text"] for event in probe.events()[since:]):
            raise StepFailed("Denied popup selection reached the ordinary editor after focus returned")
        select("emoji", "q", "☕")
        return "Quick selection refused at the Windows integrity boundary, neither editor receives it, ordinary Emoji insertion recovers"

    app_crashed = False

    def crash_owner():
        nonlocal app_crashed
        metadata = json.loads(probe.read(ready))
        environment = (f"$env:TECLOID_DEV_DIR = '{metadata['keymap']}'; "
                       f"$env:TECLOID_PORT = '{metadata['port']}'; ")
        ps(environment + f"& '{metadata['exe']}' toggle-mapper; "
           "if ($LASTEXITCODE -ne 0) { throw 'Mapper toggle failed' }", timeout=30)
        since = probe.reset()
        try:
            probe.press("f")
            wait_for("application holds virtual Ctrl", 10, lambda: (17, True) in probe.transitions(since))
            ps(f"$listeners = @(Get-NetTCPConnection -LocalAddress 127.0.0.1 -LocalPort {metadata['port']} -State Listen); "
               f"if ($listeners.Count -ne 1 -or $listeners[0].OwningProcess -ne {metadata['pid']}) "
               "{ throw 'Application ownership changed before crash' }; "
               f"Set-Content '{WORK}\\popups\\expect-crash' -Value 1; "
               f"Stop-Process -Id {metadata['pid']} -Force", timeout=30)
            app_crashed = True
            wait_for("application guard releases Ctrl before physical release", 10,
                     lambda: (17, False) in probe.transitions(since))
            probe.release("f")
            probe.receiver("focus")
            if probe.state()["modifiers_down"]:
                raise StepFailed(f"Application crash left modifiers held: {probe.state()}")
        finally:
            for key in list(probe.held):
                probe.release(key)
        probe.reset()
        vm.qmp.tap("a")
        probe.text("a")
        return "real application forced termination; guard releases Ctrl before physical release; native input works"

    completed = False
    try:
        report.step("shell-keymap-remap-restart", keymap_remap_restart, fatal=True)
        for name, popup, key, text in (
            ("popup-bmp-focus", "emoji", "q", "☕"),
            ("popup-surrogate-focus", "emoji", "w", "😀"),
            ("popup-zwj-focus", "emoji", "e", "👩‍💻"),
            ("popup-mixed-text-focus", "quick", "q", "Действие 02 😀"),
            ("popup-reopen-focus", "emoji", "q", "☕"),
        ):
            report.step(name, lambda p=popup, k=key, t=text: select(p, k, t), fatal=True)
            vm.qmp.screendump(vm.logs / f"{name}.png")
        report.step("popup-emoji-then-snippet", emoji_then_snippet, fatal=False)
        if extended:
            # These scenarios restore their own state. Keep collecting coverage
            # after a failure; the report still fails the overall run.
            for name, scenario in (("popup-elevated-uipi", elevated_popup),
                                   ("shell-explorer-restart", explorer_restart)):
                if not report.step(name, scenario):
                    try:
                        vm.qmp.screendump(vm.logs / f"{name}-failure.png")
                    except (StepFailed, OSError):
                        report.skip(f"{name}-diagnostics", "could not capture screenshot")
        else:
            for name in ("popup-elevated-uipi", "shell-explorer-restart"):
                report.skip(name, "run with --extended")
        report.step("shell-mapper-crash-held", crash_owner, fatal=True)
        completed = True
    except BaseException:
        try:
            vm.qmp.screendump(vm.logs / "popup-failure.png")
        except (StepFailed, OSError):
            report.skip("popup-failure-screenshot", "screenshot failed; original scenario failure preserved")
        raise
    finally:
        # Only this isolated instance owns the advertised keymap and port.
        try:
            if not app_crashed:
                metadata = json.loads(probe.read(ready))
                command = (f"$env:TECLOID_DEV_DIR = '{metadata['keymap']}'; "
                           f"$env:TECLOID_PORT = '{metadata['port']}'; & '{metadata['exe']}' quit; "
                           "if ($LASTEXITCODE -ne 0) { throw 'Popup shell quit failed' }")
                probe.ps(command, timeout=30)
        except (StepFailed, subprocess.TimeoutExpired, ValueError, OSError):
            if completed:
                raise
            report.skip("popup-cleanup", "cleanup failed; original scenario failure preserved")
