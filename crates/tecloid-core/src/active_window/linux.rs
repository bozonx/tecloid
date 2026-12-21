//! Linux-side active window detection.
//!
//! ```text
//! Dispatches by detected desktop / session type:
//!   * KDE Wayland     -> KWin script over D-Bus (`kwin`), `kdotool` fallback
//!   * Hyprland        -> hyprctl activewindow -j, events from socket2
//!   * Sway            -> swaymsg get_tree, events from `swaymsg subscribe`
//!   * other Wayland   -> wlr foreign-toplevel events (`wlr`) where the
//!                        compositor offers them (niri, Wayfire, labwc, …)
//!   * X11 (any DE)    -> x11rb (EWMH + RandR), PropertyNotify on root
//!   * GNOME Wayland   -> optional Tecloid Shell extension
//!   * everything else -> None (condition will not match)
//! ```

use std::io::{BufRead, BufReader};
use std::os::unix::process::CommandExt;
use std::process::{Child, Command, Stdio};
use std::sync::Arc;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicU8, Ordering};
use std::time::Duration;

use crate::exec::run_cmd_with_timeout;
use crate::platform::linux::{Desktop, SessionType, command_available};

use super::{ActiveWindow, OpenWindow, gnome, kwin, wlr};

/// Read timeout of the Hyprland event socket; bounds how long a stop waits.
const EVENT_READ_TIMEOUT: Duration = Duration::from_secs(1);

static KDOTOOL_WARN_ONCE: AtomicBool = AtomicBool::new(false);
const COMMAND_TIMEOUT_MS: u64 = 1000;
static LAST_QUERY: AtomicU8 = AtomicU8::new(0);
/// KWin script printing the active window as JSON, for `kdotool` when the
/// D-Bus script cannot run. Borderless windows covering their output
/// count as fullscreen: many games use them instead of real fullscreen.
const KDE_ACTIVE_WINDOW_SCRIPT: &str = "var w=workspace.activeWindow;var r={};\
if(w){r.title=w.caption;r.appId=String(w.resourceClass);r.pid=w.pid;r.fullscreen=w.fullScreen;\
try{var g=w.frameGeometry,o=w.output.geometry;r.fullscreen=r.fullscreen||(w.normalWindow&&w.noBorder&&\
g.x<=o.x&&g.y<=o.y&&g.x+g.width>=o.x+o.width&&g.y+g.height>=o.y+o.height);}catch(e){}}\
output_result(JSON.stringify(r));";

/// Wayland sessions without a dedicated backend: the wlr protocol may
/// serve them. GNOME does not offer it.
fn uses_wlr(desktop: &Desktop, session: SessionType) -> bool {
    session == SessionType::Wayland
        && !matches!(
            desktop,
            Desktop::Kde | Desktop::Gnome | Desktop::Hyprland | Desktop::Sway
        )
}

pub(super) fn availability() -> crate::gamemode::DetectorAvailability {
    use crate::gamemode::DetectorAvailability;
    let session = crate::platform::linux::detect();
    if uses_wlr(&session.desktop, session.session_type) {
        return if wlr::active() {
            DetectorAvailability::Available
        } else {
            DetectorAvailability::Unsupported
        };
    }
    let available = match (session.desktop, session.session_type) {
        (_, SessionType::X11) => events_active() || crate::platform::x11::Display::open().is_ok(),
        (Desktop::Kde, SessionType::Wayland) => kwin::active() || command_available("kdotool"),
        (Desktop::Hyprland, SessionType::Wayland) => command_available("hyprctl"),
        (Desktop::Sway, SessionType::Wayland) => command_available("swaymsg"),
        (Desktop::Gnome, SessionType::Wayland) => gnome_reachable(),
        _ => return DetectorAvailability::Unsupported,
    };
    if available && LAST_QUERY.load(Ordering::Relaxed) != 2 {
        DetectorAvailability::Available
    } else {
        DetectorAvailability::Unavailable
    }
}

