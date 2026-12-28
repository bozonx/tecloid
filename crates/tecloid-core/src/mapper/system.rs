//! System functions: OS-level actions that each desktop environment
//! implements its own way. Function names (`switchToDesktop1`, …) stay
//! cross-platform; the concrete action is picked per OS, and on Linux per
//! DE by dispatching through `crate::platform::linux::detect()`.
//!
//! ```text
//! Standard application shortcuts (editing, text navigation, window
//! switching; see `mapper::shortcuts`) and actions without a portable key
//! live here: switch to desktop / layout N, move window to desktop N, task
//! manager entry N, and window/shell actions that at least two platforms
//! document (close, minimize, maximize, tile, keep above, next/previous
//! desktop, next screen, show desktop, overview, application launcher,
//! clipboard history, screen off, lock). Everything else is a standard key,
//! a chord, a `kde:` global shortcut or an `xdg:` application action.
//!
//! Action shapes:
//!   * `SystemAction::Edit`    — an editing command whose keys depend on the
//!                            focused window and layout, chosen when it runs.
//!   * `SystemAction::Keys`    — a chord; compiled like a key chord.
//!   * `SystemAction::Dbus`    — Linux session-bus method call. Preferred when
//!                            the target DE exposes a DBus service: avoids
//!                            `fork+exec` of helper binaries (qdbus, gdbus)
//!                            and gives sub-millisecond latency.
//!   * `SystemAction::Process` — a Linux child process (`xdg:` actions of
//!                            applications that are not D-Bus activatable).
//!   * `SystemAction::X11`     — an EWMH or XKB request on the X11 display.
//!   * `SystemAction::Windows` — a Win32 call (`mapper::windows::system`).
//!   * `SystemAction::AppEvent` — handled by the shell on every OS.
//!
//! Current product support:
//!   * Linux + KDE   — implemented.
//!   * Linux + GNOME — optional Shell extension, fixed action allowlist.
//!   * Linux + Cinnamon (X11) — EWMH/XKB plus Cinnamon's D-Bus, keys and
//!     screensaver.
//!   * Linux + other X11 desktops — EWMH/XKB, `loginctl`, DPMS.
//!   * Linux + Sway / other Wayland compositors — skeleton.
//!   * Windows — every id with a documented Win32 API or fixed system
//!     shortcut; virtual-desktop ids have no public API there.
//! ```

/// A concrete child-process invocation: `program` + positional args.
#[derive(Clone, Debug)]
pub struct ProcessInvocation {
    pub program: String,
    pub args: Vec<String>,
    pub working_directory: Option<String>,
}

/// Arguments for a DBus method call. Only the shapes we actually need
/// are listed; extend as new backends come online.
#[cfg(target_os = "linux")]
#[derive(Clone, Debug)]
pub enum DbusArg {
    U32(u32),
    I32(i32),
    Str(String),
    /// An empty `av`.
    EmptyVariants,
    /// An empty `a{sv}`.
    EmptyVariantDict,
}

/// A direct session-bus method invocation.
#[cfg(target_os = "linux")]
#[derive(Clone, Debug)]
pub struct DbusCall {
    pub destination: String,
    pub path: String,
    pub interface: Option<String>,
    pub method: String,
    pub args: Vec<DbusArg>,
}

#[cfg(target_os = "linux")]
impl DbusCall {
    /// Zero-based layout index when this call switches the keyboard layout
    /// (KDE `org.kde.keyboard.setLayout` or GNOME bridge `switchToKeyboardLayoutN`).
    pub fn layout_switch_index(&self) -> Option<u32> {
        use crate::platform::{dbus, gnome};
        if self.destination == dbus::KEYBOARD_SERVICE
            && self.method == dbus::KEYBOARD_SET_LAYOUT
            && let [DbusArg::U32(index)] = self.args.as_slice()
        {
            return Some(*index);
        }
        if self.destination == gnome::SERVICE
            && self.path == gnome::PATH
            && self.method == "Action"
            && let [DbusArg::Str(name)] = self.args.as_slice()
        {
            return name
                .strip_prefix("switchToKeyboardLayout")
                .and_then(crate::config::actions::slot_number)
                .and_then(|slot| slot.checked_sub(1));
        }
        None
    }

    /// Whether the call switches the desktop keyboard layout.
    pub fn switches_layout(&self) -> bool {
        self.layout_switch_index().is_some()
    }

    /// Whether this call is KDE's `org.kde.KeyboardLayouts.setLayout(u32) -> bool`.
    pub fn is_kde_set_layout(&self) -> bool {
        use crate::platform::dbus;
        self.destination == dbus::KEYBOARD_SERVICE && self.method == dbus::KEYBOARD_SET_LAYOUT
    }

    /// Whether this call turns off the monitor and should wait briefly so
    /// releasing the bound key does not wake the display at once.
    pub fn is_turn_off_screen(&self) -> bool {
        use crate::platform::{dbus, gnome};
        (self.destination == dbus::KGLOBALACCEL_SERVICE
            && self.method == "invokeShortcut"
            && matches!(self.args.as_slice(), [DbusArg::Str(s)] if s == "Turn Off Screen"))
            || (self.destination == gnome::SERVICE
                && self.path == gnome::PATH
                && self.method == "Action"
                && matches!(self.args.as_slice(), [DbusArg::Str(s)] if s == "turnOffScreen"))
    }

