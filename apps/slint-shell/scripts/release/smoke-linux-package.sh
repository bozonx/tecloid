#!/bin/sh
# Install a release package in a disposable container as root, check its files,
# libraries and non-graphical commands, then remove it.
# Usage: smoke-linux-package.sh <file.deb|file.rpm|file.pkg.tar.zst|file.tar.gz> [version]
set -eu

package=$(realpath -- "$1")
expected_version=${2:-}
fixtures=$(dirname "$(realpath -- "$0")")/../../../../crates/tecloid-core/fixtures
app_id=dev.bozonx.tecloid
if [ "$(id -u)" -ne 0 ]; then
    echo 'Run this check as root inside a disposable container.' >&2
    exit 1
fi

check_binary() {
    libraries=$(ldd "$1")
    case "$libraries" in
        *'not found'*) printf 'Unresolved libraries in %s\n%s\n' "$1" "$libraries" >&2; exit 1 ;;
    esac
    version=$("$1" --version)
    printf '%s\n' "$version"
    if [ -n "$expected_version" ] && [ "$version" != "tecloid $expected_version" ]; then
        echo "Expected tecloid $expected_version in $package, got $version" >&2
        exit 1
    fi
    "$1" --help >/dev/null
}

# AppStream 0.x (Ubuntu 22.04) predates tags the metainfo uses, such as <developer>.
validate_metainfo() {
    if appstreamcli validate --no-net "$1"; then return; fi
    case "$(appstreamcli --version)" in
        *' 0.'*) echo 'Ignoring findings of an AppStream 0.x validator.' ;;
        *) exit 1 ;;
    esac
}

case "$package" in
    *.deb)
        export DEBIAN_FRONTEND=noninteractive
        apt-get update -qq
        apt-get install -y -qq "$package" >/dev/null
        ;;
    *.rpm)
        if command -v dnf >/dev/null 2>&1; then
            dnf install -y -q "$package"
        else
            zypper --non-interactive install --allow-unsigned-rpm "$package"
        fi
        ;;
    *.pkg.tar.zst)
        pacman -Sy --noconfirm >/dev/null
        pacman -U --noconfirm "$package"
        ;;
    *.tar.gz)
        pacman -Sy --noconfirm --needed fontconfig freetype2 libxkbcommon wayland \
            desktop-file-utils appstream >/dev/null
        work=$(mktemp -d)
        tar -xzf "$package" -C "$work"
        prefix="$work/prefix"
        TECLOID_INSTALL_PREFIX=$prefix sh "$work"/tecloid-*/install-linux.sh
        check_binary "$prefix/bin/tecloid"
        # Re-run installer to exercise the archive upgrade path.
        TECLOID_INSTALL_PREFIX=$prefix sh "$work"/tecloid-*/install-linux.sh
        check_binary "$prefix/bin/tecloid"
        desktop-file-validate "$prefix/share/applications/$app_id.desktop"
        validate_metainfo "$prefix/share/metainfo/$app_id.metainfo.xml"
        TECLOID_INSTALL_PREFIX=$prefix sh "$prefix/lib/$app_id/install-linux.sh" uninstall
        test ! -e "$prefix/bin/tecloid"
        echo "Smoke check passed: $package"
        exit 0
        ;;
    *) echo "Unknown package type: $package" >&2; exit 1 ;;
esac

check_binary /usr/bin/tecloid
work=$(mktemp -d)
trap 'rm -rf -- "$work"' EXIT
case "$package" in
    *.deb) dpkg-query -L tecloid > "$work/manifest" ;;
    *.rpm) rpm -ql tecloid > "$work/manifest" ;;
    *.pkg.tar.zst) pacman -Qlq tecloid > "$work/manifest" ;;
esac
# Package managers list shared directories alongside package files.
while IFS= read -r path; do
    if [ -L "$path" ] || [ -f "$path" ]; then
        printf '%s\n' "$path"
    fi
done < "$work/manifest" > "$work/files"

require_file() {
    if ! grep -Fxq -- "$1" "$work/files" || [ ! -f "$1" ] || [ -L "$1" ]; then
        echo "Missing package file: $1" >&2
        exit 1
    fi
    mode=$(stat -c '%a' -- "$1")
    if [ "$mode" != "$2" ]; then
        echo "Wrong mode for $1: expected $2, got $mode" >&2
        exit 1
    fi
}