/// Whether the GNOME Shell extension answers. The answer is reused for a
/// while: game mode asks on every detection pass.
fn gnome_reachable() -> bool {
    const TTL: std::time::Duration = std::time::Duration::from_secs(10);
    static CACHE: Mutex<Option<(std::time::Instant, bool)>> = Mutex::new(None);
    if let Ok(cache) = CACHE.lock()
        && let Some((at, reachable)) = *cache
        && at.elapsed() < TTL
    {
        return reachable;
    }
    let reachable = crate::platform::gnome::snapshot(false).is_ok();
    if let Ok(mut cache) = CACHE.lock() {
        *cache = Some((std::time::Instant::now(), reachable));
    }
    reachable
}

/// Tool that window detection needs in this session but cannot find.
pub(super) fn missing_tool() -> Option<&'static str> {
    let session = crate::platform::linux::detect();
    let tools: &[&'static str] = match (session.desktop, session.session_type) {
        (Desktop::Kde, SessionType::Wayland) if kwin::active() => &[],
        (Desktop::Kde, SessionType::Wayland) => &["kdotool"],
        (Desktop::Hyprland, SessionType::Wayland) => &["hyprctl"],
        (Desktop::Sway, SessionType::Wayland) => &["swaymsg"],
        _ => &[],
    };
    tools.iter().copied().find(|tool| !command_available(tool))
}

pub fn detect(titles: bool) -> Option<ActiveWindow> {
    let session = crate::platform::linux::detect();

    let result = match (session.desktop.clone(), session.session_type) {
        (Desktop::Gnome, SessionType::Wayland) => Ok(gnome::current(titles)),
        (Desktop::Hyprland, SessionType::Wayland) => detect_hyprland(),
        (Desktop::Kde, SessionType::Wayland) => {
            kwin::sync(titles);
            match kwin::current() {
                Some(window) => Ok(window),
                // Not reported yet, or the script did not load.
                None => detect_kde_wayland(),
            }
        }
        (Desktop::Sway, SessionType::Wayland) => detect_sway(),
        (_, SessionType::X11) => detect_x11(titles),
        (desktop, session) if uses_wlr(&desktop, session) => wlr::current().ok_or(()),
        _ => Err(()),
    };
    LAST_QUERY.store(if result.is_ok() { 1 } else { 2 }, Ordering::Relaxed);
    result.ok().flatten()
}

/// A running focus-event source.
enum Events {
    Kwin,
    Gnome,
    Wlr,
    /// A long-running command printing a line per event.
    Command(Child, Arc<AtomicBool>),
    /// Hyprland's event socket, read by a thread until `stop`.
    Socket {
        stop: Arc<AtomicBool>,
        alive: Arc<AtomicBool>,
    },
}

static EVENTS: Mutex<Option<Events>> = Mutex::new(None);

/// Start reporting focus changes through [`super::wake`]. Called on the
/// watcher thread, which outlives the sources it starts.
pub(super) fn start_events() -> bool {
    let session = crate::platform::linux::detect();
    let events = match (session.desktop, session.session_type) {
        (Desktop::Kde, SessionType::Wayland) => {
            kwin::start(super::titles_needed()).then_some(Events::Kwin)
        }
        (Desktop::Gnome, SessionType::Wayland) => Some(Events::Gnome),
        (Desktop::Hyprland, SessionType::Wayland) => hyprland_events(),
        (Desktop::Sway, SessionType::Wayland) => command_events(
            Command::new("swaymsg").args(["-m", "-r", "-t", "subscribe", "[\"window\"]"]),
            |line| sway_event_relevant(line, super::titles_needed()),
        ),
        (_, SessionType::X11) => x11_events(),
        (desktop, session) if uses_wlr(&desktop, session) => wlr::start().then_some(Events::Wlr),
        _ => None,
    };
    let started = events.is_some();
    if let Ok(mut slot) = EVENTS.lock() {
        *slot = events;
    }
    started
}