    /// Whether the call can take keyboard focus away from the current window
    /// (switching desktops/windows/overview/launcher/taskbar, closing or
    /// minimizing the window, locking, or activating another application).
    pub fn switches_focus(&self) -> bool {
        use crate::platform::{dbus, gnome};
        if self.destination == dbus::KGLOBALACCEL_SERVICE
            && self.method == "invokeShortcut"
            && let [DbusArg::Str(shortcut)] = self.args.as_slice()
        {
            // Most kglobalaccel shortcuts switch windows, desktops, activities,
            // launchers, overlays or launch apps; only known in-place window
            // geometry/power actions are guaranteed not to move focus away.
            return !matches!(
                shortcut.as_str(),
                "Window Maximize"
                    | "Window Maximize Vertical"
                    | "Window Maximize Horizontal"
                    | "Window Above Other Windows"
                    | "Window Quick Tile Left"
                    | "Window Quick Tile Right"
                    | "Window Quick Tile Top"
                    | "Window Quick Tile Bottom"
                    | "Window to Next Screen"
                    | "Window to Previous Screen"
                    | "Turn Off Screen"
            );
        }
        if self.destination == gnome::SERVICE
            && self.path == gnome::PATH
            && self.method == "Action"
            && let [DbusArg::Str(name)] = self.args.as_slice()
        {
            return matches!(
                name.as_str(),
                "switchToNextDesktop"
                    | "switchToPreviousDesktop"
                    | "moveWindowToNextDesktop"
                    | "moveWindowToPreviousDesktop"
                    | "closeWindow"
                    | "minimizeWindow"
                    | "showOverview"
                    | "showAppLauncher"
                    | "lockSession"
            ) || name.starts_with("switchToDesktop")
                || name.starts_with("moveWindowToDesktop");
        }
        if self.destination == "org.Cinnamon" && self.method == "ShowExpo" {
            return true;
        }
        if self.destination == "org.freedesktop.ScreenSaver" && self.method == "Lock" {
            return true;
        }
        self.interface.as_deref() == Some("org.freedesktop.Application")
            && self.method == "ActivateAction"
    }
}

/// Resolved system-function.
#[derive(Clone, Debug)]
pub enum SystemAction {
    Edit(super::shortcuts::EditCommand),
    /// A chord on this OS or desktop. The engine compiles it as a key chord.
    Keys(super::action::Keystroke),
    #[cfg(target_os = "linux")]
    Dbus(DbusCall),
    #[cfg(target_os = "linux")]
    Process(ProcessInvocation),
    /// A detached Linux child process (`xdg:` `Exec=` GUI apps) whose exit
    /// status is reaped without keeping a stderr pipe or reporting late exits.
    #[cfg(target_os = "linux")]
    DetachedProcess(ProcessInvocation),
    #[cfg(target_os = "linux")]
    X11(crate::platform::x11::X11Action),
    #[cfg(target_os = "windows")]
    Windows(super::windows::system::WindowsAction),
    AppEvent(crate::config::app_action::AppAction),
}

impl SystemAction {
    pub(super) fn switches_layout(&self) -> bool {
        match self {
            #[cfg(target_os = "linux")]
            Self::Dbus(call) => call.switches_layout(),
            #[cfg(target_os = "linux")]
            Self::X11(crate::platform::x11::X11Action::SwitchLayout(_)) => true,
            #[cfg(target_os = "windows")]
            Self::Windows(super::windows::system::WindowsAction::SwitchLayout(_)) => true,
            _ => false,
        }
    }

    /// Whether the shell answers this action by showing a popup that takes
    /// the keyboard focus.
    pub fn opens_popup(&self) -> bool {
        matches!(self, Self::AppEvent(crate::config::app_action::AppAction::ShowMenu { .. }))
    }

    /// Whether the action can take keyboard focus away from the current window.
    pub(super) fn switches_focus(&self) -> bool {
        match self {
            Self::AppEvent(
                crate::config::app_action::AppAction::ShowMenu { .. }
                | crate::config::app_action::AppAction::ShowAppWindow,
            ) => true,
            Self::Keys(_) => false, // Compiled to `CompiledAction::Stroke { waits_for_copy, .. }` in `builder.rs`.
            #[cfg(target_os = "linux")]
            Self::Dbus(call) => call.switches_focus(),
            #[cfg(target_os = "linux")]
            Self::Process(_) | Self::DetachedProcess(_) => true,
            #[cfg(target_os = "linux")]
            Self::X11(action) => matches!(
                action,
                crate::platform::x11::X11Action::SwitchToDesktop(_)
                    | crate::platform::x11::X11Action::SwitchDesktopBy(_)
                    | crate::platform::x11::X11Action::MoveWindowToDesktop(_)
                    | crate::platform::x11::X11Action::MoveWindowBy(_)
                    | crate::platform::x11::X11Action::CloseWindow
                    | crate::platform::x11::X11Action::MinimizeWindow
                    | crate::platform::x11::X11Action::ToggleShowDesktop
            ),
            #[cfg(target_os = "windows")]
            Self::Windows(action) => matches!(
                action,
                super::windows::system::WindowsAction::WindowClose
                    | super::windows::system::WindowsAction::WindowMinimize
                    | super::windows::system::WindowsAction::NextDesktop
                    | super::windows::system::WindowsAction::PreviousDesktop
                    | super::windows::system::WindowsAction::ShowDesktop
                    | super::windows::system::WindowsAction::Overview
                    | super::windows::system::WindowsAction::AppLauncher
                    | super::windows::system::WindowsAction::ClipboardHistory
                    | super::windows::system::WindowsAction::Lock
            ),
            _ => false,
        }
    }
}

/// Whether a `sys:` action that resolves to `SystemAction::Keys` can move focus
/// away from the current window or read the clipboard.
pub(super) fn keys_action_waits_for_copy(name: &str) -> bool {
    matches!(
        name,
        "switchWindow" | "showClipboardHistory" | "showAppLauncher"
    ) || name.starts_with("activateTaskManagerEntry")
}

/// Resolve a system-function id (e.g. "switchToDesktop3") into a concrete
/// action to run on this machine, or `None` if the function is not
/// available under the current OS or desktop environment.
pub fn resolve(name: &str) -> Option<SystemAction> {
    if let Some(command) = super::shortcuts::EditCommand::from_id(name) {
        return Some(SystemAction::Edit(command));
    }
    if let Some(keys) = super::shortcuts::fixed_keystroke(name) {
        return Some(SystemAction::Keys(keys));
    }
    #[cfg(target_os = "linux")]
    {
        let session = crate::platform::linux::detect();
        resolve_for_session(name, &session.desktop, session.session_type)
    }
    #[cfg(target_os = "windows")]
    {
        super::windows::system::resolve(name)
    }
}

/// Whether `name` is a system-function id on any platform. Config
/// validation stays portable: a config created on KDE is not rejected on
/// another desktop or OS; `resolve()` decides what runs there.
pub fn is_known(name: &str) -> bool {
    // One catalog for the mapper, the editor and the action picker.
    crate::config::actions::system_action_name(name).is_some()
}

pub fn resolve_app(name: &str) -> Option<SystemAction> {
    crate::config::app_action::AppAction::parse(name).map(SystemAction::AppEvent)
}

pub fn is_known_app(name: &str) -> bool {
    resolve_app(name).is_some()
}

