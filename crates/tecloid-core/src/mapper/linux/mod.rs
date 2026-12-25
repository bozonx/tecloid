//! Linux mapper backend: grabs keyboards through evdev, runs the engine and
//! emits through uinput.

pub(crate) mod capabilities;
pub(super) mod devices;
mod io;

/// The application that had focus when a popup was opened.
pub struct PopupTextTarget(crate::active_window::TextTarget);

impl PopupTextTarget {
    pub fn capture() -> Self {
        Self(crate::active_window::TextTarget::capture_popup())
    }

    /// The compositor has observed a popup take focus, so the text worker
    /// can wait for the destination to return as soon as hiding is requested.
    pub fn can_wait_for_return(&self) -> bool {
        self.0.can_wait_for_popup_return()
    }

    pub fn submit(self, text: &str, chosen: std::time::Instant) {
        io::submit_text(
            text,
            crate::text_input::job::TextRequest::enqueue_popup(text, self.0, chosen),
        );
    }
}

use super::keys::{
    EXTENDED_KEY_CODES, GAMEPAD_BUTTON_CODES, KEYBOARD_KEY_CODES, MOUSE_BUTTON_CODES,
};
pub use devices::{discover_input_devices, input_node_at, list_input_devices};
pub(crate) use devices::{expects_access, readable};
pub use io::{EditorCapture, begin_editor_capture};

use super::config::MapperConfig;
use super::engine::{Engine, EngineOutput};
use evdev::uinput::VirtualDevice;
use evdev::{AttributeSet, BusType, Device, InputId, KeyCode};
use io::{LoopDriver, MultiDeviceLoopDriver, OutputHold, flush_out, process_iteration};
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd};
use std::os::unix::fs::{MetadataExt, OpenOptionsExt};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

const VIRTUAL_DEVICE_NAME: &str = "Tecloid Virtual Keyboard";
const VIRTUAL_POINTER_NAME: &str = "Tecloid Pointer";
/// Sysfs devices of the virtual pointers this process created. A pointer
/// cloned from the selected mouse carries that mouse's name and id, so
/// discovery recognizes it by its device instead. (A `phys` marker cannot be
/// set: evdev 0.13 encodes `UI_SET_PHYS` with the wrong size.)
static OWN_POINTERS: Mutex<Vec<std::path::PathBuf>> = Mutex::new(Vec::new());

fn register_own_pointer(syspath: std::path::PathBuf) {
    let mut own = OWN_POINTERS.lock().unwrap_or_else(|e| e.into_inner());
    own.retain(|path| path.exists());
    own.push(syspath);
}

/// Whether the event node `event` (e.g. `/dev/input/event7`) belongs to a
/// virtual pointer of this process.
fn is_own_pointer(event: &std::path::Path) -> bool {
    let Some(name) = std::fs::canonicalize(event)
        .ok()
        .and_then(|path| path.file_name().map(ToOwned::to_owned))
    else {
        return false;
    };
    let Ok(device) = std::fs::canonicalize(
        std::path::Path::new("/sys/class/input")
            .join(name)
            .join("device"),
    ) else {
        return false;
    };
    OWN_POINTERS
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .iter()
        .any(|own| std::fs::canonicalize(own).is_ok_and(|own| own == device))
}
/// Id of the virtual keyboard: the Linux Foundation vendor id with its
/// "multifunction composite gadget" product, used by software devices. The
/// bus follows the physical keyboard (see `virtual_keyboard_bus`).
const VIRTUAL_VENDOR_ID: u16 = 0x1d6b;
const VIRTUAL_PRODUCT_ID: u16 = 0x0104;
const VIRTUAL_VERSION: u16 = 1;
/// `BTN_*` block containing mouse, joystick and gamepad buttons.
const NON_KEYBOARD_BUTTON_CODES: std::ops::RangeInclusive<u16> = 256..=351;
const DEVICE_DISCONNECTED: &str = "mapper input device disconnected";
const START_TIMEOUT: Duration = Duration::from_secs(5);

/// Device number of the keyboard the mapper holds grabbed. Its physical key
/// state never reaches the compositor: held layer keys must not delay text.
static GRABBED_KEYBOARD: Mutex<Option<u64>> = Mutex::new(None);

/// Whether `rdev` is the keyboard the running mapper grabbed.
fn is_grabbed_keyboard(rdev: u64) -> bool {
    *GRABBED_KEYBOARD.lock().unwrap_or_else(|e| e.into_inner()) == Some(rdev)
}

/// Device number of the mouse the mapper holds grabbed. Keys it reports
/// (gaming mice with modifier keys) never reach the compositor either.
static GRABBED_MOUSE: Mutex<Option<u64>> = Mutex::new(None);

/// Whether `rdev` is an input device the running mapper grabbed: its
/// physical key state is not what the desktop sees.
pub(crate) fn is_grabbed_input(rdev: u64) -> bool {
    is_grabbed_keyboard(rdev)
        || GRABBED_EXTRA
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .contains(&rdev)
        || *GRABBED_MOUSE.lock().unwrap_or_else(|e| e.into_inner()) == Some(rdev)
}

static GRABBED_EXTRA: Mutex<Vec<u64>> = Mutex::new(Vec::new());

struct GrabbedExtra(u64);

impl GrabbedExtra {
    fn register(rdev: u64) -> Self {
        GRABBED_EXTRA
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .push(rdev);
        Self(rdev)
    }
}

impl Drop for GrabbedExtra {
    fn drop(&mut self) {
        GRABBED_EXTRA
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .retain(|rdev| *rdev != self.0);
    }
}

/// Registers the grabbed mouse until dropped with its device slot.
struct GrabbedMouse;

impl GrabbedMouse {
    fn register(rdev: Option<u64>) -> Self {
        *GRABBED_MOUSE.lock().unwrap_or_else(|e| e.into_inner()) = rdev;
        Self
    }
}

impl Drop for GrabbedMouse {
    fn drop(&mut self) {
        *GRABBED_MOUSE.lock().unwrap_or_else(|e| e.into_inner()) = None;
    }
}