/// Whether the started source still delivers events.
pub(super) fn events_active() -> bool {
    // A script may have recovered after the initial start failed.
    if kwin::active() {
        return true;
    }
    match EVENTS.lock().ok().as_deref() {
        Some(Some(Events::Kwin)) => kwin::active(),
        Some(Some(Events::Wlr)) => wlr::active(),
        Some(Some(Events::Gnome)) => true,
        Some(Some(Events::Command(_, alive) | Events::Socket { alive, .. })) => {
            alive.load(Ordering::SeqCst)
        }
        _ => false,
    }
}

pub(super) fn stop_events() {
    let events = EVENTS.lock().ok().and_then(|mut slot| slot.take());
    match events {
        Some(Events::Kwin) => kwin::stop(),
        Some(Events::Wlr) => wlr::stop(),
        Some(Events::Gnome) => {}
        Some(Events::Command(mut child, _)) => {
            let _ = child.kill();
            let _ = child.wait();
        }
        Some(Events::Socket { stop, .. }) => stop.store(true, Ordering::SeqCst),
        None => {}
    }
}

/// Run `command` and wake the watcher for every output line `relevant`
/// accepts. The child dies with the watcher thread.
fn command_events(command: &mut Command, relevant: fn(&str) -> bool) -> Option<Events> {
    // SAFETY: prctl is async-signal-safe and touches no parent state.
    let mut child = unsafe {
        command
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .pre_exec(|| {
                libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGTERM);
                Ok(())
            })
            .spawn()
    }
    .inspect_err(|error| log::debug!("[active-window] event source: {error}"))
    .ok()?;
    let stdout = child.stdout.take()?;
    let alive = Arc::new(AtomicBool::new(true));
    let thread_alive = alive.clone();
    let spawned = std::thread::Builder::new()
        .name("active-window-events".into())
        .spawn(move || {
            for line in BufReader::new(stdout).lines() {
                match line {
                    Ok(line) if relevant(&line) => super::wake(),
                    Ok(_) => {}
                    Err(_) => break,
                }
            }
            thread_alive.store(false, Ordering::SeqCst);
        });
    if spawned.is_err() {
        let _ = child.kill();
        let _ = child.wait();
        return None;
    }
    Some(Events::Command(child, alive))
}

/// Whether a `swaymsg -t subscribe` window event can change the result;
/// title changes count only while titles are needed.
fn sway_event_relevant(line: &str, titles: bool) -> bool {
    let title = match serde_json::from_str::<serde_json::Value>(line) {
        Ok(event) => event.get("change").and_then(serde_json::Value::as_str) == Some("title"),
        // Pretty-printed output spreads an event over several lines.
        Err(_) => line.contains("\"change\": \"title\""),
    };
    titles || !title
}

/// Whether a Hyprland `socket2` line (`event>>data`) can change the result.
fn hyprland_event_relevant(line: &str, titles: bool) -> bool {
    match line.split(">>").next().unwrap_or("") {
        "activewindowv2" | "fullscreen" | "closewindow" => true,
        "windowtitlev2" => titles,
        _ => false,
    }
}

fn hyprland_events() -> Option<Events> {
    use std::os::unix::net::UnixStream;
    let signature = std::env::var("HYPRLAND_INSTANCE_SIGNATURE").ok()?;
    let path = dirs::runtime_dir()?
        .join("hypr")
        .join(&signature)
        .join(".socket2.sock");
    let stream = UnixStream::connect(&path)
        .inspect_err(|error| log::debug!("[active-window] Hyprland events: {error}"))
        .ok()?;
    // Bounded reads let the thread notice `stop`.
    stream.set_read_timeout(Some(EVENT_READ_TIMEOUT)).ok()?;
    let stop = Arc::new(AtomicBool::new(false));
    let alive = Arc::new(AtomicBool::new(true));
    let (thread_stop, thread_alive) = (stop.clone(), alive.clone());
    std::thread::Builder::new()
        .name("active-window-events".into())
        .spawn(move || {
            let mut reader = BufReader::new(stream);
            let mut line = String::new();
            while !thread_stop.load(Ordering::SeqCst) {
                match reader.read_line(&mut line) {
                    Ok(0) => break,
                    Ok(_) => {
                        if hyprland_event_relevant(&line, super::titles_needed()) {
                            super::wake();
                        }
                        line.clear();
                    }
                    Err(error)
                        if matches!(
                            error.kind(),
                            std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut
                        ) => {}
                    Err(_) => break,
                }
            }
            thread_alive.store(false, Ordering::SeqCst);
        })
        .ok()?;
    Some(Events::Socket { stop, alive })
}