/// Resolve a `kde:` id (`component/shortcut`) into a kglobalaccel call,
/// or `None` outside KDE or when the id is malformed.
pub fn resolve_kde_shortcut(id: &str) -> Option<SystemAction> {
    #[cfg(target_os = "linux")]
    {
        use crate::platform::linux::{Desktop, detect};
        if !matches!(detect().desktop, Desktop::Kde) {
            return None;
        }
        kde_shortcut(id)
    }
    #[cfg(not(target_os = "linux"))]
    {
        let _ = id;
        None
    }
}

/// Resolve an `xdg:` id (`desktop-id/action`) into a D-Bus activation or
/// a process, or `None` off Linux or when the application or action is
/// not installed.
pub fn resolve_desktop_entry(id: &str) -> Option<SystemAction> {
    #[cfg(target_os = "linux")]
    {
        use crate::platform::desktop_entries::{self, Launch};
        let (app, action) = crate::config::actions::desktop_entry_parts(id)?;
        Some(match desktop_entries::resolve(app, action)? {
            Launch::Activate {
                bus_name,
                path,
                action,
            } => SystemAction::Dbus(DbusCall {
                destination: bus_name,
                path,
                interface: Some("org.freedesktop.Application".into()),
                method: "ActivateAction".into(),
                args: vec![
                    DbusArg::Str(action),
                    DbusArg::EmptyVariants,
                    DbusArg::EmptyVariantDict,
                ],
            }),
            Launch::Exec {
                mut argv,
                working_directory,
            } => {
                if argv.is_empty() {
                    return None;
                }
                let program = argv.remove(0);
                SystemAction::DetachedProcess(ProcessInvocation {
                    program,
                    args: argv,
                    working_directory,
                })
            }
        })
    }
    #[cfg(not(target_os = "linux"))]
    {
        let _ = id;
        None
    }
}

/// Whether the KDE global shortcut `component/name` is what a plain `sys:`
/// action already runs on KDE; the `kde:` list hides these duplicates.
#[cfg(target_os = "linux")]
pub(crate) fn kde_runs_as_system_action(component: &str, name: &str) -> bool {
    kde::SHORTCUT_ACTIONS
        .iter()
        .any(|(_, c, n)| *c == component && *n == name)
        || (component == "ksmserver" && name == "Lock Session")
        || (component == "plasmashell"
            && (1..=kde::TASK_MANAGER_ENTRIES).any(|n| kde::task_manager_entry(n) == name))
}

#[cfg(target_os = "linux")]
fn kde_shortcut(id: &str) -> Option<SystemAction> {
    let (component, shortcut) = crate::config::actions::kde_shortcut_parts(id)?;
    Some(kde::invoke_shortcut(component, shortcut))
}

#[cfg(all(test, target_os = "linux"))]
fn resolve_for_desktop(
    name: &str,
    desktop: &crate::platform::linux::Desktop,
) -> Option<SystemAction> {
    resolve_for_session(name, desktop, crate::platform::linux::detect().session_type)
}

#[cfg(target_os = "linux")]
fn resolve_for_session(
    name: &str,
    desktop: &crate::platform::linux::Desktop,
    session_type: crate::platform::linux::SessionType,
) -> Option<SystemAction> {
    use crate::platform::linux::{Desktop, SessionType};
    if !is_known(name) || session_type == SessionType::Tty {
        return None;
    }

    let action = match desktop {
        Desktop::Kde => kde::resolve(name),
        // GNOME Shell extension is Wayland-only; GNOME Flashback / X11 falls
        // back to EWMH.
        Desktop::Gnome if session_type != SessionType::X11 => gnome::resolve(name),
        Desktop::Sway => sway::resolve(name),
        // Under Wayland `DISPLAY` is XWayland, which cannot act on the
        // compositor's windows.
        _ if session_type != SessionType::X11 => None,
        Desktop::Cinnamon => cinnamon::resolve(name),
        // Xfce, MATE, GNOME Flashback, Unknown, …: any EWMH window manager.
        _ => x11_generic::resolve(name),
    };
    action.or_else(|| default_fallback(name))
}

#[cfg(target_os = "linux")]
fn default_fallback(name: &str) -> Option<SystemAction> {
    match name {
        // Desktops without a built-in clipboard history fall back to Meta+V
        // so a third-party clipboard manager bound to Super+V can answer it.
        "showClipboardHistory" => {
            crate::mapper::action::parse_action("Meta+KeyV").map(SystemAction::Keys)
        }
        _ => None,
    }
}

// --- KDE Plasma -------------------------------------------------------------

#[cfg(target_os = "linux")]
mod kde {
    use super::{DbusArg, DbusCall, SystemAction};
    use crate::platform::dbus;

    /// Plain `sys:` actions KWin, Plasma and PowerDevil register as
    /// kglobalaccel shortcuts: (id, component, shortcut name).
    pub(super) const SHORTCUT_ACTIONS: [(&str, &str, &str); 21] = [
        ("closeWindow", "kwin", "Window Close"),
        ("minimizeWindow", "kwin", "Window Minimize"),
        ("maximizeWindow", "kwin", "Window Maximize"),
        ("maximizeWindowVertically", "kwin", "Window Maximize Vertical"),
        ("maximizeWindowHorizontally", "kwin", "Window Maximize Horizontal"),
        ("keepWindowAbove", "kwin", "Window Above Other Windows"),
        ("moveWindowToNextDesktop", "kwin", "Window to Next Desktop"),
        ("moveWindowToPreviousDesktop", "kwin", "Window to Previous Desktop"),
        ("moveWindowToNextScreen", "kwin", "Window to Next Screen"),
        ("moveWindowToPreviousScreen", "kwin", "Window to Previous Screen"),
        ("switchToNextDesktop", "kwin", "Switch to Next Desktop"),
        ("switchToPreviousDesktop", "kwin", "Switch to Previous Desktop"),
        ("showDesktop", "kwin", "Show Desktop"),
        ("showOverview", "kwin", "Overview"),
        ("showAppLauncher", "plasmashell", "activate application launcher"),
        ("turnOffScreen", "org_kde_powerdevil", "Turn Off Screen"),
        ("tileWindowLeft", "kwin", "Window Quick Tile Left"),
        ("tileWindowRight", "kwin", "Window Quick Tile Right"),
        ("tileWindowTop", "kwin", "Window Quick Tile Top"),
        ("tileWindowBottom", "kwin", "Window Quick Tile Bottom"),
        ("showClipboardHistory", "plasmashell", "show-on-mouse-pos"),
    ];