/// Registers the grabbed keyboard until dropped with the mapper loop.
struct GrabbedKeyboard;

impl GrabbedKeyboard {
    fn register(rdev: u64) -> Self {
        *GRABBED_KEYBOARD.lock().unwrap_or_else(|e| e.into_inner()) = Some(rdev);
        Self
    }
}

impl Drop for GrabbedKeyboard {
    fn drop(&mut self) {
        *GRABBED_KEYBOARD.lock().unwrap_or_else(|e| e.into_inner()) = None;
    }
}

pub enum MapperControl {
    Config(Box<MapperConfig>),
    Execute(String),
    /// A popup took the keyboard focus; emit the output held for it.
    PopupFocused,
}

const CONTROL_QUEUE_LIMIT: usize = 32;

#[derive(Default)]
struct ControlQueue {
    messages: std::collections::VecDeque<MapperControl>,
    disconnected: bool,
    closed: bool,
}

impl ControlQueue {
    fn send(&mut self, control: MapperControl) -> Result<(), String> {
        if self.closed {
            return Err("mapper control queue closed".into());
        }
        match &control {
            MapperControl::Config(_) => {
                // Execute is a barrier: it must observe the configuration queued before it.
                while matches!(self.messages.back(), Some(MapperControl::Config(_))) {
                    self.messages.pop_back();
                }
            }
            MapperControl::Execute(_) if self.disconnected => {
                return Err("mapper is waiting for its keyboard".into());
            }
            MapperControl::PopupFocused
                if self.disconnected
                    || self
                        .messages
                        .iter()
                        .any(|item| matches!(item, MapperControl::PopupFocused)) =>
            {
                return Ok(());
            }
            _ => {}
        }
        // Reserve one slot for the latest configuration.
        let limit = if matches!(control, MapperControl::Config(_)) {
            CONTROL_QUEUE_LIMIT
        } else {
            CONTROL_QUEUE_LIMIT - 1
        };
        if self.messages.len() >= limit {
            return Err("mapper control queue full".into());
        }
        self.messages.push_back(control);
        Ok(())
    }

    fn disconnect(&mut self) -> bool {
        self.disconnected = true;
        let dropped = self
            .messages
            .iter()
            .any(|item| matches!(item, MapperControl::Execute(_)));
        self.messages
            .retain(|item| matches!(item, MapperControl::Config(_)));
        dropped
    }
}

struct ControlOwner(Arc<Mutex<ControlQueue>>);

impl Drop for ControlOwner {
    fn drop(&mut self) {
        let mut queue = self.0.lock().unwrap_or_else(|e| e.into_inner());
        queue.closed = true;
        queue.messages.clear();
    }
}

/// Handle to a running mapper thread.
pub struct Handle {
    stop: Arc<AtomicBool>,
    control: Arc<Mutex<ControlQueue>>,
    /// Write end of the wake pipe: one byte per control message so the
    /// mapper's poll loop reacts immediately instead of after its timeout.
    wake_tx: OwnedFd,
    join: Option<thread::JoinHandle<()>>,
    error: Arc<Mutex<Option<String>>>,
    waiting: Arc<AtomicBool>,
    mouse: super::mouse::Monitor,
}

impl Handle {
    fn wake(&self) {
        let buf = [1u8];
        unsafe {
            libc::write(
                self.wake_tx.as_raw_fd(),
                buf.as_ptr() as *const libc::c_void,
                1,
            );
        }
    }

    pub fn stop(mut self) {
        crate::text_input::job::cancel();
        io::invalidate_pending_dbus_calls();
        self.stop.store(true, Ordering::SeqCst);
        self.wake();
        if let Some(j) = self.join.take() {
            let _ = j.join();
        }
    }

    pub fn is_alive(&self) -> bool {
        self.join
            .as_ref()
            .map(|j| !j.is_finished())
            .unwrap_or(false)
    }

    pub fn mouse_status(&self) -> super::mouse::MouseStatus {
        self.mouse.get()
    }

    pub fn waiting_for_device(&self) -> bool {
        self.waiting.load(Ordering::SeqCst)
    }

    pub fn last_error(&self) -> Option<String> {
        self.error.lock().ok().and_then(|g| g.clone())
    }

    fn send(&self, control: MapperControl) -> Result<(), String> {
        self.control
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .send(control)?;
        self.wake();
        Ok(())
    }

    pub fn update_config(&self, cfg: MapperConfig) -> Result<(), String> {
        self.send(MapperControl::Config(Box::new(cfg)))
    }

    pub fn execute_action(&self, action: String) -> Result<(), String> {
        if self.waiting_for_device() {
            return Err("mapper is waiting for its keyboard".into());
        }
        self.send(MapperControl::Execute(action))
    }

    pub fn popup_focused(&self) -> Result<(), String> {
        self.send(MapperControl::PopupFocused)
    }

    pub fn reap_if_finished(&mut self) -> bool {
        if self.is_alive() {
            return false;
        }
        if let Some(j) = self.join.take() {
            let _ = j.join();
        }
        true
    }
}

pub fn spawn(
    device_path: String,
    mouse_path: Option<String>,
    cfg: MapperConfig,
    stop: Arc<AtomicBool>,
) -> Result<Handle, String> {
    spawn_devices(device_path, mouse_path, None, cfg, stop)
}

pub(super) type Selection = Vec<(String, crate::config::model::DeviceRole)>;

