#!/bin/sh
# Drop the removed udev rule; user configuration is left untouched.
set -e
# Skip during package upgrades (deb passes "upgrade"/..., rpm passes "1");
# postinstall of the new package reloads udev rules once.
case "${1:-}" in
    upgrade|failed-upgrade|abort-upgrade|1) exit 0 ;;
esac
if command -v udevadm >/dev/null 2>&1; then
    udevadm control --reload-rules || true
    udevadm trigger --subsystem-match=input --action=change || true
    udevadm trigger --subsystem-match=misc --sysname-match=uinput || true
    udevadm settle || true
fi
exit 0
