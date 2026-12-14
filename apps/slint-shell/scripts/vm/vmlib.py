"""Shared helpers of the local KVM/QEMU e2e stands: VM description, a disposable
overlay disk, QEMU with a QMP socket, key injection and ssh into the guest.

A VM lives in its own directory outside the repository with a `vm.json` that
describes it (see docs/testing.md, "L4: virtual machines").
"""

import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import socket
import subprocess
import tarfile
import tempfile
import time

REPO = Path(__file__).resolve().parents[4]
KEYBOARD_PORT = "2"


def source_archive(path):
    """Tracked and untracked-but-not-ignored files: the tree as it is now."""
    names = subprocess.run(
        ["git", "ls-files", "-z", "--cached", "--others", "--exclude-standard"],
        cwd=REPO, capture_output=True, check=True,
    ).stdout.decode().strip("\0").split("\0")
    with tarfile.open(path, "w:gz") as archive:
        for name in filter(None, names):
            if (REPO / name).is_file():
                archive.add(REPO / name, arcname=name, recursive=False)
    return sum(bool(name) and (REPO / name).is_file() for name in names), hashlib.sha256(path.read_bytes()).hexdigest()


class StepFailed(Exception):
    pass


def synchronize_clock(ps):
    """Correct Windows guest RTC skew before writing sources or building."""
    query = "[DateTimeOffset]::UtcNow.ToUnixTimeSeconds()"
    skew = int(ps(query, timeout=30).strip()) - time.time()
    if abs(skew) > 30:
        timestamp = int(time.time())
        ps("$ErrorActionPreference = 'Stop'; "
           f"Set-Date -Date ([DateTimeOffset]::FromUnixTimeSeconds({timestamp}).LocalDateTime) | Out-Null",
           timeout=30)
    if abs(int(ps(query, timeout=30).strip()) - time.time()) > 30:
        raise StepFailed("Guest UTC clock is not synchronized; refusing to poison the Cargo cache")
    return f"guest UTC verified; initial skew {skew:+.0f}s"