    /// Task manager entries Plasma registers global shortcuts for.
    pub(super) const TASK_MANAGER_ENTRIES: u32 = 10;
    /// Virtual desktops KWin registers global shortcuts for.
    const MAX_DESKTOPS: u32 = 20;
    /// XKB supports at most four keyboard layout groups.
    const MAX_LAYOUTS: u32 = 4;

    pub(super) fn task_manager_entry(n: u32) -> String {
        format!("activate task manager entry {n}")
    }

    pub(super) fn invoke_shortcut(component: &str, shortcut: &str) -> SystemAction {
        SystemAction::Dbus(DbusCall {
            destination: dbus::KGLOBALACCEL_SERVICE.into(),
            path: format!("/component/{component}"),
            interface: Some(dbus::KGLOBALACCEL_COMPONENT_INTERFACE.into()),
            method: "invokeShortcut".into(),
            args: vec![DbusArg::Str(shortcut.into())],
        })
    }

    pub fn resolve(name: &str) -> Option<SystemAction> {
        let numbered = |prefix: &str| {
            name.strip_prefix(prefix)
                .and_then(crate::config::actions::slot_number)
        };
        // KWin registers both families as global shortcuts; the same path
        // as every other window action, instead of the legacy
        // org.kde.KWin.setCurrentDesktop.
        if let Some(n) = numbered("switchToDesktop") {
            return (n <= MAX_DESKTOPS)
                .then(|| invoke_shortcut("kwin", &format!("Switch to Desktop {n}")));
        }
        if let Some(n) = numbered("moveWindowToDesktop") {
            return (n <= MAX_DESKTOPS)
                .then(|| invoke_shortcut("kwin", &format!("Window to Desktop {n}")));
        }
        if let Some(n) = numbered("activateTaskManagerEntry") {
            return (n <= TASK_MANAGER_ENTRIES)
                .then(|| invoke_shortcut("plasmashell", &task_manager_entry(n)));
        }
        if let Some(n) = numbered("switchToKeyboardLayout") {
            return (n <= MAX_LAYOUTS).then(|| {
                SystemAction::Dbus(DbusCall {
                    destination: dbus::KEYBOARD_SERVICE.into(),
                    path: dbus::KEYBOARD_LAYOUTS_PATH.into(),
                    interface: Some(dbus::KEYBOARD_LAYOUTS_INTERFACE.into()),
                    method: dbus::KEYBOARD_SET_LAYOUT.into(),
                    args: vec![DbusArg::U32(n - 1)],
                })
            });
        }
        if name == "lockSession" {
            // The freedesktop screen saver API, served by KScreenLocker.
            return Some(SystemAction::Dbus(DbusCall {
                destination: "org.freedesktop.ScreenSaver".into(),
                path: "/ScreenSaver".into(),
                interface: Some("org.freedesktop.ScreenSaver".into()),
                method: "Lock".into(),
                args: vec![],
            }));
        }
        SHORTCUT_ACTIONS
            .iter()
            .find(|(id, _, _)| *id == name)
            .map(|(_, component, shortcut)| invoke_shortcut(component, shortcut))
    }
}

#[cfg(test)]
mod tests {
    use super::{SystemAction, is_known, resolve_app};
    use crate::config::app_action::{AppAction, GameModeRequest, Menu};
    use std::num::NonZeroU32;
    #[test]
    fn resolve_window_and_keymap_actions() {
        for (name, event) in [
            ("showQuickMenuRecent", AppAction::ShowMenu { menu: Menu::Quick, page: None }),
            ("showEmojiMenuRecent", AppAction::ShowMenu { menu: Menu::Emoji, page: None }),
            ("showAppWindow", AppAction::ShowAppWindow),
            ("activateKeymap1", AppAction::ActivateKeymap(NonZeroU32::new(1).unwrap())),
            ("activateKeymap5", AppAction::ActivateKeymap(NonZeroU32::new(5).unwrap())),
        ] {
            let Some(SystemAction::AppEvent(resolved)) = resolve_app(name) else {
                panic!("{name} did not resolve to an AppEvent");
            };
            assert_eq!(resolved, event);
            assert!(crate::config::actions::app_action_name(name).is_some());
        }
        assert!(resolve_app("activateKeymap6").is_some());
        assert!(resolve_app("activateKeymap1000").is_none());
    }

    #[test]
    fn resolve_game_mode_actions() {
        for (name, event) in [
            ("toggleGameMode", AppAction::GameMode(GameModeRequest::Toggle)),
            ("setGameModeAuto", AppAction::GameMode(GameModeRequest::Auto)),
            ("setGameModeOn", AppAction::GameMode(GameModeRequest::On)),
            ("setGameModeOff", AppAction::GameMode(GameModeRequest::Off)),
        ] {
            let Some(SystemAction::AppEvent(resolved)) = resolve_app(name) else {
                panic!("{name} did not resolve to an AppEvent");
            };
            assert_eq!(resolved, event);
            assert!(crate::config::actions::app_action_name(name).is_some());
        }
    }

    #[test]
    fn resolve_show_quick_menu_page() {
        let Some(SystemAction::AppEvent(event)) = resolve_app("showQuickMenu3") else {
            panic!("showQuickMenu3 did not resolve to an AppEvent");
        };
        assert_eq!(event, AppAction::ShowMenu { menu: Menu::Quick, page: NonZeroU32::new(3) });
        assert!(resolve_app("showQuickMenu").is_none());
    }

