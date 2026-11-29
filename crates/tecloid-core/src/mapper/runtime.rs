//! Mapper lifecycle shared by all platforms: start, stop, reconfigure and
//! status over the platform backend.

#[cfg(target_os = "linux")]
use super::linux;
#[cfg(any(target_os = "linux", target_os = "windows"))]
use super::validation;
#[cfg(target_os = "windows")]
use super::windows;
use super::{InputDevice, config};
#[cfg(target_os = "linux")]
use crate::text_input::portal;
use serde::Serialize;
use std::sync::{
    Arc, Mutex, MutexGuard,
    atomic::{AtomicBool, Ordering},
};

#[derive(Debug, Clone, Serialize, Default)]
pub struct MapperStatus {
    #[serde(skip)]
    pub phase: MapperPhase,
    pub running: bool,
    pub waiting_for_device: bool,
    pub device_path: Option<String>,
    pub mouse_device_path: Option<String>,
    /// Live UI diagnostics; kept out of the CLI status wire format.
    #[serde(skip)]
    pub mouse_status: super::mouse::MouseStatus,
    pub last_error: Option<String>,
}

/// Whether this OS has a mapper backend.
pub const SUPPORTED: bool = cfg!(any(target_os = "linux", target_os = "windows"));

/// Global mapper handle. `None` when stopped.
static STATE: Mutex<MapperRuntime<OsBackend>> = Mutex::new(MapperRuntime::new(OsBackend::new()));

trait BackendHandle: Send {
    fn stop(self: Box<Self>);
    fn update_config(&self, cfg: config::MapperConfig) -> Result<(), String>;
    fn execute_action(&self, action: String) -> Result<(), String>;
    fn popup_focused(&self) -> Result<(), String>;
    fn waiting_for_device(&self) -> bool {
        false
    }
    fn mouse_status(&self) -> super::mouse::MouseStatus {
        super::mouse::MouseStatus::NotSelected
    }
    fn last_error(&self) -> Option<String>;
    fn reap_if_finished(&mut self) -> bool;
}

trait MapperBackend: Send + Sync + 'static {
    fn list_input_devices(&self) -> Result<Vec<InputDevice>, String>;
    fn spawn(
        &self,
        device_path: String,
        mouse_path: Option<String>,
        cfg: config::MapperConfig,
        stop: Arc<AtomicBool>,
    ) -> Result<Box<dyn BackendHandle>, String>;
}

/// Device-worker lifecycle; startup and teardown reserve the mapper slot.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum MapperPhase {
    #[default]
    Stopped,
    Starting,
    Running,
    Stopping,
}

struct MapperDetails {
    device_path: Option<String>,
    mouse_device_path: Option<String>,
    last_error: Option<String>,
}

struct MapperRuntime<B> {
    backend: B,
    handle: Option<Box<dyn BackendHandle>>,
    details: MapperDetails,
    current_config: Option<config::MapperConfig>,
    /// Reserves the mapper while starting or joining outside the state lock.
    lifecycle: MapperPhase,
    start_stop: Option<Arc<AtomicBool>>,
}

impl<B> MapperRuntime<B> {
    const fn new(backend: B) -> Self {
        Self {
            backend,
            handle: None,
            details: MapperDetails {
                device_path: None,
                mouse_device_path: None,
                last_error: None,
            },
            current_config: None,
            lifecycle: MapperPhase::Stopped,
            start_stop: None,
        }
    }
}

impl<B: MapperBackend> MapperRuntime<B> {
    fn list_input_devices(&self) -> Result<Vec<InputDevice>, String> {
        self.backend.list_input_devices()
    }

    /// Reserve the "starting" slot. Must be paired with `finish_start`.
    /// Mark a start as in progress and return its cancellation flag.
    fn begin_start(&mut self) -> Result<Arc<AtomicBool>, String> {
        if let Some(handle) = self.handle.as_mut()
            && handle.reap_if_finished()
        {
            self.handle = None;
            self.lifecycle = MapperPhase::Stopped;
            self.current_config = None;
        }
        if self.lifecycle != MapperPhase::Stopped {
            return Err("mapper already running".into());
        }
        self.details.last_error = None;
        self.lifecycle = MapperPhase::Starting;
        let stop = Arc::new(AtomicBool::new(false));
        self.start_stop = Some(stop.clone());
        Ok(stop)
    }

