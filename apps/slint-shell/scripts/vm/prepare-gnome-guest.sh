#!/bin/sh
# Run as root in a disposable GNOME guest, never on the host.
set -eu
user=${1:-tester}
id "$user"
# shellcheck source=/dev/null
. /etc/os-release
case "$ID" in
    ubuntu) gdm_dir=/etc/gdm3; session=ubuntu; ssh_service=ssh ;;
    fedora) gdm_dir=/etc/gdm; session=gnome; ssh_service=sshd ;;
    *) echo "Unsupported GNOME guest: $ID" >&2; exit 1 ;;
esac
if ! command -v gnome-shell >/dev/null 2>&1; then
    echo 'Install GNOME and the test prerequisites from docs/testing.md first.' >&2
    exit 1
fi
mkdir -p "$gdm_dir" /var/lib/AccountsService/users /etc/ssh/sshd_config.d
cat > "$gdm_dir/custom.conf" <<CONFIG
[daemon]
AutomaticLoginEnable=true
AutomaticLogin=$user
CONFIG
cat > "/var/lib/AccountsService/users/$user" <<CONFIG
[User]
Session=$session
XSession=$session
SystemAccount=false
CONFIG
# Use only the shared key for SSH; unlock the local account for GDM autologin.
passwd -d "$user"
printf 'PasswordAuthentication no\n' > /etc/ssh/sshd_config.d/90-tecloid-e2e.conf
mkdir -p /etc/cloud
: > /etc/cloud/cloud-init.disabled
systemctl set-default graphical.target
systemctl enable "$ssh_service"
if [ "$ID" = fedora ]; then systemctl enable --force gdm; fi
# No input membership in the frozen base: the runner checks missing permissions.
gpasswd -d "$user" input 2>/dev/null || true
guest_home=$(getent passwd "$user" | cut -d: -f6)
install -d -o "$user" -g "$(id -gn "$user")" "$guest_home/.config"
printf 'yes\n' > "$guest_home/.config/gnome-initial-setup-done"
chown "$user:$(id -gn "$user")" "$guest_home/.config/gnome-initial-setup-done"
if [ "$ID" = ubuntu ]; then
    install -d -o "$user" -g "$(id -gn "$user")" "$guest_home/.config/gnome-initial-setup"
    : > "$guest_home/.config/gnome-initial-setup/upgrade-26.04-done"
    chown "$user:$(id -gn "$user")" "$guest_home/.config/gnome-initial-setup/upgrade-26.04-done"
fi
# Expand the GNOME version inside the guest user session.
# shellcheck disable=SC2016
runuser -u "$user" -- dbus-run-session sh -c '
    gsettings set org.gnome.desktop.input-sources sources "[(\"xkb\", \"us\"), (\"xkb\", \"ru\")]"
    gsettings set org.gnome.mutter dynamic-workspaces false
    gsettings set org.gnome.desktop.wm.preferences num-workspaces 4
    gsettings set org.gnome.desktop.session idle-delay 0
    gsettings set org.gnome.desktop.screensaver lock-enabled false
    gsettings set org.gnome.settings-daemon.plugins.power sleep-inactive-ac-timeout 0
    version=$(gnome-shell --version | cut -d " " -f 3)
    gsettings set org.gnome.shell welcome-dialog-last-shown-version "$version"
'
