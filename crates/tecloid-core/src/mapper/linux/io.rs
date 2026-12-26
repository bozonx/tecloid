//! Linux mapper loop I/O: reading grabbed devices, emitting through uinput and
//! running side effects off the input thread.

use super::super::engine::{Engine, EngineOutput};

/// How long a system D-Bus call may take before it is abandoned.
const DBUS_CALL_TIMEOUT: Duration = Duration::from_secs(5);
/// Jobs queued for a worker thread before senders drop new ones.
const WORKER_QUEUE: usize = 32;
pub(super) use super::super::output::{
    DriverInput, EventSink, LoopDriver, OutputHold, SideEffects, flush_out_tracked,
    process_iteration_with,
};
use super::super::system::{DbusArg, DbusCall, ProcessInvocation, SystemAction};
use crate::text_input::portal;
use evdev::uinput::VirtualDevice;
use evdev::{AttributeSet, Device, EventType, InputEvent, KeyCode, KeyEvent, RelativeAxisCode};
use std::collections::{HashMap, HashSet};
use std::os::unix::io::{AsRawFd, BorrowedFd};
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc;
use std::sync::{Arc, Mutex, OnceLock};
use std::thread;
use std::time::{Duration, Instant, SystemTime};

/// Pause before trying to open the selected mouse again.
const MOUSE_RETRY: Duration = Duration::from_secs(1);
/// Minimum settle window between a `/dev/uinput` keyboard event and an EIS text
/// commit on the side-effect worker, so `libinput` delivers preceding key
/// presses or modifier releases (e.g. `Space`, `Shift` release) before EIS text.
const UINPUT_TEXT_SETTLE: Duration = Duration::from_millis(12);

static UINPUT_EPOCH: OnceLock<Instant> = OnceLock::new();
static LAST_UINPUT_KEY_NS: AtomicU64 = AtomicU64::new(0);

fn note_uinput_keyboard_emit() {
    let epoch = *UINPUT_EPOCH.get_or_init(Instant::now);
    let ns = epoch.elapsed().as_nanos().min(u64::MAX as u128 - 1) as u64 + 1;
    LAST_UINPUT_KEY_NS.store(ns, Ordering::Release);
}

fn wait_for_uinput_settle() {
    let raw = LAST_UINPUT_KEY_NS.load(Ordering::Acquire);
    if raw == 0 {
        return;
    }
    let Some(epoch) = UINPUT_EPOCH.get() else {
        return;
    };
    let emitted = Duration::from_nanos(raw - 1);
    let elapsed = epoch.elapsed().saturating_sub(emitted);
    if let Some(remaining) = UINPUT_TEXT_SETTLE.checked_sub(elapsed)
        && !remaining.is_zero()
    {
        thread::sleep(remaining);
    }
}

nix::ioctl_write_ptr!(set_event_clock, b'E', 0xa0, libc::c_int);

fn event_clock_now() -> Result<SystemTime, String> {
    let mut time = libc::timespec {
        tv_sec: 0,
        tv_nsec: 0,
    };
    // SAFETY: `time` is writable and CLOCK_MONOTONIC is a valid clock id.
    if unsafe { libc::clock_gettime(libc::CLOCK_MONOTONIC, &mut time) } != 0 {
        return Err(format!(
            "clock_gettime: {}",
            std::io::Error::last_os_error()
        ));
    }
    Ok(SystemTime::UNIX_EPOCH + Duration::new(time.tv_sec as u64, time.tv_nsec as u32))
}

pub(super) type MouseOutput = Arc<Mutex<Option<VirtualDevice>>>;

type ExtraOutputs = Arc<Mutex<HashMap<usize, VirtualDevice>>>;

pub(super) struct OutputDevices {
    pub(super) keyboard: VirtualDevice,
    pub(super) keyboard_axes: Option<VirtualDevice>,
    pub(super) mouse: MouseOutput,
    pub(super) extra_outputs: ExtraOutputs,
    pub(super) native_button_sources: HashMap<KeyCode, HashSet<usize>>,
    pub(super) action_pointer: VirtualDevice,
    /// The outlet used on press also receives a raw cleanup release.
    pub(super) action_buttons_down: HashSet<KeyCode>,
}

pub(super) struct VirtualEventSink<'a> {
    virt: &'a mut OutputDevices,
    input: Option<(KeyCode, usize)>,
}

impl EventSink for VirtualEventSink<'_> {
    fn emit(&mut self, events: &[(KeyCode, bool)]) -> Result<(), String> {
        // Split only at device boundaries to retain the order of modifier
        // presses and mouse buttons even when both occur in one engine batch.
        for group in events.chunk_by(|a, b| {
            super::NON_KEYBOARD_BUTTON_CODES.contains(&a.0.code())
                == super::NON_KEYBOARD_BUTTON_CODES.contains(&b.0.code())
        }) {
            if super::NON_KEYBOARD_BUTTON_CODES.contains(&group[0].0.code()) {
                for &(key, down) in group {
                    let event = *KeyEvent::new(key, i32::from(down));
                    if !down && self.virt.action_buttons_down.remove(&key) {
                        self.virt
                            .action_pointer
                            .emit(&[event])
                            .map_err(|e| format!("action button emit: {e}"))?;
                        if !self.virt.native_button_sources.contains_key(&key) {
                            continue;
                        }
                    }
                    if down {
                        if let Some((_, source)) = self.input.filter(|(input, _)| *input == key) {
                            self.virt
                                .native_button_sources
                                .entry(key)
                                .or_default()
                                .insert(source);
                            self.pointer(source, &[event])?;
                            continue;
                        }
                    } else if let Some(sources) = self.virt.native_button_sources.remove(&key) {
                        for source in sources {
                            self.pointer(source, &[event])?;
                        }
                        continue;
                    }
                    let mut mouse = self.virt.mouse.lock().unwrap_or_else(|e| e.into_inner());
                    mouse
                        .as_mut()
                        .unwrap_or(&mut self.virt.action_pointer)
                        .emit(&[event])
                        .map_err(|e| format!("mouse emit: {e}"))?;
                }
            } else {
                let batch: Vec<_> = group
                    .iter()
                    .map(|&(key, down)| *KeyEvent::new(key, i32::from(down)))
                    .collect();
                self.virt
                    .keyboard
                    .emit(&batch)
                    .map_err(|e| format!("uinput emit: {e}"))?;
                note_uinput_keyboard_emit();
            }
        }
        Ok(())
    }

    fn emit_action(&mut self, key: KeyCode, down: bool) -> Result<(), String> {
        if !super::MOUSE_BUTTON_CODES.contains(&key.code()) {
            return self.emit(&[(key, down)]);
        }
        if down {
            self.virt.action_buttons_down.insert(key);
        } else {
            self.virt.action_buttons_down.remove(&key);
        }
        self.virt
            .action_pointer
            .emit(&[*KeyEvent::new(key, i32::from(down))])
            .map_err(|e| format!("action button emit: {e}"))
    }

    fn physical_input(&mut self, key: KeyCode, source: Option<usize>) {
        self.input = source.map(|source| (key, source));
    }

    fn overlapping_button(
        &mut self,
        source: usize,
        key: KeyCode,
        down: bool,
    ) -> Result<(), String> {
        // Only a logical press that the engine passed through opens this route.
        let Some(sources) = self.virt.native_button_sources.get_mut(&key) else {
            return Ok(());
        };
        let changed = if down {
            sources.insert(source)
        } else {
            sources.remove(&source)
        };
        if changed {
            self.pointer(source, &[*KeyEvent::new(key, i32::from(down))])?;
        }
        Ok(())
    }

    fn pointer(&mut self, source: usize, event: &[InputEvent]) -> Result<(), String> {
        // The input timestamp ordered this frame against physical keys.
        // uinput must timestamp its delivery after the modifiers just emitted.
        let frame: Vec<_> = event
            .iter()
            .map(|event| InputEvent::new(event.event_type().0, event.code(), event.value()))
            .collect();
        if source >= 2 {
            let mut outputs = self
                .virt
                .extra_outputs
                .lock()
                .unwrap_or_else(|e| e.into_inner());
            return outputs.get_mut(&source).map_or(Ok(()), |outlet| {
                outlet
                    .emit(&frame)
                    .map_err(|e| format!("device frame emit: {e}"))
            });
        }
        if source == 0 {
            return self.virt.keyboard_axes.as_mut().map_or(Ok(()), |axes| {
                axes.emit(&frame)
                    .map_err(|e| format!("keyboard axes emit: {e}"))
            });
        }
        if let Some(mouse) = self
            .virt
            .mouse
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .as_mut()
        {
            mouse
                .emit(&frame)
                .map_err(|e| format!("pointer emit: {e}"))?;
        }
        Ok(())
    }
}

/// Build the replacement before grabbing: any setup failure leaves the
/// physical pointer usable. A fresh device also handles reconnect capability changes.
fn grab_mouse(mouse: &mut Device) -> Result<VirtualDevice, MouseGrabError> {
    if mouse
        .get_key_state()
        .map_err(|e| MouseGrabError::Failed(format!("mouse key state: {e}")))?
        .iter()
        .next()
        .is_some()
    {
        // Its existing press belongs to the physical device in the compositor.
        // Wait for release before moving subsequent clicks to a new device.
        return Err(MouseGrabError::ButtonsHeld);
    }
    let virt = virtual_pointer(Some(mouse), true)
        .map_err(|e| MouseGrabError::Failed(format!("create virtual pointer: {e}")))?;
    mouse
        .grab()
        .map_err(|e| MouseGrabError::Failed(format!("grab mouse: {e}")))?;
    Ok(virt)
}

/// Why the selected mouse was not grabbed (yet).
enum MouseGrabError {
    /// A button is down; the next retry grabs it once it is released.
    ButtonsHeld,
    Failed(String),
}