fn x11_events() -> Option<Events> {
    let display = crate::platform::x11::Display::open()
        .inspect_err(|error| log::debug!("[active-window] X11 events: {error}"))
        .ok()?;
    let atom = display
        .subscribe_active_window()
        .inspect_err(|error| log::debug!("[active-window] X11 subscribe: {error}"))
        .ok()?;
    let stop = Arc::new(AtomicBool::new(false));
    let alive = Arc::new(AtomicBool::new(true));
    let (thread_stop, thread_alive) = (stop.clone(), alive.clone());
    std::thread::Builder::new()
        .name("active-window-events".into())
        .spawn(move || {
            while !thread_stop.load(Ordering::SeqCst) {
                match display.wait_active_window_event(atom, 1000) {
                    Ok(true) => super::wake(),
                    Ok(false) => {}
                    Err(_) => break,
                }
            }
            thread_alive.store(false, Ordering::SeqCst);
        })
        .ok()?;
    Some(Events::Socket { stop, alive })
}

fn detect_hyprland() -> Result<Option<ActiveWindow>, ()> {
    let output = run_cmd_with_timeout(
        Command::new("hyprctl").args(["activewindow", "-j"]),
        COMMAND_TIMEOUT_MS,
    )
    .ok_or(())?;
    if !output.status.success() {
        return Err(());
    }
    let stdout = String::from_utf8_lossy(&output.stdout);
    serde_json::from_str::<serde_json::Value>(&stdout).map_err(|_| ())?;
    Ok(parse_hyprctl_json(&stdout))
}

fn detect_kde_wayland() -> Result<Option<ActiveWindow>, ()> {
    let output = run_cmd_with_timeout(
        Command::new("kdotool").args(["kwinscript", "--inline", KDE_ACTIVE_WINDOW_SCRIPT]),
        COMMAND_TIMEOUT_MS,
    );
    let Some(output) = output else {
        if !KDOTOOL_WARN_ONCE.swap(true, Ordering::SeqCst) {
            log::debug!("[active-window] KDE Wayland active-window detection requires 'kdotool'");
        }
        return Err(());
    };
    if !output.status.success() {
        return Err(());
    }
    let value: serde_json::Value = serde_json::from_slice(&output.stdout).map_err(|_| ())?;
    Ok(window_from_json(&value, "title", "appId"))
}

fn detect_sway() -> Result<Option<ActiveWindow>, ()> {
    let output = run_cmd_with_timeout(
        Command::new("swaymsg").args(["-t", "get_tree", "-r"]),
        COMMAND_TIMEOUT_MS,
    )
    .ok_or(())?;
    if !output.status.success() {
        return Err(());
    }
    let tree: serde_json::Value = serde_json::from_slice(&output.stdout).map_err(|_| ())?;
    Ok(find_focused_window(&tree).map(|window| ActiveWindow {
        fullscreen: Some(find_focused_fullscreen(&tree, false)),
        ..window
    }))
}

/// Whether the focused Sway node, or a container holding it, is
/// fullscreen.
fn find_focused_fullscreen(node: &serde_json::Value, ancestor_fullscreen: bool) -> bool {
    let fullscreen = ancestor_fullscreen
        || node
            .get("fullscreen_mode")
            .and_then(serde_json::Value::as_u64)
            .is_some_and(|mode| mode > 0);
    if node.get("focused").and_then(serde_json::Value::as_bool) == Some(true) {
        return fullscreen;
    }
    ["nodes", "floating_nodes"].iter().any(|key| {
        node.get(key)
            .and_then(serde_json::Value::as_array)
            .is_some_and(|nodes| {
                nodes
                    .iter()
                    .any(|node| find_focused_fullscreen(node, fullscreen))
            })
    })
}

