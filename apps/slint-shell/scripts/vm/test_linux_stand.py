"""Receiver transport failures and incomplete desktop coverage must never pass."""

import contextlib
import errno
import importlib.util
import io
import json
from pathlib import Path
from types import SimpleNamespace
import subprocess
import sys
import tempfile
import unittest
from unittest.mock import Mock, call, patch

from vmlib import Qmp, Report, StepFailed, receiver_text, verify_session_lock


def module(name, filename):
    spec = importlib.util.spec_from_file_location(name, Path(__file__).with_name(filename))
    result = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(result)
    return result


guest = module("linux_guest", "linux-guest.py")
linux = module("linux_runner", "run-linux.py")
gnome = module("gnome_runner", "run-gnome.py")
cinnamon = module("cinnamon_runner", "run-cinnamon.py")
windows = module("windows_runner_keymap", "run-windows.py")
matrix_runner = module("linux_matrix", "run-linux-matrix.py")
receiver_probe = module("receiver_probe", "check-linux-receiver.py")


manual_launcher = module("manual_linux", "manual-linux.py")



class PointerInput(unittest.TestCase):
    def test_relative_click_restores_the_tablet_and_releases_the_key_on_error(self):
        qmp = Qmp(None, None)
        qmp.select_pointer = Mock()
        qmp.press = Mock()
        qmp.release = Mock()
        qmp.pointer_button = Mock(side_effect=StepFailed("input unavailable"))
        with self.assertRaisesRegex(StepFailed, "input unavailable"):
            qmp.relative_click_while_held("f")
        self.assertEqual([entry.kwargs for entry in qmp.select_pointer.call_args_list],
                         [{"absolute": False}, {"absolute": True}])
        qmp.press.assert_called_once_with("f")
        qmp.release.assert_called_once_with("f")
        qmp.pointer_button.assert_called_once_with("left")

def guest_shared_checks():
    from manual_acceptance import MANUAL_CHECKS
    return MANUAL_CHECKS