pub(super) fn spawn_devices(
    device_path: String,
    mouse_path: Option<String>,
    selection: Option<Selection>,
    cfg: MapperConfig,
    stop: Arc<AtomicBool>,
) -> Result<Handle, String> {
    crate::text_input::portal::set_text_backend(
        cfg.settings.linux_wayland_text_mode,
        cfg.settings.linux_paste_shortcut,
        cfg.settings.terminal_paste_override(),
        cfg.settings.linux_ydotool_path.as_deref(),
        cfg.settings.linux_xdotool_path.as_deref(),
    );
    // Starting the mapper is an explicit user action: give a backend that
    // failed before (e.g. a declined portal dialog) another chance.
    crate::text_input::portal::retry_text_backend();
    #[cfg(debug_assertions)]
    {
        log::debug!(
            "[mapper] started: device={} mouse={:?} rules={} layers={}",
            device_path,
            mouse_path,
            cfg.rules.len(),
            cfg.layer_keymaps.len()
        );
        for r in &cfg.rules {
            log::debug!(
                "[mapper]   rule key={} layer={:?} tap={:?} hold={:?} holdMs={:?}",
                r.key,
                r.layer_id,
                r.tap_action,
                r.hold_action,
                r.hold_timeout_ms
            );
        }
        for (lid, km) in &cfg.layer_keymaps {
            log::debug!("[mapper]   keymap[{lid}] keys={}", km.keys.len());
        }
    }

    let error: Arc<Mutex<Option<String>>> = Arc::new(Mutex::new(None));
    let waiting = Arc::new(AtomicBool::new(false));
    let waiting_thread = waiting.clone();
    let mouse = super::mouse::Monitor::default();
    let mouse_thread = mouse.clone();
    // Set once the worker reports readiness: an earlier failure is returned
    // by `spawn`, so it must not also be announced as a stopped mapper.
    let ready = Arc::new(AtomicBool::new(false));
    let ready_thread = ready.clone();
    let stop_thread = stop.clone();
    let err_thread = error.clone();
    let (ready_tx, ready_rx) = mpsc::channel::<Result<(), String>>();
    let control = Arc::new(Mutex::new(ControlQueue::default()));
    let control_rx = control.clone();
    let (wake_rx, wake_tx) = make_wake_pipe()?;

    let join = thread::Builder::new()
        .name("tecloid-mapper".into())
        .spawn(move || {
            let _control_owner = ControlOwner(control_rx.clone());
            use std::panic::catch_unwind;
            let result = catch_unwind(std::panic::AssertUnwindSafe(|| {
                run(
                    device_path,
                    mouse_path,
                    selection,
                    cfg,
                    stop_thread.clone(),
                    ready_tx,
                    control_rx,
                    wake_rx,
                    waiting_thread,
                    &ready_thread,
                    mouse_thread,
                )
            }));
            if stop_thread.load(Ordering::SeqCst) {
                return;
            }
            let started = ready_thread.load(Ordering::SeqCst);
            match result {
                Ok(Ok(())) => {}
                Ok(Err(e)) => {
                    log::debug!("[mapper] run_loop error: {e}");
                    if let Ok(mut slot) = err_thread.lock() {
                        *slot = Some(e.clone());
                    }
                    if started {
                        notify_mapper_stopped(&e);
                    }
                }
                Err(panic_info) => {
                    let msg = if let Some(s) = panic_info.downcast_ref::<String>() {
                        s.clone()
                    } else if let Some(s) = panic_info.downcast_ref::<&str>() {
                        s.to_string()
                    } else {
                        "mapper thread panicked".to_string()
                    };
                    log::debug!("[mapper] {msg}");
                    if let Ok(mut slot) = err_thread.lock() {
                        *slot = Some(msg.clone());
                    }
                    if started {
                        notify_mapper_stopped(&msg);
                    }
                }
            }
        })
        .map_err(|e| format!("spawn thread: {e}"))?;

    match ready_rx.recv_timeout(START_TIMEOUT) {
        Ok(Ok(())) => {}
        Ok(Err(e)) => {
            let _ = join.join();
            return Err(e);
        }
        Err(mpsc::RecvTimeoutError::Timeout) => {
            stop.store(true, Ordering::SeqCst);
            drop(join); // detach — may be stuck in a kernel syscall; stop flag is set, thread cleans up when unblocked
            let err_msg = "mapper start timed out";
            if let Ok(mut slot) = error.lock() {
                *slot = Some(err_msg.into());
            }
            return Err(err_msg.into());
        }
        Err(mpsc::RecvTimeoutError::Disconnected) => {
            let _ = join.join();
            let err_msg = error
                .lock()
                .ok()
                .and_then(|slot| slot.clone())
                .unwrap_or_else(|| "mapper worker exited before reporting readiness".into());
            if let Ok(mut slot) = error.lock() {
                *slot = Some(err_msg.clone());
            }
            return Err(err_msg);
        }
    }

    Ok(Handle {
        stop,
        control,
        wake_tx,
        join: Some(join),
        error,
        waiting,
        mouse,
    })
}

/// Tell the shell the mapper thread died unexpectedly (device gone,
/// panic, …) so it can update state without waiting for a status poll.
fn notify_mapper_stopped(error: &str) {
    super::notify_mapper_stopped(error);
}

fn make_wake_pipe() -> Result<(OwnedFd, OwnedFd), String> {
    let mut fds = [0i32; 2];
    let rc = unsafe { libc::pipe2(fds.as_mut_ptr(), libc::O_NONBLOCK | libc::O_CLOEXEC) };
    if rc != 0 {
        return Err(format!("pipe2: {}", std::io::Error::last_os_error()));
    }
    // SAFETY: pipe2 just returned these fds and nothing else owns them.
    Ok(unsafe { (OwnedFd::from_raw_fd(fds[0]), OwnedFd::from_raw_fd(fds[1])) })
}

fn acquire_mapper_locks() -> Result<[std::fs::File; 2], String> {
    let uid = nix::unistd::Uid::effective();
    // Use the OS account home independently of the session and development environment.
    let account = nix::unistd::User::from_uid(uid)
        .map_err(|error| format!("resolve mapper lock directory for UID {uid}: {error}"))?
        .ok_or_else(|| format!("resolve mapper lock directory: unknown UID {uid}"))?;
    if !account.dir.is_absolute() {
        return Err(format!(
            "resolve mapper lock directory: invalid home for UID {uid}"
        ));
    }
    let account_lock = lock_mapper_file(&account.dir.join(".tecloid-mapper.lock"))?;
    // Keep excluding an older Tecloid instance in the same runtime directory.
    let base = std::env::var_os("XDG_RUNTIME_DIR")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(std::env::temp_dir);
    let runtime_lock = lock_mapper_file(&base.join(format!("tecloid-mapper-{uid}.lock")))?;
    Ok([account_lock, runtime_lock])
}