    /// Commit (or roll back) a spawn attempt made outside the lock.
    fn finish_start(
        &mut self,
        result: Result<Box<dyn BackendHandle>, String>,
        device_path: &str,
        mouse_path: Option<&str>,
    ) -> Result<Option<Box<dyn BackendHandle>>, String> {
        self.lifecycle = MapperPhase::Stopped;
        let cancelled = self
            .start_stop
            .take()
            .is_some_and(|stop| stop.load(Ordering::SeqCst));
        if cancelled {
            if result.is_ok() {
                self.lifecycle = MapperPhase::Stopping;
            }
            return result
                .map(Some)
                .map_err(|_| "mapper start cancelled".into());
        }
        let handle = result.inspect_err(|error| self.details.last_error = Some(error.clone()))?;
        self.handle = Some(handle);
        self.lifecycle = MapperPhase::Running;
        self.details = MapperDetails {
            device_path: (!device_path.is_empty()).then(|| device_path.to_owned()),
            mouse_device_path: mouse_path.map(|s| s.to_string()),
            last_error: None,
        };
        Ok(None)
    }

    #[cfg(test)]
    fn start(
        &mut self,
        device_path: &str,
        mouse_path: Option<&str>,
        cfg: config::MapperConfig,
    ) -> Result<(), String> {
        let stop = self.begin_start()?;
        let result = self.backend.spawn(
            device_path.to_string(),
            mouse_path.map(|s| s.to_string()),
            cfg,
            stop,
        );
        if let Some(handle) = self.finish_start(result, device_path, mouse_path)? {
            handle.stop();
            self.finish_stop();
            return Err("mapper start cancelled".into());
        }
        Ok(())
    }

    /// Detach the running handle so the caller can join it without
    /// holding the state lock.
    fn take_handle(&mut self) -> Result<Box<dyn BackendHandle>, String> {
        match self.handle.take() {
            Some(handle) => {
                self.current_config = None;
                self.lifecycle = MapperPhase::Stopping;
                Ok(handle)
            }
            None => Err("mapper is not running".into()),
        }
    }

    #[cfg(test)]
    fn stop(&mut self) -> Result<(), String> {
        let handle = self.take_handle()?;
        handle.stop();
        self.finish_stop();
        Ok(())
    }

    fn finish_stop(&mut self) {
        self.details.last_error = None;
        self.lifecycle = MapperPhase::Stopped;
    }

    fn update_config(&mut self, cfg: config::MapperConfig) -> Result<(), String> {
        let Some(handle) = self.handle.as_mut() else {
            return Err("mapper is not running".into());
        };
        if handle.reap_if_finished() {
            self.handle = None;
            self.lifecycle = MapperPhase::Stopped;
            self.current_config = None;
            return Err("mapper is not running".into());
        }
        handle.update_config(cfg)
    }

    fn execute_action(&mut self, action: String) -> Result<(), String> {
        let Some(handle) = self.handle.as_mut() else {
            return Err("mapper is not running".into());
        };
        if handle.reap_if_finished() {
            self.handle = None;
            self.lifecycle = MapperPhase::Stopped;
            self.current_config = None;
            return Err("mapper is not running".into());
        }
        handle.execute_action(action)
    }

    fn popup_focused(&self) -> Result<(), String> {
        self.handle
            .as_ref()
            .map_or(Ok(()), |handle| handle.popup_focused())
    }