/// Clone a node's axes and properties. With no source, build the pointer for
/// mouse actions when no physical mouse is captured.
pub(super) fn virtual_pointer(
    source: Option<&Device>,
    extend_mouse_buttons: bool,
) -> std::io::Result<VirtualDevice> {
    // A clone keeps the name and id of the physical mouse: udev's hwdb
    // (MOUSE_DPI, wheel click angle), libinput quirks and the desktop's
    // per-device pointer settings all match on them.
    let name = source
        .and_then(Device::name)
        .unwrap_or(super::VIRTUAL_POINTER_NAME);
    let mut builder = VirtualDevice::builder()?.name(name);
    if let Some(mouse) = source {
        builder = builder.input_id(mouse.input_id());
    }
    let mut keys = source
        .and_then(Device::supported_keys)
        .map(|keys| keys.iter().collect::<AttributeSet<KeyCode>>())
        .unwrap_or_default();
    // A clickpad has a single physical button; extra buttons on it make
    // libinput treat it as a buggy device.
    let buttonpad =
        source.is_some_and(|mouse| mouse.properties().contains(evdev::PropType::BUTTONPAD));
    if extend_mouse_buttons && !buttonpad {
        for code in super::MOUSE_BUTTON_CODES {
            keys.insert(KeyCode::new(code));
        }
    }
    builder = builder.with_keys(&keys)?;
    if let Some(mouse) = source {
        builder = builder.with_properties(mouse.properties())?;
        if let Some(misc) = mouse.misc_properties() {
            let misc: AttributeSet<evdev::MiscCode> = misc
                .iter()
                .filter(|code| *code != evdev::MiscCode::MSC_SCAN)
                .collect();
            if misc.iter().next().is_some() {
                builder = builder.with_msc(&misc)?;
            }
        }
        if let Some(axes) = mouse.supported_relative_axes() {
            builder = builder.with_relative_axes(axes)?;
        }
        if let Some(axes) = mouse.supported_absolute_axes() {
            let state = mouse.get_abs_state()?;
            for axis in axes.iter() {
                builder = builder.with_absolute_axis(&evdev::UinputAbsSetup::new(
                    axis,
                    evdev::AbsInfo::from(state[axis.0 as usize]),
                ))?;
            }
        }
    } else {
        // Relative axes let libinput recognize the button-only output as a mouse.
        let mut axes = AttributeSet::new();
        axes.insert(RelativeAxisCode::REL_X);
        axes.insert(RelativeAxisCode::REL_Y);
        builder = builder.with_relative_axes(&axes)?;
    }
    let mut pointer = builder.build()?;
    match pointer.get_syspath() {
        Ok(syspath) => super::register_own_pointer(syspath),
        Err(error) => log::warn!("[mapper] virtual pointer sysfs path: {error}"),
    }
    Ok(pointer)
}

pub(super) struct RuntimeSideEffects<'a> {
    clipboard: Option<&'a super::super::clipboard_watch::ClipboardWatcher>,
}

impl SideEffects for RuntimeSideEffects<'_> {
    fn held_layer_changed(&mut self, state: super::super::layer_state::HeldLayerState) {
        super::super::layer_state::publish(state);
    }
    fn sleep(&mut self, duration: Duration) {
        if !duration.is_zero() {
            thread::sleep(duration);
        }
    }

    fn type_text(&mut self, text: &str) {
        submit_text(text, crate::text_input::job::TextRequest::enqueue(text));
    }

    fn type_macro_text(&mut self, text: &str, job: &crate::text_input::MacroText) {
        submit_text(
            text,
            crate::text_input::job::TextRequest::enqueue_macro(text, job.clone()),
        );
    }

    fn text_pending(&self) -> bool {
        crate::text_input::job::pending()
    }

    fn clipboard_generation(&self) -> Option<u64> {
        self.clipboard.and_then(|watcher| watcher.generation())
    }

    fn run_system(&mut self, action: &SystemAction) {
        run_sys_action(action);
    }

    fn run_command(&mut self, command: &ProcessInvocation) {
        super::super::commands::spawn(command.clone());
    }
}

// Injection runs on the text worker.
pub(super) fn submit_text(
    text: &str,
    request: Result<crate::text_input::job::TextRequest, crate::events::TextInputFailure>,
) {
    match request {
        Ok(request) => {
            let job = SideEffectJob::Text(text.to_owned(), request.clone());
            if !enqueue_side_effect(job) {
                request.complete(true);
                portal::report(crate::events::TextInputFailure::BackendUnavailable(
                    "text input queue is unavailable or full".into(),
                ));
            }
        }
        Err(error) => portal::report(error),
    }
}

enum SideEffectJob {
    Text(String, crate::text_input::job::TextRequest),
}

fn side_effect_tx() -> &'static mpsc::SyncSender<SideEffectJob> {
    static TX: OnceLock<mpsc::SyncSender<SideEffectJob>> = OnceLock::new();
    TX.get_or_init(|| {
        let (tx, rx) = mpsc::sync_channel(WORKER_QUEUE);
        match thread::Builder::new()
            .name("tecloid-side-effects".into())
            .spawn(move || run_side_effect_worker(rx))
        {
            Ok(_) => {}
            Err(e) => log::debug!("[mapper] could not spawn side-effect worker: {e}"),
        }
        tx
    })
}

fn enqueue_side_effect(job: SideEffectJob) -> bool {
    if let Err(e) = side_effect_tx().try_send(job) {
        log::warn!("[mapper] side-effect queue unavailable: {e}");
        return false;
    }
    true
}

fn run_side_effect_worker(rx: mpsc::Receiver<SideEffectJob>) {
    for job in rx {
        match job {
            SideEffectJob::Text(text, request) => {
                wait_for_uinput_settle();
                let started = Instant::now();
                let result = portal::type_text(&text, request.clone());
                log::debug!("[text] input took {} ms", started.elapsed().as_millis());
                request.complete(result.is_err());
                if let Err(error) = result {
                    portal::report(error);
                }
            }
        }
    }
}

/// Identity of the selected mouse, once a device at its path was seen.
/// Shared across keyboard reconnects: a device that later takes the path
/// must be the same mouse.
type CaptureSender = mpsc::SyncSender<(u16, bool)>;
static EDITOR_CAPTURE: Mutex<std::sync::Weak<CaptureSender>> = Mutex::new(std::sync::Weak::new());

/// Input before rules are applied, scoped to the open capture in the editor.
/// Dropping the reader stops new interception immediately.
pub struct EditorCapture {
    _sender: Arc<CaptureSender>,
    events: mpsc::Receiver<(u16, bool)>,
}

impl EditorCapture {
    pub fn try_next(&self) -> Option<(u16, bool)> {
        self.events.try_recv().ok()
    }
}

pub fn begin_editor_capture() -> EditorCapture {
    let (sender, events) = mpsc::sync_channel(64);
    let sender = Arc::new(sender);
    *EDITOR_CAPTURE.lock().unwrap_or_else(|e| e.into_inner()) = Arc::downgrade(&sender);
    EditorCapture {
        _sender: sender,
        events,
    }
}

#[derive(Default)]
struct CapturedKeys {
    pressed: HashMap<KeyCode, std::sync::Weak<CaptureSender>>,
}

impl CapturedKeys {
    fn intercept(&mut self, key: KeyCode, down: bool) -> bool {
        if !down {
            let Some(owner) = self.pressed.remove(&key) else {
                return false;
            };
            if let Some(owner) = owner.upgrade() {
                let _ = owner.try_send((key.code(), false));
            }
            // Suppress the matching release even after the editor closes.
            return true;
        }
        if matches!(
            key,
            KeyCode::BTN_LEFT | KeyCode::BTN_RIGHT | KeyCode::BTN_MIDDLE
        ) {
            return false;
        }
        let sender = EDITOR_CAPTURE
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .upgrade();
        if let Some(sender) = sender
            && sender.try_send((key.code(), true)).is_ok()
        {
            self.pressed.insert(key, Arc::downgrade(&sender));
            return true;
        }
        false
    }
}

pub(super) type MouseIdentity = Arc<Mutex<Option<super::DeviceIdentity>>>;

struct SelectedNode {
    path: String,
    role: crate::config::model::DeviceRole,
    identity: Option<super::DeviceIdentity>,
    grab: Option<super::GrabbedExtra>,
    status: super::super::mouse::MouseStatus,
}

pub(super) struct MultiDeviceLoopDriver {
    /// The keyboard, and the mouse while it is grabbed.
    devices: Vec<Option<Device>>,
    pub(super) mouse_output: MouseOutput,
    pub(super) extra_outputs: ExtraOutputs,
    selected: Vec<SelectedNode>,
    suspended: bool,
    next_device_retry: Instant,
    mouse_path: Option<String>,
    mouse_identity: MouseIdentity,
    /// Sysfs device of the node at the mouse path that was refused (not a
    /// mouse, or another device). It is not opened again, since opening runs
    /// its driver's open hook; a replugged device gets a new sysfs device.
    mouse_refused: Option<PathBuf>,
    /// Registered while the mouse in `devices[1]` is grabbed.
    grabbed_mouse: Option<super::GrabbedMouse>,
    /// Last mouse failure logged; a retry every second must not repeat it.
    mouse_error: Option<String>,
    next_mouse_retry: Instant,
    mouse_status: super::super::mouse::Monitor,
    keys: DeviceKeys,
    debouncer: super::super::debounce::KeyDebouncer,
    captured: CapturedKeys,
    last_event: Instant,
    /// Read end of the control wake pipe. The `Handle` writes a byte after
    /// queuing a control message so the poll below returns immediately
    /// instead of sleeping out its full timeout.
    wake_rx: Option<std::os::fd::OwnedFd>,
}