fn find_focused_window(node: &serde_json::Value) -> Option<ActiveWindow> {
    if node.get("focused").and_then(serde_json::Value::as_bool) == Some(true) {
        let title = node
            .get("name")
            .and_then(serde_json::Value::as_str)
            .unwrap_or_default()
            .to_string();
        let app_id = node
            .get("app_id")
            .and_then(serde_json::Value::as_str)
            .or_else(|| node.get("window_properties")?.get("class")?.as_str())
            .unwrap_or_default()
            .to_string();
        if !title.is_empty() || !app_id.is_empty() {
            return Some(ActiveWindow {
                title,
                app_id,
                process_name: process_name(node.get("pid").and_then(serde_json::Value::as_u64)),
                fullscreen: None,
            });
        }
    }
    ["nodes", "floating_nodes"].iter().find_map(|key| {
        node.get(key)?
            .as_array()?
            .iter()
            .find_map(find_focused_window)
    })
}

fn process_name(pid: Option<u64>) -> Option<String> {
    crate::gamemode::process::proc_display_name(pid.filter(|pid| *pid > 0)?)
}

/// KWin reports `fullscreen` as a boolean, Hyprland as a mode number
/// whose bit 2 is real fullscreen (1 is maximized).
fn fullscreen_from_json(value: &serde_json::Value) -> Option<bool> {
    match value.get("fullscreen")? {
        serde_json::Value::Bool(value) => Some(*value),
        serde_json::Value::Number(value) => value.as_u64().map(|value| value & 2 != 0),
        _ => None,
    }
}

pub(super) fn window_from_json(
    value: &serde_json::Value,
    title_key: &str,
    app_key: &str,
) -> Option<ActiveWindow> {
    let title = value
        .get(title_key)
        .and_then(serde_json::Value::as_str)
        .unwrap_or_default()
        .to_string();
    let app_id = value
        .get(app_key)
        .and_then(serde_json::Value::as_str)
        .unwrap_or_default()
        .to_string();
    if title.is_empty() && app_id.is_empty() {
        return None;
    }
    Some(ActiveWindow {
        title,
        app_id,
        process_name: process_name(value.get("pid").and_then(serde_json::Value::as_u64)),
        fullscreen: fullscreen_from_json(value),
    })
}

fn detect_x11(titles: bool) -> Result<Option<ActiveWindow>, ()> {
    let display = crate::platform::x11::Display::open().map_err(|_| ())?;
    let Some(window) = display.active_window_opt().map_err(|_| ())? else {
        return Ok(None);
    };
    x11_window(&display, window, titles, true)
}

/// One X11 window; `geometry` also checks whether a borderless window
/// covers a monitor.
fn x11_window(
    display: &crate::platform::x11::Display,
    window: u32,
    titles: bool,
    geometry: bool,
) -> Result<Option<ActiveWindow>, ()> {
    let title = if titles {
        display.window_title(window).unwrap_or_default()
    } else {
        String::new()
    };
    let app_id = display.wm_class(window).unwrap_or_default();
    let pid = display.window_pid(window).ok().flatten();
    let process_name = process_name(pid);
    if title.is_empty() && app_id.is_empty() && process_name.is_none() {
        return Ok(None);
    }
    let fullscreen = display.window_has_fullscreen_hint(window).unwrap_or(false)
        || (geometry && x11_covers_monitor(display, window));
    Ok(Some(ActiveWindow {
        title,
        app_id,
        process_name,
        fullscreen: Some(fullscreen),
    }))
}

/// Whether the window covers a whole monitor: many games use a borderless
/// window instead of real fullscreen. A decorated maximized window does
/// not, its client area is smaller.
fn x11_covers_monitor(display: &crate::platform::x11::Display, window: u32) -> bool {
    let Ok(Some(rect)) = display.window_rect(window) else {
        return false;
    };
    display
        .monitors()
        .iter()
        .any(|monitor| rect.covers(monitor))
}

