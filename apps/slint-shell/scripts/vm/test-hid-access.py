"""Exercise HID permissions and remapping on a disposable Fedora KDE overlay."""

import argparse
import json
import os
import pathlib
import selectors
import struct
import subprocess
import sys
import tempfile
import time

P = pathlib.Path


def run(*args):
    return subprocess.check_output(args, text=True).strip()


def wait(predicate):
    for _ in range(150):
        value = predicate()
        if value:
            return value
        time.sleep(0.1)
    raise AssertionError("timeout")


# Standard HID keyboard F13, separate programmable button, and gamepad.
fixtures = {
    "Tecloid VM Macro": (
        "050c0901a1010903a1040509090115002501750195018102750795018103c0c0",
        0x290,
    ),
    "Tecloid VM F13": ("05010906a1010507096815002501750195018102750795018103c0", 183),
    "Tecloid VM Media": ("050c0901a10109e915002501750195018102750795018103c0", 115),
    "Tecloid VM Mouse": (
        "05010902a1010901a1000509190129051500250175019505810275039501810305010930093109381581257f750895038106c0c0",
        0x110,
    ),
    "Tecloid VM Pad": (
        "05010905a101050919012904150025017501950481027504950181030501093009311581257f750895028102c0",
        0x130,
    ),
}


def serve_hid():
    fds = []
    for i, (name, (desc, _)) in enumerate(fixtures.items()):
        fd = os.open("/dev/uhid", os.O_RDWR)
        data = bytes.fromhex(desc)
        os.write(
            fd,
            struct.pack(
                "<I128s64s64sHHIIII",
                11,
                name.encode(),
                b"",
                b"",
                len(data),
                3,
                0xFEED,
                0x8100 + i,
                1,
                0,
            )
            + data,
        )
        fds.append(fd)
    print("ready", flush=True)
    for report in sys.stdin:
        data = bytes.fromhex(report)
        os.write(fds[0], struct.pack("<IH", 12, len(data)) + data)


baseline = {}


def assess(expected):
    proc = subprocess.Popen(
        ["sudo", "-n", "python3", __file__, "--serve-hid"],
        stdin=subprocess.PIPE,
        stdout=subprocess.PIPE,
        text=True,
    )
    try:
        assert proc.stdout.readline().strip() == "ready"
        nodes = {}
        for name, (_, code) in fixtures.items():

            def find(name=name):
                for node in P("/sys/class/input").glob("event*"):
                    try:
                        if (node / "device/name").read_text().strip() == name:
                            return node
                    except FileNotFoundError:
                        pass

            node = wait(find)
            dev = "/dev/input/" + node.name
            nodes[name] = dev
            # Verify the reported capability, including the exact high key code.
            mask = int(
                "".join(
                    word.zfill(16)
                    for word in (node / "device/capabilities/key").read_text().split()
                ),
                16,
            )
            assert mask & (1 << code), (name, hex(mask), hex(code))
            assert any(
                (parent / "subsystem").is_symlink()
                and (parent / "subsystem").resolve().name == "hid"
                for parent in (node / "device").resolve().parents
            )
            run("sudo", "udevadm", "settle")
            info = run("udevadm", "info", "-q", "property", "-n", dev)
            tagged = any(
                "uaccess" in line.split(":")
                for line in info.splitlines()
                if line.startswith("CURRENT_TAGS=")
            )
            readable = os.access(dev, os.R_OK)
            print(name, hex(code), f"tagged={tagged} readable={readable}", flush=True)
            if name == "Tecloid VM Pad":
                assert "ID_INPUT_JOYSTICK=1" in info, info
                if not expected:
                    baseline[name] = (tagged, readable)
                else:
                    assert (tagged, readable) == baseline[name], info
            else:
                assert tagged == readable == expected, (name, info)
        if expected:
            check_remap(nodes["Tecloid VM Macro"], proc.stdin)
    finally:
        proc.stdin.close()
        proc.wait(timeout=10)