class LinuxStandTests(unittest.TestCase):
    def test_input_grab_waits_for_the_restored_node_and_its_access(self):
        args = SimpleNamespace(device="/dev/input/by-id/test-keyboard", timeout=2)
        observations = [FileNotFoundError(errno.ENOENT, "missing"),
                        PermissionError(errno.EACCES, "not ready"), False, True]
        with patch.object(guest, "device_grabbed", side_effect=observations) as grabbed:
            with patch.object(guest.time, "sleep"), contextlib.redirect_stdout(io.StringIO()) as output:
                guest.cmd_wait_input_grab(args)
        self.assertEqual(grabbed.call_args_list, [call(args.device)] * 4)
        self.assertIn(f"grabbed {args.device}", output.getvalue())

    def test_screen_lock_activates_the_screensaver_and_retries_a_missed_signal(self):
        vm = Mock()
        service = vm.guest
        service.side_effect = ["no", "no", "yes", "no"]

        with patch("vmlib.time.sleep"):
            verify_session_lock(vm, service)

        self.assertEqual(vm.mock_calls, [
            call.guest("screen-locked"),
            call.qmp.press("shift"),
            call.ssh("sudo loginctl lock-sessions"),
            call.guest("screen-locked"),
            call.ssh("sudo loginctl lock-sessions"),
            call.guest("screen-locked"),
            call.qmp.release("shift"),
            call.ssh("sudo loginctl unlock-sessions"),
            call.guest("screen-locked"),
        ])

    def test_selecting_backend_preserves_other_fixture_settings(self):
        with tempfile.TemporaryDirectory() as directory:
            config = Path(directory) / "config.json"
            original = {"version": 1, "settings": {
                "linux": {"textMode": "libeiWithClipboardFallback", "pasteShortcut": "auto"},
                "devices": {"keyboards": ["e2e-keyboard"]},
            }}
            config.write_text(json.dumps(original), encoding="utf-8")
            with patch.object(guest, "CONFIG_DIR", config.parent):
                guest.cmd_set_text_backend(SimpleNamespace(mode="gnomeCommitText"))
            original["settings"]["linux"]["textMode"] = "gnomeCommitText"
            self.assertEqual(json.loads(config.read_text(encoding="utf-8")), original)

    def test_manual_launcher_selects_native_package_without_booting(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            key = root / "key"
            key.touch()
            aliases = {
                "fedora": "plasma6-fedora44",
                "debian": "plasma6-debian13",
                "gnome": "gnome50-ubuntu26.04",
                "gnome50": "gnome50-ubuntu26.04",
                "gnome46": "gnome46-ubuntu24.04",
                "cinnamon": "cinnamon6.6-mint22.3",
            }
            stands = {stand: stand for stand in manual_launcher.STANDS}
            for stand, canonical in (stands | aliases).items():
                filename, _ = manual_launcher.STANDS[canonical]
                vm = root / f"tecloid-{canonical}"
                vm.mkdir(exist_ok=True)
                config = {"ssh_key": str(key)}
                if canonical == "plasma6-fedora44":
                    config["base"] = "acceptance.qcow2"
                (vm / config.get("base", "base.qcow2")).touch()
                (vm / "vm.json").write_text(json.dumps(config))
                packages = root / "release-artifacts"
                packages.mkdir(exist_ok=True)
                package = packages / filename.format(version="1.2.3")
                package.touch()
                metadata = {"target_directory": str(root),
                            "packages": [{"name": "slint-shell", "version": "1.2.3"}]}
                output = io.StringIO()
                with patch.object(sys, "argv", ["manual-linux.py", stand, "--vm-root", str(root), "--check"]), \
                        patch.object(manual_launcher.subprocess, "check_output", return_value=json.dumps(metadata)), \
                        patch.object(manual_launcher.os, "execv") as boot, \
                        contextlib.redirect_stdout(output):
                    manual_launcher.main()
                boot.assert_not_called()
                self.assertIn(str(package), output.getvalue())
                with patch.object(sys, "argv", ["manual-linux.py", stand, "--vm-root", str(root)]), \
                        patch.object(manual_launcher.subprocess, "check_output", return_value=json.dumps(metadata)), \
                        patch.object(manual_launcher.os, "chdir"), \
                        patch.object(manual_launcher.os, "execv") as boot, \
                        contextlib.redirect_stdout(output):
                    manual_launcher.main()
                command = boot.call_args.args[1]
                runner = {
                    "gnome50-ubuntu26.04": "run-gnome.py",
                    "gnome46-ubuntu24.04": "run-gnome.py",
                    "cinnamon6.6-mint22.3": "run-cinnamon.py",
                }.get(canonical, "run-linux.py")
                self.assertEqual(command[command.index("--vm") + 1], str(vm))
                self.assertEqual(Path(command[1]).name, runner)
                self.assertIn("--manual", command)
                self.assertEqual("--popup-mode" in command, runner == "run-linux.py")


    def test_cinnamon_checklist_keeps_shared_checks_and_ends_with_removal(self):
        names = [name for name, _ in cinnamon.CINNAMON_MANUAL_CHECKS]
        self.assertEqual(names[-1], "removal")
        self.assertTrue({name for name, _ in guest_shared_checks()} <= set(names))
        self.assertIn("x11-window-actions", names)

    def test_x11_layouts_parse_xprop_rules_names(self):
        with patch.object(guest, "xprop_root",
                          return_value='"evdev", "pc105", "us,ru", ",", "grp:alt_shift_toggle"'):
            self.assertEqual(guest.x11_layouts(), "us,ru")
        with patch.object(guest, "xprop_root", return_value=""):
            self.assertEqual(guest.x11_layouts(), "")

    def test_gnome_manual_checklist_keeps_skipped_checks_incomplete(self):
        report = Report()
        checks = gnome.manual_checks("/usr/share/tecloid/install-gnome-extension.sh",
                                    "sudo apt-get remove tecloid")
        with contextlib.redirect_stdout(io.StringIO()):
            gnome.manual_acceptance(report, lambda _: "skip", checks=checks)
        self.assertTrue(report.unsuccessful)
        self.assertIn("manual-gnome-bridge", report.incomplete)
        self.assertIn("manual-gnome-clipboard", report.incomplete)
        self.assertEqual(checks[-1][0], "removal")

    def test_manual_acceptance_records_operator_results(self):
        report = Report()
        answers = iter(["invalid", "fail broken tray", "skip no device"] +
                       ["pass checked"] * (len(linux.MANUAL_CHECKS) - 2))
        with contextlib.redirect_stdout(io.StringIO()):
            linux.manual_acceptance(report, lambda _: next(answers))
        self.assertTrue(report.unsuccessful)
        self.assertEqual(report.failed, 1)
        self.assertEqual(len(report.incomplete), 2)
        self.assertEqual(report.steps[0][2], "operator: broken tray")

    def test_manual_acceptance_requires_every_item(self):
        report = Report()
        with contextlib.redirect_stdout(io.StringIO()):
            linux.manual_acceptance(report, lambda _: "pass")
        self.assertFalse(report.unsuccessful)
        self.assertEqual(len(report.steps), len(linux.MANUAL_CHECKS))

    def test_disabled_startup_rejects_a_process_even_without_ipc(self):
        args = SimpleNamespace(absent=True, timeout=90)
        with patch.object(guest.time, "monotonic", side_effect=[0, 1]), \
                patch.object(guest, "processes", return_value=["123"]), \
                patch.object(guest, "app_ipc") as app:
            with self.assertRaises(SystemExit):
                guest.cmd_wait_app(args)
            app.assert_not_called()

    def test_disabled_startup_observes_the_entire_interval(self):
        args = SimpleNamespace(absent=True, timeout=90)
        with patch.object(guest.time, "monotonic", side_effect=[0, 1, 45, 90]), \
                patch.object(guest.time, "sleep") as sleep, \
                patch.object(guest, "processes", return_value=[]), \
                patch.object(guest, "app_ipc", return_value=SimpleNamespace(returncode=1)) as app:
            guest.cmd_wait_app(args)
            self.assertEqual(app.call_count, 2)
            self.assertEqual(sleep.call_count, 2)

    def test_portal_denial_stops_after_the_job_is_cancelled(self):
        click = Mock()
        visible = Mock(return_value=False)
        with patch.object(linux.time, "sleep"):
            linux.decline_portal_dialogs([[0.7, 0.6], [0.6, 0.6]], click,
                                         lambda: click.call_count == 1, visible)
        self.assertEqual(click.call_count, 1)
        visible.assert_not_called()

    def test_portal_denial_handles_a_second_dialog(self):
        click = Mock()
        with patch.object(linux.time, "sleep"):
            linux.decline_portal_dialogs([[0.7, 0.6], [0.6, 0.6]], click,
                                         lambda: click.call_count == 2, lambda: True)
        self.assertEqual(click.call_count, 2)

    def test_portal_denial_still_requires_a_cancelled_job(self):
        with patch.object(linux.time, "sleep"), patch.object(linux, "wait_for") as wait:
            def probe(what, timeout, callback):
                if not callback():
                    raise StepFailed("timed out: " + what)
            wait.side_effect = probe
            with self.assertRaisesRegex(StepFailed, "declined text job"):
                linux.decline_portal_dialogs([[0.7, 0.6]], Mock(), lambda: False, lambda: False)

    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        self.work = patch.object(guest, "WORK", Path(self.tmp.name))
        self.work.start()
        self.addCleanup(self.work.stop)
        self.args = SimpleNamespace(name="probe", timeout=0, expect=None, title_suffix="")

    def result(self):
        output = io.StringIO()
        with contextlib.redirect_stdout(output):
            guest.cmd_receiver_result(self.args)
        return receiver_text(output.getvalue())

    def test_timeout_cannot_be_accepted_as_empty_input(self):
        with patch.object(guest, "unit_active", return_value=True), patch.object(guest.subprocess, "run") as run:
            with self.assertRaises(SystemExit):
                self.result()
            self.assertIn("stop", run.call_args.args[0])
            self.assertIn("--no-block", run.call_args.args[0])
            self.assertLessEqual(run.call_args.kwargs["timeout"], 5)

    def test_exited_receiver_without_result_fails(self):
        self.args.timeout = 5
        with patch.object(guest, "unit_active", return_value=False), self.assertRaises(SystemExit):
            self.result()

    def test_cancelled_receiver_does_not_pass_negative_input_assertion(self):
        guest.receiver_path("probe").write_text(json.dumps({"status": "failed", "text": "", "exit_code": 1}))
        with self.assertRaises(SystemExit):
            self.result()

    def test_empty_whitespace_and_unicode_are_exact_results(self):
        for text in ("", "  ", "\nhello\n\n", "Привет 👩‍💻\n"):
            guest.receiver_path("probe").write_text(json.dumps({"status": "accepted", "text": text, "exit_code": 0}))
            self.assertEqual(self.result(), text)

    def test_dialog_wrapper_removes_only_one_framing_newline(self):
        for raw, expected in ((b'\n', ''), (b'\nhello\n\n', '\nhello\n'), (b'  \n', '  ')):
            completed = subprocess.CompletedProcess([], 0, raw, b'')
            with patch.object(guest, "user_environment", return_value={}), patch.object(guest.subprocess, "run", return_value=completed):
                guest.cmd_receive(self.args)
            self.assertEqual(self.result(), expected)

    def test_wrapper_records_cancel_as_failure(self):
        completed = subprocess.CompletedProcess([], 1, b'', b'cancelled')
        with patch.object(guest, "user_environment", return_value={}), patch.object(guest.subprocess, "run", return_value=completed):
            guest.cmd_receive(self.args)
        with self.assertRaises(SystemExit):
            self.result()

    def test_application_resetting_the_fixture_is_an_explicit_setup_failure(self):
        with patch.object(guest, "CONFIG_DIR", Path(self.tmp.name)):
            config = Path(self.tmp.name) / "config.json"
            config.write_text('{"settings":{}}')
            with self.assertRaises(SystemExit):
                guest.cmd_check_keymap(SimpleNamespace(device="/dev/test"))
            config.write_text(json.dumps({"settings": {"devices": {"keyboards": ["/dev/test"]},
                                                       "keymaps": {"manualKeymap": "user:E2E"}}}))
            with contextlib.redirect_stdout(io.StringIO()):
                guest.cmd_check_keymap(SimpleNamespace(device="/dev/test"))

    def test_host_rejects_transport_noise_missing_and_malformed_results(self):
        for raw in ('', 'ssh failed', '{}', 'null', '[]', '{"status":"failed","text":""}',
                    '{"status":"accepted","text":null}', '{"status":"accepted","text":"","exit_code":1}',
                    '{"status":"accepted","text":"","exit_code":false}', '{"status":"accepted","text":""}'):
            with self.assertRaises(StepFailed):
                receiver_text(raw)

    def test_popup_ipc_ack_without_frame_or_focus_does_not_pass(self):
        with patch.object(guest, "app", return_value=SimpleNamespace(returncode=0)), \
             patch.object(guest, "metric_count", return_value=0), \
             patch.object(guest, "wait", side_effect=SystemExit(1)), \
             self.assertRaises(SystemExit):
            guest.cmd_popups(SimpleNamespace())

    def test_failed_prerequisite_blocks_without_running_scenario(self):
        report = Report()
        scenario = Mock()
        with contextlib.redirect_stdout(io.StringIO()):
            report.step("start", lambda: (_ for _ in ()).throw(StepFailed("start failed")))
            self.assertFalse(report.step("held-keys", scenario, requires=("start",)))
        scenario.assert_not_called()
        self.assertEqual(report.steps[-1][1], "BLOCKED")
        self.assertTrue(report.unsuccessful)

    def test_a_later_failed_precondition_invalidates_an_earlier_pass(self):
        report = Report()
        report.require(("start",))
        report.steps = [("start", "passed", ""), ("start", "FAILED", "restart failed")]
        self.assertFalse(report.passed("start"))
        self.assertEqual(report.incomplete, ["start"])

    def test_required_skipped_or_unreached_step_is_incomplete(self):
        for status in ("skipped", "BLOCKED", None):
            report = Report()
            report.require(("suspend",))
            if status:
                report.steps.append(("suspend", status, "unavailable"))
            with contextlib.redirect_stdout(io.StringIO()):
                path = Path(self.tmp.name) / "summary.txt"
                report.write([], path)
            self.assertTrue(report.unsuccessful)
            self.assertIn("Acceptance: INCOMPLETE", path.read_text())
            if status is None:
                self.assertIn("suspend: NOT RUN", path.read_text())

    def test_complete_keymap_allows_only_explicit_nonrequired_skip(self):
        report = Report()
        report.require(("suspend",))
        with contextlib.redirect_stdout(io.StringIO()):
            report.step("suspend", lambda: "resumed")
            report.skip("physical-hardware", "VM scope")
        self.assertFalse(report.unsuccessful)

    def test_linux_acceptance_rejects_short_stress_missing_upgrade_and_no_s3(self):
        args = SimpleNamespace(acceptance=True, stress_seconds=180, previous=None, first_release=True)
        linux.validate_acceptance(args)
        with self.assertRaises(StepFailed):
            linux.validate_acceptance(args, "S3 not available")
        for field, value in (("stress_seconds", 179), ("first_release", False), ("previous", Path("old.deb"))):
            changed = SimpleNamespace(**{**vars(args), field: value})
            with self.assertRaises(StepFailed):
                linux.validate_acceptance(changed)

    def test_negative_receiver_probe_does_not_accept_transport_failure(self):
        probe = receiver_probe.ReceiverProbe(Mock())
        probe.guest = Mock(side_effect=["ready", StepFailed("ssh exited with 255")])
        with self.assertRaisesRegex(StepFailed, "ssh exited with 255"):
            probe.expect_failure("cancelled", "receiver failed:", "esc")
        probe.guest = Mock(side_effect=["ready", StepFailed("ssh exited with 255: receiver timed out")])
        with self.assertRaisesRegex(StepFailed, "ssh exited with 255"):
            probe.expect_failure("timeout", "receiver timed out")
        probe.guest = Mock(side_effect=["ready", StepFailed("guest exited with 1: receiver failed:")])
        self.assertEqual(probe.expect_failure("cancelled", "receiver failed:", "esc"), "receiver failed:")
        probe.guest = Mock(side_effect=["ready", "unexpected success"])
        with self.assertRaisesRegex(StepFailed, "silently accepted"):
            probe.expect_failure("timeout", "receiver timed out")

    def test_matrix_covers_every_backend_and_desktop_package_combination(self):
        args = SimpleNamespace(deb_vm=Path("debian"), rpm_vm=Path("fedora"),
                               deb_package=Path("new.deb"), rpm_package=Path("new.rpm"),
                               previous_deb=None, previous_rpm=None, first_release=True,
                               stress_seconds=180)
        commands = matrix_runner.matrix(args)
        self.assertEqual(len(commands), 12)
        self.assertEqual(len({name for name, _ in commands}), 12)
        for _, command in commands:
            self.assertIn("--acceptance", command)
            self.assertIn("--first-release", command)
        args.first_release = False
        with self.assertRaises(StepFailed):
            matrix_runner.matrix(args)
        args.previous_deb = Path("old.deb")
        with self.assertRaises(StepFailed):
            matrix_runner.matrix(args)
        args.previous_rpm = Path("old.rpm")
        self.assertEqual(len(matrix_runner.matrix(args)), 12)
        args.rpm_vm = args.deb_vm
        with self.assertRaises(StepFailed):
            matrix_runner.matrix(args)

    def test_windows_acceptance_rejects_smoke_and_diagnostic_filters(self):
        args = SimpleNamespace(acceptance=True, suite="full", extended=True,
                               mapper_from=None, mapper_only=None, stress_seconds=180,
                               previous_package=None, first_release=True)
        windows.validate_acceptance(args)
        for field, value in (("suite", "smoke"), ("extended", False), ("mapper_only", "mapper-remap"),
                             ("mapper_from", "mapper-remap"), ("stress_seconds", 179)):
            with self.assertRaises(StepFailed):
                windows.validate_acceptance(SimpleNamespace(**{**vars(args), field: value}))


if __name__ == "__main__":
    unittest.main()