    #[test]
    fn resolve_show_emoji_menu_page() {
        let Some(SystemAction::AppEvent(event)) = resolve_app("showEmojiMenu12") else {
            panic!("showEmojiMenu12 did not resolve to an AppEvent");
        };
        assert_eq!(event, AppAction::ShowMenu { menu: Menu::Emoji, page: NonZeroU32::new(12) });
        assert!(resolve_app("showEmojiMenu").is_none());
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn switches_focus_classifies_desktop_and_window_actions() {
        use crate::platform::linux::Desktop;
        for desktop in [Desktop::Kde, Desktop::Gnome] {
            for id in [
                "switchToDesktop1",
                "switchToNextDesktop",
                "moveWindowToDesktop2",
                "activateTaskManagerEntry2",
                "showOverview",
                "showAppLauncher",
                "closeWindow",
                "minimizeWindow",
            ] {
                let action = super::resolve_for_desktop(id, &desktop)
                    .unwrap_or_else(|| panic!("{id} did not resolve on {desktop:?}"));
                let waits = if matches!(action, SystemAction::Keys(_)) {
                    super::keys_action_waits_for_copy(id)
                } else {
                    action.switches_focus()
                };
                assert!(waits, "{id} on {desktop:?} should wait after copy");
            }
            for id in ["maximizeWindow", "switchToKeyboardLayout1", "tileWindowLeft"] {
                let action = super::resolve_for_desktop(id, &desktop)
                    .unwrap_or_else(|| panic!("{id} did not resolve on {desktop:?}"));
                assert!(
                    !action.switches_focus(),
                    "{id} on {desktop:?} should not switch focus"
                );
            }
        }
    }

    #[test]
    fn app_ids_are_not_system_ids() {
        for id in [
            "showQuickMenu3",
            "showEmojiMenu5",
            "taskEntry1",
            "lockScreen",
            "volumeUp",
        ] {
            assert!(!is_known(id), "{id}");
        }
        assert!(is_known("switchToDesktop10") && is_known("turnOffScreen"));
        // Any slot up to MAX_SLOT; the picker shows only the first ones.
        assert!(is_known("switchToDesktop11") && is_known("moveWindowToDesktop999"));
        assert!(!is_known("switchToDesktop1000"));
        for entry in crate::config::actions::system_actions() {
            let crate::config::actions::Action::System(id) = entry.action else {
                panic!("system catalog holds only sys: actions");
            };
            assert!(is_known(&id), "{id}");
        }
        assert!(matches!(
            resolve_app("showAppWindow"),
            Some(SystemAction::AppEvent(_))
        ));
    }
}

#[cfg(all(test, target_os = "linux"))]
mod linux_tests {
    use super::{DbusArg, SystemAction, is_known, kde_shortcut, resolve_for_desktop};
    use crate::platform::linux::Desktop;

    #[test]
    fn shortcut_actions_resolve_on_every_desktop() {
        use super::resolve;
        for id in crate::config::actions::SHORTCUT_SYSTEM_ACTIONS {
            assert!(
                matches!(resolve(id), Some(SystemAction::Edit(_) | SystemAction::Keys(_))),
                "{id}"
            );
            assert!(!crate::mapper::builtin_macros::BUILTIN_MACROS.iter().any(|item| item.id == id));
        }
        let Some(SystemAction::Keys(tile)) = resolve_for_desktop("tileWindowLeft", &Desktop::Gnome)
        else {
            panic!("GNOME tiles with its keybinding");
        };
        assert_eq!(tile.mods, [crate::mapper::key_code::KeyCode::KEY_LEFTMETA]);
        assert!(resolve_for_desktop("activateTaskManagerEntry9", &Desktop::Gnome).is_some());
        for id in ["activateTaskManagerEntry10", "tileWindowTop"] {
            assert!(resolve_for_desktop(id, &Desktop::Gnome).is_none(), "{id}");
        }
        for desktop in [Desktop::Gnome, Desktop::Cinnamon, Desktop::Sway, Desktop::Unknown] {
            let Some(SystemAction::Keys(clip)) =
                resolve_for_desktop("showClipboardHistory", &desktop)
            else {
                panic!("showClipboardHistory should fall back to Meta+V on {desktop:?}");
            };
            assert_eq!(clip.mods, [crate::mapper::key_code::KeyCode::KEY_LEFTMETA]);
            assert_eq!(clip.key, crate::mapper::key_code::KeyCode::KEY_V);
        }
        let Some(SystemAction::Dbus(call)) =
            resolve_for_desktop("activateTaskManagerEntry10", &Desktop::Kde)
        else {
            panic!("KDE activates task manager entries over kglobalaccel");
        };
        assert!(matches!(call.args.as_slice(), [DbusArg::Str(s)] if s == "activate task manager entry 10"));
        assert!(resolve_for_desktop("activateTaskManagerEntry11", &Desktop::Kde).is_none());
    }

    #[test]
    fn keys_action_waits_for_copy_matches_focus_and_clipboard_wrappers() {
        for id in [
            "switchWindow",
            "showClipboardHistory",
            "showAppLauncher",
            "activateTaskManagerEntry1",
            "activateTaskManagerEntry10",
        ] {
            assert!(super::keys_action_waits_for_copy(id), "{id}");
        }
        for id in ["moveWordLeft", "tileWindowLeft", "moveToLineStart"] {
            assert!(!super::keys_action_waits_for_copy(id), "{id}");
        }
    }

    #[test]
    fn known_ids_match_the_kde_catalog_within_kwin_and_xkb_limits() {
        for (prefix, limit) in [
            ("switchToDesktop", 20_u32),
            ("moveWindowToDesktop", 20_u32),
            ("switchToKeyboardLayout", 4_u32),
        ] {
            for n in 0..=25 {
                let id = format!("{prefix}{n}");
                assert_eq!(
                    is_known(&id) && (1..=limit).contains(&n),
                    resolve_for_desktop(&id, &Desktop::Kde).is_some(),
                    "{id}"
                );
            }
        }
        assert!(resolve_for_desktop("closeWindow", &Desktop::Kde).is_some());
    }

    #[test]
    fn session_type_gates_tty_and_gnome_on_x11() {
        use super::resolve_for_session;
        use crate::platform::linux::SessionType;

        // TTY never resolves desktop actions, including fallback clipboard history.
        for id in ["closeWindow", "showClipboardHistory", "switchToDesktop1"] {
            assert!(
                resolve_for_session(id, &Desktop::Unknown, SessionType::Tty).is_none(),
                "{id} should not resolve in TTY"
            );
            assert!(
                resolve_for_session(id, &Desktop::Kde, SessionType::Tty).is_none(),
                "{id} should not resolve in TTY"
            );
        }

        // GNOME Flashback / GNOME on X11 falls back to generic X11/EWMH instead
        // of the Wayland-only GNOME Shell extension.
        assert!(matches!(
            resolve_for_session("closeWindow", &Desktop::Gnome, SessionType::X11),
            Some(SystemAction::X11(crate::platform::x11::X11Action::CloseWindow))
        ));
        assert!(matches!(
            resolve_for_session("closeWindow", &Desktop::Gnome, SessionType::Wayland),
            Some(SystemAction::Dbus(call)) if call.destination == "org.gnome.Shell"
        ));

        // GNOME slot limits match extension.js (20 desktops, 10 layouts).
        assert!(resolve_for_session("switchToDesktop20", &Desktop::Gnome, SessionType::Wayland).is_some());
        assert!(resolve_for_session("switchToDesktop21", &Desktop::Gnome, SessionType::Wayland).is_none());
        assert!(resolve_for_session("moveWindowToDesktop20", &Desktop::Gnome, SessionType::Wayland).is_some());
        assert!(resolve_for_session("moveWindowToDesktop21", &Desktop::Gnome, SessionType::Wayland).is_none());
        assert!(resolve_for_session("switchToKeyboardLayout10", &Desktop::Gnome, SessionType::Wayland).is_some());
        assert!(resolve_for_session("switchToKeyboardLayout11", &Desktop::Gnome, SessionType::Wayland).is_none());
    }

