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

## Windows limitations

- Remapping applies to all keyboards in the current session. Mouse selection
  also applies to all mice. Tecloid supports the left, right and middle mouse
  buttons and two standard side buttons. Additional buttons work only if the
  driver exposes them as a supported button or key. Pointer movement cannot
  be remapped.
- Remapping is unavailable on the sign-in and lock screens, the Ctrl+Alt+Del
  screen, and UAC prompts shown on the secure desktop. When Tecloid runs
  without elevation, Windows blocks it from sending remapped keys and text to
  apps running as administrator.
- Tecloid passes through keyboard and mouse events that Windows marks as
  software-generated, including input from other automation tools.
- Tecloid can switch to the next or previous virtual desktop. Switching by
  desktop number and moving windows between desktops are unavailable.
  Taskbar actions by position support entries 1–10.
- After importing settings from Linux, select your input devices again. KDE
  shortcuts (`kde:`) and Linux desktop-entry actions (`xdg:`) are unavailable.
  Custom commands need a Windows PowerShell script. Layout conditions use
  language codes such as `en` and cannot distinguish layouts of the same language.

Documentation: https://github.com/bozonx/tecloid. License: GPL-3.0-or-later.