/// Applications with open windows in this session.
pub(super) fn open_windows() -> Vec<OpenWindow> {
    let session = crate::platform::linux::detect();
    let windows = match (session.desktop, session.session_type) {
        (Desktop::Kde, SessionType::Wayland) => kwin::open_windows().unwrap_or_default(),
        (Desktop::Gnome, SessionType::Wayland) => crate::platform::gnome::windows()
            .unwrap_or_default()
            .iter()
            .filter_map(|value| window_from_json(value, "title", "appId"))
            .collect(),
        (Desktop::Hyprland, SessionType::Wayland) => json_command(&["hyprctl", "clients", "-j"])
            .and_then(|value| value.as_array().cloned())
            .unwrap_or_default()
            .iter()
            .filter_map(|client| window_from_json(client, "title", "class"))
            .collect(),
        (Desktop::Sway, SessionType::Wayland) => {
            let mut windows = Vec::new();
            if let Some(tree) = json_command(&["swaymsg", "-t", "get_tree", "-r"]) {
                collect_sway_windows(&tree, &mut windows);
            }
            windows
        }
        (_, SessionType::X11) => crate::platform::x11::Display::open()
            .map(|display| {
                display
                    .client_list()
                    .unwrap_or_default()
                    .into_iter()
                    .filter_map(|id| x11_window(&display, id, true, false).ok().flatten())
                    .collect()
            })
            .unwrap_or_default(),
        _ => Vec::new(),
    };
    windows
        .into_iter()
        .map(|window| OpenWindow {
            app_id: window.app_id,
            process_name: window.process_name,
            title: window.title,
        })
        .collect()
}

fn json_command(command: &[&str]) -> Option<serde_json::Value> {
    let output = run_cmd_with_timeout(
        Command::new(command[0]).args(&command[1..]),
        COMMAND_TIMEOUT_MS,
    )?;
    output
        .status
        .success()
        .then(|| serde_json::from_slice(&output.stdout).ok())
        .flatten()
}

/// Sway windows: leaves with a pid.
fn collect_sway_windows(node: &serde_json::Value, out: &mut Vec<ActiveWindow>) {
    if node
        .get("pid")
        .and_then(serde_json::Value::as_u64)
        .is_some_and(|pid| pid > 0)
    {
        let mut focused = node.clone();
        focused["focused"] = true.into();
        out.extend(find_focused_window(&focused));
    }
    for key in ["nodes", "floating_nodes"] {
        for child in node
            .get(key)
            .and_then(serde_json::Value::as_array)
            .into_iter()
            .flatten()
        {
            collect_sway_windows(child, out);
        }
    }
}