    #[test]
    fn dbus_call_helpers_detect_turn_off_screen_and_kde_set_layout() {
        use super::resolve_for_session;
        use crate::platform::linux::SessionType;

        let Some(SystemAction::Dbus(kde_off)) =
            resolve_for_session("turnOffScreen", &Desktop::Kde, SessionType::Wayland)
        else {
            panic!("KDE turnOffScreen should resolve to Dbus");
        };
        assert!(kde_off.is_turn_off_screen());
        assert!(!kde_off.is_kde_set_layout());

        let Some(SystemAction::Dbus(gnome_off)) =
            resolve_for_session("turnOffScreen", &Desktop::Gnome, SessionType::Wayland)
        else {
            panic!("GNOME turnOffScreen should resolve to Dbus");
        };
        assert!(gnome_off.is_turn_off_screen());

        let Some(SystemAction::Dbus(kde_layout)) =
            resolve_for_session("switchToKeyboardLayout2", &Desktop::Kde, SessionType::Wayland)
        else {
            panic!("KDE switchToKeyboardLayout2 should resolve to Dbus");
        };
        assert!(kde_layout.is_kde_set_layout());
        assert!(!kde_layout.is_turn_off_screen());
    }
    #[test]
    fn gnome_actions_use_only_the_fixed_bridge_api() {
        for name in [
            "switchToKeyboardLayout1",
            "switchToDesktop2",
            "moveWindowToDesktop3",
            "closeWindow",
            "maximizeWindowVertically",
            "maximizeWindowHorizontally",
            "moveWindowToNextDesktop",
            "moveWindowToPreviousDesktop",
            "moveWindowToNextScreen",
            "moveWindowToPreviousScreen",
            "switchToNextDesktop",
            "showOverview",
            "turnOffScreen",
            "lockSession",
        ] {
            let Some(SystemAction::Dbus(call)) = resolve_for_desktop(name, &Desktop::Gnome) else {
                panic!("{name} did not resolve");
            };
            assert_eq!(call.destination, "org.gnome.Shell");
            assert_eq!(call.path, "/dev/bozonx/Tecloid/Gnome");
            assert_eq!(call.method, "Action");
            assert!(matches!(call.args.as_slice(), [DbusArg::Str(value)] if value == name));
        }
        for name in [
            "showDesktop",
            "switchToKeyboardLayout0",
            "switchToKeyboardLayout1000",
            "switchToDesktop01",
            "Eval",
            "global.display.focus_window.delete(0)",
        ] {
            assert!(resolve_for_desktop(name, &Desktop::Gnome).is_none());
        }
    }

    #[test]
    fn switch_layout_uses_zero_based_kde_index() {
        let Some(SystemAction::Dbus(call)) = resolve_for_desktop("switchToKeyboardLayout1", &Desktop::Kde)
        else {
            panic!("switchToKeyboardLayout1 did not resolve to a DBus action");
        };
        assert_eq!(call.method, "setLayout");
        assert!(matches!(call.args.as_slice(), [DbusArg::U32(0)]));

        let Some(SystemAction::Dbus(call)) = resolve_for_desktop("switchToKeyboardLayout3", &Desktop::Kde)
        else {
            panic!("switchToKeyboardLayout3 did not resolve to a DBus action");
        };
        assert!(matches!(call.args.as_slice(), [DbusArg::U32(2)]));
        assert_eq!(call.layout_switch_index(), Some(2));

        let Some(SystemAction::Dbus(gnome_call)) =
            resolve_for_desktop("switchToKeyboardLayout2", &Desktop::Gnome)
        else {
            panic!("GNOME switchToKeyboardLayout2 did not resolve to a DBus action");
        };
        assert_eq!(gnome_call.layout_switch_index(), Some(1));
        assert!(gnome_call.switches_layout());
    }

    #[test]
    fn window_to_desktop_and_kde_shortcuts_use_kglobalaccel() {
        let Some(SystemAction::Dbus(call)) = resolve_for_desktop("moveWindowToDesktop3", &Desktop::Kde)
        else {
            panic!("moveWindowToDesktop3 did not resolve to a DBus action");
        };
        assert_eq!(call.destination, "org.kde.kglobalaccel");
        assert_eq!(call.path, "/component/kwin");
        assert_eq!(
            call.interface.as_deref(),
            Some("org.kde.kglobalaccel.Component")
        );
        assert_eq!(call.method, "invokeShortcut");
        assert!(matches!(call.args.as_slice(), [DbusArg::Str(s)] if s == "Window to Desktop 3"));

        let Some(SystemAction::Dbus(call)) = kde_shortcut("org_kde_powerdevil/Turn Off Screen")
        else {
            panic!("kde shortcut did not resolve to a DBus action");
        };
        assert_eq!(call.path, "/component/org_kde_powerdevil");
        assert!(matches!(call.args.as_slice(), [DbusArg::Str(s)] if s == "Turn Off Screen"));
        assert!(kde_shortcut("Turn Off Screen").is_none());

        let Some(SystemAction::Dbus(call)) = resolve_for_desktop("switchToDesktop2", &Desktop::Kde)
        else {
            panic!("switchToDesktop2 did not resolve to a DBus action");
        };
        assert_eq!(call.path, "/component/kwin");
        assert!(matches!(call.args.as_slice(), [DbusArg::Str(s)] if s == "Switch to Desktop 2"));

        let Some(SystemAction::Dbus(call)) = resolve_for_desktop("lockSession", &Desktop::Kde)
        else {
            panic!("lockSession did not resolve to a DBus action");
        };
        assert_eq!(call.destination, "org.freedesktop.ScreenSaver");
        assert_eq!(call.method, "Lock");

        for removed in ["taskEntry1", "volumeUp", "toggleOverview"] {
            assert!(resolve_for_desktop(removed, &Desktop::Kde).is_none());
        }
    }