    fn status(&mut self) -> MapperStatus {
        if let Some(handle) = self.handle.as_mut() {
            let err = handle.last_error();
            let finished = handle.reap_if_finished();
            if let Some(err) = err {
                self.details.last_error = Some(err);
            }
            if finished {
                self.handle = None;
                self.lifecycle = MapperPhase::Stopped;
                self.current_config = None;
            }
        }
        MapperStatus {
            phase: self.lifecycle,
            running: self.lifecycle == MapperPhase::Running,
            waiting_for_device: self
                .handle
                .as_ref()
                .is_some_and(|handle| handle.waiting_for_device()),
            device_path: self.details.device_path.clone(),
            mouse_device_path: self.details.mouse_device_path.clone(),
            mouse_status: self
                .handle
                .as_ref()
                .map_or(super::mouse::MouseStatus::NotSelected, |handle| {
                    handle.mouse_status()
                }),
            last_error: self.details.last_error.clone(),
        }
    }
}

#[cfg(target_os = "linux")]
impl BackendHandle for linux::Handle {
    fn mouse_status(&self) -> super::mouse::MouseStatus {
        self.mouse_status()
    }
    fn waiting_for_device(&self) -> bool {
        self.waiting_for_device()
    }
    fn stop(self: Box<Self>) {
        (*self).stop();
    }

    fn update_config(&self, cfg: config::MapperConfig) -> Result<(), String> {
        self.update_config(cfg)
    }

    fn execute_action(&self, action: String) -> Result<(), String> {
        self.execute_action(action)
    }

    fn popup_focused(&self) -> Result<(), String> {
        self.popup_focused()
    }

    fn last_error(&self) -> Option<String> {
        self.last_error()
    }

    fn reap_if_finished(&mut self) -> bool {
        self.reap_if_finished()
    }
}

#[cfg(target_os = "linux")]
struct LinuxBackend;

#[cfg(target_os = "linux")]
impl LinuxBackend {
    const fn new() -> Self {
        Self
    }
}

#[cfg(target_os = "linux")]
impl MapperBackend for LinuxBackend {
    fn list_input_devices(&self) -> Result<Vec<InputDevice>, String> {
        linux::list_input_devices()
    }

    fn spawn(
        &self,
        device_path: String,
        mouse_path: Option<String>,
        cfg: config::MapperConfig,
        stop: Arc<AtomicBool>,
    ) -> Result<Box<dyn BackendHandle>, String> {
        linux::spawn(device_path, mouse_path, cfg, stop)
            .map(|handle| Box::new(handle) as Box<dyn BackendHandle>)
    }
}

#[cfg(target_os = "windows")]
impl BackendHandle for windows::Handle {
    fn stop(self: Box<Self>) {
        (*self).stop();
    }

    fn mouse_status(&self) -> super::mouse::MouseStatus {
        self.mouse_status()
    }

    fn update_config(&self, cfg: config::MapperConfig) -> Result<(), String> {
        self.update_config(cfg)
    }

    fn execute_action(&self, action: String) -> Result<(), String> {
        self.execute_action(action)
    }

    fn popup_focused(&self) -> Result<(), String> {
        self.popup_focused()
    }

    fn last_error(&self) -> Option<String> {
        self.last_error()
    }

    fn reap_if_finished(&mut self) -> bool {
        self.reap_if_finished()
    }
}

#[cfg(target_os = "windows")]
struct WindowsBackend;

#[cfg(target_os = "windows")]
impl WindowsBackend {
    const fn new() -> Self {
        Self
    }
}

#[cfg(target_os = "windows")]
impl MapperBackend for WindowsBackend {
    fn list_input_devices(&self) -> Result<Vec<InputDevice>, String> {
        windows::list_input_devices()
    }

    fn spawn(
        &self,
        device_path: String,
        mouse_path: Option<String>,
        cfg: config::MapperConfig,
        stop: Arc<AtomicBool>,
    ) -> Result<Box<dyn BackendHandle>, String> {
        windows::spawn(device_path, mouse_path, cfg, stop)
            .map(|handle| Box::new(handle) as Box<dyn BackendHandle>)
    }
}

#[cfg(not(any(target_os = "linux", target_os = "windows")))]
struct UnsupportedBackend;

#[cfg(not(any(target_os = "linux", target_os = "windows")))]
impl UnsupportedBackend {
    const fn new() -> Self {
        Self
    }
}

