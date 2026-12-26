//! X11 session helpers: EWMH window/desktop requests, active-window queries,
//! RandR monitors, DPMS screen-off, and the XKB group.
//!
//! Every EWMH-compliant window manager (Muffin/Cinnamon, Xfwm, Marco,
//! Openbox, KWin and Mutter on X11) honours these root-window client
//! messages and properties, so the same code serves every X11 desktop without
//! helper binaries. Layout names come from the `_XKB_RULES_NAMES` root
//! property that `setxkbmap` and the desktops' keyboard daemons keep current.

use std::os::fd::AsFd;

use nix::poll::{PollFd, PollFlags, PollTimeout, poll};
use x11rb::connection::Connection;
use x11rb::protocol::Event;
use x11rb::protocol::dpms;
use x11rb::protocol::randr;
use x11rb::protocol::xkb::{self, ConnectionExt as _};
use x11rb::protocol::xproto::{
    AtomEnum, ChangeWindowAttributesAux, ClientMessageEvent, ConnectionExt as _, EventMask,
    InputFocus, MapState, ModMask, Window,
};
use x11rb::rust_connection::RustConnection;

/// A window-manager or keyboard request on the X11 display.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum X11Action {
    /// Zero-based desktop.
    SwitchToDesktop(u32),
    /// `+1` next, `-1` previous; clamped to the existing desktops.
    SwitchDesktopBy(i32),
    /// Zero-based desktop for the active window.
    MoveWindowToDesktop(u32),
    /// Wrap at either end and follow the active window.
    MoveWindowBy(i32),
    CloseWindow,
    MinimizeWindow,
    /// Toggle `_NET_WM_STATE_MAXIMIZED_VERT` / `_HORZ`.
    ToggleMaximize {
        vertical: bool,
        horizontal: bool,
    },
    ToggleKeepAbove,
    ToggleShowDesktop,
    TurnOffScreen,
    /// Zero-based XKB group.
    SwitchLayout(u32),
}

/// Screen or window rectangle in root-window coordinates.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rect {
    pub x: i64,
    pub y: i64,
    pub width: i64,
    pub height: i64,
}

impl Rect {
    pub fn covers(&self, other: &Rect) -> bool {
        self.x <= other.x
            && self.y <= other.y
            && self.x + self.width >= other.x + other.width
            && self.y + self.height >= other.y + other.height
    }
}

/// One X11 connection with the root window of its default screen.
pub struct Display {
    conn: RustConnection,
    screen: usize,
    root: Window,
    xkb: bool,
}

/// `_NET_*` source indication: a pager or other tool acting for the user.
const SOURCE_PAGER: u32 = 2;
/// `_NET_WM_STATE` operations.
const STATE_REMOVE: u32 = 0;
const STATE_ADD: u32 = 1;
const STATE_TOGGLE: u32 = 2;
/// ICCCM `IconicState` for `WM_CHANGE_STATE`.
const ICONIC_STATE: u32 = 3;
/// XKB supports at most four groups.
pub const MAX_GROUPS: u32 = 4;
/// Timeout for Cinnamon D-Bus layout switching inside the X11 worker.
const CINNAMON_DBUS_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(2);

/// Failure of an [`X11Action`], distinguishing connection errors from logical
/// rejections (no active window, desktop out of range, etc.).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActionError {
    pub message: String,
    pub disconnect: bool,
}

impl ActionError {
    fn logical(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            disconnect: false,
        }
    }

    fn transport(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            disconnect: true,
        }
    }
}

impl From<String> for ActionError {
    fn from(message: String) -> Self {
        Self::transport(message)
    }
}

static CINNAMON_BUS: std::sync::Mutex<Option<zbus::blocking::Connection>> =
    std::sync::Mutex::new(None);

fn cinnamon_bus() -> Result<zbus::blocking::Connection, String> {
    let mut slot = CINNAMON_BUS.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(bus) = slot.as_ref() {
        return Ok(bus.clone());
    }
    let bus = zbus::blocking::connection::Builder::session()
        .and_then(|builder| builder.method_timeout(CINNAMON_DBUS_TIMEOUT).build())
        .map_err(err)?;
    *slot = Some(bus.clone());
    Ok(bus)
}

fn reset_cinnamon_bus() {
    *CINNAMON_BUS.lock().unwrap_or_else(|e| e.into_inner()) = None;
}

fn err(error: impl std::fmt::Display) -> String {
    format!("X11: {error}")
}

