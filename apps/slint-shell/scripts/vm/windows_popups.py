"""Native hotkey -> popup selection -> foreground editor acceptance."""

import json
from pathlib import Path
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

    ipc_script = (Path(__file__).resolve().parents[1] / "windows" /
                  "test-ipc-client.ps1").read_text(encoding="utf-8")

    def shell_ipc(metadata, command):
        environment = (f"$env:TECLOID_DEV_DIR = '{metadata['keymap']}'; "
                       f"$env:TECLOID_PIPE = '{metadata['pipe']}'; ")
        probe.ps("$ErrorActionPreference = 'Stop'; " + environment + ipc_script +
                 f"\nSend-TestIpc '{command}'", timeout=30)

    def shell_command(*arguments):
        shell_ipc(json.loads(probe.read(ready)), " ".join(arguments))

    def select(popup, key, expected):
        probe.reset()
        before = count("t2_shown", popup)
        vm.qmp.tap("f9" if popup == "emoji" else "f10")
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
        vm.qmp.tap("z")
        probe.text(expected + "z")
        return "mapper action and cell key; exact Unicode once; focus restored; modifiers released"

    def repeat_emoji(hold_for_hint):
        probe.reset()
        shown = count("t2_shown", "emoji")
        navigated = count("navigation_handled", "emoji")
        vm.qmp.tap("caps_lock-a")
        wait_for("Emoji shown", 10, lambda: count("t2_shown", "emoji") == shown + 1)
        if probe.state()["form_active"]:
            # This scenario starts with an active popup. Explorer may deny
            # background activation when the mapped shortcut is swallowed.
            pid = json.loads(probe.read(ready))["pid"]
            title = probe.receiver("popup-message", pid=pid, message="Unicode")
            if not title["position"]:
                raise StepFailed("Cannot focus the visible Emoji popup")
            vm.qmp.click(title["position"]["x"], title["position"]["y"])
        wait_for("Emoji focused", 10, lambda: not probe.state()["form_active"])
        if hold_for_hint:
            probe.press("caps_lock")
            try:
                # Leave the edit layer held past the hint delay.
                time.sleep(2.6)
                pid = json.loads(probe.read(ready))["pid"]
                hint = probe.receiver("popup-message", pid=pid, message="Navigation keys")
                if hint["visible"]:
                    raise StepFailed("The layer hint appeared while Emoji owned focus")
                vm.qmp.tap("a")
            finally:
                probe.release("caps_lock")
        else:
            vm.qmp.tap("caps_lock-a")
        wait_for("Emoji page advanced", 10,
                 lambda: count("navigation_handled", "emoji") > navigated)
        if count("t2_shown", "emoji") != shown + 1:
            raise StepFailed("Repeating CapsLock+A reopened Emoji")
        vm.qmp.tap("q")
        probe.text("🔥")
        return "CapsLock+A twice, one popup, exact page-two selection in the original editor"

    def tray_toggle():
        # The VM can show a OneDrive banner over the notification overflow.
        vm.qmp.tap("meta_l-n", "esc")
        probe.reset()
        pid = json.loads(probe.read(ready))["pid"]

        hwnd = None

        def settings():
            return probe.receiver("settings-window", pid=pid, hwnd=hwnd)

        def click_tray(stage):
            # Clear the previous tray tooltip before locating the icon again.
            vm.qmp.move_pointer(0.5, 0.1)
            tray = probe.receiver("tray")
            vm.qmp.screendump(vm.logs / f"tray-settings-{stage}.png")
            vm.qmp.click(tray["x"], tray["y"])

        shell_command("show", "settings")
        wait_for("initial Settings visible", 10, lambda: settings()["visible"])
        probe.reset()
        if not settings()["visible"]:
            raise StepFailed("Settings disappeared after switching to the editor")
        click_tray("background")

        def active_settings():
            state = settings()
            return state if state["active"] else None

        hwnd = wait_for("background Settings activated", 10, active_settings)["hwnd"]
        click_tray("foreground")
        wait_for("foreground Settings hidden", 10, lambda: not settings()["visible"])
        hwnd = None
        click_tray("hidden")
        hwnd = wait_for("Settings reopened", 10, active_settings)["hwnd"]
        vm.qmp.tap("ctrl-q")
        wait_for("Settings closed after tray scenario", 10, lambda: not settings()["visible"])
        return "focus background, hide foreground, reopen"

    def passive_overlays():
        first_event = probe.reset()
        pid = json.loads(probe.read(ready))["pid"]

        def assert_editor_focused():
            state = probe.state()
            if not state["form_active"] or not state["editor_focused"]:
                raise StepFailed(f"Overlay changed the keyboard focus: {state}")

        def position(message):
            result = probe.receiver("popup-message", pid=pid, message=message)
            assert_editor_focused()
            return result["position"]

        def shown(message, screenshot):
            try:
                return wait_for(f"visible overlay {message!r}", 5, lambda: position(message))
            finally:
                vm.qmp.screendump(vm.logs / screenshot)

        def hidden(message):
            wait_for(f"hidden overlay {message!r}", 5, lambda: position(message) is None)

        layer = "Navigation keys"
        probe.receiver("maximize-receiver")
        try:
            probe.press("f6")
            try:
                point = shown(layer, "overlay-held-layer.png")
                since = len(probe.events())
                vm.qmp.click(point["x"], point["y"])
                wait_for("click went through the overlay", 5, lambda: any(
                    event["event"] == "mouse-down" for event in probe.events()[since:]))
                vm.qmp.tap("j")
                hidden(layer)
            finally:
                probe.release("f6")
        finally:
            probe.receiver("restore-receiver")
        probe.press("f6")
        try:
            shown(layer, "overlay-reopened-layer.png")
        finally:
            probe.release("f6")
        hidden(layer)

        for key, message, screenshot in (
            ("f7", "Keymap: Second keymap", "overlay-keymap.png"),
            ("f8", "Copied", "overlay-copy.png"),
            ("f5", "Keymap: Popup acceptance", "overlay-keymap-restored.png"),
        ):
            # Poll UI Automation inside the guest before sending the key. A
            # host round trip can outlast a notice's short visibility window.
            request = probe.command("receiver", "popup-message", wait_response=False,
                                    pid=pid, message=message, wait_ms=8000)
            vm.qmp.tap(key)
            time.sleep(0.5)
            vm.qmp.screendump(vm.logs / screenshot)
            vm.qmp.tap("z")
            result = probe.response("receiver", "popup-message", request)
            if not result.get("visible"):
                raise StepFailed(f"Overlay {message!r} did not appear: {result}")
            assert_editor_focused()
            hidden(message)
        probe.text("zzz")
        if any(event["event"] == "form-deactivated" and not event["form_active"]
               for event in probe.events()[first_event:]):
            raise StepFailed("The receiver lost foreground focus during the overlay scenarios")
        return "layer grid passes clicks and hides on use and release; keymap and copy overlays expire; editor keeps focus"

    def popup_after_unlock():
        probe.reset()
        probe.receiver("lock")
        try:
            wait_for("Windows lock screen", 30, lambda: probe.receiver("session-state")["locked"])
        finally:
            probe.unlock()
        return select("emoji", "q", "☕")

    def emoji_then_snippet():
        probe.reset()
        expected = ""
        for popup, key, piece in (
            ("emoji", "r", "🤨"),
            ("emoji", "t", "💪"),
            # The fixture maps A to B or C before the popup sees it.
            ("emoji", "x", "👀"),
            ("quick", "e", "Have a nice day!"),
        ):
            before = count("t2_shown", popup)
            vm.qmp.tap("f9" if popup == "emoji" else "f10")
            wait_for("popup shown", 10, lambda: count("t2_shown", popup) > before)
            wait_for("popup owns focus", 10, lambda: not probe.state()["form_active"])
            vm.qmp.tap(key)
            expected += piece
            probe.text(expected)
        vm.qmp.screendump(vm.logs / "popup-receiver-snippet.png")
        return "three emojis + 'Have a nice day!' intact in receiver"

    def notepad_snippets():
        def state():
            try:
                return json.loads(probe.read(f"{WORK}\\receiver\\notepad.json"))
            except (StepFailed, ValueError):
                return {}

        def active_state():
            current = state()
            return current if current.get("active") else None

        def exact_text(expected):
            current = active_state()
            return current if current and current.get("text", "").rstrip("\r\n") == expected else None

        probe.reset()
        clipboard = probe.receiver("clipboard-formats", seed=True)["clipboard"]
        if not all(clipboard.values()):
            raise StepFailed(f"Clipboard fixture is incomplete: {clipboard}")
        probe.command("receiver", "notepad", wait_response=False, fresh_document=True)
        completed = False
        try:
            initial = wait_for("owned Notepad in the foreground", 45, active_state)
            if initial.get("text", "").rstrip("\r\n"):
                # Modern Notepad may activate a restored tab before opening the test file.
                vm.qmp.tap("ctrl-n")
            wait_for("empty Notepad document", 45, lambda: exact_text(""))
            # Notepad can foreground the new tab with focus on its tab strip.
            vm.qmp.click(0.5, 0.5)
            expected = "?!:#; "
            vm.qmp.type_ascii(expected)
            baseline = wait_for("Notepad punctuation", 10, lambda: exact_text(expected))
            if baseline.get("font_size") is None:
                raise StepFailed(f"Notepad did not report the starting font size: {baseline}")
            vm.qmp.tap("f11")
            expected += "❓"
            wait_for("mapped question mark in Notepad", 10, lambda: exact_text(expected))
            for popup, key, piece in (
                ("emoji", "s", "❓"),
                ("emoji", "t", "💪"),
                ("quick", "e", "Have a nice day!"),
                ("quick", "e", "Have a nice day!"),
                ("quick", "r", "Looking forward to hearing from you."),
                ("quick", "r", "Looking forward to hearing from you."),
            ):
                before = count("t4_focused", popup)
                vm.qmp.tap("f9" if popup == "emoji" else "f10")
                wait_for(f"{popup} focused from Notepad", 10, lambda: count("t4_focused", popup) > before)
                vm.qmp.tap(key)
                expected += piece
                current = wait_for(f"exact Notepad text {expected!r}", 10, lambda: exact_text(expected))
                if current.get("font_size") != baseline["font_size"] or current.get("modifiers_down"):
                    raise StepFailed(f"Popup paste changed Notepad formatting or modifiers: {current}")
            vm.qmp.type_ascii(" xyz123")
            wait_for("ordinary input after Notepad paste", 10, lambda: exact_text(expected + " xyz123"))
            restored = probe.receiver("clipboard-formats")["clipboard"]
            if restored != clipboard:
                raise StepFailed(f"Clipboard formats changed after popup paste: {restored}")
            vm.qmp.screendump(vm.logs / "popup-notepad-snippets.png")
            completed = True
        except StepFailed:
            (vm.logs / "popup-notepad-failure.json").write_text(
                json.dumps(state(), ensure_ascii=False, indent=2))
            vm.qmp.screendump(vm.logs / "popup-notepad-failure.png")
            raise
        finally:
            try:
                probe.receiver("notepad-close")
                probe.reset()
            except (StepFailed, subprocess.SubprocessError, OSError) as error:
                if completed:
                    raise
                report.skip("popup-notepad-cleanup", str(error))
        return "exact emoji and repeated snippets in Notepad; font, focus, typing and rich clipboard verified"

    def keymap_remap_restart():
        metadata = json.loads(probe.read(ready))

        def command(*arguments):
            shell_ipc(metadata, " ".join(arguments))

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
        restart = f"{WORK}\\popups\\restart-request"
        probe.ps(f"[IO.File]::WriteAllText('{restart}.tmp', '1'); "
                 f"[IO.File]::Move('{restart}.tmp', '{restart}')", timeout=30)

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
            before = count("t2_shown")
            select("emoji", "q", "☕")
            if count("t2_shown") != before + 1:
                raise StepFailed("A single mapper action opened more than one popup after Explorer restart")
        finally:
            shell_command("toggle-mapper")
        return "one tray icon, menu opens Settings, A -> B still works, one popup per mapper action"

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
            # Elevated windows bypass the mapper hook. Open Tecloid's own
            # popup over IPC to exercise the separate text-injection refusal.
            shell_command("show", "quick")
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
        shell_ipc(metadata, "toggle-mapper")
        since = probe.reset()
        try:
            probe.press("f")
            wait_for("application holds virtual Ctrl", 10, lambda: (17, True) in probe.transitions(since))
            ps(f"Get-Process -Id {metadata['pid']} -ErrorAction Stop | Out-Null; "
               f"if (@([IO.Directory]::GetFiles('\\\\.\\pipe\\', '{metadata['pipe']}')).Count -ne 1) "
               "{ throw 'Application pipe missing before crash' }; "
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
        shell_command("toggle-mapper")
        try:
            report.step("tray-settings-toggle", tray_toggle)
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
            report.step("popup-repeat-lhc-emoji", repeat_emoji, False)
            report.step("popup-repeat-lhc-emoji-held-layer", repeat_emoji, True)
            report.step("passive-overlays", passive_overlays)
            if extended:
                report.step("popup-notepad-snippets", notepad_snippets, fatal=True)
                report.step("popup-after-unlock", popup_after_unlock, fatal=True)
                # These scenarios restore their own state. Keep collecting coverage
                # after a failure; the report still fails the overall run.
                if not report.step("popup-elevated-uipi", elevated_popup):
                    try:
                        vm.qmp.screendump(vm.logs / "popup-elevated-uipi-failure.png")
                    except (StepFailed, OSError):
                        report.skip("popup-elevated-uipi-diagnostics", "could not capture screenshot")
        finally:
            shell_command("toggle-mapper")
        if extended:
            if not report.step("shell-explorer-restart", explorer_restart):
                try:
                    vm.qmp.screendump(vm.logs / "shell-explorer-restart-failure.png")
                except (StepFailed, OSError):
                    report.skip("shell-explorer-restart-diagnostics", "could not capture screenshot")
        else:
            for name in ("popup-notepad-snippets", "popup-after-unlock", "popup-elevated-uipi",
                         "shell-explorer-restart"):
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
        # Only this isolated instance owns the advertised keymap and pipe.
        try:
            if not app_crashed:
                metadata = json.loads(probe.read(ready))
                shell_ipc(metadata, "quit")
        except (StepFailed, subprocess.TimeoutExpired, ValueError, OSError):
            if completed:
                raise
            report.skip("popup-cleanup", "cleanup failed; original scenario failure preserved")