fn lock_mapper_file(path: &std::path::Path) -> Result<std::fs::File, String> {
    let file = std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .mode(0o600)
        .custom_flags(libc::O_NOFOLLOW | libc::O_CLOEXEC)
        .open(path)
        .map_err(|error| format!("open mapper lock {}: {error}", path.display()))?;
    let metadata = file
        .metadata()
        .map_err(|error| format!("inspect mapper lock {}: {error}", path.display()))?;
    if !metadata.is_file() || metadata.uid() != nix::unistd::Uid::effective().as_raw() {
        return Err(format!(
            "mapper lock {} must be a file owned by this user",
            path.display()
        ));
    }
    file.try_lock().map_err(|error| match error {
        std::fs::TryLockError::WouldBlock => "mapper is already active in another process".into(),
        std::fs::TryLockError::Error(error) => {
            format!("lock mapper file {}: {error}", path.display())
        }
    })?;
    Ok(file)
}

#[allow(clippy::too_many_arguments)]
fn run(
    device_path: String,
    mouse_path: Option<String>,
    selection: Option<Selection>,
    cfg: MapperConfig,
    stop: Arc<AtomicBool>,
    ready_tx: mpsc::Sender<Result<(), String>>,
    control_rx: Arc<Mutex<ControlQueue>>,
    wake_rx: OwnedFd,
    waiting: Arc<AtomicBool>,
    ready: &AtomicBool,
    mouse: super::mouse::Monitor,
) -> Result<(), String> {
    if stop.load(Ordering::SeqCst) {
        return Err("mapper start cancelled".into());
    }
    let _mapper_locks = acquire_mapper_locks()?;
    // However the mapper ends, its queued system actions must not run later.
    let _dbus_calls = DbusCallsOwner;
    let mut cfg = cfg;
    let mouse_identity = io::MouseIdentity::default();
    if selection.is_some() || device_path.is_empty() {
        return run_device(
            None,
            &device_path,
            if selection.is_some() {
                None
            } else {
                mouse_path.as_deref()
            },
            selection,
            mouse,
            mouse_identity,
            &mut cfg,
            stop,
            &ready_tx,
            &control_rx,
            &waiting,
            ready,
            wake_rx,
        );
    }
    reconnect_loop(
        &stop,
        &device_path,
        || open_device_id(&device_path),
        |device| DeviceIdentity::at(device, &device_path),
        |device| {
            run_device(
                Some(device),
                &device_path,
                mouse_path.as_deref(),
                None,
                mouse.clone(),
                mouse_identity.clone(),
                &mut cfg,
                stop.clone(),
                &ready_tx,
                &control_rx,
                &waiting,
                ready,
                wake_rx
                    .try_clone()
                    .map_err(|e| format!("clone wake pipe: {e}"))?,
            )
        },
        || {
            let dropped = control_rx
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .disconnect();
            set_waiting(&waiting, true);
            if dropped {
                crate::events::emit(crate::events::CoreEvent::MapperActionFailed(
                    "pending actions cancelled because the keyboard disconnected".into(),
                ));
            }
            // A keyboard that is not plugged in yet is waited for like a
            // disconnected one: the start succeeds and reports the wait.
            if !ready.swap(true, Ordering::SeqCst) {
                let _ = ready_tx.send(Ok(()));
            }
        },
        || thread::sleep(RECONNECT_RETRY),
    )
}

/// Invalidates the mapper's queued D-Bus calls when it ends.
struct DbusCallsOwner;

impl Drop for DbusCallsOwner {
    fn drop(&mut self) {
        io::invalidate_pending_dbus_calls();
    }
}

/// How long to wait before looking for a disconnected keyboard again.
const RECONNECT_RETRY: Duration = Duration::from_millis(100);

/// Run the device until it fails. While it is absent (not plugged in at the
/// start, or disconnected later) call `absent` once and wait for a device
/// with the same identity at the same path, then run it again; any other
/// failure ends the loop.
fn reconnect_loop<D, I: PartialEq>(
    stop: &AtomicBool,
    device_path: &str,
    mut open: impl FnMut() -> std::io::Result<D>,
    identity: impl Fn(&D) -> I,
    mut run_device: impl FnMut(D) -> Result<(), String>,
    mut absent: impl FnMut(),
    mut wait: impl FnMut(),
) -> Result<(), String> {
    let mut expected = None;
    let mut reconnecting = false;
    loop {
        if stop.load(Ordering::SeqCst) {
            return Ok(());
        }
        let device = match open() {
            Ok(device) => device,
            Err(_) if reconnecting => {
                wait();
                continue;
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                log::info!("[mapper] waiting for {device_path}");
                absent();
                reconnecting = true;
                wait();
                continue;
            }
            Err(error) => return Err(format!("open {device_path}: {error}")),
        };
        let current = identity(&device);
        match &expected {
            // Event numbers can be reused by an unrelated keyboard.
            Some(expected) if expected != &current => {
                drop(device);
                wait();
                continue;
            }
            Some(_) => {}
            None => expected = Some(current),
        }
        let result = run_device(device);
        if !matches!(&result, Err(error) if error == DEVICE_DISCONNECTED) {
            return result;
        }
        log::info!("[mapper] input disconnected; waiting for {device_path}");
        absent();
        reconnecting = true;
    }
}

/// What tells one input device from another that later takes its path.
#[derive(Debug, PartialEq, Eq)]
struct DeviceIdentity {
    id: InputId,
    name: Option<String>,
    physical: Option<String>,
    unique: Option<String>,
}