pub(super) fn device_rdev(device: &Device) -> Option<u64> {
    let mut stat = std::mem::MaybeUninit::<libc::stat>::uninit();
    // SAFETY: the device owns a valid fd and stat points to writable storage.
    if unsafe { libc::fstat(device.as_raw_fd(), stat.as_mut_ptr()) } != 0 {
        return None;
    }
    Some(unsafe { stat.assume_init() }.st_rdev)
}

impl MultiDeviceLoopDriver {
    /// Drive the grabbed `keyboard`, and the mouse at `mouse_path` whenever
    /// it can be grabbed. The mouse is attached here and on every retry by
    /// the same checks, so a start and a reconnect accept the same devices.
    pub(super) fn new(
        keyboard: Option<Device>,
        mouse_path: Option<&str>,
        mouse_identity: MouseIdentity,
        mouse_status: super::super::mouse::Monitor,
        wake_rx: Option<std::os::fd::OwnedFd>,
    ) -> Result<Self, String> {
        if let Some(keyboard) = &keyboard {
            Self::prepare_device(keyboard)?;
        }
        let mut driver = Self {
            devices: vec![keyboard, None],
            mouse_output: Arc::new(Mutex::new(None)),
            extra_outputs: Default::default(),
            selected: Vec::new(),
            suspended: false,
            next_device_retry: Instant::now(),
            mouse_path: mouse_path.map(str::to_owned),
            mouse_identity,
            mouse_refused: None,
            grabbed_mouse: None,
            mouse_error: None,
            next_mouse_retry: Instant::now(),
            mouse_status,
            wake_rx,
            keys: DeviceKeys::default(),
            debouncer: Default::default(),
            captured: CapturedKeys::default(),
            last_event: Instant::now(),
        };
        driver.reconnect_mouse();
        Ok(driver)
    }

    pub(super) fn set_selection(&mut self, selection: super::Selection) {
        self.selected = selection
            .into_iter()
            .map(|(path, role)| SelectedNode {
                path,
                role,
                identity: None,
                grab: None,
                status: Default::default(),
            })
            .collect();
        self.devices.resize_with(self.selected.len() + 2, || None);
        self.reconnect_selected();
    }

    fn reconnect_selected(&mut self) {
        if self.suspended || self.selected.is_empty() || Instant::now() < self.next_device_retry {
            return;
        }
        self.next_device_retry = Instant::now() + MOUSE_RETRY;
        let mut already_grabbed: HashSet<_> = self
            .devices
            .iter()
            .flatten()
            .filter_map(device_rdev)
            .collect();
        for (source, node) in (2..).zip(&mut self.selected) {
            if self.devices[source].is_some() {
                continue;
            }
            match node.open(&already_grabbed) {
                Ok((device, output, rdev)) => {
                    already_grabbed.insert(rdev);
                    node.grab = Some(super::GrabbedExtra::register(rdev));
                    node.status = super::super::mouse::MouseStatus::Connected;
                    self.devices[source] = Some(device);
                    if let Some(output) = output {
                        self.extra_outputs
                            .lock()
                            .unwrap_or_else(|e| e.into_inner())
                            .insert(source, output);
                    }
                }
                Err(status) => node.status = status,
            }
        }
        self.update_selected_mouse_status();
    }

    fn update_selected_mouse_status(&self) {
        use super::super::mouse::MouseStatus;
        use crate::config::model::DeviceRole;
        if self.selected.is_empty() {
            return;
        }
        let mut statuses = self
            .selected
            .iter()
            .filter(|node| node.role == DeviceRole::Mouse)
            .map(|node| node.status);
        let initial = statuses.next().unwrap_or_default();
        self.mouse_status
            .set(if statuses.any(|status| status == MouseStatus::Connected) {
                MouseStatus::Connected
            } else {
                initial
            });
    }

    fn prepare_device(device: &Device) -> Result<(), String> {
        let fd = device.as_raw_fd();
        // All sources must use one clock; wall-clock adjustments must not
        // change tap/hold duration or reorder keyboard and mouse events.
        // SAFETY: the device owns this fd; the ioctl reads a valid clock id.
        unsafe { set_event_clock(fd, &libc::CLOCK_MONOTONIC) }
            .map_err(|e| format!("set input event clock: {e}"))?;
        // SAFETY: `fd` is a valid raw file descriptor obtained from an
        // `evdev::Device` that is still alive; `fcntl` only queries and
        // modifies the open-file description flags, never the device itself.
        unsafe {
            let flags = libc::fcntl(fd, libc::F_GETFL);
            if flags < 0 {
                return Err("fcntl F_GETFL failed".into());
            }
            if libc::fcntl(fd, libc::F_SETFL, flags | libc::O_NONBLOCK) < 0 {
                return Err("fcntl F_SETFL O_NONBLOCK failed".into());
            }
        }
        Ok(())
    }

    fn reconnect_mouse(&mut self) {
        use super::super::mouse::MouseStatus;
        if self.devices[1].is_some() || Instant::now() < self.next_mouse_retry {
            return;
        }
        self.next_mouse_retry = Instant::now() + MOUSE_RETRY;
        let Some(path) = self.mouse_path.clone() else {
            return;
        };
        let node = super::devices::resolve_device_path(&path)
            .and_then(|resolved| super::capabilities::sysfs_device(&resolved))
            .and_then(|device| std::fs::canonicalize(device).ok());
        if node.is_some() && node == self.mouse_refused {
            return;
        }
        let status = self.attach_mouse(&path);
        self.mouse_refused = matches!(
            status,
            MouseStatus::Unsupported | MouseStatus::DeviceChanged
        )
        .then_some(node)
        .flatten();
        self.mouse_status.set(status);
    }

    /// Open, check and grab the mouse at `path`.
    fn attach_mouse(&mut self, path: &str) -> super::super::mouse::MouseStatus {
        use super::super::mouse::MouseStatus;
        let Some(resolved) = super::devices::resolve_device_path(path) else {
            return MouseStatus::Missing;
        };
        // Known from sysfs not to fit: not opened at all.
        if super::capabilities::of_path(&resolved)
            .is_ok_and(|capabilities| capabilities.mouse().is_err())
        {
            return MouseStatus::Unsupported;
        }
        let mut mouse = match Device::open(&resolved) {
            Ok(mouse) => mouse,
            Err(error) => return MouseStatus::from_error(&error),
        };
        let identity = super::DeviceIdentity::at(&mouse, path);
        let mut known = self
            .mouse_identity
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        if known.as_ref().is_some_and(|known| *known != identity) {
            return MouseStatus::DeviceChanged;
        }
        if let Err(error) = super::validate_mouse_capabilities(&mouse) {
            log::debug!("[mapper] mouse {path}: {error}");
            return MouseStatus::Unsupported;
        }
        let rdev = device_rdev(&mouse);
        let output = match Self::prepare_device(&mouse)
            .map_err(MouseGrabError::Failed)
            .and_then(|()| grab_mouse(&mut mouse))
        {
            Ok(output) => output,
            // Present and accessible: grabbed on a retry after the release.
            Err(MouseGrabError::ButtonsHeld) => {
                known.get_or_insert(identity);
                return MouseStatus::Ready;
            }
            Err(MouseGrabError::Failed(error)) => {
                if self.mouse_error.as_ref() != Some(&error) {
                    log::warn!("[mapper] mouse {path}: {error}");
                    self.mouse_error = Some(error);
                }
                return MouseStatus::Unavailable;
            }
        };
        *known = Some(identity);
        drop(known);
        self.mouse_error = None;
        *self.mouse_output.lock().unwrap_or_else(|e| e.into_inner()) = Some(output);
        // Drop the previous registration first: its drop clears the slot.
        self.grabbed_mouse = None;
        self.grabbed_mouse = Some(super::GrabbedMouse::register(rdev));
        self.devices[1] = Some(mouse);
        MouseStatus::Connected
    }

    fn drain_wake_pipe(&self) {
        let Some(fd) = self.wake_rx.as_ref() else {
            return;
        };
        let mut buf = [0u8; 64];
        loop {
            let n = unsafe {
                libc::read(
                    fd.as_raw_fd(),
                    buf.as_mut_ptr() as *mut libc::c_void,
                    buf.len(),
                )
            };
            if n <= 0 {
                break;
            }
        }
    }
}

impl SelectedNode {
    fn open(
        &mut self,
        already_grabbed: &HashSet<u64>,
    ) -> Result<(Device, Option<VirtualDevice>, u64), super::super::mouse::MouseStatus> {
        use super::super::mouse::MouseStatus;
        use crate::config::model::DeviceRole;
        let Some(resolved) = super::devices::resolve_device_path(&self.path) else {
            return Err(MouseStatus::Missing);
        };
        let path = resolved.as_path();
        if super::is_own_pointer(path) {
            return Err(MouseStatus::Unsupported);
        }
        let accepts = |caps: super::capabilities::Capabilities| match self.role {
            DeviceRole::Keyboard => caps.keyboard().is_ok(),
            DeviceRole::Mouse => caps.mouse().is_ok(),
        };
        if super::capabilities::of_path(path).is_ok_and(|caps| !accepts(caps)) {
            return Err(MouseStatus::Unsupported);
        }
        let mut device = Device::open(path).map_err(|error| MouseStatus::from_error(&error))?;
        if device.name() == Some(super::VIRTUAL_DEVICE_NAME)
            || !accepts(super::capabilities::Capabilities::of(&device))
        {
            return Err(MouseStatus::Unsupported);
        }
        let rdev = device_rdev(&device).ok_or(MouseStatus::Unavailable)?;
        if already_grabbed.contains(&rdev) {
            return Err(MouseStatus::Connected);
        }
        let identity = super::DeviceIdentity::at(&device, &self.path);
        if self
            .identity
            .as_ref()
            .is_some_and(|expected| *expected != identity)
        {
            return Err(MouseStatus::DeviceChanged);
        }
        self.identity.get_or_insert(identity);
        MultiDeviceLoopDriver::prepare_device(&device).map_err(|_| MouseStatus::Unavailable)?;
        if device
            .get_key_state()
            .map_err(|error| MouseStatus::from_error(&error))?
            .iter()
            .next()
            .is_some()
        {
            return Err(MouseStatus::Ready);
        }
        let pointer = self.role == DeviceRole::Mouse;
        let output = if pointer
            || device.supported_relative_axes().is_some()
            || device.supported_absolute_axes().is_some()
        {
            Some(
                virtual_pointer(Some(&device), pointer)
                    .map_err(|error| MouseStatus::from_error(&error))?,
            )
        } else {
            None
        };
        device
            .grab()
            .map_err(|error| MouseStatus::from_error(&error))?;
        Ok((device, output, rdev))
    }
}