class Vm:
    """One VM directory: `vm.json`, the base image and per-run state."""

    def __init__(self, directory):
        self.dir = Path(directory).expanduser().resolve()
        config_path = self.dir / "vm.json"
        if not config_path.is_file():
            raise SystemExit(f"{config_path} not found; see docs/testing.md")
        self.config = json.loads(config_path.read_text(encoding="utf-8"))
        self.machine = self.config.get("machine", "q35")
        if not isinstance(self.machine, str) or not re.fullmatch(r"[A-Za-z0-9_.-]+", self.machine):
            raise SystemExit("machine must be a QEMU machine type without options")
        if self.config.get("uefi") and not (
            self.machine == "q35" or self.machine.startswith("pc-q35-")
        ):
            raise SystemExit("the UEFI stand requires a q35 machine")
        self.name = self.config.get("name", self.dir.name)
        self.base = self.dir / self.config.get("base", "base.qcow2")
        self.user = self.config["user"]
        self.key = Path(self.config["ssh_key"]).expanduser()
        self.port = int(self.config.get("ssh_port", 2222))
        stamp = time.strftime("%Y%m%d-%H%M%S")
        self.run_dir = self.dir / "runs" / stamp
        self.logs = self.run_dir / "logs"
        self.qemu = None
        self.swtpm = None
        self.ssh_multiplex = False
        # UNIX socket paths are limited to 108 bytes: keep them short.
        self.sockets = Path(tempfile.mkdtemp(
            prefix="tecloid-vm-", dir=os.environ.get("XDG_RUNTIME_DIR") or "/tmp"))

    def get(self, key, default=None):
        return self.config.get(key, default)

    # --- QEMU lifecycle -------------------------------------------------

    def start(self, show=False):
        if not self.base.is_file():
            raise SystemExit(f"base image {self.base} not found")
        self.logs.mkdir(parents=True)
        overlay = self.run_dir / "run.qcow2"
        subprocess.run(
            ["qemu-img", "create", "-q", "-f", "qcow2", "-F", "qcow2",
             "-b", str(self.base), str(overlay)],
            check=True,
        )
        bus = self.get("disk_bus", "virtio")
        command = [
            "qemu-system-x86_64", "-name", f"tecloid-e2e-{self.name}",
            "-enable-kvm", "-cpu", self.get("cpu", "host"),
            "-smp", str(self.get("cpus", 4)), "-m", str(self.get("memory", 6144)),
            # Fixed ports: a replugged keyboard keeps its /dev/input/by-id name.
            "-device", "qemu-xhci", "-device", "usb-tablet,port=1",
            "-device", "usb-mouse,port=3",
            "-device", f"usb-kbd,id=kbd0,port={KEYBOARD_PORT}",
            "-netdev", f"user,id=net0,hostfwd=tcp:127.0.0.1:{self.port}-:22",
            "-device", f"{self.get('nic', 'virtio-net-pci')},netdev=net0",
            "-device", "virtio-rng-pci",
            "-qmp", f"unix:{self.sockets / 'qmp.sock'},server=on,wait=off",
            "-display", "gtk,gl=off" if show else "none",
        ]
        if self.get("audio"):
            # A guest HDA endpoint for volume-key tests, with silent host output.
            command += ["-audiodev", "none,id=tecloid-audio", "-device", "intel-hda",
                        "-device", "hda-duplex,audiodev=tecloid-audio"]
        if self.get("vga"):
            command += ["-vga", "none", "-device", self.get("vga")]
        if self.get("uefi"):
            command += self._uefi_arguments()
        else:
            command += ["-machine", f"{self.machine},accel=kvm"]
        if bus == "ahci":
            command += [
                "-device", "ich9-ahci,id=ahci",
                "-drive", f"file={overlay},if=none,id=osdisk,format=qcow2,discard=unmap",
                "-device", "ide-hd,drive=osdisk,bus=ahci.0,bootindex=1",
            ]
        else:
            command += ["-drive", f"file={overlay},if=virtio,format=qcow2,discard=unmap"]
        if self.get("cdrom"):
            command += ["-cdrom", str(Path(self.get("cdrom")).resolve())]
        cache = self.get("cache_disk")
        if cache:
            # Persistent between runs: keeps Cargo's target directory warm.
            command += ["-drive", f"file={self.dir / cache},if=none,id=cache,format=qcow2"]
            command += ["-device", "ide-hd,drive=cache,bus=ahci.1" if bus == "ahci"
                        else "virtio-blk-pci,drive=cache"]
        with (self.logs / "qemu.log").open("w") as log:
            # The controller must collect diagnostics before Ctrl+C stops the VM.
            self.qemu = subprocess.Popen(command, stdout=log, stderr=log, start_new_session=True)
        self.qmp = Qmp(self.sockets / "qmp.sock", self.qemu, self.logs / "qmp-events.jsonl")
        # Confirm this process started before SSH can reach an older VM that
        # still owns the forwarded port while it is shutting down.
        self.qmp.status()

    def _uefi_arguments(self):
        uefi = self.get("uefi")
        vars_copy = self.run_dir / "OVMF_VARS.fd"
        shutil.copy2(self.dir / uefi["vars"], vars_copy)
        arguments = [
            "-machine", f"{self.machine},accel=kvm,smm=on",
            "-global", "driver=cfi.pflash01,property=secure,value=on",
            "-drive", f"if=pflash,format=raw,readonly=on,file={uefi['code']}",
            "-drive", f"if=pflash,format=raw,file={vars_copy}",
        ]
        if uefi.get("tpm"):
            # Windows binds state to the TPM: each run starts from a copy of
            # the TPM that belongs to the base image.
            tpm = self.run_dir / "tpm"
            shutil.copytree(self.dir / uefi["tpm"], tpm)
            sock = self.sockets / "swtpm.sock"
            with (self.logs / "swtpm.log").open("w") as log:
                self.swtpm = subprocess.Popen(
                    ["swtpm", "socket", "--tpm2", "--tpmstate", f"dir={tpm}",
                     "--ctrl", f"type=unixio,path={sock}"],
                    stdout=log, stderr=log,
                )
            wait_for("swtpm socket", 10, sock.exists)
            arguments += [
                "-chardev", f"socket,id=chrtpm,path={sock}",
                "-tpmdev", "emulator,id=tpm0,chardev=chrtpm",
                "-device", "tpm-tis,tpmdev=tpm0",
            ]
        return arguments

    def close_ssh_master(self):
        if self.ssh_multiplex and (self.sockets / "ssh").exists():
            try:
                subprocess.run(["ssh", *self._ssh_options(), "-O", "exit", "-p", str(self.port),
                                f"{self.user}@127.0.0.1"], capture_output=True, timeout=5)
            except (OSError, subprocess.TimeoutExpired):
                pass

    def stop(self, keep=False):
        self.close_ssh_master()
        if self.qemu and self.qemu.poll() is None:
            try:
                self.qmp.execute("system_powerdown")
                self.qemu.wait(timeout=90)
            except (OSError, StepFailed, subprocess.TimeoutExpired):
                self.qemu.kill()
                self.qemu.wait()
        if self.swtpm and self.swtpm.poll() is None:
            self.swtpm.terminate()
            self.swtpm.wait()
        shutil.rmtree(self.sockets, ignore_errors=True)
        if not keep:
            for name in ("run.qcow2", "OVMF_VARS.fd", "tpm"):
                path = self.run_dir / name
                if path.is_dir():
                    shutil.rmtree(path)
                else:
                    path.unlink(missing_ok=True)

    # --- ssh ------------------------------------------------------------

    def _ssh_options(self):
        options = ["-i", str(self.key), "-o", "BatchMode=yes",
                   "-o", "StrictHostKeyChecking=no", "-o", "UserKnownHostsFile=/dev/null",
                   "-o", "LogLevel=ERROR", "-o", "ConnectTimeout=5"]
        if self.ssh_multiplex:
            options += ["-o", "ControlMaster=auto", "-o", "ControlPersist=60",
                        "-o", f"ControlPath={self.sockets / 'ssh'}",
                        "-o", "ServerAliveInterval=10", "-o", "ServerAliveCountMax=3"]
        return options

    def ssh(self, command, check=True, timeout=600, background=False):
        """Run `command` in the guest's login shell; returns its stdout."""
        argv = self._ssh_command(command)
        if background:
            return subprocess.Popen(argv, stdin=subprocess.DEVNULL, stdout=subprocess.PIPE, stderr=subprocess.PIPE,
                                    text=True)
        result = subprocess.run(argv, capture_output=True, text=True, timeout=timeout)
        if check and result.returncode:
            raise StepFailed(f"`{command}` exited with {result.returncode}:\n"
                             f"{result.stdout[-3000:]}{result.stderr[-3000:]}")
        return result.stdout

    def _ssh_command(self, command):
        return ["ssh", *self._ssh_options(), "-p", str(self.port),
                f"{self.user}@127.0.0.1", command]

    def ssh_logged(self, command, log_path):
        """Start a guest command with both streams directed to a host log."""
        with log_path.open("wb") as log:
            return subprocess.Popen(self._ssh_command(command), stdin=subprocess.DEVNULL,
                                    stdout=log, stderr=subprocess.STDOUT)

    def copy_to(self, source, destination):
        subprocess.run(["scp", *self._ssh_options(), "-P", str(self.port), "-r",
                        str(source), f"{self.user}@127.0.0.1:{destination}"],
                       check=True, capture_output=True, timeout=600)

    def copy_from(self, source, destination):
        result = subprocess.run(["scp", *self._ssh_options(), "-P", str(self.port), "-r",
                                 f"{self.user}@127.0.0.1:{source}", str(destination)],
                                capture_output=True, timeout=600)
        return result.returncode == 0

    def wait_ssh(self, timeout=600):
        def ready():
            if self.qemu.poll() is not None:
                raise StepFailed(f"QEMU exited with {self.qemu.returncode}; "
                                 f"see {self.logs / 'qemu.log'}")
            try:
                self.ssh("echo ok", timeout=20)
                return True
            except (StepFailed, subprocess.TimeoutExpired):
                return False
        wait_for("ssh in the guest", timeout, ready, interval=5)


