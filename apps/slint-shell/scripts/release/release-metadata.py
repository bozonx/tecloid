#!/usr/bin/env python3
"""Check that a release tag matches the workspace version, CHANGELOG.md and
AppStream metainfo; with --notes, print the changelog section of the version."""

import argparse
import os
from pathlib import Path
import re
import sys
import tomllib
import xml.etree.ElementTree as ET

root = Path(__file__).resolve().parents[4]


def downloads_section(tag: str, version: str, repo: str) -> str:
    base = f"https://github.com/{repo}/releases/download/{tag}"

    def link(filename: str) -> str:
        return f"[{filename}]({base}/{filename})"

    return "\n".join([
        "## Downloads",
        "",
        "### Linux",
        "",
        f"- **Debian / Ubuntu** (`.deb`): {link(f'tecloid_{version}_amd64.deb')}",
        f"- **Fedora / openSUSE** (`.rpm`): {link(f'tecloid-{version}-1.x86_64.rpm')}",
        f"- **Arch Linux** (`.pkg.tar.zst`): {link(f'tecloid-{version}-1-x86_64.pkg.tar.zst')}",
        f"- **Generic Linux** (`.tar.gz`): {link(f'tecloid-{version}-linux-x86_64.tar.gz')}",
        "",
        "### Windows",
        "",
        f"- **Windows x86_64** (portable `.zip`): {link(f'tecloid-{version}-windows-x86_64.zip')}",
        "",
        "### Checksums & Offline Build",
        "",
        f"- **Checksums**: {link('SHA256SUMS')}",
        f"- **Vendored sources** (for offline/distro builds): {link(f'tecloid-{version}-vendor.tar.xz')}",
    ])


def changelog_section(version: str) -> str | None:
    text = (root / "CHANGELOG.md").read_text(encoding="utf-8")
    match = re.search(
        rf"^## \[{re.escape(version)}\] - \d{{4}}-\d{{2}}-\d{{2}}\n(.*?)(?=^## |\Z)",
        text, re.M | re.S,
    )
    return match.group(1).strip() if match else None


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("tag", help="release tag, e.g. v0.3.0")
    parser.add_argument("--notes", action="store_true", help="print release notes")
    parser.add_argument(
        "--repo",
        default=os.environ.get("GITHUB_REPOSITORY", "bozonx/tecloid"),
        help="GitHub repository slug (owner/repo) for download links",
    )
    args = parser.parse_args()

    version = tomllib.loads((root / "Cargo.toml").read_text(encoding="utf-8"))[
        "workspace"]["package"]["version"]
    errors = []
    if args.tag != f"v{version}":
        errors.append(f"tag {args.tag} does not match workspace version {version}")
    notes = changelog_section(version)
    if notes is None:
        errors.append(f"CHANGELOG.md has no '## [{version}] - YYYY-MM-DD' section")
    metainfo = root / "apps/slint-shell/packaging/linux/dev.bozonx.tecloid.metainfo.xml"
    releases = ET.parse(metainfo).getroot().find("releases")
    newest = releases[0] if releases is not None and len(releases) else None
    if newest is None or newest.get("version") != version or not newest.get("date"):
        errors.append(f"newest <release> in metainfo is not version {version} with a date")
    for error in errors:
        print(f"error: {error}", file=sys.stderr)
    if errors:
        return 1
    if args.notes:
        print(downloads_section(args.tag, version, args.repo))
        print()
        print(notes)
    return 0


if __name__ == "__main__":
    sys.exit(main())