impl LoopDriver for MultiDeviceLoopDriver {
    fn waiting_for_inputs(&self) -> bool {
        !self.selected.is_empty() && self.devices.iter().all(Option::is_none)
    }

    fn suspend_capture(&mut self, suspended: bool) -> Result<bool, String> {
        // Discard dialog input and detect unplugging without ever replaying it.
        let _ = self.fetch_inputs()?;
        if !suspended {
            for device in self.devices.iter().flatten() {
                if device
                    .get_key_state()
                    .map_err(|error| format!("permission key state: {error}"))?
                    .iter()
                    .next()
                    .is_some()
                {
                    return Ok(false);
                }
            }
        }
        for device in self.devices.iter_mut().flatten() {
            if suspended {
                device.ungrab()
            } else {
                device.grab()
            }
            .map_err(|error| format!("permission capture: {error}"))?;
        }
        self.suspended = suspended;
        self.keys = DeviceKeys::default();
        self.debouncer.clear();
        self.captured = CapturedKeys::default();
        Ok(true)
    }

    fn now(&mut self) -> Instant {
        Instant::now()
    }

    fn after_flush_now(&mut self, _before: Instant) -> Instant {
        Instant::now()
    }

    fn debounce_deadline(&self) -> Option<Instant> {
        self.debouncer.next_deadline()
    }

    fn settling_since(&self) -> Option<Instant> {
        self.debouncer.settling_since()
    }

    fn wait(&mut self, timeout: Duration) -> Result<bool, String> {
        use nix::poll::{PollFd, PollFlags, PollTimeout, poll};
        if !self.suspended {
            self.reconnect_mouse();
            self.reconnect_selected();
        }

        // Round *up* to whole milliseconds. `poll` takes millisecond
        // granularity; truncating a sub-millisecond remainder to 0 makes
        // `poll` return instantly while the deadline it was meant to wait
        // for has not elapsed, so `tick` does nothing and the loop spins.
        // A genuine zero timeout (deadline already passed) stays 0.
        let timeout_ms: u16 = timeout.as_nanos().div_ceil(1_000_000).min(u16::MAX as u128) as u16;
        let mut pfds: Vec<PollFd> = self
            .devices
            .iter()
            .flatten()
            .map(|d| {
                let borrowed = unsafe { BorrowedFd::borrow_raw(d.as_raw_fd()) };
                PollFd::new(borrowed, PollFlags::POLLIN)
            })
            .collect();
        let device_count = pfds.len();
        if let Some(wake) = self.wake_rx.as_ref() {
            let borrowed = unsafe { BorrowedFd::borrow_raw(wake.as_raw_fd()) };
            pfds.push(PollFd::new(borrowed, PollFlags::POLLIN));
        }
        match poll(&mut pfds, PollTimeout::from(timeout_ms)) {
            Ok(_) => {
                // POLLERR / POLLHUP fire when the device disappears
                // (keyboard unplugged). They must count as "ready" so the
                // subsequent read surfaces the error and the loop exits —
                // checking POLLIN alone makes poll() return instantly
                // forever without ever reading, i.e. a silent busy-loop.
                let ready_flags = PollFlags::POLLIN | PollFlags::POLLERR | PollFlags::POLLHUP;
                let device_ready = pfds[..device_count].iter().any(|p| {
                    p.revents()
                        .map(|r| r.intersects(ready_flags))
                        .unwrap_or(false)
                });
                // A wake-pipe byte just means "return to the loop so the
                // control channel gets drained" — it is not device input.
                self.drain_wake_pipe();
                Ok(device_ready)
            }
            Err(nix::errno::Errno::EINTR) => Ok(false),
            Err(e) => Err(format!("poll: {e}")),
        }
    }

    fn fetch_key_events(&mut self) -> Result<Vec<(KeyCode, bool)>, String> {
        self.fetch_timed_key_events().map(|events| {
            events
                .into_iter()
                .map(|(key, down, _)| (key, down))
                .collect()
        })
    }

    fn fetch_timed_key_events(&mut self) -> Result<Vec<(KeyCode, bool, Instant)>, String> {
        Ok(self
            .fetch_inputs()?
            .into_iter()
            .filter_map(|input| match input {
                DriverInput::Key { key, down, at, .. } => Some((key, down, at)),
                _ => None,
            })
            .collect())
    }

    fn fetch_inputs(&mut self) -> Result<Vec<DriverInput>, String> {
        let mut events = Vec::new();
        let mut pointer = Vec::new();
        let mut physical_sources = HashSet::new();
        for (source, slot) in self.devices.iter_mut().enumerate() {
            let Some(device) = slot.as_mut() else {
                continue;
            };
            let is_physical = device.input_id().bus_type() != evdev::BusType::BUS_VIRTUAL
                && device.physical_path().is_some_and(|path| !path.is_empty());
            let has_frame_output = source == 1
                || device.supported_relative_axes().is_some()
                || device.supported_absolute_axes().is_some();
            let mut disconnected = None;
            match device.fetch_events() {
                Ok(iter) => {
                    let mut frame = Vec::new();
                    for ev in iter {
                        // Touch, tool and other non-button codes of a pointer
                        // (BTN_TOUCH, BTN_TOOL_FINGER, BTN_0) belong to its
                        // frame: they are not keys the engine may buffer or
                        // count as presses, and the frame must reach
                        // libinput whole.
                        if has_frame_output && pointer_frame_event(&ev) {
                            frame.push(ev);
                            continue;
                        }
                        if ev.event_type() != EventType::KEY {
                            if ev.event_type() == EventType::SYNCHRONIZATION && !frame.is_empty() {
                                pointer.push((source, std::mem::take(&mut frame)));
                            }
                            continue;
                        }
                        // A button splits the frame; misc data (MSC_TIMESTAMP)
                        // stays with the axes that follow it.
                        if frame.iter().any(|ev| ev.event_type() != EventType::MISC) {
                            pointer.push((source, std::mem::take(&mut frame)));
                        }
                        let value = ev.value();
                        if value == 2 {
                            continue;
                        }
                        events.push((ev.timestamp(), source, KeyCode::new(ev.code()), value == 1));
                    }
                    if !frame.is_empty() {
                        pointer.push((source, frame));
                    }
                }
                Err(e) if e.raw_os_error() == Some(libc::EAGAIN) => {}
                Err(e) if e.raw_os_error() == Some(libc::ENODEV) => {
                    if source == 0 {
                        return Err(super::DEVICE_DISCONNECTED.into());
                    }
                    disconnected = Some(super::super::mouse::MouseStatus::Missing);
                    self.keys
                        .release_source(source, &mut events, event_clock_now()?);
                    self.next_mouse_retry = Instant::now() + MOUSE_RETRY;
                }
                Err(e) if source != 0 => {
                    log::warn!("[mapper] read input source {source}: {e}");
                    disconnected = Some(super::super::mouse::MouseStatus::from_error(&e));
                    self.keys
                        .release_source(source, &mut events, event_clock_now()?);
                    self.next_mouse_retry = Instant::now() + MOUSE_RETRY;
                }
                Err(e) => return Err(format!("fetch_events: {e}")),
            };
            if let Some(status) = disconnected {
                *slot = None;
                if source == 1 {
                    self.mouse_status.set(status);
                } else {
                    let node = &mut self.selected[source - 2];
                    node.grab = None;
                    node.status = status;
                    self.extra_outputs
                        .lock()
                        .unwrap_or_else(|e| e.into_inner())
                        .remove(&source);
                }
            } else if is_physical {
                physical_sources.insert(source);
            }
        }
        self.update_selected_mouse_status();
        if self.devices[1].is_none() && self.grabbed_mouse.take().is_some() {
            // Destroying the clone releases touches and tools that passed
            // through outside the engine.
            *self.mouse_output.lock().unwrap_or_else(|e| e.into_inner()) = None;
        }
        let wall = event_clock_now()?;
        let now = Instant::now();
        let previous = self.last_event;
        let mut inputs: Vec<_> = self
            .keys
            .merge(&mut events, wall, now, &mut self.last_event)
            .into_iter()
            .filter_map(|(key, down, at, source, logical)| {
                if !logical {
                    return Some(DriverInput::OverlappingButton {
                        key,
                        down,
                        at,
                        source,
                    });
                }
                (!self.captured.intercept(key, down)).then_some(DriverInput::Key {
                    key,
                    down,
                    at,
                    source: Some(source),
                })
            })
            .collect();
        for (source, event) in pointer {
            let at = now
                .checked_sub(
                    wall.duration_since(event[0].timestamp())
                        .unwrap_or_default(),
                )
                .unwrap_or(previous)
                .max(previous);
            self.last_event = self.last_event.max(at);
            inputs.push(DriverInput::Pointer { source, event, at });
        }
        // A button splits its pointer frame. Within one capture time the axes
        // go first, so the button acts at the position of its own frame (a
        // clickpad decides left or right click from where the finger is).
        inputs.sort_by_key(|input| match input {
            DriverInput::Pointer { at, .. } => (*at, 0),
            DriverInput::Key { at, .. } | DriverInput::OverlappingButton { at, .. } => (*at, 1),
            DriverInput::Repeat(_) => (now, 1),
        });
        let tagged = inputs.into_iter().map(|input| {
            let debounce = matches!(
                &input,
                DriverInput::Key {
                    source: Some(source),
                    ..
                } if physical_sources.contains(source)
            );
            (input, debounce)
        });
        Ok(self.debouncer.process_tagged(tagged, now))
    }
}