class Qmp:
    """Minimal QMP client: commands, key taps and screenshots."""

    def __init__(self, path, process, event_log=None):
        self.event_log = event_log
        self.path = path
        self.process = process
        self.sock = None
        self.buffer = b""
        self.held = set()

    def _connect(self):
        if self.sock:
            return
        def connect():
            if self.process.poll() is not None:
                raise StepFailed("QEMU exited before QMP was available")
            try:
                sock = socket.socket(socket.AF_UNIX)
                sock.connect(str(self.path))
                self.sock = sock
                return True
            except OSError:
                return False
        wait_for("QMP socket", 30, connect, interval=0.2)
        self.sock.settimeout(30)
        self._read()  # greeting
        self.execute("qmp_capabilities")

    def _read(self):
        while b"\n" not in self.buffer:
            chunk = self.sock.recv(65536)
            if not chunk:
                raise StepFailed("QMP connection closed")
            self.buffer += chunk
        line, self.buffer = self.buffer.split(b"\n", 1)
        return json.loads(line)

    def execute(self, command, **arguments):
        self._connect()
        message = {"execute": command}
        if arguments:
            message["arguments"] = arguments
        self.sock.sendall(json.dumps(message).encode() + b"\n")
        while True:
            reply = self._read()
            if "event" in reply and self.event_log is not None:
                with self.event_log.open("a", encoding="utf-8") as log:
                    log.write(json.dumps(reply) + "\n")
            if "return" in reply:
                return reply["return"]
            if "error" in reply:
                raise StepFailed(f"QMP {command}: {reply['error'].get('desc')}")

    def _keys(self, keys, down):
        events = [{"type": "key", "data": {"down": down,
                                           "key": {"type": "qcode", "data": key}}}
                  for key in keys]
        self.execute("input-send-event", events=events)
        for key in keys:
            if down:
                self.held.add(key)
            else:
                self.held.discard(key)

    def release_all(self):
        for key in tuple(self.held):
            self.release(key)

    def press(self, key):
        self._keys([key], True)

    def release(self, key):
        self._keys([key], False)

    def sequence(self, *events):
        """`("f", True)` presses, `("f", False)` releases, a number sleeps:
        exact timing for tap/hold decisions."""
        for event in events:
            if isinstance(event, (int, float)):
                time.sleep(event)
            else:
                self._keys([event[0]], event[1])

    def move_pointer(self, x, y):
        """Move to (x, y), fractions of the screen size (usb-tablet)."""
        self.select_pointer(absolute=True)
        self.execute("input-send-event", events=[
            {"type": "abs", "data": {"axis": "x", "value": int(x * 32767)}},
            {"type": "abs", "data": {"axis": "y", "value": int(y * 32767)}}])

    def click(self, x, y, button="left"):
        """Click at (x, y), fractions of the screen size (usb-tablet)."""
        self.move_pointer(x, y)
        time.sleep(0.2)
        self.pointer_button(button)

    def select_pointer(self, *, absolute):
        name = "QEMU HID Tablet" if absolute else "QEMU HID Mouse"
        matches = [device for device in self.execute("query-mice") if device["name"] == name]
        if len(matches) != 1:
            raise StepFailed(f"Expected one {name}, got {matches}")
        device = matches[0]
        if not device["current"]:
            self.execute("human-monitor-command", **{"command-line": f"mouse_set {device['index']}"})
            if not any(item["index"] == device["index"] and item["current"]
                       for item in self.execute("query-mice")):
                raise StepFailed(f"QEMU did not activate {name}")

    def relative_click_while_held(self, key):
        self.select_pointer(absolute=False)
        try:
            self.press(key)
            try:
                # Let the keyboard HID report arrive before the mouse HID report.
                time.sleep(0.05)
                self.pointer_button("left")
            finally:
                self.release(key)
        finally:
            self.select_pointer(absolute=True)

    def pointer_button(self, button):
        """Send a click or a wheel step through the guest's HID pointer."""
        try:
            self.execute("input-send-event", events=[
                {"type": "btn", "data": {"down": True, "button": button}}])
            time.sleep(0.1)
        finally:
            self.execute("input-send-event", events=[
                {"type": "btn", "data": {"down": False, "button": button}}])
        time.sleep(0.1)

    def replug_keyboard(self, away=3):
        """Unplug the USB keyboard and plug it back into the same port."""
        self.execute("device_del", id="kbd0")
        time.sleep(away)
        self.execute("device_add", driver="usb-kbd", id="kbd0", port=KEYBOARD_PORT)

    def status(self):
        return self.execute("query-status")["status"]

    def tap(self, *chords, delay=0.08):
        """Tap QEMU qcodes; `shift-x` presses a chord. Pauses keep the
        guest's tap/hold timing unambiguous."""
        for chord in chords:
            keys = chord.split("-")
            for key in keys:
                self._keys([key], True)
                time.sleep(0.02)
            for key in reversed(keys):
                self._keys([key], False)
                time.sleep(0.02)
            time.sleep(delay)

    def type_ascii(self, text):
        """Type US-layout text through the emulated keyboard, without logging it."""
        plain = dict(zip(" `-=[]\\;',./", (
            "spc", "grave_accent", "minus", "equal", "bracket_left", "bracket_right",
            "backslash", "semicolon", "apostrophe", "comma", "dot", "slash")))
        shifted = dict(zip('~!@#$%^&*()_+{}|:"<>?', (
            "grave_accent", "1", "2", "3", "4", "5", "6", "7", "8", "9", "0",
            "minus", "equal", "bracket_left", "bracket_right", "backslash",
            "semicolon", "apostrophe", "comma", "dot", "slash")))
        keys = []
        for character in text:
            if character.isascii() and character.isalnum():
                keys.append(("shift-" if character.isupper() else "") + character.lower())
            elif character in plain:
                keys.append(plain[character])
            elif character in shifted:
                keys.append("shift-" + shifted[character])
            else:
                raise StepFailed("QMP text requires printable US-layout ASCII")
        self.tap(*keys, delay=0.01)

    def screendump(self, path):
        try:
            self.execute("screendump", filename=str(path), format="png")
        except StepFailed:
            pass