fn set_waiting(waiting: &AtomicBool, value: bool) {
    if waiting.swap(value, Ordering::SeqCst) != value {
        crate::events::bus().emit(crate::events::CoreEvent::MapperDeviceChanged);
    }
}

fn open_device_id(id: &str) -> std::io::Result<Device> {
    let path = devices::resolve_device_path(id)
        .ok_or_else(|| std::io::Error::from(std::io::ErrorKind::NotFound))?;
    Device::open(path)
}

fn stable_device_path(path: &str) -> bool {
    std::path::Path::new(path).parent() == Some(std::path::Path::new(devices::BY_ID_DIR))
        || crate::mapper::devices::is_evdev_id(path)
}

impl DeviceIdentity {
    /// Identity of `device` opened at `path`. A `by-id` link follows its
    /// device to another port, so there the port is not part of it.
    fn at(device: &Device, path: &str) -> Self {
        Self {
            id: device.input_id(),
            name: device.name().map(str::to_owned),
            physical: device.physical_path().map(str::to_owned),
            unique: device.unique_name().map(str::to_owned),
        }
        .for_path(path)
    }

    fn for_path(mut self, path: &str) -> Self {
        if stable_device_path(path) {
            self.physical = None;
        }
        self
    }
}

#[allow(clippy::too_many_arguments)]
fn run_device(
    mut device: Option<Device>,
    device_path: &str,
    mouse_path: Option<&str>,
    selection: Option<Selection>,
    mouse_status: super::mouse::Monitor,
    mouse_identity: io::MouseIdentity,
    cfg: &mut MapperConfig,
    stop: Arc<AtomicBool>,
    ready_tx: &mpsc::Sender<Result<(), String>>,
    control_rx: &Arc<Mutex<ControlQueue>>,
    waiting: &AtomicBool,
    ready: &AtomicBool,
    wake_rx: OwnedFd,
) -> Result<(), String> {
    let mut keyboard_axes = None;
    // Declared before the loop driver, so it is cleared after the grab ends.
    let _grabbed = if let Some(device) = device.as_mut() {
        validate_keyboard_capabilities(device)?;
        let rdev = io::device_rdev(device).ok_or("stat keyboard failed")?;
        if device.supported_relative_axes().is_some() || device.supported_absolute_axes().is_some()
        {
            // Set up the replacement before grabbing so an error leaves the
            // original axes available to the desktop.
            keyboard_axes = Some(
                io::virtual_pointer(Some(device), false)
                    .map_err(|e| format!("clone keyboard axes for {device_path}: {e}"))?,
            );
        }
        wait_for_released_keys(device, &stop);
        device.grab().map_err(|e| {
            format!("grab {device_path} (check device permissions and active local session): {e}")
        })?;
        Some(GrabbedKeyboard::register(rdev))
    } else {
        None
    };

    let all_keys = virtual_keyboard_keys(device.as_ref().and_then(Device::supported_keys));
    let keyboard_bus = device.as_ref().map_or_else(
        || {
            selection
                .as_ref()
                .and_then(|paths| {
                    paths.iter().find_map(|(path, role)| {
                        if *role != crate::config::model::DeviceRole::Keyboard {
                            return None;
                        }
                        let node = capabilities::sysfs_device(std::path::Path::new(path))?;
                        let value = std::fs::read_to_string(node.join("id/bustype")).ok()?;
                        (u16::from_str_radix(value.trim(), 16).ok()? == BusType::BUS_I8042.0)
                            .then_some(BusType::BUS_I8042)
                    })
                })
                .unwrap_or(BusType::BUS_USB)
        },
        |device| virtual_keyboard_bus(device.input_id().bus_type()),
    );

    let virt = VirtualDevice::builder()
        .map_err(|e| format!("uinput builder (need /dev/uinput access?): {e}"))?
        .name(VIRTUAL_DEVICE_NAME)
        .input_id(InputId::new(
            keyboard_bus,
            VIRTUAL_VENDOR_ID,
            VIRTUAL_PRODUCT_ID,
            VIRTUAL_VERSION,
        ))
        .with_keys(&all_keys)
        .map_err(|e| format!("uinput with_keys: {e}"))?
        .build()
        .map_err(|e| format!("uinput build: {e}"))?;

    {
        let mut controls = control_rx.lock().unwrap_or_else(|e| e.into_inner());
        if controls.disconnected {
            for control in controls.messages.drain(..) {
                if let MapperControl::Config(next) = control {
                    *cfg = *next;
                }
            }
        }
    }
    crate::text_input::portal::set_text_backend(
        cfg.settings.linux_wayland_text_mode,
        cfg.settings.linux_paste_shortcut,
        cfg.settings.terminal_paste_override(),
        cfg.settings.linux_ydotool_path.as_deref(),
        cfg.settings.linux_xdotool_path.as_deref(),
    );
    // The keyboard role refuses every node the mouse role accepts, so the
    // keyboard's own node selected as the mouse is refused as no mouse.
    let mut driver = MultiDeviceLoopDriver::new(
        device,
        mouse_path,
        mouse_identity,
        mouse_status,
        Some(wake_rx),
    )?;
    if let Some(selection) = selection {
        driver.set_selection(selection);
    }
    let mut text_session = crate::text_input::job::Session::start();
    control_rx
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .disconnected = false;
    let output = io::OutputDevices {
        keyboard: virt,
        keyboard_axes,
        mouse: driver.mouse_output.clone(),
        extra_outputs: driver.extra_outputs.clone(),
        native_button_sources: Default::default(),
        action_pointer: io::virtual_pointer(None, true)
            .map_err(|e| format!("create virtual pointer for mouse actions: {e}"))?,
        action_buttons_down: Default::default(),
    };
    set_waiting(waiting, driver.waiting_for_inputs());
    ready.store(true, Ordering::SeqCst);
    let _ = ready_tx.send(Ok(()));
    run_loop(
        driver,
        output,
        cfg,
        stop,
        control_rx,
        waiting,
        &mut text_session,
    )
}

