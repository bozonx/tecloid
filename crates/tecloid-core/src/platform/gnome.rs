//! Narrow GNOME Shell extension API, served by the authenticated Shell bus owner.

use std::sync::{Arc, Mutex, OnceLock};
use std::time::Duration;

use serde::Deserialize;
use serde_json::Value;
use zbus::blocking::{Connection, Proxy};

/// Reply timeout of GNOME Shell calls.
const METHOD_TIMEOUT: Duration = Duration::from_millis(750);

pub(crate) const SERVICE: &str = "org.gnome.Shell";
pub(crate) const PATH: &str = "/dev/bozonx/Tecloid/Gnome";
pub(crate) const INTERFACE: &str = "dev.bozonx.Tecloid.Gnome";
/// Activation tries while the window is not mapped yet, and their pause.
const ACTIVATION_ATTEMPTS: u32 = 5;
const ACTIVATION_RETRY: Duration = Duration::from_millis(100);

#[derive(Deserialize)]
pub(crate) struct Snapshot {
    version: u32,
    pub window: Option<Value>,
    #[serde(rename = "externalWindow")]
    pub external_window: Option<Value>,
    pub layouts: Vec<InputSource>,
    pub current: Option<u32>,
    #[serde(rename = "textKeymap")]
    pub text_keymap: Option<TextKeymap>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub(crate) struct TextKeymap {
    pub layouts: String,
    pub variants: String,
    pub options: String,
    pub model: String,
    pub group: u32,
}

#[derive(Deserialize)]
pub(crate) struct InputSource {
    pub short: String,
    pub variant: String,
    pub display: String,
    pub long: String,
    pub index: u32,
}

static BUS: Mutex<Option<Connection>> = Mutex::new(None);

fn connection() -> Result<Connection, String> {
    let mut slot = BUS.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(bus) = slot.as_ref() {
        return Ok(bus.clone());
    }
    let bus = zbus::blocking::connection::Builder::session()
        .and_then(|builder| builder.method_timeout(METHOD_TIMEOUT).build())
        .map_err(|error| format!("GNOME session bus: {error}"))?;
    *slot = Some(bus.clone());
    Ok(bus)
}

fn reset_if_transport(error: &zbus::Error) {
    if !matches!(error, zbus::Error::MethodError(..)) {
        *BUS.lock().unwrap_or_else(|e| e.into_inner()) = None;
    }
}

pub(crate) fn proxy() -> Result<Proxy<'static>, String> {
    let conn = connection()?;
    Proxy::new_owned(conn, SERVICE, PATH, INTERFACE)
        .map_err(|error| format!("GNOME bridge: {error}"))
}

pub fn uses_shell_hints() -> bool {
    let session = super::linux::detect();
    matches!(session.desktop, super::linux::Desktop::Gnome)
        && matches!(session.session_type, super::linux::SessionType::Wayland)
}

pub fn enqueue_layer_hint(json: String) -> Result<(), String> {
    static QUEUE: OnceLock<Arc<super::osd_queue::Queue>> = OnceLock::new();
    QUEUE.get_or_init(Arc::default).submit(json, |json| {
        let columns = crate::config::layer_grid::LEFT_COLUMNS as u32;
        proxy()?
            .call("ShowLayerHint", &(json, columns))
            .map_err(|error| format!("GNOME ShowLayerHint: {error}"))
    })
}

pub(crate) fn show_osd(text: &str) -> Result<(), String> {
    proxy()?
        .call("ShowOsd", &(text,))
        .map_err(|error| format!("GNOME ShowOsd: {error}"))
}

pub(crate) fn supports_commit_text() -> bool {
    introspect_contains("name=\"CommitText\"")
}

pub(crate) fn supports_clipboard_changed() -> bool {
    introspect_contains("name=\"ClipboardChanged\"")
}

fn introspect_contains(needle: &str) -> bool {
    let Ok(conn) = connection() else { return false };
    let Ok(proxy) = Proxy::new(&conn, SERVICE, PATH, "org.freedesktop.DBus.Introspectable") else {
        return false;
    };
    match proxy.call::<_, _, String>("Introspect", &()) {
        Ok(xml) => xml.contains(needle),
        Err(error) => {
            reset_if_transport(&error);
            false
        }
    }
}