/// Whether `ev` of the selected mouse passes through inside its pointer
/// frame instead of reaching the engine as a key: axes, misc data (serials,
/// timestamps) and the `BTN_*` codes that are not mouse buttons.
fn pointer_frame_event(ev: &InputEvent) -> bool {
    match ev.event_type() {
        EventType::RELATIVE | EventType::ABSOLUTE => true,
        // The scan code of a button means nothing to the virtual pointer.
        EventType::MISC => ev.code() != evdev::MiscCode::MSC_SCAN.0,
        EventType::KEY => {
            super::NON_KEYBOARD_BUTTON_CODES.contains(&ev.code())
                && !super::MOUSE_BUTTON_CODES.contains(&ev.code())
        }
        _ => false,
    }
}

/// Merge equal key codes from independent devices without releasing another
/// device's held key. Ordering is established before ownership is updated.
#[derive(Default)]
struct DeviceKeys {
    held: HashSet<(usize, KeyCode)>,
    owners: HashMap<KeyCode, usize>,
}

impl DeviceKeys {
    fn release_source(
        &self,
        source: usize,
        events: &mut Vec<(SystemTime, usize, KeyCode, bool)>,
        at: SystemTime,
    ) {
        let mut keys: HashSet<_> = self
            .held
            .iter()
            .filter_map(|&(owner, key)| (owner == source).then_some(key))
            .collect();
        keys.extend(
            events
                .iter()
                .filter_map(|&(_, owner, key, down)| (owner == source && down).then_some(key)),
        );
        events.extend(keys.into_iter().map(|key| (at, source, key, false)));
    }

    fn merge(
        &mut self,
        events: &mut [(SystemTime, usize, KeyCode, bool)],
        wall: SystemTime,
        now: Instant,
        last: &mut Instant,
    ) -> Vec<(KeyCode, bool, Instant, usize, bool)> {
        events.sort_by_key(|(at, ..)| *at);
        let mut out = Vec::new();
        for &(at, source, key, down) in events.iter() {
            let age = wall.duration_since(at).unwrap_or_default();
            let at = now.checked_sub(age).unwrap_or(*last).max(*last).min(now);
            *last = at;
            let changed = self.held.contains(&(source, key)) != down;
            let logical = self.transition(source, key, down);
            if logical || (changed && super::MOUSE_BUTTON_CODES.contains(&key.code())) {
                out.push((key, down, at, source, logical));
            }
        }
        out
    }

    fn transition(&mut self, source: usize, key: KeyCode, down: bool) -> bool {
        if down {
            if !self.held.insert((source, key)) {
                return false;
            }
            let owners = self.owners.entry(key).or_default();
            *owners += 1;
            *owners == 1
        } else {
            if !self.held.remove(&(source, key)) {
                return false;
            }
            let owners = self.owners.entry(key).or_default();
            *owners -= 1;
            *owners == 0
        }
    }
}

pub(super) fn process_iteration<D: LoopDriver>(
    driver: &mut D,
    engine: &mut Engine,
    hold: &mut OutputHold,
    virt: &mut OutputDevices,
    out_buf: &mut Vec<EngineOutput>,
    clipboard: &super::super::clipboard_watch::ClipboardWatcher,
) -> Result<(), String> {
    let mut sink = VirtualEventSink { virt, input: None };
    let mut effects = RuntimeSideEffects {
        clipboard: Some(clipboard),
    };
    process_iteration_with(driver, engine, hold, &mut sink, &mut effects, out_buf)
}

pub(super) fn flush_out(
    virt: &mut OutputDevices,
    buf: &mut Vec<EngineOutput>,
) -> Result<(), String> {
    flush_out_tracked_virt(virt, buf).map(|_| ())
}

pub(super) fn flush_out_tracked_virt(
    virt: &mut OutputDevices,
    buf: &mut Vec<EngineOutput>,
) -> Result<bool, String> {
    let mut sink = VirtualEventSink { virt, input: None };
    let mut effects = RuntimeSideEffects { clipboard: None };
    flush_out_tracked(&mut sink, &mut effects, buf)
}

/// Delay before turning off the display so releasing the bound key or layer
/// modifier does not wake the monitor again at once.
const SCREEN_OFF_DELAY: Duration = Duration::from_millis(500);

fn schedule_screen_off(action: impl FnOnce() + Send + 'static) {
    // Stores `generation + 1` while a timer for that mapper generation is
    // pending, or `0` when idle. A mapper restart bumps `generation` so a
    // stale timer never blocks a new `turnOffScreen` press.
    static PENDING_GEN: AtomicU64 = AtomicU64::new(0);
    let generation = DBUS_GENERATION.load(Ordering::SeqCst);
    let token = generation.wrapping_add(1).max(1);
    if PENDING_GEN.swap(token, Ordering::AcqRel) == token {
        return;
    }
    let spawned = thread::Builder::new()
        .name("tecloid-screen-off".into())
        .spawn(move || {
            thread::sleep(SCREEN_OFF_DELAY);
            let _ = PENDING_GEN.compare_exchange(token, 0, Ordering::AcqRel, Ordering::Relaxed);
            if generation == DBUS_GENERATION.load(Ordering::SeqCst) {
                action();
            }
        });
    if let Err(error) = spawned {
        let _ = PENDING_GEN.compare_exchange(token, 0, Ordering::AcqRel, Ordering::Relaxed);
        report_action_failure(format!("Screen off failed: {error}"));
    }
}

/// Dispatch a resolved system action on the current OS/DE.
fn run_sys_action(action: &SystemAction) {
    match action {
        // Emitted through the output sink.
        SystemAction::Edit(_) | SystemAction::Keys(_) => {}
        SystemAction::Dbus(call) => {
            if call.is_turn_off_screen() {
                let call = call.clone();
                schedule_screen_off(move || call_dbus(&call));
                return;
            }
            if let Some(index) = call.layout_switch_index() {
                crate::keyboard_layout::anticipate_layout_index(index);
            }
            call_dbus(call);
        }
        SystemAction::Process(process) => super::super::commands::spawn_system(process.clone()),
        SystemAction::DetachedProcess(process) => {
            super::super::commands::spawn_detached(process.clone())
        }
        SystemAction::X11(action) => {
            if matches!(action, crate::platform::x11::X11Action::TurnOffScreen) {
                let action = *action;
                schedule_screen_off(move || run_x11(action));
                return;
            }
            if let crate::platform::x11::X11Action::SwitchLayout(group) = *action {
                crate::keyboard_layout::anticipate_layout_index(group);
            }
            run_x11(*action);
        }
        SystemAction::AppEvent(event) => {
            super::super::emit_app_event(event);
        }
    }
}

/// One queued X11 action with the generation and time it was queued at.
struct X11Job {
    action: crate::platform::x11::X11Action,
    generation: u64,
    queued: Instant,
}

fn spawn_x11_worker() -> Option<mpsc::SyncSender<X11Job>> {
    let (tx, rx) = mpsc::sync_channel::<X11Job>(WORKER_QUEUE);
    let spawned = thread::Builder::new()
        .name("tecloid-x11".into())
        .spawn(move || {
            let mut display = None;
            for job in rx {
                let action = job.action;
                // Same rule as D-Bus jobs: nothing runs after the mapper stops.
                if job.generation != DBUS_GENERATION.load(Ordering::SeqCst) {
                    continue;
                }
                if job.queued.elapsed() > DBUS_JOB_MAX_AGE {
                    report_action_failure(format!(
                        "{action:?} skipped: queued too long behind a slow system action"
                    ));
                    continue;
                }
                if display.is_none() {
                    display = crate::platform::x11::Display::open()
                        .map_err(report_action_failure)
                        .ok();
                }
                let Some(connection) = &display else { continue };
                match connection.run(action) {
                    Ok(()) => {
                        if matches!(action, crate::platform::x11::X11Action::SwitchLayout(_)) {
                            super::super::refresh_layout();
                        }
                        log::debug!("[mapper] x11 {action:?}");
                    }
                    Err(error) => {
                        // Only reopen on transport errors; logical rejections
                        // (missing desktop, no active window) keep the display.
                        if error.disconnect {
                            display = None;
                        }
                        if matches!(action, crate::platform::x11::X11Action::SwitchLayout(_)) {
                            super::super::refresh_layout();
                        }
                        report_action_failure(format!("{action:?}: {}", error.message));
                    }
                }
            }
        });
    if let Err(e) = spawned {
        log::debug!("[mapper] could not spawn x11 worker: {e}");
        return None;
    }
    Some(tx)
}

/// Queue an X11 request on the `tecloid-x11` worker, which keeps one
/// display connection, so a slow X server never blocks the input loop.
fn run_x11(action: crate::platform::x11::X11Action) {
    static TX: Mutex<Option<mpsc::SyncSender<X11Job>>> = Mutex::new(None);
    let mut job = X11Job {
        action,
        generation: DBUS_GENERATION.load(Ordering::SeqCst),
        queued: Instant::now(),
    };
    let mut slot = TX.lock().unwrap_or_else(|e| e.into_inner());
    for _ in 0..2 {
        if slot.is_none() {
            *slot = spawn_x11_worker();
        }
        let Some(tx) = slot.as_ref() else {
            break;
        };
        match tx.try_send(job) {
            Ok(()) => return,
            Err(mpsc::TrySendError::Disconnected(returned)) => {
                *slot = None;
                job = returned;
            }
            Err(mpsc::TrySendError::Full(_)) => break,
        }
    }
    report_action_failure(format!(
        "System action queue unavailable or full: {action:?}"
    ));
}