/// Wait (bounded) until no key of `device` is down. A key held while the
/// grab starts stays pressed in the compositor: its release goes to the
/// grabbed handle only, so it would repeat until the mapper stops.
fn wait_for_released_keys(device: &Device, stop: &AtomicBool) {
    const POLL: std::time::Duration = std::time::Duration::from_millis(10);
    const LIMIT: std::time::Duration = std::time::Duration::from_secs(3);
    let started = std::time::Instant::now();
    while !stop.load(Ordering::SeqCst) && started.elapsed() < LIMIT {
        match device.get_key_state() {
            Ok(keys) if keys.iter().next().is_some() => std::thread::sleep(POLL),
            Ok(_) => return,
            Err(error) => {
                log::debug!("[mapper] read key state before grab: {error}");
                return;
            }
        }
    }
    log::debug!("[mapper] keys still held after {LIMIT:?}; grabbing anyway");
}

/// Key codes the virtual keyboard registers. uinput silently drops emits of
/// unregistered codes, so this covers every key the engine may produce plus
/// every keyboard key of the physical device (e.g. `KEY_MACRO1`), which
/// unmapped passthrough re-emits verbatim.
fn virtual_keyboard_keys(
    physical: Option<&evdev::AttributeSetRef<KeyCode>>,
) -> AttributeSet<KeyCode> {
    let mut all_keys = AttributeSet::<KeyCode>::new();
    // Keyboard block (1..=248) plus the extended KEY_* block above the
    // BTN_* range: keys.rs maps e.g. KEY_SELECT (353) and KEY_FN (464).
    // The BTN_* block (256..=351) is skipped on purpose so the device is
    // not classified as a mouse/joystick.
    for code in KEYBOARD_KEY_CODES.chain(EXTENDED_KEY_CODES) {
        // D-pad and grip buttons fall in the middle of the extended key block.
        if !GAMEPAD_BUTTON_CODES.contains(&code) {
            all_keys.insert(KeyCode::new(code));
        }
    }
    // Include any catalog keys defined beyond that block.
    for key in crate::config::key_catalog::CATEGORIES
        .iter()
        .flat_map(|keys| keys.iter())
        .filter_map(|name| super::keys::code_to_key(name))
        .filter(|key| key.code() > *EXTENDED_KEY_CODES.end())
    {
        all_keys.insert(key);
    }
    // Physical keys outside both blocks. BTN_* codes were already rejected by
    // `validate_keyboard_capabilities`; the filter keeps that guarantee here.
    for key in physical
        .into_iter()
        .flat_map(|keys| keys.iter())
        .filter(|key| !NON_KEYBOARD_BUTTON_CODES.contains(&key.code()))
    {
        all_keys.insert(key);
    }
    all_keys
}

/// Bus the virtual keyboard reports. libinput treats a PS/2 keyboard as the
/// laptop's built-in one and pairs it with the touchpad ("disable touchpad
/// while typing"); the physical keyboard is grabbed, so its replacement must
/// keep that bus. Other keyboards appear as USB, as before.
fn virtual_keyboard_bus(physical: BusType) -> BusType {
    if physical == BusType::BUS_I8042 {
        physical
    } else {
        BusType::BUS_USB
    }
}

/// Refuse a keyboard node the mapper cannot run (see
/// [`capabilities::Capabilities::keyboard`]).
fn validate_keyboard_capabilities(device: &Device) -> Result<(), String> {
    use crate::mapper::devices::RoleIssue;
    capabilities::Capabilities::of(device)
        .keyboard()
        .map_err(|issue| match issue {
            RoleIssue::NoKeys => "This input device has no keys to remap; select a keyboard".into(),
            _ => "This input device also provides pointer movement or non-keyboard buttons; select its separate keyboard interface to avoid blocking those inputs".into(),
        })
}

/// A selected mouse must be a relative pointer or a touchpad (see
/// [`capabilities::Capabilities::mouse`]).
pub(crate) fn validate_mouse_capabilities(mouse: &Device) -> Result<(), String> {
    capabilities::Capabilities::of(mouse).mouse().map_err(|_| {
        "this device is not a mouse or touchpad (touchscreens, pen tablets and game controllers cannot be selected)".into()
    })
}

