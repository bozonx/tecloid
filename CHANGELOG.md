# Changelog

All notable changes to tecloid are documented here.
Format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/).
New entries go under `[Unreleased]`; `cargo release` turns it into a dated version section.

## [Unreleased]
- Added a documentation link to the new keymap dialog when creating a bundled keymap with documentation (such as Left Hand Control).

## [0.5.0] - 2026-12-21
- Added a native Arch Linux `.pkg.tar.zst` release package (`sudo pacman -U ./tecloid-*.pkg.tar.zst`) with automatic udev and `uinput` setup alongside `.deb`, `.rpm`, and `.tar.gz`.