/// Mapper generation of D-Bus jobs. Stopping the mapper bumps it, so calls
/// queued by that mapper never run after remapping is off.
static DBUS_GENERATION: AtomicU64 = AtomicU64::new(0);
/// A queued call older than this is dropped: it waited behind a slow call
/// and would fire long after the key press that requested it.
const DBUS_JOB_MAX_AGE: Duration = Duration::from_secs(2);

/// Drop every D-Bus call that has been queued but not started yet.
pub(super) fn invalidate_pending_dbus_calls() {
    DBUS_GENERATION.fetch_add(1, Ordering::SeqCst);
}

/// One queued D-Bus call with the generation and time it was queued at.
struct DbusJob {
    call: DbusCall,
    generation: u64,
    queued: Instant,
}

fn spawn_dbus_worker() -> Option<mpsc::SyncSender<DbusJob>> {
    let (tx, rx) = mpsc::sync_channel(WORKER_QUEUE);
    if let Err(e) = thread::Builder::new()
        .name("tecloid-dbus".into())
        .spawn(move || {
            run_dbus_worker(rx, &mut SessionBus::default(), &DBUS_GENERATION, |error| {
                report_action_failure(error)
            })
        })
    {
        log::debug!("[mapper] could not spawn dbus worker: {e}");
        return None;
    }
    Some(tx)
}

/// Enqueue a DBus call on the dedicated `tecloid-dbus` worker. Calls stay
/// ordered among themselves (macros rely on that) but never block the
/// side-effect worker, so a hung DBus service cannot stall text
/// injection or shell commands queued after it.
fn call_dbus(call: &DbusCall) {
    static TX: Mutex<Option<mpsc::SyncSender<DbusJob>>> = Mutex::new(None);
    let mut job = DbusJob {
        call: call.clone(),
        generation: DBUS_GENERATION.load(Ordering::SeqCst),
        queued: Instant::now(),
    };
    let mut slot = TX.lock().unwrap_or_else(|e| e.into_inner());
    for _ in 0..2 {
        if slot.is_none() {
            *slot = spawn_dbus_worker();
        }
        let Some(tx) = slot.as_ref() else {
            break;
        };
        match tx.try_send(job) {
            Ok(()) => return,
            Err(mpsc::TrySendError::Disconnected(returned)) => {
                *slot = None;
                job = returned;
            }
            Err(mpsc::TrySendError::Full(_)) => break,
        }
    }
    report_action_failure(format!(
        "System action queue unavailable or full: {}.{}",
        call.destination, call.method
    ));
    log::debug!(
        "[mapper] dbus {}.{} dropped (worker unavailable)",
        call.destination,
        call.method
    );
}

/// Failure of one D-Bus call.
#[derive(Debug)]
struct DbusFailure {
    message: String,
    /// The connection is unusable; the next call reconnects.
    reconnect: bool,
}

/// Where the worker sends calls; a test substitutes a delayed transport.
trait DbusTransport {
    fn call(&mut self, call: &DbusCall) -> Result<(), DbusFailure>;
}

/// The session bus. The connection's method timeout ends a hung call in
/// the worker itself, so no abandoned call thread keeps running.
#[derive(Default)]
struct SessionBus(Option<zbus::blocking::Connection>);

impl DbusTransport for SessionBus {
    fn call(&mut self, call: &DbusCall) -> Result<(), DbusFailure> {
        // One long-lived session connection instead of a connection per call.
        let conn = match &self.0 {
            Some(conn) => conn.clone(),
            None => {
                let conn = zbus::blocking::connection::Builder::session()
                    .map(|builder| builder.method_timeout(DBUS_CALL_TIMEOUT))
                    .and_then(|builder| builder.build())
                    .map_err(|e| DbusFailure {
                        message: format!("Cannot connect to session bus: {e}"),
                        reconnect: true,
                    })?;
                self.0 = Some(conn.clone());
                conn
            }
        };
        let reply = dispatch_dbus_call(&conn, call).map_err(|e| {
            // Method-level errors keep the connection; anything else
            // (transport, serialization, timeout) forces a reconnect.
            let reconnect = !matches!(e, zbus::Error::MethodError(..));
            if reconnect {
                self.0 = None;
            }
            DbusFailure {
                message: format!("{}.{} failed: {e}", call.destination, call.method),
                reconnect,
            }
        })?;
        // KDE's `org.kde.KeyboardLayouts.setLayout(u32) -> bool` returns false
        // when the requested layout index is not configured.
        if call.is_kde_set_layout() && reply.body().deserialize::<bool>().ok() == Some(false) {
            let slot = call.layout_switch_index().map_or(0, |index| index + 1);
            return Err(DbusFailure {
                message: format!("KDE keyboard layout {slot} is not configured"),
                reconnect: false,
            });
        }
        Ok(())
    }
}

fn run_dbus_worker(
    rx: mpsc::Receiver<DbusJob>,
    transport: &mut dyn DbusTransport,
    generation: &AtomicU64,
    report: impl Fn(String),
) {
    for job in rx {
        let call = &job.call;
        if job.generation != generation.load(Ordering::SeqCst) {
            log::debug!(
                "[mapper] dbus {}.{} skipped: mapper stopped",
                call.destination,
                call.method
            );
            continue;
        }
        if job.queued.elapsed() > DBUS_JOB_MAX_AGE {
            report(format!(
                "{}.{} skipped: queued too long behind a slow system action",
                call.destination, call.method
            ));
            continue;
        }
        match transport.call(call) {
            Ok(()) => {
                if call.switches_layout() {
                    super::super::refresh_layout();
                }
                log::debug!(
                    "[mapper] dbus {} {} {}.{}",
                    call.destination,
                    call.path,
                    call.interface.as_deref().unwrap_or(""),
                    call.method,
                );
            }
            Err(failure) => {
                if call.switches_layout() {
                    super::super::refresh_layout();
                }
                log::debug!(
                    "[mapper] dbus {} (reconnect: {})",
                    failure.message,
                    failure.reconnect
                );
                report(failure.message);
            }
        }
    }
}

fn report_action_failure(error: String) {
    crate::events::emit(crate::events::CoreEvent::MapperActionFailed(error));
}