fn run_loop<D: LoopDriver>(
    mut driver: D,
    mut virt: io::OutputDevices,
    cfg: &mut MapperConfig,
    stop: Arc<AtomicBool>,
    control_rx: &Arc<Mutex<ControlQueue>>,
    waiting: &AtomicBool,
    text_session: &mut crate::text_input::job::Session,
) -> Result<(), String> {
    let mut engine = Engine::new(cfg);
    let mut out_buf: Vec<EngineOutput> = Vec::with_capacity(16);
    let mut hold = OutputHold::default();
    let clipboard = super::clipboard_watch::ClipboardWatcher::start();
    text_session.register_capture();
    let mut suspended = None;
    let result = (|| {
        while !stop.load(Ordering::SeqCst) {
            // Take a bounded batch without holding the queue lock during engine work.
            let controls = std::mem::take(
                &mut control_rx
                    .lock()
                    .unwrap_or_else(|e| e.into_inner())
                    .messages,
            );
            for ctrl in controls {
                match ctrl {
                    MapperControl::Config(next_cfg) => {
                        let next_cfg = *next_cfg;
                        if next_cfg == *cfg {
                            continue;
                        }
                        hold.cancel_actions(&mut out_buf);
                        crate::text_input::job::cancel();
                        log::debug!(
                            "[mapper] live config update: rules={} layers={}",
                            next_cfg.rules.len(),
                            next_cfg.layer_keymaps.len()
                        );
                        crate::text_input::portal::set_text_backend(
                            next_cfg.settings.linux_wayland_text_mode,
                            next_cfg.settings.linux_paste_shortcut,
                            next_cfg.settings.terminal_paste_override(),
                            next_cfg.settings.linux_ydotool_path.as_deref(),
                            next_cfg.settings.linux_xdotool_path.as_deref(),
                        );
                        engine.reconfigure(&next_cfg, &mut out_buf);
                        super::layer_state::publish(engine.held_layer_state());
                        text_session.restart();
                        *cfg = next_cfg;
                    }
                    MapperControl::Execute(_)
                        if suspended.is_some() || text_session.permission_pending() =>
                    {
                        log::debug!("[mapper] action ignored during system permission dialog");
                    }
                    MapperControl::Execute(action) => {
                        log::debug!("[mapper] remote execute requested");
                        engine.execute_remote(&action, &mut out_buf);
                    }
                    MapperControl::PopupFocused => hold.release(),
                }
            }
            if text_session.permission_pending() {
                if suspended.is_none() {
                    hold.suspend_for_permission(std::time::Instant::now());
                    out_buf.clear();
                    engine.suspend_input(&mut out_buf);
                    flush_out(&mut virt, &mut out_buf)?;
                    driver.suspend_capture(true)?;
                    suspended = Some(std::time::Instant::now());
                    super::layer_state::publish(super::layer_state::HeldLayerState::default());
                }
                text_session.capture_suspended(true);
                std::thread::sleep(std::time::Duration::from_millis(5));
                continue;
            }
            if let Some(started) = suspended {
                if !driver.suspend_capture(false)? {
                    std::thread::sleep(std::time::Duration::from_millis(5));
                    continue;
                }
                text_session.capture_suspended(false);
                engine.resume_after_permission(started.elapsed());
                suspended = None;
            }
            hold.gate_with_mods(
                &mut out_buf,
                std::time::Instant::now(),
                crate::text_input::job::pending(),
                clipboard.generation(),
                &engine.held_modifiers(),
            );
            let ok = io::flush_out_tracked_virt(&mut virt, &mut out_buf)?;
            hold.finish_copy_emit(std::time::Instant::now(), ok);
            process_iteration(
                &mut driver,
                &mut engine,
                &mut hold,
                &mut virt,
                &mut out_buf,
                &clipboard,
            )?;
            set_waiting(waiting, driver.waiting_for_inputs());
        }
        Ok(())
    })();
    crate::text_input::job::cancel();
    super::layer_state::publish(super::layer_state::HeldLayerState::default());

    hold.discard();
    engine.shutdown(&mut out_buf);
    let _ = flush_out(&mut virt, &mut out_buf);
    result
}

#[cfg(test)]
mod tests {
    #[test]
    fn configuration_coalescing_preserves_execution_barriers() {
        let mut queue = super::ControlQueue::default();
        let config = |delay| {
            let mut cfg: super::MapperConfig = serde_json::from_str("{}").unwrap();
            cfg.settings.default_macro_modifier_delay_ms = delay;
            super::MapperControl::Config(Box::new(cfg))
        };
        queue.send(config(1)).unwrap();
        queue
            .send(super::MapperControl::Execute("macro:x".into()))
            .unwrap();
        queue.send(config(2)).unwrap();
        queue.send(config(3)).unwrap();
        assert!(
            matches!(queue.messages.pop_front(), Some(super::MapperControl::Config(cfg)) if cfg.settings.default_macro_modifier_delay_ms == 1)
        );
        assert!(matches!(
            queue.messages.pop_front(),
            Some(super::MapperControl::Execute(_))
        ));
        assert!(
            matches!(queue.messages.pop_front(), Some(super::MapperControl::Config(cfg)) if cfg.settings.default_macro_modifier_delay_ms == 3)
        );
        assert!(queue.messages.is_empty());
    }

    #[test]
    fn disconnected_control_queue_keeps_only_latest_config_and_rejects_actions() {
        let mut queue = super::ControlQueue::default();
        queue
            .send(super::MapperControl::Execute("old action".into()))
            .unwrap();
        assert!(queue.disconnect());
        for delay in 1..100 {
            let mut cfg: super::MapperConfig = serde_json::from_str("{}").unwrap();
            cfg.settings.default_macro_modifier_delay_ms = delay;
            queue
                .send(super::MapperControl::Config(Box::new(cfg)))
                .unwrap();
        }
        assert_eq!(queue.messages.len(), 1);
        assert!(
            queue
                .send(super::MapperControl::Execute("late action".into()))
                .is_err()
        );
        assert!(
            matches!(queue.messages.pop_front(), Some(super::MapperControl::Config(cfg)) if cfg.settings.default_macro_modifier_delay_ms == 99)
        );
    }

    #[test]
    fn control_queue_is_bounded_and_reserves_space_for_configuration() {
        let mut queue = super::ControlQueue::default();
        for _ in 0..super::CONTROL_QUEUE_LIMIT - 1 {
            queue
                .send(super::MapperControl::Execute("action".into()))
                .unwrap();
        }
        assert!(
            queue
                .send(super::MapperControl::Execute("overflow".into()))
                .is_err()
        );
        let cfg = serde_json::from_str("{}").unwrap();
        queue
            .send(super::MapperControl::Config(Box::new(cfg)))
            .unwrap();
        assert_eq!(queue.messages.len(), super::CONTROL_QUEUE_LIMIT);
        queue.closed = true;
        assert!(queue.send(super::MapperControl::PopupFocused).is_err());
    }

    #[test]
    fn stable_identity_allows_port_change_but_not_another_device() {
        let identity = |physical: &str, unique: &str| super::DeviceIdentity {
            id: evdev::InputId::new(evdev::BusType::BUS_USB, 1, 2, 1),
            name: Some("keyboard".into()),
            physical: Some(physical.into()),
            unique: Some(unique.into()),
        };
        let at =
            |physical: &str, unique: &str, path: &str| identity(physical, unique).for_path(path);
        let (by_id, event) = ("/dev/input/by-id/keyboard", "/dev/input/event3");
        assert_eq!(
            at("port-1", "serial-1", by_id),
            at("port-2", "serial-1", by_id)
        );
        assert_ne!(
            at("port-1", "serial-1", event),
            at("port-2", "serial-1", event)
        );
        assert_ne!(
            at("port-1", "serial-1", by_id),
            at("port-2", "serial-2", by_id)
        );
    }

