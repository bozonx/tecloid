#!/usr/bin/env python3
"""Open a prepared Windows 11 VM for manual acceptance of a portable ZIP."""

import argparse
import base64
from functools import partial
import json
import os
from pathlib import Path
import shutil
import subprocess

from vmlib import REPO, StepFailed, Vm, source_archive, synchronize_clock
from windows_autostart import reboot


HELPER = Path("apps/slint-shell/scripts/windows/manual-windows.ps1")
CHECKLIST = Path("docs/manual-acceptance.md")
PACKAGER = Path("apps/slint-shell/scripts/release/package-windows.ps1")
BUILD_CACHE = "D:/tecloid-e2e/src/target"


def powershell(vm, script, **kwargs):
    encoding = "[Console]::OutputEncoding = [System.Text.UTF8Encoding]::new($false)\n"
    encoded = base64.b64encode((encoding + script).encode("utf-16le")).decode("ascii")
    return vm.ssh(f"powershell -NoProfile -NonInteractive -ExecutionPolicy Bypass -EncodedCommand {encoded}",
                  **kwargs).strip()


def build_package(vm, filename):
    synchronize_clock(partial(powershell, vm))
    print("Uploading the working tree and building the Windows release in the VM.", flush=True)
    archive = vm.run_dir / "source.tar.gz"
    source_archive(archive)
    remote_archive = f"tecloid-source-{vm.run_dir.name}.tar.gz"
    vm.copy_to(archive, remote_archive)
    output = powershell(vm, f"""
$ErrorActionPreference = 'Stop'
$env:Path = "$env:USERPROFILE/.cargo/bin;$env:Path"
$env:CARGO_BUILD_JOBS = '1'
$volume = Get-Volume -DriveLetter D
if ($volume.FileSystemLabel -ne 'Tecloid-CACHE') {{ throw 'D: is not Tecloid-CACHE' }}
$env:CARGO_HOME = 'D:/tecloid-e2e/cargo'
$root = Join-Path $env:USERPROFILE 'tecloid-build-{vm.run_dir.name}'
New-Item -ItemType Directory -Path $root | Out-Null
tar -xmzf (Join-Path $env:USERPROFILE '{remote_archive}') -C $root
if ($LASTEXITCODE) {{ throw "Source extraction failed (exit $LASTEXITCODE)" }}
$env:CARGO_TARGET_DIR = '{BUILD_CACHE}'
& (Join-Path $root '{PACKAGER.as_posix()}')
""", timeout=150 * 60)
    (vm.logs / "package-build.log").write_text(output + "\n", encoding="utf-8")
    remote_package = f"{BUILD_CACHE}/release-artifacts-windows/{filename}"
    package = vm.run_dir / filename
    if not vm.copy_from(remote_package, package):
        raise StepFailed(f"Could not copy the built package from {remote_package}")
    print(f"Package: {package}", flush=True)
    return package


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
    preparation = json.loads(powershell(vm, f"""
$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'
$root = Join-Path $env:USERPROFILE '{payload.name}'
$layoutChanged = & (Join-Path $root '{HELPER.as_posix()}') -Archive (Join-Path $root '{archive}') -Build '{build}' -Environment VM 6>$null
$reports = @(Get-ChildItem (Join-Path $root 'target/test-results/windows') -Recurse -File -Filter 'manual-acceptance.md')
if ($reports.Count -ne 1) {{ throw 'Expected one manual acceptance report' }}
$exe = Get-ChildItem (Join-Path $reports[0].DirectoryName 'package') -Recurse -File -Filter 'tecloid.exe'
$desktop = [Environment]::GetFolderPath('DesktopDirectory')
$shortcut = (New-Object -ComObject WScript.Shell).CreateShortcut((Join-Path $desktop '{payload.name}.lnk'))
$shortcut.TargetPath = $exe.FullName
$shortcut.WorkingDirectory = $exe.DirectoryName
$shortcut.Save()
@{{ report = $reports[0].FullName; layoutChanged = ($layoutChanged -contains $true) }} | ConvertTo-Json -Compress
"""))
    report = preparation["report"].replace("\\", "/")
    if preparation["layoutChanged"]:
        print("Restarting Windows to apply keyboard layouts to the interactive session.", flush=True)
        reboot(vm, partial(powershell, vm))
    destination = vm.logs / "manual-acceptance.md"
    if not vm.copy_from(report, destination):
        raise StepFailed(f"Could not copy the checklist from {report}")
    print(f"Desktop shortcut: {payload.name}\nRecord results in: {destination}", flush=True)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    vm_choice = parser.add_mutually_exclusive_group()
    vm_choice.add_argument("--vm", type=Path, help="explicit VM directory containing vm.json")
    vm_choice.add_argument("--vm-root", type=Path, help="parent directory of tecloid-windows-adapted")
    package_choice = parser.add_mutually_exclusive_group()
    package_choice.add_argument("--package", type=Path, help="explicit candidate ZIP")
    package_choice.add_argument("--build", action="store_true", help="build the current working tree in the VM")
    parser.add_argument("--build-id", help="version or commit to record in the acceptance report")
    parser.add_argument("--check", action="store_true", help="validate paths without booting")
    args = parser.parse_args()
    if args.build and args.check:
        parser.error("--build cannot be combined with --check")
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
    if args.build and not (config.get("cache_disk") and (directory / config["cache_disk"]).is_file()):
        parser.error("--build requires a prepared Windows VM with a build cache disk")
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
    if not args.build and (not package.is_file() or package.suffix.lower() != ".zip"):
        parser.error(f"ZIP not found: {package}; use --build or pass --package")
    print(f"VM: {directory}", flush=True)
    if not args.build:
        print(f"Package: {package}", flush=True)
    if args.check:
        return 0

    vm = Vm(directory)
    if not args.build:
        vm.config.pop("cache_disk", None)
    try:
        vm.start(show=True)
        vm.wait_ssh()
        if args.build:
            package = build_package(vm, package.name)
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