#[cfg(not(any(target_os = "linux", target_os = "windows")))]
impl MapperBackend for UnsupportedBackend {
    fn list_input_devices(&self) -> Result<Vec<InputDevice>, String> {
        Err(unsupported_os_msg("listing input devices"))
    }

    fn spawn(
        &self,
        _device_path: String,
        _mouse_path: Option<String>,
        _cfg: config::MapperConfig,
        _stop: Arc<AtomicBool>,
    ) -> Result<Box<dyn BackendHandle>, String> {
        Err(unsupported_os_msg("starting mapper"))
    }
}

#[cfg(target_os = "linux")]
type OsBackend = LinuxBackend;

#[cfg(target_os = "windows")]
type OsBackend = WindowsBackend;

#[cfg(not(any(target_os = "linux", target_os = "windows")))]
type OsBackend = UnsupportedBackend;

fn lock_state() -> MutexGuard<'static, MapperRuntime<OsBackend>> {
    STATE.lock().unwrap_or_else(|e| {
        log::debug!("[mapper] STATE mutex poisoned, recovering");
        e.into_inner()
    })
}

pub fn list_input_devices() -> Result<Vec<InputDevice>, String> {
    lock_state().list_input_devices()
}

/// Input devices together with those that exist but could not be opened.
pub fn discover_input_devices() -> Result<super::devices::DeviceDiscovery, String> {
    #[cfg(target_os = "linux")]
    {
        linux::discover_input_devices()
    }
    #[cfg(not(target_os = "linux"))]
    {
        list_input_devices().map(|devices| super::devices::DeviceDiscovery {
            devices,
            unavailable: Vec::new(),
        })
    }
}

#[cfg(not(any(target_os = "linux", target_os = "windows")))]
fn unsupported_os_msg(op: &str) -> String {
    #[cfg(target_os = "macos")]
    {
        format!(
            "{op}: macOS backend not implemented yet (planned: CGEventTap + CGEventPost, requires Accessibility permission)"
        )
    }
    #[cfg(not(target_os = "macos"))]
    {
        format!("{op} is not supported on this operating system")
    }
}

/// Start the mapper. On Linux an empty keyboard path selects mouse-only mode.
pub fn start(
    device_path: &str,
    mouse_path: Option<&str>,
    cfg: config::MapperConfig,
) -> Result<(), String> {
    start_inner(device_path, mouse_path, cfg, |cfg, stop| {
        OsBackend::new().spawn(
            device_path.to_owned(),
            mouse_path.map(str::to_owned),
            cfg,
            stop,
        )
    })
}

/// Start with each saved node on Linux. Windows uses the session-wide ids.
pub fn start_selected(
    keyboards: &[String],
    mice: &[String],
    cfg: config::MapperConfig,
) -> Result<(), String> {
    let keyboard = keyboards.first().map_or("", String::as_str);
    let mouse = mice.first().map(String::as_str);
    #[cfg(target_os = "linux")]
    {
        use crate::config::model::DeviceRole;
        let selection = keyboards
            .iter()
            .cloned()
            .map(|path| (path, DeviceRole::Keyboard))
            .chain(mice.iter().cloned().map(|path| (path, DeviceRole::Mouse)))
            .collect();
        start_inner(keyboard, mouse, cfg, |cfg, stop| {
            linux::spawn_devices(
                keyboard.to_owned(),
                mouse.map(str::to_owned),
                Some(selection),
                cfg,
                stop,
            )
            .map(|handle| Box::new(handle) as Box<dyn BackendHandle>)
        })
    }
    #[cfg(not(target_os = "linux"))]
    start(keyboard, mouse, cfg)
}