pub(crate) fn parse_hyprctl_json(stdout: &str) -> Option<ActiveWindow> {
    let value: serde_json::Value = serde_json::from_str(stdout).ok()?;
    window_from_json(&value, "title", "class")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sway_finds_native_and_xwayland_focused_windows() {
        let native = serde_json::json!({"nodes": [{"nodes": [{"focused": true, "name": "Game", "app_id": "game"}]}]});
        assert_eq!(find_focused_window(&native).unwrap().app_id, "game");
        let xwayland = serde_json::json!({"floating_nodes": [{"focused": true, "name": "Game", "app_id": null, "window_properties": {"class": "Game.exe"}}]});
        assert_eq!(find_focused_window(&xwayland).unwrap().app_id, "Game.exe");
        assert!(find_focused_window(&serde_json::json!({"focused": true, "name": null})).is_none());
    }

    #[test]
    fn sway_fullscreen_can_belong_to_a_focused_childs_parent() {
        let tree =
            serde_json::json!({"nodes": [{"fullscreen_mode": 1, "nodes": [{"focused": true}]}]});
        assert!(find_focused_fullscreen(&tree, false));
        let tree = serde_json::json!({"nodes": [{"fullscreen_mode": 1, "focused": false}, {"focused": true}]});
        assert!(!find_focused_fullscreen(&tree, false));
        let tree = serde_json::json!({"floating_nodes": [{"fullscreen_mode": 1, "focused": true}]});
        assert!(find_focused_fullscreen(&tree, false));
    }

    #[test]
    fn reads_kwin_and_hyprland_fullscreen() {
        let kde = serde_json::json!({"title": "Game", "appId": "steam_app_1", "fullscreen": true});
        assert_eq!(
            window_from_json(&kde, "title", "appId").unwrap().fullscreen,
            Some(true)
        );
        for (mode, fullscreen) in [(0, false), (1, false), (2, true), (3, true)] {
            let hyprland = format!(r#"{{"title":"Game","class":"game","fullscreen":{mode}}}"#);
            assert_eq!(
                parse_hyprctl_json(&hyprland).unwrap().fullscreen,
                Some(fullscreen)
            );
        }
        let unknown = serde_json::json!({"title": "Game", "appId": "game"});
        assert_eq!(
            window_from_json(&unknown, "title", "appId")
                .unwrap()
                .fullscreen,
            None
        );
    }

    #[test]
    fn hyprland_events_that_change_the_window() {
        assert!(hyprland_event_relevant("activewindowv2>>5612abcd\n", false));
        assert!(hyprland_event_relevant("fullscreen>>1\n", false));
        assert!(!hyprland_event_relevant(
            "windowtitlev2>>5612abcd,zsh\n",
            false
        ));
        assert!(hyprland_event_relevant(
            "windowtitlev2>>5612abcd,zsh\n",
            true
        ));
        assert!(!hyprland_event_relevant("workspace>>2\n", true));
    }

    #[test]
    fn sway_title_events_count_only_with_titles() {
        let title = r#"{"change":"title","container":{"name":"zsh"}}"#;
        assert!(!sway_event_relevant(title, false));
        assert!(sway_event_relevant(title, true));
        assert!(sway_event_relevant(r#"{"change":"focus"}"#, false));
        assert!(sway_event_relevant("not json", false));
        assert!(!sway_event_relevant(r#"  "change": "title","#, false));
    }

    #[test]
    fn kwin_reports_without_titles_or_window() {
        let report = serde_json::json!({"appId": "org.kde.kate", "pid": 0, "fullscreen": false});
        let window = window_from_json(&report, "title", "appId").unwrap();
        assert_eq!(
            (window.app_id.as_str(), window.title.as_str()),
            ("org.kde.kate", "")
        );
        assert_eq!(window.process_name, None);
        assert_eq!(window.fullscreen, Some(false));
        assert!(window_from_json(&serde_json::json!({}), "title", "appId").is_none());
    }

    #[test]
    fn sway_lists_every_window() {
        let tree = serde_json::json!({"nodes": [{"pid": 0, "nodes": [
            {"pid": 10, "name": "A", "app_id": "a"},
            {"pid": 11, "name": "B", "app_id": null, "window_properties": {"class": "B"}},
        ]}]});
        let mut windows = Vec::new();
        collect_sway_windows(&tree, &mut windows);
        let ids: Vec<_> = windows
            .iter()
            .map(|window| window.app_id.as_str())
            .collect();
        assert_eq!(ids, ["a", "B"]);
    }

    #[test]
    fn parses_hyprctl_json_basic() {
        let s =
            r#"{"address":"0x1","title":"My Doc - Editor","class":"editor","fullscreen":false}"#;
        let aw = parse_hyprctl_json(s).unwrap();
        assert_eq!(aw.title, "My Doc - Editor");
        assert_eq!(aw.app_id, "editor");
    }

    #[test]
    fn parses_hyprctl_json_missing_fields_returns_none() {
        assert!(parse_hyprctl_json("{}").is_none());
    }

    #[test]
    fn parses_hyprctl_json_escaped_unicode() {
        let s = r#"{"title":"\u0422\u0435\u0441\u0442","class":"kitty"}"#;
        let aw = parse_hyprctl_json(s).unwrap();
        assert_eq!(aw.title, "Тест");
        assert_eq!(aw.app_id, "kitty");
    }
}