def wait_for(what, timeout, probe, interval=0.5):
    deadline = time.monotonic() + timeout
    while True:
        value = probe()
        if value:
            return value
        if time.monotonic() >= deadline:
            raise StepFailed(f"timed out waiting for {what}")
        time.sleep(interval)


def verify_popup_destination(vm, guest, open_popup):
    for scenario in ("switch", "closed"):
        source = f"focus-{scenario}-source"
        other = f"focus-{scenario}-other"
        guest(f"start-receiver --name {source} --tagged")
        open_popup()
        guest(f"start-receiver --name {other} --tagged --keep-existing")
        if scenario == "closed":
            vm.ssh(f"systemctl --user stop tecloid-e2e-receiver-{source}.service")
        vm.qmp.tap("q")
        time.sleep(1)
        vm.qmp.tap("ret")
        text = receiver_text(guest(f"receiver-result --name {other}"))
        if text not in ("", "q"):
            raise StepFailed(f"{scenario}: unexpected text in the other window: {text!r}")
    return "switching or closing the source never typed the popup choice in the other window"


def verify_held_key_crash(vm, guest, expect, popup_mode="auto"):
    killed = False

    def kill_held():
        nonlocal killed
        vm.qmp.press("shift")
        try:
            time.sleep(0.5)
            guest("kill-app")
            killed = True
            time.sleep(2)
        finally:
            vm.qmp.release("shift")
        time.sleep(0.5)
        vm.qmp.tap("a", "b", "c")

    try:
        return expect("stuck-kill", "abc", action=kill_held)
    finally:
        if killed:
            # Keep the settings window from taking focus from the next receiver.
            guest(f"start-app --background --popups {popup_mode}")
            guest("mapper --timeout 30")


