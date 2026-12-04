#!/usr/bin/env python3
"""Open a prepared Windows 11 VM for manual acceptance of a portable ZIP."""

import argparse
import base64
import json
import os
from pathlib import Path
import shutil
import subprocess

from vmlib import REPO, StepFailed, Vm


HELPER = Path("apps/slint-shell/scripts/windows/manual-windows.ps1")
CHECKLIST = Path("docs/manual-acceptance.md")


def powershell(vm, script):
    encoding = "[Console]::OutputEncoding = [System.Text.UTF8Encoding]::new($false)\n"
    encoded = base64.b64encode((encoding + script).encode("utf-16le")).decode("ascii")
    return vm.ssh(f"powershell -NoProfile -NonInteractive -ExecutionPolicy Bypass -EncodedCommand {encoded}").strip()


def prepare(vm, package, build):
    payload = vm.run_dir / f"tecloid-manual-{vm.run_dir.name}"
    for path in (HELPER, CHECKLIST):
        destination = payload / path
        destination.parent.mkdir(parents=True, exist_ok=True)
        shutil.copy2(REPO / path, destination)
    shutil.copy2(package, payload)
    vm.copy_to(payload, ".")
    build = build.replace("'", "''")
    archive = package.name.replace("'", "''")
    report = powershell(vm, f"""
$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'
$root = Join-Path $env:USERPROFILE '{payload.name}'
& (Join-Path $root '{HELPER.as_posix()}') -Archive (Join-Path $root '{archive}') -Build '{build}' -Environment VM 6>$null
$reports = @(Get-ChildItem (Join-Path $root 'target/test-results/windows') -Recurse -File -Filter 'manual-acceptance.md')
if ($reports.Count -ne 1) {{ throw 'Expected one manual acceptance report' }}
$exe = Get-ChildItem (Join-Path $reports[0].DirectoryName 'package') -Recurse -File -Filter 'tecloid.exe'
$desktop = [Environment]::GetFolderPath('DesktopDirectory')
$shortcut = (New-Object -ComObject WScript.Shell).CreateShortcut((Join-Path $desktop '{payload.name}.lnk'))
$shortcut.TargetPath = $exe.FullName
$shortcut.WorkingDirectory = $exe.DirectoryName
$shortcut.Save()
$reports[0].FullName
""").replace("\\", "/")
    destination = vm.logs / "manual-acceptance.md"
    if not vm.copy_from(report, destination):
        raise StepFailed(f"Could not copy the checklist from {report}")
    print(f"Desktop shortcut: {payload.name}\nRecord results in: {destination}", flush=True)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    vm_choice = parser.add_mutually_exclusive_group()
    vm_choice.add_argument("--vm", type=Path, help="explicit VM directory containing vm.json")
    vm_choice.add_argument("--vm-root", type=Path, help="parent directory of tecloid-windows-adapted")
    parser.add_argument("--package", type=Path, help="explicit candidate ZIP")
    parser.add_argument("--build-id", help="version or commit to record for an explicit ZIP")
    parser.add_argument("--check", action="store_true", help="validate paths without booting")
    args = parser.parse_args()
    directory = args.vm
    if directory is None:
        root = args.vm_root or os.environ.get("TECLOID_VM_ROOT")
        config = REPO / "dev-files/vm/manual.json"
        if not root and config.is_file():
            root = json.loads(config.read_text())["vm_root"]
        if not root:
            parser.error("set --vm, --vm-root or TECLOID_VM_ROOT; see docs/testing.md")
        directory = Path(root).expanduser() / "tecloid-windows-adapted"
    directory = directory.expanduser().resolve()
    config_path = directory / "vm.json"
    if not config_path.is_file():
        parser.error(f"{config_path} missing; prepare the Windows stand")
    config = json.loads(config_path.read_text())
    for path in (directory / config.get("base", "base.qcow2"), Path(config["ssh_key"]).expanduser()):
        if not path.is_file():
            parser.error(f"{path} missing; prepare the Windows stand")

    package, build = args.package, args.build_id
    if package is None:
        metadata = json.loads(subprocess.check_output(
            ["cargo", "metadata", "--locked", "--format-version", "1", "--no-deps"], cwd=REPO))
        version = next(item["version"] for item in metadata["packages"] if item["name"] == "slint-shell")
        package = Path(metadata["target_directory"]) / "release-artifacts-windows" / f"tecloid-{version}-windows-x86_64.zip"
        build = build or version
    package = package.expanduser().resolve()
    if not package.is_file() or package.suffix.lower() != ".zip":
        parser.error(f"ZIP not found: {package}; build it on Windows or pass --package")
    print(f"VM: {directory}\nPackage: {package}", flush=True)
    if args.check:
        return 0

    vm = Vm(directory)
    vm.config.pop("cache_disk", None)
    try:
        vm.start(show=True)
        vm.wait_ssh()
        prepare(vm, package, build or package.stem)
        print("Run the checks in QEMU. Shut down Windows or press Ctrl+C here when finished.", flush=True)
        return vm.qemu.wait()
    except KeyboardInterrupt:
        return 130
    except (StepFailed, subprocess.SubprocessError, OSError) as error:
        parser.exit(1, f"{error}\n")
    finally:
        vm.stop(keep=True)
        print(f"VM overlay and logs: {vm.run_dir}", flush=True)


if __name__ == "__main__":
    raise SystemExit(main())