/// Convert an X11 reply error to [`ActionError`]: a `BadWindow` race (the
/// active window closed between queries) is logical and keeps the display.
fn reply_action_err(error: x11rb::errors::ReplyError) -> ActionError {
    if matches!(
        error,
        x11rb::errors::ReplyError::X11Error(ref x11)
            if x11.error_kind == x11rb::protocol::ErrorKind::Window
    ) {
        ActionError::logical(err(error))
    } else {
        ActionError::transport(err(error))
    }
}

/// Convert an X11 connection error for an optional extension call: an
/// unsupported extension is logical and keeps the display.
fn extension_action_err(error: x11rb::errors::ConnectionError) -> ActionError {
    if matches!(error, x11rb::errors::ConnectionError::UnsupportedExtension) {
        ActionError::logical(err(error))
    } else {
        ActionError::transport(err(error))
    }
}

fn wrapped_desktop(current: u32, count: u32, step: i32) -> Result<u32, String> {
    if current == u32::MAX {
        return Err("X11: the window is on all desktops".into());
    }
    if current >= count {
        return Err("X11: the window's desktop is unavailable".into());
    }
    Ok((i64::from(current) + i64::from(step)).rem_euclid(i64::from(count)) as u32)
}

pub(crate) fn xtest_available() -> bool {
    x11rb::connect(None).ok().is_some_and(|(conn, _)| {
        conn.query_extension(b"XTEST")
            .ok()
            .and_then(|cookie| cookie.reply().ok())
            .is_some_and(|reply| reply.present)
    })
}

impl Display {
    /// Connect to `$DISPLAY`.
    pub fn open() -> Result<Self, String> {
        let (conn, screen) = x11rb::connect(None).map_err(err)?;
        let root = conn
            .setup()
            .roots
            .get(screen)
            .ok_or_else(|| err("no such screen"))?
            .root;
        let xkb = conn
            .xkb_use_extension(1, 0)
            .map_err(err)?
            .reply()
            .is_ok_and(|reply| reply.supported);
        Ok(Self {
            conn,
            screen,
            root,
            xkb,
        })
    }

    fn atom(&self, name: &str) -> Result<u32, String> {
        Ok(self
            .conn
            .intern_atom(false, name.as_bytes())
            .map_err(err)?
            .reply()
            .map_err(err)?
            .atom)
    }

    fn root_cardinal(&self, name: &str, kind: AtomEnum) -> Result<Option<u32>, String> {
        self.cardinal(self.root, name, kind)
    }

    fn cardinal(&self, window: Window, name: &str, kind: AtomEnum) -> Result<Option<u32>, String> {
        let atom = self.atom(name)?;
        let reply = self
            .conn
            .get_property(false, window, atom, kind, 0, 1)
            .map_err(err)?
            .reply()
            .map_err(err)?;
        Ok(reply.value32().and_then(|mut values| values.next()))
    }

    pub(crate) fn active_window(&self) -> Result<Window, String> {
        self.active_window_opt()?
            .ok_or_else(|| "X11: no active window".to_owned())
    }

    pub fn active_window_opt(&self) -> Result<Option<Window>, String> {
        Ok(self
            .root_cardinal("_NET_ACTIVE_WINDOW", AtomEnum::WINDOW)?
            .filter(|window| *window != 0))
    }

    pub fn client_list(&self) -> Result<Vec<Window>, String> {
        let atom = self.atom("_NET_CLIENT_LIST")?;
        let reply = self
            .conn
            .get_property(false, self.root, atom, AtomEnum::WINDOW, 0, 4096)
            .map_err(err)?
            .reply()
            .map_err(err)?;
        Ok(reply
            .value32()
            .map(|values| values.collect())
            .unwrap_or_default())
    }

    pub fn wm_class(&self, window: Window) -> Result<String, String> {
        let atom = self.atom("WM_CLASS")?;
        let reply = self
            .conn
            .get_property(false, window, atom, AtomEnum::STRING, 0, 1024)
            .map_err(err)?
            .reply()
            .map_err(err)?;
        Ok(parse_wm_class_bytes(&reply.value))
    }

    pub fn window_title(&self, window: Window) -> Result<String, String> {
        for name in ["_NET_WM_NAME", "WM_NAME"] {
            let atom = self.atom(name)?;
            let reply = self
                .conn
                .get_property(false, window, atom, AtomEnum::ANY, 0, 4096)
                .map_err(err)?
                .reply()
                .map_err(err)?;
            let title = String::from_utf8_lossy(&reply.value).trim().to_owned();
            if !title.is_empty() {
                return Ok(title);
            }
        }
        Ok(String::new())
    }