def verify_session_lock(vm, guest):
    # Query first so D-Bus can activate a stopped screensaver before logind
    # broadcasts the lock signal. It can still be subscribing to logind.
    wait_for("initially unlocked screen", 15, lambda: guest("screen-locked") == "no")

    def lock():
        vm.ssh("sudo loginctl lock-sessions")
        return guest("screen-locked") == "yes"

    vm.qmp.press("shift")
    try:
        wait_for("screen lock", 15, lock)
    finally:
        vm.qmp.release("shift")
        vm.ssh("sudo loginctl unlock-sessions")
    wait_for("screen unlock", 15, lambda: guest("screen-locked") == "no")


def verify_close_window(vm, guest):
    guest("start-receiver --name close-other --tagged")
    guest("start-receiver --name close-target --tagged --keep-existing")
    vm.qmp.tap("f9")
    wait_for("target window to close", 10,
             lambda: guest("receiver-state --name close-target") == "failed")
    if guest("receiver-state --name close-other") != "open":
        raise StepFailed("the unfocused window closed too")
    return "only the focused receiver closed"


def receiver_text(raw):
    """Decode a completed receiver; empty text is distinct from missing output."""
    try:
        result = json.loads(raw)
    except (ValueError, TypeError) as error:
        raise StepFailed("invalid receiver result JSON") from error
    if (not isinstance(result, dict) or result.get("status") != "accepted"
            or type(result.get("exit_code")) is not int or result["exit_code"] != 0
            or not isinstance(result.get("text"), str)):
        raise StepFailed(f"receiver did not accept input: {result!r}")
    return result["text"]