def check_remap(device, reports):
    with tempfile.TemporaryDirectory(prefix="tecloid-hid-") as directory:
        root = P(directory) / "linux"
        config = root / ".config/dev.bozonx.tecloid"
        keymaps = root / ".local/share/dev.bozonx.tecloid/keymaps"
        config.mkdir(parents=True)
        keymaps.mkdir(parents=True)
        (config / "config.json").write_text(
            json.dumps(
                {
                    "version": 1,
                    "settings": {
                        "devices": {"keyboards": [device]},
                        "keymaps": {"mode": "manual", "manualKeymap": "user:HidTest"},
                        "startMapperOnLaunch": True,
                    },
                }
            )
        )
        (keymaps / "HidTest.json").write_text(
            json.dumps(
                {
                    "version": 1,
                    "rules": [{"key": "Evdev0x290", "tap": "KeyA"}],
                }
            )
        )
        uid = os.getuid()
        runtime = f"/run/user/{uid}"
        wayland = wait(
            lambda: next(
                (
                    path.name
                    for path in P(runtime).glob("wayland-*")
                    if path.is_socket()
                ),
                None,
            )
        )
        env = dict(
            os.environ,
            TECLOID_DEV_DIR=directory,
            TECLOID_SOCKET="tecloid-hid-test.sock",
            TECLOID_HOTKEYS="off",
            WAYLAND_DISPLAY=wayland,
            XDG_RUNTIME_DIR=runtime,
            XDG_CURRENT_DESKTOP="KDE",
            XDG_SESSION_TYPE="wayland",
            DBUS_SESSION_BUS_ADDRESS=f"unix:path={runtime}/bus",
        )
        with (P(directory) / "app.log").open("w+") as log:
            app = subprocess.Popen(["/tmp/tecloid"], env=env, stdout=log, stderr=log)
            try:

                def output():
                    if app.poll() is not None:
                        raise AssertionError(
                            "Tecloid exited before creating its virtual keyboard"
                        )
                    for node in P("/sys/class/input").glob("event*"):
                        if (
                            node / "device/name"
                        ).read_text().strip() == "Tecloid Virtual Keyboard":
                            device = P("/dev/input") / node.name
                            if os.access(device, os.R_OK):
                                return device

                with (
                    wait(output).open("rb", buffering=0) as events,
                    selectors.DefaultSelector() as sel,
                ):
                    sel.register(events, selectors.EVENT_READ)
                    for report in ("01", "00"):
                        reports.write(report + "\n")
                        reports.flush()
                        time.sleep(0.05)
                    key_events = []
                    event = struct.Struct("@llHHi")
                    deadline = time.monotonic() + 3
                    while len(key_events) < 2 and time.monotonic() < deadline:
                        if not sel.select(max(0, deadline - time.monotonic())):
                            break
                        _, _, kind, code, value = event.unpack(events.read(event.size))
                        if kind == 1:
                            key_events.append((code, value))
                    assert key_events == [(30, 1), (30, 0)], key_events
                print("KEY_MACRO1 remapped to KeyA as the desktop user")
            except Exception:
                log.seek(0)
                print(log.read(), file=sys.stderr)
                raise
            finally:
                app.terminate()
                app.wait(timeout=10)


def guest_test():
    assert "input" not in run("id", "-nG").split()
    wait(
        lambda: run("loginctl", "show-seat", "seat0", "-p", "ActiveSession", "--value")
    )
    run("sudo", "-n", "modprobe", "uhid")
    run("sudo", "-n", "modprobe", "uinput")
    run(
        "sudo",
        "-n",
        "rm",
        "-f",
        "/usr/lib/udev/rules.d/60-tecloid.rules",
        "/etc/udev/rules.d/60-tecloid.rules",
    )
    run("sudo", "udevadm", "control", "--reload")
    assess(False)
    run(
        "sudo",
        "install",
        "-m644",
        "/tmp/60-tecloid.rules",
        "/etc/udev/rules.d/60-tecloid.rules",
    )
    run("sudo", "udevadm", "verify", "/etc/udev/rules.d/60-tecloid.rules")
    run("sudo", "udevadm", "control", "--reload")
    run(
        "sudo", "udevadm", "trigger", "--subsystem-match=misc", "--sysname-match=uinput"
    )
    run("sudo", "udevadm", "settle")
    assess(True)


def main():
    from vmlib import Vm

    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--vm", type=P, required=True)
    parser.add_argument(
        "--binary", type=P, required=True, help="Tecloid built from the current sources"
    )
    args = parser.parse_args()
    binary = args.binary.resolve(strict=True)
    rule = P(__file__).resolve().parents[2] / "packaging/linux/60-tecloid.rules"
    vm = Vm(args.vm)
    try:
        vm.start()
        vm.wait_ssh(timeout=150)
        vm.copy_to(binary, "/tmp/tecloid")
        vm.copy_to(rule, "/tmp/60-tecloid.rules")
        vm.copy_to(__file__, "/tmp/tecloid-hid-test.py")
        print(
            vm.ssh(
                "chmod +x /tmp/tecloid && python3 -u /tmp/tecloid-hid-test.py --guest"
            )
        )
    finally:
        vm.stop()


if __name__ == "__main__":
    if sys.argv[1:] == ["--serve-hid"]:
        serve_hid()
    elif sys.argv[1:] == ["--guest"]:
        guest_test()
    else:
        main()