fn start_inner(
    device_path: &str,
    mouse_path: Option<&str>,
    cfg: config::MapperConfig,
    spawn: impl FnOnce(config::MapperConfig, Arc<AtomicBool>) -> Result<Box<dyn BackendHandle>, String>,
) -> Result<(), String> {
    #[cfg(target_os = "linux")]
    if device_path.is_empty() && mouse_path.is_none_or(str::is_empty) {
        return Err("select an input device".into());
    }
    #[cfg(any(target_os = "linux", target_os = "windows"))]
    validation::validate_config(&cfg)?;
    // Spawn outside the state lock: waiting for the worker to grab the
    // device and report readiness can take seconds and must not block
    // concurrent status()/stop() calls from the shell.
    let stop = {
        let mut state = lock_state();
        let stop = state.begin_start()?;
        crate::events::bus().discard_app_actions();
        stop
    };
    let result = spawn(cfg.clone(), stop);
    let mut state = lock_state();
    if let Some(handle) = state.finish_start(result, device_path, mouse_path)? {
        drop(state);
        handle.stop();
        lock_state().finish_stop();
        return Err("mapper start cancelled".into());
    }
    state.current_config = Some(cfg);
    Ok(())
}

pub fn stop() -> Result<(), String> {
    crate::events::bus().discard_app_actions();
    // Join the worker thread outside the state lock so status polling
    // does not freeze while the mapper shuts down.
    let handle = {
        let mut state = lock_state();
        if let Some(stop) = &state.start_stop {
            stop.store(true, Ordering::SeqCst);
            return Ok(());
        }
        state.take_handle()?
    };
    handle.stop();
    crate::events::bus().discard_app_actions();
    lock_state().finish_stop();
    Ok(())
}

pub fn update_config(cfg: config::MapperConfig) -> Result<(), String> {
    #[cfg(any(target_os = "linux", target_os = "windows"))]
    validation::validate_config(&cfg)?;
    let mut state = lock_state();
    state.update_config(cfg.clone())?;
    state.current_config = Some(cfg);
    Ok(())
}

/// Push a saved config to the mapper when it is running; no-op otherwise.
pub fn update_config_if_running(cfg: config::MapperConfig) -> Result<(), String> {
    let mut state = lock_state();
    if !state.status().running {
        return Ok(());
    }
    #[cfg(any(target_os = "linux", target_os = "windows"))]
    validation::validate_config(&cfg)?;
    state.update_config(cfg.clone())?;
    state.current_config = Some(cfg);
    Ok(())
}

pub fn current_config() -> Option<config::MapperConfig> {
    let mut state = lock_state();
    state
        .status()
        .running
        .then(|| state.current_config.clone())
        .flatten()
}

pub fn execute_action(action: String) -> Result<(), String> {
    lock_state().execute_action(action)
}

/// A popup opened by a mapper action took the keyboard focus. The mapper
/// holds the keys typed after that action until this call (or a timeout),
/// so they reach the popup instead of the window below it.
pub fn popup_focused() -> Result<(), String> {
    lock_state().popup_focused()
}

/// Forget a failure tied to the old device selection while stopped.
pub fn clear_stopped_error() {
    let mut state = lock_state();
    if state.lifecycle == MapperPhase::Stopped {
        state.details.last_error = None;
    }
}

pub fn status() -> MapperStatus {
    lock_state().status()
}

/// Tell the portal singleton where to read/write the saved
/// `restore_token`. Should be called once at app startup, before any
/// literal-injection request.
#[cfg(target_os = "linux")]
pub fn set_portal_token_dir(dir: std::path::PathBuf) {
    portal::set_token_dir(dir);
}

#[cfg(not(target_os = "linux"))]
pub fn set_portal_token_dir(_dir: std::path::PathBuf) {}

#[cfg(test)]
mod tests {
    use super::{BackendHandle, InputDevice, MapperBackend, MapperPhase, MapperRuntime};
    use crate::mapper::config::{MapperConfig, Settings};
    use std::collections::VecDeque;
    use std::sync::{Arc, Mutex};

    struct FakeHandle {
        stop_called: Arc<Mutex<bool>>,
        finished: bool,
        last_error: Option<String>,
        update_configs: Arc<Mutex<Vec<MapperConfig>>>,
        executed_actions: Arc<Mutex<Vec<String>>>,
    }

    impl BackendHandle for FakeHandle {
        fn stop(self: Box<Self>) {
            if let Ok(mut slot) = self.stop_called.lock() {
                *slot = true;
            }
        }