fn dispatch_dbus_call(
    conn: &zbus::blocking::Connection,
    call: &DbusCall,
) -> zbus::Result<zbus::Message> {
    use zbus::zvariant::StructureBuilder;

    if call.args.is_empty() {
        return conn.call_method(
            Some(call.destination.as_str()),
            call.path.as_str(),
            call.interface.as_deref(),
            call.method.as_str(),
            &(),
        );
    }
    let mut b = StructureBuilder::new();
    for a in &call.args {
        b = match a {
            DbusArg::U32(v) => b.add_field(*v),
            DbusArg::I32(v) => b.add_field(*v),
            DbusArg::Str(s) => b.add_field(s.clone()),
            DbusArg::EmptyVariants => b.add_field(Vec::<zbus::zvariant::OwnedValue>::new()),
            DbusArg::EmptyVariantDict => b.add_field(std::collections::HashMap::<
                String,
                zbus::zvariant::OwnedValue,
            >::new()),
        };
    }
    let body = b.build()?;
    conn.call_method(
        Some(call.destination.as_str()),
        call.path.as_str(),
        call.interface.as_deref(),
        call.method.as_str(),
        &body,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    /// Records calls; the first one blocks until released, like a hung
    /// D-Bus service.
    struct DelayedTransport {
        started: mpsc::Sender<String>,
        release: mpsc::Receiver<()>,
        first: bool,
    }

    impl DbusTransport for DelayedTransport {
        fn call(&mut self, call: &DbusCall) -> Result<(), DbusFailure> {
            let _ = self.started.send(call.method.clone());
            if std::mem::take(&mut self.first) {
                let _ = self.release.recv();
            }
            Ok(())
        }
    }

    fn dbus_job(method: &str, generation: &AtomicU64) -> DbusJob {
        DbusJob {
            call: DbusCall {
                destination: "org.example".into(),
                path: "/".into(),
                interface: None,
                method: method.into(),
                args: Vec::new(),
            },
            generation: generation.load(Ordering::SeqCst),
            queued: Instant::now(),
        }
    }

    /// A D-Bus worker on a [`DelayedTransport`] and its observation ends.
    struct DelayedWorker {
        jobs: mpsc::SyncSender<DbusJob>,
        started: mpsc::Receiver<String>,
        release: mpsc::Sender<()>,
        reports: mpsc::Receiver<String>,
        generation: &'static AtomicU64,
        worker: thread::JoinHandle<()>,
    }

    fn delayed_worker() -> DelayedWorker {
        let generation: &'static AtomicU64 = Box::leak(Box::new(AtomicU64::new(0)));
        let (jobs, rx) = mpsc::sync_channel(WORKER_QUEUE);
        let (started_tx, started) = mpsc::channel();
        let (release, release_rx) = mpsc::channel();
        let (report_tx, reports) = mpsc::channel();
        let worker = thread::spawn(move || {
            let mut transport = DelayedTransport {
                started: started_tx,
                release: release_rx,
                first: true,
            };
            run_dbus_worker(rx, &mut transport, generation, |error| {
                let _ = report_tx.send(error);
            });
        });
        DelayedWorker {
            jobs,
            started,
            release,
            reports,
            generation,
            worker,
        }
    }

    #[test]
    fn pointer_frames_keep_touch_tool_and_misc_codes() {
        use evdev::{EventType, InputEvent, KeyCode, MiscCode};
        let key = |code: KeyCode| InputEvent::new(EventType::KEY.0, code.0, 1);
        assert!(super::pointer_frame_event(&key(KeyCode::BTN_TOUCH)));
        assert!(super::pointer_frame_event(&key(KeyCode::BTN_TOOL_FINGER)));
        assert!(super::pointer_frame_event(&key(KeyCode::BTN_0)));
        // Mouse buttons and keys of a gaming mouse go to the engine.
        assert!(!super::pointer_frame_event(&key(KeyCode::BTN_LEFT)));
        assert!(!super::pointer_frame_event(&key(KeyCode::BTN_TASK)));
        assert!(!super::pointer_frame_event(&key(KeyCode::new(0x11f))));
        assert!(!super::pointer_frame_event(&key(KeyCode::KEY_A)));
        let misc = |code: MiscCode| InputEvent::new(EventType::MISC.0, code.0, 7);
        assert!(super::pointer_frame_event(&misc(MiscCode::MSC_TIMESTAMP)));
        assert!(!super::pointer_frame_event(&misc(MiscCode::MSC_SCAN)));
    }

    #[test]
    fn stopping_the_mapper_drops_dbus_calls_queued_behind_a_delayed_one() {
        let DelayedWorker {
            jobs,
            started,
            release,
            reports,
            generation,
            worker,
        } = delayed_worker();
        jobs.send(dbus_job("Slow", generation)).unwrap();
        assert_eq!(
            started.recv_timeout(Duration::from_secs(1)).unwrap(),
            "Slow"
        );
        jobs.send(dbus_job("Queued", generation)).unwrap();
        // The mapper stops while the first call is still in the transport.
        generation.fetch_add(1, Ordering::SeqCst);
        jobs.send(dbus_job("NextMapper", generation)).unwrap();
        release.send(()).unwrap();
        drop(jobs);
        worker.join().unwrap();
        assert_eq!(started.try_iter().collect::<Vec<_>>(), ["NextMapper"]);
        assert!(reports.try_recv().is_err());
    }

    #[test]
    fn stale_dbus_calls_are_reported_instead_of_run_late() {
        let DelayedWorker {
            jobs,
            started,
            release,
            reports,
            generation,
            worker,
        } = delayed_worker();
        jobs.send(dbus_job("Slow", generation)).unwrap();
        started.recv_timeout(Duration::from_secs(1)).unwrap();
        let mut stale = dbus_job("Stale", generation);
        stale.queued -= DBUS_JOB_MAX_AGE + Duration::from_millis(1);
        jobs.send(stale).unwrap();
        release.send(()).unwrap();
        drop(jobs);
        worker.join().unwrap();
        assert!(started.try_recv().is_err());
        assert!(reports.try_recv().unwrap().contains("Stale"));
    }

    #[test]
    fn disconnect_releases_only_mouse_ownership_and_pending_presses() {
        let mut keys = DeviceKeys::default();
        assert!(keys.transition(0, KeyCode::KEY_A, true));
        assert!(!keys.transition(1, KeyCode::KEY_A, true));
        assert!(keys.transition(1, KeyCode::BTN_LEFT, true));
        let now = Instant::now();
        let wall = SystemTime::now();
        let mut last = now;
        let mut events = vec![(wall, 1, KeyCode::BTN_RIGHT, true)];
        keys.release_source(1, &mut events, wall);
        let out = keys.merge(&mut events, wall, now, &mut last);
        assert!(
            out.iter()
                .any(|&(key, down, _, _, _)| key == KeyCode::BTN_LEFT && !down)
        );
        assert!(
            !out.iter()
                .any(|&(key, down, _, _, _)| key == KeyCode::KEY_A && !down)
        );
        assert!(!keys.held.iter().any(|&(owner, _)| owner == 1));
        assert!(keys.held.contains(&(0, KeyCode::KEY_A)));
        assert!(keys.transition(0, KeyCode::KEY_A, false));
    }

    /// A synthetic keyboard, or a mouse with a key, and its event node.
    fn synthetic_input(pointer: bool) -> (VirtualDevice, std::path::PathBuf) {
        let mut keys = evdev::AttributeSet::new();
        keys.insert(KeyCode::KEY_A);
        keys.insert(KeyCode::KEY_B);
        if pointer {
            keys.insert(KeyCode::BTN_LEFT);
            keys.insert(KeyCode::BTN_RIGHT);
        }
        let mut builder = VirtualDevice::builder()
            .unwrap()
            .name("Tecloid isolated mapper test")
            .with_keys(&keys)
            .unwrap();
        if pointer {
            let mut axes = AttributeSet::new();
            axes.insert(RelativeAxisCode::REL_X);
            axes.insert(RelativeAxisCode::REL_Y);
            builder = builder.with_relative_axes(&axes).unwrap();
        }
        let mut virt = builder.build().unwrap();
        let deadline = Instant::now() + Duration::from_secs(2);
        let path = loop {
            let candidate = virt
                .enumerate_dev_nodes_blocking()
                .unwrap()
                .filter_map(Result::ok)
                .find(|path| Device::open(path).is_ok());
            if let Some(path) = candidate {
                break path;
            }
            assert!(
                Instant::now() < deadline,
                "synthetic device did not become readable"
            );
            thread::sleep(Duration::from_millis(10));
        };
        (virt, path)
    }

    #[test]
    #[ignore = "requires /dev/uinput and access to synthetic /dev/input devices"]
    fn uinput_adapter_validates_roles_and_grabs_aliased_nodes_only_once() {
        use super::super::super::mouse::MouseStatus;
        use crate::config::model::DeviceRole;

        let (mut physical, path) = synthetic_input(true);
        let node = |path: &Path, role| SelectedNode {
            path: path.to_str().unwrap().to_owned(),
            role,
            identity: None,
            grab: None,
            status: MouseStatus::NotSelected,
        };

        assert!(matches!(
            node(&path, DeviceRole::Keyboard).open(&HashSet::new()),
            Err(MouseStatus::Unsupported)
        ));
        let (device, clone, id) = node(&path, DeviceRole::Mouse)
            .open(&HashSet::new())
            .unwrap();
        assert!(clone.is_some());

        let temp = tempfile::tempdir().unwrap();
        let alias = temp.path().join("alias");
        std::os::unix::fs::symlink(&path, &alias).unwrap();
        assert!(matches!(
            node(&alias, DeviceRole::Mouse).open(&HashSet::from([id])),
            Err(MouseStatus::Connected)
        ));
        assert!(matches!(
            node(&alias, DeviceRole::Mouse).open(&HashSet::new()),
            Err(MouseStatus::Unavailable)
        ));
        physical
            .emit(&[*KeyEvent::new(KeyCode::BTN_LEFT, 1)])
            .unwrap();
        assert!(matches!(
            node(&alias, DeviceRole::Mouse).open(&HashSet::new()),
            Err(MouseStatus::Ready)
        ));
        physical
            .emit(&[*KeyEvent::new(KeyCode::BTN_LEFT, 0)])
            .unwrap();
        drop(device);

        assert!(
            node(&alias, DeviceRole::Mouse)
                .open(&HashSet::new())
                .is_ok()
        );
    }

    #[test]
    #[ignore = "requires /dev/uinput and access to synthetic /dev/input devices"]
    fn uinput_adapter_orders_events_and_reconnects() {
        let (mut first, first_path) = synthetic_input(false);
        let (mut second, second_path) = synthetic_input(true);
        let mut first_input = Device::open(&first_path).unwrap();
        // Grab the synthetic keyboard before emitting anything: no test
        // keystroke may reach the user's compositor or focused window. The
        // driver grabs the synthetic mouse itself.
        first_input.grab().unwrap();
        let mouse_status = super::super::super::mouse::Monitor::default();
        let mut driver = MultiDeviceLoopDriver::new(
            Some(first_input),
            second_path.to_str(),
            MouseIdentity::default(),
            mouse_status.clone(),
            None,
        )
        .unwrap();
        assert_eq!(
            mouse_status.get(),
            super::super::super::mouse::MouseStatus::Connected
        );
        second.emit(&[*KeyEvent::new(KeyCode::KEY_B, 1)]).unwrap();
        thread::sleep(Duration::from_millis(2));
        first.emit(&[*KeyEvent::new(KeyCode::KEY_A, 1)]).unwrap();
        thread::sleep(Duration::from_millis(2));
        second.emit(&[*KeyEvent::new(KeyCode::KEY_B, 0)]).unwrap();
        thread::sleep(Duration::from_millis(2));
        first.emit(&[*KeyEvent::new(KeyCode::KEY_A, 0)]).unwrap();
        assert!(driver.wait(Duration::from_secs(1)).unwrap());
        let events = driver.fetch_timed_key_events().unwrap();
        assert_eq!(
            events
                .iter()
                .map(|(key, down, _)| (*key, *down))
                .collect::<Vec<_>>(),
            vec![
                (KeyCode::KEY_B, true),
                (KeyCode::KEY_A, true),
                (KeyCode::KEY_B, false),
                (KeyCode::KEY_A, false)
            ]
        );
        for pair in events.windows(2) {
            assert!(pair[1].2 > pair[0].2);
        }
        // An independent evdev client can grab both physical sources only while
        // consent owns input. No keystrokes are emitted during the ungrabbed gap.
        let mut observers: Vec<_> = [&mut first, &mut second]
            .into_iter()
            .map(|device| {
                let path = device
                    .enumerate_dev_nodes_blocking()
                    .unwrap()
                    .next()
                    .unwrap()
                    .unwrap();
                Device::open(path).unwrap()
            })
            .collect();
        for observer in &mut observers {
            assert_eq!(
                observer.grab().unwrap_err().raw_os_error(),
                Some(libc::EBUSY)
            );
        }
        assert!(driver.suspend_capture(true).unwrap());
        for observer in &mut observers {
            observer.grab().unwrap();
            observer.ungrab().unwrap();
        }
        assert!(driver.suspend_capture(false).unwrap());
        for observer in &mut observers {
            assert_eq!(
                observer.grab().unwrap_err().raw_os_error(),
                Some(libc::EBUSY)
            );
        }

        second.emit(&[*KeyEvent::new(KeyCode::KEY_B, 1)]).unwrap();
        assert!(driver.wait(Duration::from_secs(1)).unwrap());
        driver.fetch_timed_key_events().unwrap();
        drop(second);
        assert!(driver.wait(Duration::from_secs(1)).unwrap());
        let released = driver.fetch_timed_key_events().unwrap();
        assert!(
            released
                .iter()
                .any(|&(key, down, _)| key == KeyCode::KEY_B && !down)
        );
        assert!(driver.devices[1].is_none());
        assert_eq!(
            mouse_status.get(),
            super::super::super::mouse::MouseStatus::Missing
        );
        // The same mouse plugged in again, reached through a link.
        let (mut replacement, replacement_path) = synthetic_input(true);
        let temp = tempfile::tempdir().unwrap();
        let mouse_path = temp.path().join("mouse");
        std::os::unix::fs::symlink(replacement_path, &mouse_path).unwrap();
        driver.mouse_path = Some(mouse_path.to_str().unwrap().into());
        driver.next_mouse_retry = Instant::now();
        driver.wait(Duration::ZERO).unwrap();
        assert_eq!(
            mouse_status.get(),
            super::super::super::mouse::MouseStatus::Connected
        );
        assert!(
            driver.devices[1].is_some(),
            "mouse reconnected without keyboard input"
        );
        replacement
            .emit(&[*KeyEvent::new(KeyCode::KEY_B, 1)])
            .unwrap();
        assert!(driver.wait(Duration::from_secs(1)).unwrap());
        assert!(
            driver
                .fetch_timed_key_events()
                .unwrap()
                .iter()
                .any(|&(key, down, _)| key == KeyCode::KEY_B && down)
        );

        first.emit(&[*KeyEvent::new(KeyCode::KEY_A, 1)]).unwrap();
        assert!(driver.wait(Duration::from_secs(1)).unwrap());
        assert!(
            driver
                .fetch_timed_key_events()
                .unwrap()
                .iter()
                .any(|&(key, down, _)| key == KeyCode::KEY_A && down)
        );
    }

    #[test]
    #[ignore = "requires /dev/uinput and access to synthetic /dev/input devices"]
    fn uinput_adapter_captures_original_keys_without_leaking_a_release() {
        let (mut second, second_path) = synthetic_input(true);
        let mouse_status = super::super::super::mouse::Monitor::default();
        let mut driver = MultiDeviceLoopDriver::new(
            None,
            second_path.to_str(),
            MouseIdentity::default(),
            mouse_status.clone(),
            None,
        )
        .unwrap();
        assert_eq!(
            mouse_status.get(),
            super::super::super::mouse::MouseStatus::Connected
        );
        second
            .emit(&[*KeyEvent::new(KeyCode::BTN_LEFT, 1)])
            .unwrap();
        second
            .emit(&[*KeyEvent::new(KeyCode::BTN_LEFT, 0)])
            .unwrap();
        assert!(driver.wait(Duration::from_secs(1)).unwrap());
        assert_eq!(
            driver.fetch_key_events().unwrap(),
            vec![(KeyCode::BTN_LEFT, true), (KeyCode::BTN_LEFT, false)]
        );

        let capture = begin_editor_capture();
        second.emit(&[*KeyEvent::new(KeyCode::KEY_B, 1)]).unwrap();
        assert!(driver.fetch_key_events().unwrap().is_empty());
        assert_eq!(capture.try_next(), Some((KeyCode::KEY_B.code(), true)));
        drop(capture);
        second.emit(&[*KeyEvent::new(KeyCode::KEY_B, 0)]).unwrap();
        assert!(driver.fetch_key_events().unwrap().is_empty());
        second.emit(&[*KeyEvent::new(KeyCode::KEY_B, 1)]).unwrap();
        second.emit(&[*KeyEvent::new(KeyCode::KEY_B, 0)]).unwrap();
        assert_eq!(
            driver.fetch_key_events().unwrap(),
            vec![(KeyCode::KEY_B, true), (KeyCode::KEY_B, false)]
        );
    }

    #[test]
    #[ignore = "requires /dev/uinput and access to synthetic /dev/input devices"]
    fn uinput_adapter_routes_native_and_assigned_buttons_to_separate_outputs() {
        let (_physical, path) = synthetic_input(true);
        let driver = MultiDeviceLoopDriver::new(
            None,
            path.to_str(),
            MouseIdentity::default(),
            super::super::super::mouse::Monitor::default(),
            None,
        )
        .unwrap();
        let (keyboard, _) = synthetic_input(false);
        let mut output = OutputDevices {
            keyboard,
            keyboard_axes: None,
            mouse: driver.mouse_output.clone(),
            extra_outputs: driver.extra_outputs.clone(),
            native_button_sources: HashMap::new(),
            action_pointer: virtual_pointer(None, true).unwrap(),
            action_buttons_down: HashSet::new(),
        };
        let capture_output = |virt: &mut VirtualDevice| {
            let deadline = Instant::now() + Duration::from_secs(2);
            let mut input = loop {
                let device = virt
                    .enumerate_dev_nodes_blocking()
                    .unwrap()
                    .filter_map(Result::ok)
                    .find_map(|path| Device::open(path).ok());
                if let Some(device) = device {
                    break device;
                }
                assert!(
                    Instant::now() < deadline,
                    "virtual output did not become readable"
                );
                thread::sleep(Duration::from_millis(10));
            };
            input.grab().unwrap();
            input.set_nonblocking(true).unwrap();
            input
        };
        let mut native = capture_output(output.mouse.lock().unwrap().as_mut().unwrap());
        let (mut second_clone, _) = synthetic_input(true);
        let mut second_native = capture_output(&mut second_clone);
        output.extra_outputs.lock().unwrap().insert(2, second_clone);
        let mut actions = capture_output(&mut output.action_pointer);
        let mut sink = VirtualEventSink {
            virt: &mut output,
            input: None,
        };
        sink.physical_input(KeyCode::BTN_LEFT, Some(1));
        sink.emit(&[(KeyCode::BTN_LEFT, true)]).unwrap();
        sink.emit_action(KeyCode::BTN_LEFT, true).unwrap();
        sink.overlapping_button(2, KeyCode::BTN_LEFT, true).unwrap();
        sink.overlapping_button(1, KeyCode::BTN_LEFT, false)
            .unwrap();
        // The engine sends one final release for the remaining native
        // source and for the synthetic button.
        sink.emit(&[(KeyCode::BTN_LEFT, false)]).unwrap();
        sink.emit_action(KeyCode::BTN_TASK, true).unwrap();
        sink.emit_action(KeyCode::BTN_TASK, false).unwrap();
        let keys = |device: &mut Device| {
            device
                .fetch_events()
                .unwrap()
                .filter(|event| event.event_type() == EventType::KEY)
                .map(|event| (event.code(), event.value()))
                .collect::<Vec<_>>()
        };
        assert_eq!(
            keys(&mut native),
            [(KeyCode::BTN_LEFT.code(), 1), (KeyCode::BTN_LEFT.code(), 0)]
        );
        assert_eq!(
            keys(&mut second_native),
            [(KeyCode::BTN_LEFT.code(), 1), (KeyCode::BTN_LEFT.code(), 0)]
        );
        assert_eq!(
            keys(&mut actions),
            [
                (KeyCode::BTN_LEFT.code(), 1),
                (KeyCode::BTN_LEFT.code(), 0),
                (KeyCode::BTN_TASK.code(), 1),
                (KeyCode::BTN_TASK.code(), 0),
            ]
        );
    }

    #[test]
    fn events_are_merged_by_capture_time_and_keep_their_original_spacing() {
        let now = Instant::now();
        let wall = SystemTime::now();
        let mut events = vec![
            (wall - Duration::from_millis(5), 0, KeyCode::KEY_A, false),
            (wall - Duration::from_millis(25), 1, KeyCode::BTN_SIDE, true),
            (wall - Duration::from_millis(40), 0, KeyCode::KEY_A, true),
        ];
        let mut last = now - Duration::from_secs(1);
        let events = DeviceKeys::default().merge(&mut events, wall, now, &mut last);
        assert_eq!(
            events,
            vec![
                (
                    KeyCode::KEY_A,
                    true,
                    now - Duration::from_millis(40),
                    0,
                    true
                ),
                (
                    KeyCode::BTN_SIDE,
                    true,
                    now - Duration::from_millis(25),
                    1,
                    true
                ),
                (
                    KeyCode::KEY_A,
                    false,
                    now - Duration::from_millis(5),
                    0,
                    true
                ),
            ]
        );
    }

    #[test]
    fn independent_devices_share_ownership_without_duplicate_transitions() {
        for key in [KeyCode::KEY_LEFTCTRL, KeyCode::BTN_LEFT] {
            for [first_up, last_up] in [[2, 3], [3, 2]] {
                let mut keys = DeviceKeys::default();
                assert!(keys.transition(2, key, true));
                assert!(!keys.transition(2, key, true));
                assert!(!keys.transition(3, key, true));
                assert!(!keys.transition(first_up, key, false));
                assert!(!keys.transition(first_up, key, false));
                assert!(keys.transition(last_up, key, false));
            }
        }
    }

    #[test]
    fn app_actions_bypass_the_text_worker() {
        let (sent, received) = std::sync::mpsc::channel();
        let _events = crate::events::bus().subscribe(move |event| {
            if matches!(event, crate::events::CoreEvent::AppAction(name) if *name == crate::config::app_action::AppAction::parse("activateKeymap5").unwrap()) {
                sent.send(()).unwrap();
            }
        }).unwrap();
        RuntimeSideEffects { clipboard: None }.run_system(&SystemAction::AppEvent(
            crate::config::app_action::AppAction::parse("activateKeymap5").unwrap(),
        ));
        received.recv_timeout(Duration::from_secs(1)).unwrap();
    }
}