    #[test]
    fn plain_system_actions_resolve_on_kde() {
        for id in crate::config::actions::PLAIN_SYSTEM_ACTIONS {
            assert!(
                matches!(
                    resolve_for_desktop(id, &Desktop::Kde),
                    Some(SystemAction::Dbus(_))
                ),
                "{id} has no KDE implementation"
            );
        }
        let Some(SystemAction::Dbus(call)) = resolve_for_desktop("turnOffScreen", &Desktop::Kde) else {
            panic!("turnOffScreen did not resolve to a DBus action");
        };
        assert_eq!(call.path, "/component/org_kde_powerdevil");
        assert!(matches!(call.args.as_slice(), [DbusArg::Str(s)] if s == "Turn Off Screen"));
    }

    #[test]
    fn x11_actions_use_ewmh_and_xkb() {
        use super::{cinnamon, x11_generic};
        use crate::platform::x11::X11Action;
        for (name, expected) in [
            ("switchToDesktop2", X11Action::SwitchToDesktop(1)),
            ("moveWindowToDesktop3", X11Action::MoveWindowToDesktop(2)),
            ("switchToKeyboardLayout1", X11Action::SwitchLayout(0)),
            ("switchToKeyboardLayout4", X11Action::SwitchLayout(3)),
            ("switchToNextDesktop", X11Action::SwitchDesktopBy(1)),
            ("moveWindowToPreviousDesktop", X11Action::MoveWindowBy(-1)),
            ("closeWindow", X11Action::CloseWindow),
            ("showDesktop", X11Action::ToggleShowDesktop),
            ("turnOffScreen", X11Action::TurnOffScreen),
            (
                "maximizeWindowVertically",
                X11Action::ToggleMaximize { vertical: true, horizontal: false },
            ),
        ] {
            for resolved in [x11_generic::resolve(name), cinnamon::resolve(name)] {
                assert!(matches!(resolved, Some(SystemAction::X11(a)) if a == expected), "{name}");
            }
        }
        // XKB has four groups; no EWMH request for these.
        for name in ["switchToKeyboardLayout5", "showClipboardHistory", "moveWindowToNextScreen"] {
            assert!(x11_generic::resolve(name).is_none(), "{name}");
            assert!(cinnamon::resolve(name).is_none(), "{name}");
        }
        assert!(matches!(
            x11_generic::resolve("lockSession"),
            Some(SystemAction::Process(p)) if p.program == "loginctl"
        ));
        assert!(matches!(
            cinnamon::resolve("lockSession"),
            Some(SystemAction::Process(p)) if p.program == "cinnamon-screensaver-command"
        ));
        assert!(matches!(
            cinnamon::resolve("showOverview"),
            Some(SystemAction::Dbus(call)) if call.destination == "org.Cinnamon" && call.method == "ShowExpo"
        ));
        assert!(x11_generic::resolve("tileWindowLeft").is_none());
        let Some(SystemAction::Keys(tile)) = cinnamon::resolve("tileWindowLeft") else {
            panic!("Cinnamon tiles with its keybinding");
        };
        assert_eq!(tile.mods, [crate::mapper::key_code::KeyCode::KEY_LEFTMETA]);
        assert!(matches!(cinnamon::resolve("showAppLauncher"), Some(SystemAction::Keys(_))));
    }

    #[test]
    fn focus_switching_classification_covers_window_moves_and_custom_kde_shortcuts() {
        use super::{gnome, x11_generic};
        for name in [
            "switchToDesktop1",
            "switchToNextDesktop",
            "switchToPreviousDesktop",
            "moveWindowToDesktop2",
            "moveWindowToNextDesktop",
            "moveWindowToPreviousDesktop",
            "closeWindow",
            "minimizeWindow",
            "showOverview",
            "showDesktop",
            "showAppLauncher",
            "showClipboardHistory",
            "lockSession",
            "activateTaskManagerEntry1",
        ] {
            let action = resolve_for_desktop(name, &Desktop::Kde)
                .unwrap_or_else(|| panic!("{name} should resolve on KDE"));
            assert!(action.switches_focus(), "KDE {name} should switch focus");
        }

        for name in [
            "maximizeWindow",
            "maximizeWindowVertically",
            "maximizeWindowHorizontally",
            "keepWindowAbove",
            "tileWindowLeft",
            "tileWindowRight",
            "tileWindowTop",
            "tileWindowBottom",
            "moveWindowToNextScreen",
            "moveWindowToPreviousScreen",
            "turnOffScreen",
            "switchToKeyboardLayout1",
        ] {
            let action = resolve_for_desktop(name, &Desktop::Kde)
                .unwrap_or_else(|| panic!("{name} should resolve on KDE"));
            assert!(!action.switches_focus(), "KDE {name} should not switch focus");
        }

        // Custom kde: shortcuts (launchers, drop-down terminals, window switchers)
        // default to focus-switching; known in-place power/tiling actions do not.
        for custom in [
            "krunner/_launch",
            "yakuake/toggle-window-state",
            "org_kde_konsole_desktop/_launch",
        ] {
            let action = kde_shortcut(custom).expect("valid custom kde shortcut");
            assert!(action.switches_focus(), "kde:{custom} should switch focus");
        }
        assert!(
            !kde_shortcut("org_kde_powerdevil/Turn Off Screen")
                .unwrap()
                .switches_focus()
        );

        // GNOME and X11 window-to-desktop moves also wait for Copy.
        for name in ["moveWindowToNextDesktop", "moveWindowToPreviousDesktop"] {
            assert!(
                gnome::resolve(name).unwrap().switches_focus(),
                "GNOME {name} should switch focus"
            );
            assert!(
                x11_generic::resolve(name).unwrap().switches_focus(),
                "X11 {name} should switch focus"
            );
        }
        assert!(!gnome::resolve("maximizeWindow").unwrap().switches_focus());
        assert!(!x11_generic::resolve("maximizeWindow").unwrap().switches_focus());
    }
}

// --- GNOME (Mutter / Shell) -------------------------------------------------

#[cfg(target_os = "linux")]
mod gnome {
    use super::{DbusArg, DbusCall, SystemAction};