        fn update_config(&self, cfg: MapperConfig) -> Result<(), String> {
            if let Ok(mut slot) = self.update_configs.lock() {
                slot.push(cfg);
            }
            Ok(())
        }

        fn execute_action(&self, action: String) -> Result<(), String> {
            if let Ok(mut slot) = self.executed_actions.lock() {
                slot.push(action);
            }
            Ok(())
        }

        fn popup_focused(&self) -> Result<(), String> {
            Ok(())
        }

        fn last_error(&self) -> Option<String> {
            self.last_error.clone()
        }

        fn reap_if_finished(&mut self) -> bool {
            self.finished
        }
    }

    type HandleQueue = Arc<Mutex<VecDeque<Result<Box<dyn BackendHandle>, String>>>>;

    struct FakeBackend {
        devices: Vec<InputDevice>,
        next_handles: HandleQueue,
    }

    impl FakeBackend {
        fn new(
            devices: Vec<InputDevice>,
            next_handles: Vec<Result<Box<dyn BackendHandle>, String>>,
        ) -> Self {
            Self {
                devices,
                next_handles: Arc::new(Mutex::new(next_handles.into())),
            }
        }
    }

    impl MapperBackend for FakeBackend {
        fn list_input_devices(&self) -> Result<Vec<InputDevice>, String> {
            Ok(self.devices.clone())
        }

        fn spawn(
            &self,
            _device_path: String,
            _mouse_path: Option<String>,
            _cfg: MapperConfig,
            _stop: std::sync::Arc<std::sync::atomic::AtomicBool>,
        ) -> Result<Box<dyn BackendHandle>, String> {
            self.next_handles
                .lock()
                .expect("lock handles")
                .pop_front()
                .unwrap_or_else(|| Err("no fake handle".into()))
        }
    }

    fn empty_cfg() -> MapperConfig {
        MapperConfig {
            rules: Vec::new(),
            layer_keymaps: Default::default(),
            macros: Vec::new(),
            commands: Vec::new(),
            settings: Settings::default(),
        }
    }

    #[test]
    fn status_projects_lifecycle_and_preserves_start_failure_until_retry() {
        let mut runtime = MapperRuntime::new(FakeBackend::new(Vec::new(), Vec::new()));
        assert_eq!(runtime.status().phase, MapperPhase::Stopped);
        runtime.begin_start().unwrap();
        let starting = runtime.status();
        assert_eq!(starting.phase, MapperPhase::Starting);
        assert!(!starting.running);
        assert!(
            runtime
                .finish_start(Err("device unavailable".into()), "keyboard", None)
                .is_err()
        );
        let failed = runtime.status();
        assert_eq!(failed.phase, MapperPhase::Stopped);
        assert_eq!(failed.last_error.as_deref(), Some("device unavailable"));
        assert!(!failed.running);
        assert!(
            serde_json::to_value(&failed)
                .unwrap()
                .get("phase")
                .is_none()
        );
        runtime.begin_start().unwrap();
        let retrying = runtime.status();
        assert_eq!(retrying.phase, MapperPhase::Starting);
        assert!(retrying.last_error.is_none());
    }

    #[test]
    fn runtime_updates_status_from_finished_handle() {
        let runtime_backend = FakeBackend::new(
            Vec::new(),
            vec![Ok(Box::new(FakeHandle {
                stop_called: Arc::new(Mutex::new(false)),
                finished: true,
                last_error: Some("boom".into()),
                update_configs: Arc::new(Mutex::new(Vec::new())),
                executed_actions: Arc::new(Mutex::new(Vec::new())),
            }))],
        );
        let mut runtime = MapperRuntime::new(runtime_backend);

        runtime
            .start("/dev/input/event1", None, empty_cfg())
            .expect("start");
        runtime.current_config = Some(empty_cfg());
        let status = runtime.status();

        assert!(runtime.current_config.is_none());
        assert!(!status.running);
        assert_eq!(status.device_path.as_deref(), Some("/dev/input/event1"));
        assert_eq!(status.last_error.as_deref(), Some("boom"));
    }