    pub fn window_pid(&self, window: Window) -> Result<Option<u64>, String> {
        Ok(self
            .cardinal(window, "_NET_WM_PID", AtomEnum::CARDINAL)?
            .map(u64::from))
    }

    fn window_states(&self, window: Window) -> Result<Vec<u32>, ActionError> {
        let state_atom = self.atom("_NET_WM_STATE")?;
        let reply = self
            .conn
            .get_property(false, window, state_atom, AtomEnum::ATOM, 0, 256)
            .map_err(err)?
            .reply()
            .map_err(reply_action_err)?;
        Ok(reply
            .value32()
            .map(|atoms| atoms.collect())
            .unwrap_or_default())
    }

    pub fn window_has_fullscreen_hint(&self, window: Window) -> Result<bool, String> {
        let fullscreen_atom = self.atom("_NET_WM_STATE_FULLSCREEN")?;
        if self
            .window_states(window)
            .map_err(|e| e.message)?
            .contains(&fullscreen_atom)
        {
            return Ok(true);
        }
        Ok(self.cardinal(window, "_NET_WM_BYPASS_COMPOSITOR", AtomEnum::CARDINAL)? == Some(1))
    }

    pub fn window_rect(&self, window: Window) -> Result<Option<Rect>, String> {
        let geom = self
            .conn
            .get_geometry(window)
            .map_err(err)?
            .reply()
            .map_err(err)?;
        let coords = self
            .conn
            .translate_coordinates(window, self.root, 0, 0)
            .map_err(err)?
            .reply()
            .map_err(err)?;
        Ok(Some(Rect {
            x: coords.dst_x.into(),
            y: coords.dst_y.into(),
            width: geom.width.into(),
            height: geom.height.into(),
        }))
    }

