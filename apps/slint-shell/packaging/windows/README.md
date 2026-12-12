# Tecloid for Windows 11 x64 (portable)

Requires the [Microsoft Visual C++ v14 Redistributable (x64)](https://aka.ms/vc14/vc_redist.x64.exe).
Verify the ZIP with `Get-FileHash -Algorithm SHA256 <archive.zip>` against
`WINDOWS-SHA256SUMS`. The executable is not Authenticode-signed.

Extract the whole ZIP into a folder writable by your user and run `tecloid.exe`
without administrator rights to open Settings. On Windows 11 24H2 and later,
launching from Explorer opens no console window. Run `tecloid.exe --help` from
an existing terminal to see the available commands. Settings are stored in
your user profile.

Update: quit (`tecloid.exe quit`), extract the new ZIP into a new folder and
start it once so "Launch at login" points at it. Uninstall: turn off
"Launch at login", quit and delete the folder. Configuration is kept.

Input to elevated windows and the secure desktop (UAC, lock screen) is not
intercepted.

Documentation: https://github.com/bozonx/tecloid. License: GPL-3.0-or-later.