pub(crate) fn commit_text(text: &str, window: &str) -> Result<(), crate::events::TextInputFailure> {
    use crate::events::TextInputFailure as Failure;
    proxy()
        .map_err(Failure::BackendUnavailable)?
        .call("CommitText", &(text, window))
        .map_err(|error| match &error {
            zbus::Error::MethodError(name, _, _)
                if name.as_str() == "dev.bozonx.Tecloid.Gnome.DestinationChanged" =>
            {
                Failure::DestinationChanged
            }
            zbus::Error::MethodError(name, _, _)
                if name.as_str() == "dev.bozonx.Tecloid.Gnome.NoInputContext" =>
            {
                Failure::NoInputContext
            }
            _ => Failure::BackendUnavailable(format!("GNOME CommitText: {error}")),
        })
}

pub(crate) fn snapshot(titles: bool) -> Result<Snapshot, String> {
    let json: String = proxy()?.call("Snapshot", &(titles,)).map_err(|error| {
        format!(
            "Enable the {} GNOME extension: {error}",
            crate::storage::APP_NAME
        )
    })?;
    parse_snapshot(&json)
}

fn parse_snapshot(json: &str) -> Result<Snapshot, String> {
    let snapshot: Snapshot = serde_json::from_str(json)
        .map_err(|error| format!("Invalid GNOME bridge snapshot: {error}"))?;
    if snapshot.version != 1 {
        return Err("Unsupported GNOME bridge version".into());
    }
    Ok(snapshot)
}

pub(crate) fn windows() -> Result<Vec<Value>, String> {
    let json: String = proxy()?
        .call("Windows", &())
        .map_err(|error| format!("GNOME window list: {error}"))?;
    serde_json::from_str(&json).map_err(|error| format!("Invalid GNOME windows: {error}"))
}

pub(crate) fn action(name: &str) -> Result<(), String> {
    proxy()?.call("Action", &(name,)).map_err(|error| {
        reset_if_transport(&error);
        format!("GNOME action {name}: {error}")
    })
}

pub(super) fn reveal_window_on_current_workspace(title: &str) -> Result<bool, String> {
    proxy()?
        .call("MoveToCurrentWorkspace", &(title,))
        .map_err(|error| format!("GNOME reveal window: {error}"))
}

/// Request focus for one of this process's own GNOME windows, identified by title.
/// The Shell checks the authenticated caller PID; mapping retries stay off the UI thread.
pub fn request_window_activation(title: String) -> Result<(), String> {
    std::thread::Builder::new()
        .name("gnome-activation".into())
        .spawn(move || {
            let proxy = match proxy() {
                Ok(proxy) => proxy,
                Err(error) => {
                    log::warn!("[gnome] activation: {error}");
                    return;
                }
            };
            let not_mapped = format!("{INTERFACE}.NotMapped");
            for attempt in 1..=ACTIVATION_ATTEMPTS {
                match proxy.call::<_, _, ()>("Activate", &(title.as_str(),)) {
                    Ok(()) => return,
                    Err(zbus::Error::MethodError(name, _, _))
                        if name.as_str() == not_mapped && attempt < ACTIVATION_ATTEMPTS =>
                    {
                        std::thread::sleep(ACTIVATION_RETRY);
                    }
                    Err(error) => {
                        log::warn!("[gnome] activation: {error}");
                        return;
                    }
                }
            }
        })
        .map(|_| ())
        .map_err(|error| error.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_focus_and_source_are_explicit() {
        let snapshot =
            parse_snapshot(r#"{"version":1,"window":null,"layouts":[],"current":null}"#).unwrap();
        assert!(snapshot.window.is_none());
        assert!(snapshot.current.is_none());
        assert!(snapshot.text_keymap.is_none());
        assert!(
            parse_snapshot(r#"{"version":2,"window":null,"layouts":[],"current":null}"#).is_err()
        );
        assert!(parse_snapshot(r#"{"version":1}"#).is_err());
    }

    #[test]
    fn snapshot_reads_the_optional_active_xkb_group() {
        let snapshot = parse_snapshot(
            r#"{"version":1,"layouts":[],"current":1,"textKeymap":{
                "layouts":"us,ru","variants":"dvorak,","options":"caps:shiftlock",
                "model":"pc105","group":1}}"#,
        )
        .unwrap();
        let keymap = snapshot.text_keymap.unwrap();
        assert_eq!(keymap.group, 1);
        assert_eq!(keymap.variants, "dvorak,");
        assert_eq!(keymap.options, "caps:shiftlock");
    }
}