    #[test]
    fn virtual_keyboard_carries_extended_physical_keys() {
        use super::{NON_KEYBOARD_BUTTON_CODES, virtual_keyboard_keys};
        use evdev::{AttributeSet, KeyCode};
        // evdev has no constants for these: KEY_MACRO1, KEY_KBD_LCD_MENU1.
        let (macro1, lcd_menu1) = (KeyCode::new(0x290), KeyCode::new(0x2b8));
        let mut physical = AttributeSet::<KeyCode>::new();
        physical.insert(KeyCode::KEY_A);
        physical.insert(macro1);
        physical.insert(lcd_menu1);
        let keys = virtual_keyboard_keys(Some(&physical));
        assert!(keys.contains(macro1));
        assert!(keys.contains(lcd_menu1));
        assert!(keys.contains(KeyCode::KEY_FN));
        assert!(
            !keys
                .iter()
                .any(|key| NON_KEYBOARD_BUTTON_CODES.contains(&key.code()))
        );
        let waiting = virtual_keyboard_keys(None);
        assert!(waiting.contains(macro1));
        assert!(waiting.contains(lcd_menu1));
        assert!(!waiting.contains(KeyCode::BTN_TRIGGER_HAPPY1));
        assert!(!waiting.contains(KeyCode::BTN_DPAD_UP));
    }

    #[test]
    fn built_in_keyboard_stays_built_in_for_touchpad_pairing() {
        use evdev::BusType;
        assert_eq!(
            super::virtual_keyboard_bus(BusType::BUS_I8042),
            BusType::BUS_I8042
        );
        for other in [
            BusType::BUS_USB,
            BusType::BUS_BLUETOOTH,
            BusType::BUS_VIRTUAL,
        ] {
            assert_eq!(super::virtual_keyboard_bus(other), BusType::BUS_USB);
        }
    }

    /// Scripted device opens for [`super::reconnect_loop`]: each entry is
    /// the identity of the device found, or `None` when the path is absent.
    /// Returns the result, the devices run, the waits and the absences.
    fn reconnect(
        opens: &[Option<u32>],
        runs: &[Result<(), &str>],
    ) -> (Result<(), String>, Vec<u32>, usize, usize) {
        let stop = std::sync::atomic::AtomicBool::new(false);
        let mut opens = opens.iter().copied();
        let mut runs = runs.iter().cloned();
        let mut ran = Vec::new();
        let (mut waits, mut absences) = (0, 0);
        let result = super::reconnect_loop(
            &stop,
            "/dev/input/by-id/kbd",
            || {
                opens
                    .next()
                    .flatten()
                    .ok_or_else(|| std::io::ErrorKind::NotFound.into())
            },
            |device: &u32| *device,
            |device| {
                ran.push(device);
                runs.next().expect("scripted run").map_err(str::to_owned)
            },
            || absences += 1,
            || waits += 1,
        );
        (result, ran, waits, absences)
    }

    #[test]
    fn a_keyboard_missing_at_the_start_is_awaited() {
        let (result, ran, waits, absences) = reconnect(&[None, None, Some(7)], &[Ok(())]);
        assert_eq!(result, Ok(()));
        assert_eq!(ran, [7]);
        assert_eq!((waits, absences), (2, 1));
    }

    #[test]
    fn a_keyboard_that_cannot_be_opened_fails_the_start() {
        let stop = std::sync::atomic::AtomicBool::new(false);
        let result = super::reconnect_loop(
            &stop,
            "/dev/input/by-id/kbd",
            || Err::<u32, _>(std::io::ErrorKind::PermissionDenied.into()),
            |device| *device,
            |_| Ok(()),
            || panic!("not absent"),
            || {},
        );
        assert_eq!(
            result.unwrap_err(),
            "open /dev/input/by-id/kbd: permission denied"
        );
    }

    #[test]
    fn a_disconnected_keyboard_is_awaited_and_resumed() {
        let disconnected = Err(super::DEVICE_DISCONNECTED);
        let (result, ran, waits, absences) =
            reconnect(&[Some(7), None, None, Some(7)], &[disconnected, Ok(())]);
        assert_eq!(result, Ok(()));
        assert_eq!(ran, [7, 7]);
        assert_eq!((waits, absences), (2, 1));
    }

    #[test]
    fn another_keyboard_on_the_same_path_is_not_grabbed() {
        let disconnected = Err(super::DEVICE_DISCONNECTED);
        let (result, ran, waits, _) =
            reconnect(&[Some(7), Some(9), Some(7)], &[disconnected, Ok(())]);
        assert_eq!(result, Ok(()));
        assert_eq!(ran, [7, 7], "the other keyboard never runs");
        assert_eq!(waits, 1);
    }

    #[test]
    fn errors_other_than_a_disconnect_stop_the_mapper() {
        let (result, ran, waits, _) = reconnect(&[Some(7)], &[Err("uinput emit: broken")]);
        assert_eq!(result.unwrap_err(), "uinput emit: broken");
        assert_eq!((ran.len(), waits), (1, 0));
    }

    #[test]
    fn stop_ends_the_wait_for_a_keyboard() {
        let stop = std::sync::atomic::AtomicBool::new(false);
        let mut first = true;
        let result = super::reconnect_loop(
            &stop,
            "kbd",
            || {
                if std::mem::take(&mut first) {
                    Ok(1u32)
                } else {
                    Err(std::io::ErrorKind::NotFound.into())
                }
            },
            |device| *device,
            |_| Err(super::DEVICE_DISCONNECTED.to_string()),
            || {},
            || stop.store(true, std::sync::atomic::Ordering::SeqCst),
        );
        assert_eq!(result, Ok(()));
    }

    #[test]
    fn mapper_lock_excludes_another_instance() {
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().join("mapper.lock");
        let first = super::lock_mapper_file(&path).unwrap();
        assert!(super::lock_mapper_file(&path).is_err());
        drop(first);
        assert!(super::lock_mapper_file(&path).is_ok());
    }
}