# The expected payload is independent of what the packager actually included.
extension_uuid=tecloid@bozonx.dev
extension_source=/usr/share/tecloid/gnome-extension/$extension_uuid
extension_installer=/usr/share/tecloid/install-gnome-extension.sh
require_file /usr/bin/tecloid 755
require_file "$extension_installer" 755
for path in \
    "$extension_source/metadata.json" \
    "$extension_source/extension.js" \
    "/usr/share/applications/$app_id.desktop" \
    "/usr/share/metainfo/$app_id.metainfo.xml" \
    "/usr/share/icons/hicolor/scalable/apps/$app_id.svg" \
    /usr/lib/udev/rules.d/60-tecloid.rules \
    /usr/lib/modules-load.d/tecloid.conf; do
    require_file "$path" 644
done
for size in 16 22 24 32 48 64 128 256 512; do
    require_file "/usr/share/icons/hicolor/${size}x${size}/apps/$app_id.png" 644
done
case "$package" in
    *.deb)
        require_file /usr/share/doc/tecloid/copyright 644
        require_file /usr/share/doc/tecloid/changelog.Debian.gz 644
        require_file /usr/share/lintian/overrides/tecloid 644
        apt-get install -y -qq desktop-file-utils appstream >/dev/null
        ;;
    *.rpm)
        require_file /usr/share/licenses/tecloid/LICENSE 644
        if command -v dnf >/dev/null 2>&1; then
            # Fedora's minimal image does not ship runuser.
            dnf install -y -q desktop-file-utils appstream util-linux
        else
            zypper --non-interactive install desktop-file-utils AppStream
        fi
        ;;
    *.pkg.tar.zst)
        require_file /usr/share/licenses/tecloid/LICENSE 644
        pacman -S --noconfirm --needed desktop-file-utils appstream >/dev/null
        ;;
esac
desktop-file-validate "/usr/share/applications/$app_id.desktop"
validate_metainfo "/usr/share/metainfo/$app_id.metainfo.xml"

test_user=tecloid-smoke
useradd -m "$test_user"
trap 'userdel -r "$test_user"; rm -rf -- "$work"' EXIT
test_home=$(getent passwd "$test_user" | cut -d: -f6)
config="$test_home/.config/$app_id/config.json"
keymap="$test_home/.local/share/$app_id/keymaps/Smoke.json"
mkdir -p "$(dirname "$config")" "$(dirname "$keymap")"
cp "$fixtures/config.v1.defaults.linux.json" "$config"
cp "$fixtures/keymap.v1.json" "$keymap"
chown -R "$test_user" "$test_home"
sha256sum "$config" "$keymap" > "$work/user-data.sha256"

extension_data="$test_home/extension-data"
extension_dir="$extension_data/gnome-shell/extensions/$extension_uuid"
run_extension_installer() {
    runuser -u "$test_user" -- env HOME="$test_home" XDG_DATA_HOME="$extension_data" \
        DBUS_SESSION_BUS_ADDRESS="unix:path=$work/no-session" "$extension_installer" "$@"
}
run_extension_installer install
for file in metadata.json extension.js; do
    expected=$(sha256sum < "$extension_source/$file")
    actual=$(sha256sum < "$extension_dir/$file")
    test "$expected" = "$actual" || { echo "GNOME installer changed $file" >&2; exit 1; }
done
run_extension_installer uninstall
test ! -e "$extension_dir"

# Reinstall the same version over the existing installation.
case "$package" in
    *.deb) apt-get install -y -qq --reinstall "$package" >/dev/null ;;
    *.rpm)
        if command -v dnf >/dev/null 2>&1; then dnf reinstall -y -q "$package"
        else zypper --non-interactive install --force --allow-unsigned-rpm "$package"; fi
        ;;
    *.pkg.tar.zst) pacman -U --noconfirm "$package" ;;
esac
check_binary /usr/bin/tecloid
sha256sum -c "$work/user-data.sha256"

case "$package" in
    *.deb)
        apt-get remove -y -qq tecloid >/dev/null
        if [ "$(dpkg-query -W -f='${db:Status-Status}' tecloid 2>/dev/null || :)" = installed ]; then
            echo 'DEB package is still installed' >&2
            exit 1
        fi
        ;;
    *.rpm)
        if command -v dnf >/dev/null 2>&1; then dnf remove -y -q tecloid
        else zypper --non-interactive remove tecloid; fi
        if rpm -q tecloid >/dev/null; then
            echo 'RPM package is still installed' >&2
            exit 1
        fi
        ;;
    *.pkg.tar.zst)
        pacman -R --noconfirm tecloid
        if pacman -Q tecloid >/dev/null 2>&1; then
            echo 'Arch package is still installed' >&2
            exit 1
        fi
        ;;
esac
while IFS= read -r path; do
    if [ -e "$path" ] || [ -L "$path" ]; then
        echo "Not removed: $path" >&2
        exit 1
    fi
done < "$work/files"
sha256sum -c "$work/user-data.sha256"
echo "Smoke check passed: $package"