class StepSkipped(Exception):
    """A scenario could not run because the environment lacks a prerequisite."""


class Report:
    """Named steps with their outcome; failures do not stop later steps
    unless the caller says so."""

    def __init__(self):
        self.steps = []
        self.required = set()

    def require(self, names):
        self.required.update(names)

    def passed(self, name):
        return next((status == "passed" for step, status, _ in reversed(self.steps) if step == name), False)

    def step(self, name, function, *arguments, fatal=False, requires=()):
        missing = [dependency for dependency in requires if not self.passed(dependency)]
        if missing:
            detail = "unmet prerequisites: " + ", ".join(missing)
            self.steps.append((name, "BLOCKED", detail))
            print(f"{name:<28} BLOCKED ({detail})")
            if fatal:
                raise StepFailed(detail)
            return False
        print(f"{name:<28} ", end="", flush=True)
        try:
            detail = function(*arguments)
            self.steps.append((name, "passed", detail or ""))
            print("passed" + (f" ({detail})" if detail else ""), flush=True)
            return True
        except StepSkipped as error:
            self.steps.append((name, "skipped", str(error)))
            print(f"skipped ({error})", flush=True)
            return False
        except (StepFailed, subprocess.SubprocessError, OSError, ValueError) as error:
            self.steps.append((name, "FAILED", str(error).strip()))
            print(f"FAILED\n    {str(error).strip()[:2000]}", flush=True)
            if fatal:
                raise StepFailed(str(error)) from error
            return False

    def skip(self, name, reason):
        self.steps.append((name, "skipped", reason))
        print(f"{name:<28} skipped ({reason})")

    @property
    def failed(self):
        return sum(1 for _, result, _ in self.steps if result == "FAILED")

    @property
    def incomplete(self):
        return sorted(name for name in self.required if not self.passed(name))

    @property
    def unsuccessful(self):
        return bool(self.failed or self.incomplete or
                    any(status == "BLOCKED" for _, status, _ in self.steps))

    def write(self, header, path, *, required_label="Acceptance"):
        recorded = {name for name, _, _ in self.steps}
        for name in sorted(self.required - recorded):
            self.steps.append((name, "NOT RUN", "required scenario was not reached"))
        lines = list(header) + [""]
        for name, result, detail in self.steps:
            lines.append(f"- {name}: {result}" + (f" — {detail}" if detail else ""))
        passed = sum(1 for _, result, _ in self.steps if result == "passed")
        skipped = sum(1 for _, status, _ in self.steps if status == "skipped")
        blocked = sum(1 for _, status, _ in self.steps if status in ("BLOCKED", "NOT RUN"))
        summary = [f"Passed: {passed}, failed: {self.failed}, skipped: {skipped}, blocked/not run: {blocked}"]
        if self.required:
            status = "INCOMPLETE — " + ", ".join(self.incomplete) if self.incomplete else "FAILED" if self.failed else "COMPLETE"
            summary.append(f"{required_label}: {status}")
        lines += ["", *summary]
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text("\n".join(lines) + "\n", encoding="utf-8")
        print("\n" + "\n".join(summary) + f"\nSummary: {path}")


def result_path(platform, name):
    directory = REPO / "target/test-results" / platform
    base = f"{time.strftime('%F')}-vm-{name}"
    path = directory / f"{base}.txt"
    n = 2
    while path.exists():
        path = directory / f"{base}-{n}.txt"
        n += 1
    return path


def commit():
    head = subprocess.run(["git", "rev-parse", "--short", "HEAD"], cwd=REPO,
                          capture_output=True, text=True).stdout.strip()
    dirty = subprocess.run(["git", "diff", "--quiet", "HEAD"], cwd=REPO).returncode
    return f"{head} (with uncommitted changes)" if dirty else head




def environment_ok():
    missing = [tool for tool in ("qemu-system-x86_64", "qemu-img", "ssh", "scp")
               if not shutil.which(tool)]
    if missing:
        raise SystemExit("missing host tools: " + ", ".join(missing))
    if not os.access("/dev/kvm", os.R_OK | os.W_OK):
        raise SystemExit("/dev/kvm is not accessible to this user")