    /// Matches the limits enforced by `extension.js`.
    const MAX_DESKTOPS: u32 = 20;
    const MAX_LAYOUTS: u32 = 10;

    pub fn resolve(name: &str) -> Option<SystemAction> {
        let numbered = |prefix: &str| {
            name.strip_prefix(prefix)
                .and_then(crate::config::actions::slot_number)
        };
        // Mutter's default keybindings: the extension has no API for these.
        let task_entry = numbered("activateTaskManagerEntry");
        let keys = match name {
            "tileWindowLeft" => Some("Meta+ArrowLeft".to_owned()),
            "tileWindowRight" => Some("Meta+ArrowRight".to_owned()),
            _ => task_entry
                .filter(|n| *n <= 9)
                .map(|n| format!("Meta+Digit{n}")),
        };
        if let Some(keys) = keys {
            return crate::mapper::action::parse_action(&keys).map(SystemAction::Keys);
        }
        if numbered("switchToDesktop").is_some_and(|n| n > MAX_DESKTOPS)
            || numbered("moveWindowToDesktop").is_some_and(|n| n > MAX_DESKTOPS)
            || numbered("switchToKeyboardLayout").is_some_and(|n| n > MAX_LAYOUTS)
        {
            return None;
        }
        // GNOME has no "show desktop" mode, top/bottom tiling or clipboard
        // history.
        if !super::is_known(name)
            || task_entry.is_some()
            || matches!(
                name,
                "showDesktop" | "tileWindowTop" | "tileWindowBottom" | "showClipboardHistory"
            )
        {
            return None;
        }
        Some(SystemAction::Dbus(DbusCall {
            destination: crate::platform::gnome::SERVICE.into(),
            path: crate::platform::gnome::PATH.into(),
            interface: Some(crate::platform::gnome::INTERFACE.into()),
            method: "Action".into(),
            args: vec![DbusArg::Str(name.into())],
        }))
    }
}

// --- Sway / wlroots ---------------------------------------------------------

#[cfg(target_os = "linux")]
mod sway {
    use super::SystemAction;

    pub fn resolve(name: &str) -> Option<SystemAction> {
        log::debug!("[sys/sway] {name:?}: not implemented yet");
        None
    }
}

// --- Generic X11 / EWMH -----------------------------------------------------

#[cfg(target_os = "linux")]
mod x11_generic {
    use super::{ProcessInvocation, SystemAction};
    use crate::platform::x11::{MAX_GROUPS, X11Action};

    pub(super) fn process(program: &str, args: &[&str]) -> SystemAction {
        SystemAction::Process(ProcessInvocation {
            program: program.into(),
            args: args.iter().map(|arg| (*arg).into()).collect(),
            working_directory: None,
        })
    }

    /// Window-manager requests every EWMH window manager honours.
    pub fn resolve(name: &str) -> Option<SystemAction> {
        let numbered = |prefix: &str| {
            name.strip_prefix(prefix)
                .and_then(crate::config::actions::slot_number)
        };
        if let Some(n) = numbered("switchToDesktop") {
            return Some(SystemAction::X11(X11Action::SwitchToDesktop(n - 1)));
        }
        if let Some(n) = numbered("moveWindowToDesktop") {
            return Some(SystemAction::X11(X11Action::MoveWindowToDesktop(n - 1)));
        }
        if let Some(n) = numbered("switchToKeyboardLayout") {
            // XKB has at most four groups.
            return (n <= MAX_GROUPS).then_some(SystemAction::X11(X11Action::SwitchLayout(n - 1)));
        }
        let action = match name {
            "closeWindow" => X11Action::CloseWindow,
            "minimizeWindow" => X11Action::MinimizeWindow,
            "maximizeWindow" => X11Action::ToggleMaximize {
                vertical: true,
                horizontal: true,
            },
            "maximizeWindowVertically" => X11Action::ToggleMaximize {
                vertical: true,
                horizontal: false,
            },
            "maximizeWindowHorizontally" => X11Action::ToggleMaximize {
                vertical: false,
                horizontal: true,
            },
            "keepWindowAbove" => X11Action::ToggleKeepAbove,
            "switchToNextDesktop" => X11Action::SwitchDesktopBy(1),
            "switchToPreviousDesktop" => X11Action::SwitchDesktopBy(-1),
            "moveWindowToNextDesktop" => X11Action::MoveWindowBy(1),
            "moveWindowToPreviousDesktop" => X11Action::MoveWindowBy(-1),
            "showDesktop" => X11Action::ToggleShowDesktop,
            // logind asks the session's screen locker to lock.
            "lockSession" => return Some(process("loginctl", &["lock-session"])),
            "turnOffScreen" => X11Action::TurnOffScreen,
            _ => {
                log::debug!("[sys/x11] {name:?}: no EWMH equivalent");
                return None;
            }
        };
        Some(SystemAction::X11(action))
    }
}

// --- Cinnamon (Muffin, X11) -------------------------------------------------

#[cfg(target_os = "linux")]
mod cinnamon {
    use super::{DbusCall, SystemAction};

    pub fn resolve(name: &str) -> Option<SystemAction> {
        // Muffin's and the Cinnamon menu's default keybindings.
        let keys = match name {
            "tileWindowLeft" => Some("Meta+ArrowLeft"),
            "tileWindowRight" => Some("Meta+ArrowRight"),
            "tileWindowTop" => Some("Meta+ArrowUp"),
            "tileWindowBottom" => Some("Meta+ArrowDown"),
            "showAppLauncher" => Some("MetaLeft"),
            _ => None,
        };
        if let Some(keys) = keys {
            return crate::mapper::action::parse_action(keys).map(SystemAction::Keys);
        }
        match name {
            "showOverview" => Some(SystemAction::Dbus(DbusCall {
                destination: "org.Cinnamon".into(),
                path: "/org/Cinnamon".into(),
                interface: Some("org.Cinnamon".into()),
                method: "ShowExpo".into(),
                args: vec![],
            })),
            // cinnamon-screensaver does not lock on logind's request in
            // every release; its own client always does.
            "lockSession" => Some(super::x11_generic::process(
                "cinnamon-screensaver-command",
                &["--lock"],
            )),
            _ => super::x11_generic::resolve(name),
        }
    }
}