    pub fn monitors(&self) -> Vec<Rect> {
        let monitors = randr::get_monitors(&self.conn, self.root, true)
            .ok()
            .and_then(|cookie| cookie.reply().ok())
            .map(|reply| {
                reply
                    .monitors
                    .into_iter()
                    .map(|monitor| Rect {
                        x: monitor.x.into(),
                        y: monitor.y.into(),
                        width: monitor.width.into(),
                        height: monitor.height.into(),
                    })
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default();
        if monitors.is_empty() {
            vec![self.screen_rect()]
        } else {
            monitors
        }
    }

    fn screen_rect(&self) -> Rect {
        let screen = &self.conn.setup().roots[self.screen];
        Rect {
            x: 0,
            y: 0,
            width: screen.width_in_pixels.into(),
            height: screen.height_in_pixels.into(),
        }
    }

    pub fn subscribe_active_window(&self) -> Result<u32, String> {
        let aux = ChangeWindowAttributesAux::new().event_mask(EventMask::PROPERTY_CHANGE);
        self.conn
            .change_window_attributes(self.root, &aux)
            .map_err(err)?;
        self.conn.flush().map_err(err)?;
        self.atom("_NET_ACTIVE_WINDOW")
    }

    pub fn wait_active_window_event(
        &self,
        active_window_atom: u32,
        timeout_ms: u16,
    ) -> Result<bool, String> {
        if self.drain_active_window_events(active_window_atom)? {
            return Ok(true);
        }
        let mut fds = [PollFd::new(self.conn.stream().as_fd(), PollFlags::POLLIN)];
        let ready = match poll(&mut fds, PollTimeout::from(timeout_ms)) {
            Ok(ready) => ready,
            Err(nix::errno::Errno::EINTR) => return Ok(false),
            Err(error) => return Err(err(error)),
        };
        if ready == 0 {
            return Ok(false);
        }
        let revents = fds[0].revents().unwrap_or_else(PollFlags::empty);
        if revents.intersects(PollFlags::POLLERR | PollFlags::POLLHUP | PollFlags::POLLNVAL) {
            return Err("X11: event connection closed".into());
        }
        self.drain_active_window_events(active_window_atom)
    }

    fn drain_active_window_events(&self, active_window_atom: u32) -> Result<bool, String> {
        let mut matched = false;
        while let Some(event) = self.conn.poll_for_event().map_err(err)? {
            if let Event::PropertyNotify(ev) = event
                && ev.window == self.root
                && ev.atom == active_window_atom
            {
                matched = true;
            }
        }
        Ok(matched)
    }

    fn turn_off_screen(&self) -> Result<(), ActionError> {
        let capable = dpms::capable(&self.conn)
            .map_err(extension_action_err)?
            .reply()
            .map_err(err)?
            .capable;
        if !capable {
            return Err(ActionError::logical("X11: DPMS is not supported"));
        }
        let enabled = dpms::info(&self.conn)
            .map_err(err)?
            .reply()
            .map_err(err)?
            .state;
        if !enabled {
            dpms::enable(&self.conn)
                .map_err(err)?
                .check()
                .map_err(err)?;
        }
        dpms::force_level(&self.conn, dpms::DPMSMode::OFF)
            .map_err(err)?
            .check()
            .map_err(err)?;
        Ok(())
    }

    pub fn pointer_position(&self) -> Result<(i32, i32), String> {
        let pointer = self
            .conn
            .query_pointer(self.root)
            .map_err(err)?
            .reply()
            .map_err(err)?;
        Ok((pointer.root_x.into(), pointer.root_y.into()))
    }

    fn message(&self, window: Window, kind: &str, data: [u32; 5]) -> Result<(), String> {
        let event = ClientMessageEvent::new(32, window, self.atom(kind)?, data);
        self.conn
            .send_event(
                false,
                self.root,
                EventMask::SUBSTRUCTURE_REDIRECT | EventMask::SUBSTRUCTURE_NOTIFY,
                event,
            )
            .map_err(err)?;
        self.conn.flush().map_err(err)
    }

    /// Give a mapped popup keyboard focus in response to an explicit show request.
    pub fn focus_popup(&self, window: Window) -> Result<(), String> {
        let attributes = self
            .conn
            .get_window_attributes(window)
            .map_err(err)?
            .reply()
            .map_err(err)?;
        if attributes.map_state != MapState::VIEWABLE {
            return Ok(());
        }
        self.conn
            .set_input_focus(InputFocus::PARENT, window, x11rb::CURRENT_TIME)
            .map_err(err)?
            .check()
            .map_err(err)
    }

    /// Restore a minimized window or move a window here and activate it.
    pub fn reveal_on_current_desktop(&self, window: Window) -> Result<bool, String> {
        let Some(current) = self.root_cardinal("_NET_CURRENT_DESKTOP", AtomEnum::CARDINAL)? else {
            return Ok(false);
        };
        let Some(desktop) = self.cardinal(window, "_NET_WM_DESKTOP", AtomEnum::CARDINAL)? else {
            return Ok(false);
        };
        if desktop != current && desktop != u32::MAX {
            self.message(window, "_NET_WM_DESKTOP", [current, SOURCE_PAGER, 0, 0, 0])?;
        } else if self.cardinal(window, "WM_STATE", AtomEnum::ANY)? != Some(ICONIC_STATE)
            && self.root_cardinal("_NET_ACTIVE_WINDOW", AtomEnum::WINDOW)? == Some(window)
        {
            return Ok(false);
        }
        self.message(window, "_NET_ACTIVE_WINDOW", [SOURCE_PAGER, 0, 0, 0, 0])?;
        Ok(true)
    }

    fn desktops(&self) -> Result<(u32, u32), ActionError> {
        let count = self
            .root_cardinal("_NET_NUMBER_OF_DESKTOPS", AtomEnum::CARDINAL)?
            .ok_or_else(|| {
                ActionError::logical("X11: the window manager does not report desktops")
            })?;
        let current = self
            .root_cardinal("_NET_CURRENT_DESKTOP", AtomEnum::CARDINAL)?
            .unwrap_or(0);
        Ok((current, count))
    }

    fn checked_desktop(&self, index: u32) -> Result<u32, ActionError> {
        let (_, count) = self.desktops()?;
        if index < count {
            Ok(index)
        } else {
            Err(ActionError::logical(format!(
                "X11: desktop {} does not exist ({count} desktops)",
                index + 1
            )))
        }
    }

    fn relative_desktop(&self, step: i32) -> Result<u32, ActionError> {
        let (current, count) = self.desktops()?;
        let target = i64::from(current) + i64::from(step);
        Ok(target.clamp(0, i64::from(count.max(1)) - 1) as u32)
    }

    pub fn run(&self, action: X11Action) -> Result<(), ActionError> {
        match action {
            X11Action::SwitchToDesktop(index) => {
                let index = self.checked_desktop(index)?;
                self.message(self.root, "_NET_CURRENT_DESKTOP", [index, 0, 0, 0, 0])?;
                Ok(())
            }
            X11Action::SwitchDesktopBy(step) => {
                let index = self.relative_desktop(step)?;
                self.message(self.root, "_NET_CURRENT_DESKTOP", [index, 0, 0, 0, 0])?;
                Ok(())
            }
            X11Action::MoveWindowToDesktop(index) => {
                let index = self.checked_desktop(index)?;
                let window = self.require_active_window()?;
                self.message(window, "_NET_WM_DESKTOP", [index, SOURCE_PAGER, 0, 0, 0])?;
                Ok(())
            }
            X11Action::MoveWindowBy(step) => {
                let window = self.require_active_window()?;
                let (current, count) = self.desktops()?;
                let desktop = self
                    .window_cardinal_action(window, "_NET_WM_DESKTOP", AtomEnum::CARDINAL)?
                    .unwrap_or(current);
                let index = wrapped_desktop(desktop, count, step).map_err(ActionError::logical)?;
                if index == desktop {
                    return Ok(());
                }
                self.message(window, "_NET_WM_DESKTOP", [index, SOURCE_PAGER, 0, 0, 0])?;
                self.message(self.root, "_NET_CURRENT_DESKTOP", [index, 0, 0, 0, 0])?;
                self.message(window, "_NET_ACTIVE_WINDOW", [SOURCE_PAGER, 0, 0, 0, 0])?;
                Ok(())
            }
            X11Action::CloseWindow => {
                let window = self.require_active_window()?;
                self.message(window, "_NET_CLOSE_WINDOW", [0, SOURCE_PAGER, 0, 0, 0])?;
                Ok(())
            }
            X11Action::MinimizeWindow => {
                let window = self.require_active_window()?;
                self.message(window, "WM_CHANGE_STATE", [ICONIC_STATE, 0, 0, 0, 0])?;
                Ok(())
            }
            X11Action::ToggleMaximize {
                vertical,
                horizontal,
            } => {
                let window = self.require_active_window()?;
                let vert_atom = self.atom("_NET_WM_STATE_MAXIMIZED_VERT")?;
                let horz_atom = self.atom("_NET_WM_STATE_MAXIMIZED_HORZ")?;
                let (op, first, second) = match (vertical, horizontal) {
                    (true, true) => {
                        // Toggling both flags on a half-maximized window would
                        // invert its axes instead of maximizing it fully.
                        let states = self.window_states(window)?;
                        let both = states.contains(&vert_atom) && states.contains(&horz_atom);
                        (
                            if both { STATE_REMOVE } else { STATE_ADD },
                            vert_atom,
                            horz_atom,
                        )
                    }
                    (true, false) => (STATE_TOGGLE, vert_atom, 0),
                    (false, true) => (STATE_TOGGLE, horz_atom, 0),
                    (false, false) => return Ok(()),
                };
                self.message(
                    window,
                    "_NET_WM_STATE",
                    [op, first, second, SOURCE_PAGER, 0],
                )?;
                Ok(())
            }
            X11Action::ToggleKeepAbove => {
                let window = self.require_active_window()?;
                let above = self.atom("_NET_WM_STATE_ABOVE")?;
                self.message(
                    window,
                    "_NET_WM_STATE",
                    [STATE_TOGGLE, above, 0, SOURCE_PAGER, 0],
                )?;
                Ok(())
            }
            X11Action::ToggleShowDesktop => {
                let showing = self
                    .root_cardinal("_NET_SHOWING_DESKTOP", AtomEnum::CARDINAL)?
                    .unwrap_or(0);
                self.message(
                    self.root,
                    "_NET_SHOWING_DESKTOP",
                    [u32::from(showing == 0), 0, 0, 0, 0],
                )?;
                Ok(())
            }
            X11Action::TurnOffScreen => self.turn_off_screen(),
            X11Action::SwitchLayout(group) => self.lock_group_checked(group),
        }
    }

    fn window_cardinal_action(
        &self,
        window: Window,
        name: &str,
        kind: AtomEnum,
    ) -> Result<Option<u32>, ActionError> {
        let atom = self.atom(name)?;
        let reply = self
            .conn
            .get_property(false, window, atom, kind, 0, 1)
            .map_err(err)?
            .reply()
            .map_err(reply_action_err)?;
        Ok(reply.value32().and_then(|mut values| values.next()))
    }

    fn is_desktop_or_dock(&self, window: Window) -> Result<bool, ActionError> {
        let type_atom = self.atom("_NET_WM_WINDOW_TYPE")?;
        let desktop_atom = self.atom("_NET_WM_WINDOW_TYPE_DESKTOP")?;
        let dock_atom = self.atom("_NET_WM_WINDOW_TYPE_DOCK")?;
        let reply = self
            .conn
            .get_property(false, window, type_atom, AtomEnum::ATOM, 0, 32)
            .map_err(err)?
            .reply()
            .map_err(reply_action_err)?;
        Ok(reply
            .value32()
            .is_some_and(|mut atoms| atoms.any(|a| a == desktop_atom || a == dock_atom)))
    }

    fn require_active_window(&self) -> Result<Window, ActionError> {
        let window = self
            .active_window_opt()?
            .ok_or_else(|| ActionError::logical("X11: no active window"))?;
        if self.is_desktop_or_dock(window)? {
            return Err(ActionError::logical(
                "X11: no application window is focused",
            ));
        }
        Ok(window)
    }

    fn require_xkb(&self) -> Result<(), String> {
        if self.xkb {
            Ok(())
        } else {
            Err("X11: the XKB extension is not available".into())
        }
    }

    /// Effective XKB group of the core keyboard.
    pub fn group(&self) -> Result<u32, String> {
        self.require_xkb()?;
        let reply = self
            .conn
            .xkb_get_state(xkb::ID::USE_CORE_KBD.into())
            .map_err(err)?
            .reply()
            .map_err(err)?;
        Ok(u32::from(u8::from(reply.group)))
    }

    /// Lock the core keyboard to group `group` (zero-based). Desktop
    /// indicators follow the XKB state, so no desktop API is needed.
    pub fn lock_group(&self, group: u32) -> Result<(), String> {
        self.lock_group_checked(group)
            .map_err(|error| error.message)
    }

    fn lock_group_checked(&self, group: u32) -> Result<(), ActionError> {
        self.require_xkb().map_err(ActionError::logical)?;
        let layouts = self.layouts()?;
        if group >= MAX_GROUPS || (!layouts.is_empty() && group as usize >= layouts.len()) {
            return Err(ActionError::logical(format!(
                "X11: keyboard layout {} is not configured",
                group + 1
            )));
        }
        if crate::platform::linux::detect().desktop == crate::platform::linux::Desktop::Cinnamon {
            // Muffin owns the locked group on Cinnamon 6.6 and restores it
            // after external XKB requests. Older versions use XKB directly.
            let bus = cinnamon_bus().map_err(ActionError::logical)?;
            match bus.call_method(
                Some("org.Cinnamon"),
                "/org/Cinnamon",
                Some("org.Cinnamon"),
                "ActivateInputSourceIndex",
                &(group as i32,),
            ) {
                Ok(_) => return Ok(()),
                Err(zbus::Error::MethodError(name, _, _))
                    if name.as_str() == "org.freedesktop.DBus.Error.UnknownMethod" => {}
                Err(error) => {
                    if !matches!(error, zbus::Error::MethodError(..)) {
                        reset_cinnamon_bus();
                    }
                    return Err(ActionError::logical(err(error)));
                }
            }
        }
        self.conn
            .xkb_latch_lock_state(
                xkb::ID::USE_CORE_KBD.into(),
                ModMask::from(0u16),
                ModMask::from(0u16),
                true,
                xkb::Group::from(group as u8),
                ModMask::from(0u16),
                false,
                0,
            )
            .map_err(err)?
            .check()
            .map_err(err)?;
        Ok(())
    }

    /// Configured `(layout, variant)` pairs in group order.
    pub fn layouts(&self) -> Result<Vec<(String, String)>, String> {
        let atom = self.atom("_XKB_RULES_NAMES")?;
        let reply = self
            .conn
            .get_property(false, self.root, atom, AtomEnum::STRING, 0, 1024)
            .map_err(err)?
            .reply()
            .map_err(err)?;
        Ok(parse_rules_names(&reply.value))
    }
}

/// `WM_CLASS` is `instance\0Class\0`. Returns the class (second value) when
/// present, otherwise the instance, otherwise empty.
pub(crate) fn parse_wm_class_bytes(value: &[u8]) -> String {
    let mut parts = value
        .split(|byte| *byte == 0)
        .map(|part| String::from_utf8_lossy(part).trim().to_owned())
        .filter(|part| !part.is_empty());
    match (parts.next(), parts.next()) {
        (_, Some(class)) => class,
        (Some(instance), None) => instance,
        (None, None) => String::new(),
    }
}

/// `_XKB_RULES_NAMES` is `rules\0model\0layouts\0variants\0options\0`.
pub(crate) fn parse_rules_names(value: &[u8]) -> Vec<(String, String)> {
    let fields: Vec<_> = value
        .split(|byte| *byte == 0)
        .map(String::from_utf8_lossy)
        .collect();
    let layouts = fields.get(2).map(|s| s.trim()).unwrap_or_default();
    if layouts.is_empty() {
        return Vec::new();
    }
    let variants: Vec<&str> = fields
        .get(3)
        .map(|s| s.split(',').collect())
        .unwrap_or_default();
    layouts
        .split(',')
        .take(MAX_GROUPS as usize)
        .enumerate()
        .map(|(index, layout)| {
            (
                layout.trim().to_owned(),
                variants
                    .get(index)
                    .map(|v| v.trim())
                    .unwrap_or_default()
                    .to_owned(),
            )
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::{Rect, parse_rules_names, parse_wm_class_bytes, wrapped_desktop};

    #[test]
    fn wm_class_prefers_class_then_instance() {
        assert_eq!(parse_wm_class_bytes(b"firefox\0firefox\0"), "firefox");
        assert_eq!(parse_wm_class_bytes(b"navigator\0Firefox\0"), "Firefox");
        assert_eq!(parse_wm_class_bytes(b"only\0"), "only");
        assert_eq!(parse_wm_class_bytes(b"\0\0"), "");
        assert_eq!(parse_wm_class_bytes(b""), "");
    }

    #[test]
    fn rect_covers_monitor() {
        let primary = Rect {
            x: 0,
            y: 0,
            width: 2560,
            height: 1440,
        };
        let secondary = Rect {
            x: 2560,
            y: 0,
            width: 1920,
            height: 1080,
        };
        let window = Rect {
            x: 2560,
            y: 0,
            width: 1920,
            height: 1080,
        };
        assert!(!window.covers(&primary));
        assert!(window.covers(&secondary));
    }

    #[test]
    fn moving_a_window_wraps_at_both_ends() {
        assert_eq!(wrapped_desktop(3, 4, 1), Ok(0));
        assert_eq!(wrapped_desktop(0, 4, -1), Ok(3));
        assert_eq!(wrapped_desktop(1, 4, 1), Ok(2));
        assert_eq!(wrapped_desktop(0, 1, -1), Ok(0));
        assert!(wrapped_desktop(u32::MAX, 4, 1).is_err());
        assert!(wrapped_desktop(0, 0, 1).is_err());
    }

    #[test]
    fn rules_names_give_layouts_and_variants() {
        let names = parse_rules_names(b"evdev\0pc105\0us,ru\0dvorak,\0grp:alt_shift_toggle\0");
        assert_eq!(
            names,
            [("us".into(), "dvorak".into()), ("ru".into(), String::new())]
        );
        assert_eq!(
            parse_rules_names(b"evdev\0pc105\0de\0\0\0"),
            [("de".into(), String::new())]
        );
        assert!(parse_rules_names(b"evdev\0pc105\0\0\0\0").is_empty());
        assert!(parse_rules_names(b"").is_empty());
        assert_eq!(parse_rules_names(b"evdev\0pc105\0a,b,c,d,e\0\0\0").len(), 4);
    }

    #[test]
    fn bad_window_and_unsupported_extension_keep_display_connected() {
        let bad_window = x11rb::errors::ReplyError::X11Error(x11rb::x11_utils::X11Error {
            error_kind: x11rb::protocol::ErrorKind::Window,
            error_code: 3,
            sequence: 1,
            bad_value: 42,
            minor_opcode: 0,
            major_opcode: 20,
            extension_name: None,
            request_name: None,
        });
        assert!(!super::reply_action_err(bad_window).disconnect);
        assert!(
            !super::extension_action_err(x11rb::errors::ConnectionError::UnsupportedExtension)
                .disconnect
        );
        assert!(
            super::extension_action_err(x11rb::errors::ConnectionError::UnknownError).disconnect
        );
    }
}