    #[test]
    fn runtime_stop_calls_handle_stop() {
        let stop_called = Arc::new(Mutex::new(false));
        let runtime_backend = FakeBackend::new(
            Vec::new(),
            vec![Ok(Box::new(FakeHandle {
                stop_called: stop_called.clone(),
                finished: false,
                last_error: None,
                update_configs: Arc::new(Mutex::new(Vec::new())),
                executed_actions: Arc::new(Mutex::new(Vec::new())),
            }))],
        );
        let mut runtime = MapperRuntime::new(runtime_backend);

        runtime
            .start("/dev/input/event2", None, empty_cfg())
            .expect("start");
        runtime.current_config = Some(empty_cfg());
        runtime.stop().expect("stop");
        assert!(runtime.current_config.is_none());

        assert!(*stop_called.lock().expect("lock stop flag"));
        assert!(!runtime.status().running);
    }

    #[test]
    fn stopping_reserves_the_slot_until_the_worker_is_joined() {
        let backend = FakeBackend::new(Vec::new(), Vec::new());
        let mut runtime = MapperRuntime::new(backend);
        runtime.handle = Some(Box::new(FakeHandle {
            stop_called: Arc::new(Mutex::new(false)),
            finished: false,
            last_error: None,
            update_configs: Arc::new(Mutex::new(Vec::new())),
            executed_actions: Arc::new(Mutex::new(Vec::new())),
        }));
        runtime.lifecycle = MapperPhase::Running;
        let handle = runtime.take_handle().unwrap();
        assert!(!runtime.status().running);
        assert!(runtime.begin_start().is_err());
        handle.stop();
        runtime.finish_stop();
        assert!(runtime.begin_start().is_ok());
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn macos_reports_the_missing_mapper_and_stays_stopped() {
        let mut runtime = MapperRuntime::new(super::UnsupportedBackend);
        assert!(runtime.list_input_devices().unwrap_err().contains("macOS"));
        assert!(
            runtime
                .start("/dev/keyboard", None, empty_cfg())
                .unwrap_err()
                .contains("macOS")
        );
        let status = runtime.status();
        assert_eq!(status.phase, MapperPhase::Stopped);
        assert!(!status.running);
        assert!(status.last_error.unwrap().contains("macOS"));
    }

    #[test]
    fn runtime_lists_devices_via_backend() {
        let runtime = MapperRuntime::new(FakeBackend::new(
            vec![InputDevice {
                path: "/dev/input/event3".into(),
                name: "Test Keyboard".into(),
                is_keyboard: true,
                is_mouse: false,
                is_virtual: false,
                keyboard_issue: None,
                mouse_issue: Some(crate::mapper::devices::RoleIssue::NotPointer),
                access_denied: false,
                ..Default::default()
            }],
            Vec::new(),
        ));

        let devices = runtime.list_input_devices().expect("list devices");
        assert_eq!(devices.len(), 1);
        assert_eq!(devices[0].name, "Test Keyboard");
    }

    #[test]
    fn runtime_update_config_propagates_to_handle() {
        let updated = Arc::new(Mutex::new(Vec::new()));
        let runtime_backend = FakeBackend::new(
            Vec::new(),
            vec![Ok(Box::new(FakeHandle {
                stop_called: Arc::new(Mutex::new(false)),
                finished: false,
                last_error: None,
                update_configs: updated.clone(),
                executed_actions: Arc::new(Mutex::new(Vec::new())),
            }))],
        );
        let mut runtime = MapperRuntime::new(runtime_backend);

        runtime
            .start("/dev/input/event1", None, empty_cfg())
            .expect("start");
        let mut cfg = empty_cfg();
        cfg.macros.push(crate::mapper::config::Macro {
            id: "test".into(),
            steps: vec![],
            step_pause_ms: None,
            modifier_delay_ms: None,
        });
        runtime.update_config(cfg.clone()).expect("update");

        let configs = updated.lock().expect("lock");
        assert_eq!(configs.len(), 1);
        assert_eq!(configs[0].macros[0].id, "test");
    }

    #[test]
    fn runtime_execute_action_propagates_to_handle() {
        let executed = Arc::new(Mutex::new(Vec::new()));
        let runtime_backend = FakeBackend::new(
            Vec::new(),
            vec![Ok(Box::new(FakeHandle {
                stop_called: Arc::new(Mutex::new(false)),
                finished: false,
                last_error: None,
                update_configs: Arc::new(Mutex::new(Vec::new())),
                executed_actions: executed.clone(),
            }))],
        );
        let mut runtime = MapperRuntime::new(runtime_backend);

        runtime
            .start("/dev/input/event1", None, empty_cfg())
            .expect("start");
        runtime
            .execute_action("macro:test".into())
            .expect("execute");

        let actions = executed.lock().expect("lock");
        assert_eq!(actions.as_slice(), &["macro:test"]);
    }

    #[test]
    fn runtime_update_config_fails_when_not_running() {
        let mut runtime = MapperRuntime::new(FakeBackend::new(Vec::new(), Vec::new()));
        let err = runtime.update_config(empty_cfg()).expect_err("should fail");
        assert!(err.contains("not running"));
    }

    #[test]
    fn runtime_execute_action_fails_when_not_running() {
        let mut runtime = MapperRuntime::new(FakeBackend::new(Vec::new(), Vec::new()));
        let err = runtime
            .execute_action("test".into())
            .expect_err("should fail");
        assert!(err.contains("not running"));
    }

    #[test]
    fn runtime_start_fails_when_already_running() {
        let runtime_backend = FakeBackend::new(
            Vec::new(),
            vec![
                Ok(Box::new(FakeHandle {
                    stop_called: Arc::new(Mutex::new(false)),
                    finished: false,
                    last_error: None,
                    update_configs: Arc::new(Mutex::new(Vec::new())),
                    executed_actions: Arc::new(Mutex::new(Vec::new())),
                })),
                Ok(Box::new(FakeHandle {
                    stop_called: Arc::new(Mutex::new(false)),
                    finished: false,
                    last_error: None,
                    update_configs: Arc::new(Mutex::new(Vec::new())),
                    executed_actions: Arc::new(Mutex::new(Vec::new())),
                })),
            ],
        );
        let mut runtime = MapperRuntime::new(runtime_backend);

        runtime
            .start("/dev/input/event1", None, empty_cfg())
            .expect("first start");
        let err = runtime
            .start("/dev/input/event2", None, empty_cfg())
            .expect_err("second start");
        assert!(err.contains("already running"));
    }
    #[test]
    fn cancelled_start_never_commits_running_state_and_can_be_retried() {
        let mut runtime = MapperRuntime::new(FakeBackend::new(Vec::new(), Vec::new()));
        runtime.begin_start().unwrap();
        runtime
            .start_stop
            .as_ref()
            .unwrap()
            .store(true, std::sync::atomic::Ordering::SeqCst);
        assert!(runtime.begin_start().is_err());
        let stopped = Arc::new(Mutex::new(false));
        let handle = Box::new(FakeHandle {
            stop_called: stopped.clone(),
            finished: false,
            last_error: None,
            update_configs: Arc::new(Mutex::new(Vec::new())),
            executed_actions: Arc::new(Mutex::new(Vec::new())),
        });
        let cancelled = runtime
            .finish_start(Ok(handle), "keyboard", None)
            .unwrap()
            .unwrap();
        assert!(!runtime.status().running);
        assert!(runtime.handle.is_none());
        assert!(runtime.begin_start().is_err());
        cancelled.stop();
        runtime.finish_stop();
        assert!(*stopped.lock().unwrap());
        runtime.begin_start().unwrap();
        assert!(
            !runtime
                .start_stop
                .as_ref()
                .unwrap()
                .load(std::sync::atomic::Ordering::SeqCst)
        );
        assert!(
            runtime
                .finish_start(Err("open failed".into()), "keyboard", None)
                .is_err()
        );
        assert!(runtime.lifecycle == MapperPhase::Stopped);
    }
}
