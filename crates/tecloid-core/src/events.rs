//! Core → shell event delivery.
//!
//! The core emits events from background threads (mapper, watchers). Each
//! shell subscribes once at startup and forwards events to its own UI
//! runtime (for example, Slint `invoke_from_event_loop`). This is the
//! only notification channel out of the core.

use crate::active_window::ActiveWindow;
use crate::gamemode::GameModeStatus;
use crate::keyboard_layout::KeyboardLayoutInfo;
use std::collections::VecDeque;
use std::sync::{
    Arc, Condvar, Mutex, OnceLock, Weak,
    atomic::{AtomicBool, AtomicU64, Ordering},
};
use std::time::{Duration, Instant};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CoreEvent {
    /// Tecloid emitted a copy shortcut; clipboard contents are not verified.
    CopyCommandSent,
    /// The OS keyboard layout changed; `None` means detection became unavailable.
    LayoutChanged(Option<KeyboardLayoutInfo>),
    /// Game-mode detection produced a new status.
    GameModeChanged(GameModeStatus),
    /// The focused window changed (`None` when it cannot be detected).
    ActiveWindowChanged(Option<ActiveWindow>),
    /// The mapper thread stopped on its own; the payload is the reason.
    MapperStopped(String),
    /// Keyboard or mouse availability changed while the mapper thread remains alive.
    MapperDeviceChanged,
    /// The topmost held mapper layer changed; `None` when no layer is held.
    ActiveLayerChanged(Option<String>),
    /// A key was pressed inside the held layer.
    LayerKeyPressed,
    /// An application action requested by the mapper.
    AppAction(crate::config::app_action::AppAction),
    CommandLaunchResult {
        script: String,
        result: Result<(), String>,
    },
    /// A `text:` action was not typed.
    TextInputFailed(TextInputFailure),
    /// Literal text for a native window owned by this process.
    #[cfg(target_os = "windows")]
    LocalTextInput { window: isize, text: String },
    /// A mapper system action could not be submitted or executed.
    MapperActionFailed(String),
    /// A bound action cannot run on this OS or desktop and was skipped;
    /// the payload is the action string.
    ActionUnavailable(String),
    /// A macro run was rejected or stopped before completing.
    MacroRunFailed(MacroRunFailure),
    /// Keys typed after a text were dropped: the text took too long to type.
    TypingDiscarded,
    /// The desktop's high-contrast or reduced-motion preference changed.
    SystemAccessibilityChanged(crate::platform::accessibility::SystemAccessibility),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MacroRunFailure {
    QueueFull,
    Timeout,
    Command,
}

/// Why a `text:` action was not typed. Details are untranslated.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TextInputFailure {
    /// The active keyboard layout lacks a character of the text.
    MissingCharacters,
    /// The focused field does not accept text from the GNOME input method.
    NoInputContext,
    /// The active keyboard layout is unknown, so keys cannot be chosen.
    LayoutUnknown,
    /// The input backend could not start or stopped working.
    BackendUnavailable(String),
    /// The destination lost focus or could not be identified.
    DestinationChanged,
    /// Safe clipboard access or the paste transfer failed.
    Clipboard(String),
    /// Native input failed or was interrupted (permissions, modifiers or injection).
    NativeInput(String),
    /// The external typing tool failed.
    Tool(String),
}

/// Recovery category of a clipboard transport error. Details remain diagnostic.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClipboardFailureKind {
    PreservationLimit,
    Permission,
    NotConsumed,
    Sensitive,
    Other,
}

impl ClipboardFailureKind {
    pub fn from_detail(detail: &str) -> Self {
        if detail.contains("sensitive clipboard") {
            Self::Sensitive
        } else if detail.contains("too large")
            || detail.contains("too many")
            || detail.contains("owner timed out")
            || detail.contains("saving clipboard timed out")
        {
            Self::PreservationLimit
        } else if detail.contains("permission") || detail.contains("RequestClipboard") {
            Self::Permission
        } else if detail.contains("not consumed")
            || detail.contains("text transfer did not complete")
            || detail.contains("did not read the clipboard")
        {
            Self::NotConsumed
        } else {
            Self::Other
        }
    }
}

/// States and diagnostics are coalesced. Requests retain order within a bounded
/// queue; overload evicts the oldest request. Producers never wait for callbacks.
type Listeners = Mutex<Vec<Arc<Listener>>>;

const PENDING_LIMIT: usize = 256;
/// Longest useful delay for an interactive mapper request.
const APP_ACTION_MAX_AGE: Duration = Duration::from_secs(1);

/// Origin of a delivery, retained across a shell's asynchronous UI dispatch.
#[derive(Clone, Copy)]
pub struct EventContext {
    created: Instant,
    generation: u64,
}

impl EventContext {
    /// Application requests expire and cannot outlive their mapper session.
    pub fn action_is_current(self, bus: &EventBus) -> bool {
        self.generation == bus.action_generation() && self.created.elapsed() <= APP_ACTION_MAX_AGE
    }
}

struct PendingEvent {
    event: CoreEvent,
    created: Instant,
    generation: u64,
}

#[derive(Default)]
struct Pending {
    events: Mutex<VecDeque<PendingEvent>>,
    ready: Condvar,
}

impl CoreEvent {
    fn state_key(&self) -> Option<u8> {
        Some(match self {
            Self::LayoutChanged(_) => 0,
            Self::GameModeChanged(_) => 1,
            Self::ActiveWindowChanged(_) => 2,
            Self::MapperDeviceChanged => 3,
            Self::ActiveLayerChanged(_) => 4,
            Self::LayerKeyPressed => 5,
            Self::CopyCommandSent => 12,
            Self::CommandLaunchResult { result: Ok(()), .. } => 6,
            Self::CommandLaunchResult { result: Err(_), .. } => 11,
            Self::TextInputFailed(_) => 7,
            Self::MapperActionFailed(_) => 8,
            Self::ActionUnavailable(_) => 9,
            Self::MacroRunFailed(_) => 10,
            _ => return None,
        })
    }
}

struct Listener {
    pending: Arc<Pending>,
    active: Arc<AtomicBool>,
}

/// Keeps a callback subscribed. Dropping it revokes queued delivery without
/// waiting for a callback that may already be running.
#[must_use = "dropping the subscription stops event delivery"]
pub struct Subscription {
    listener: Arc<Listener>,
    listeners: Weak<Listeners>,
}

impl Drop for Subscription {
    fn drop(&mut self) {
        // Synchronize with the consumer's condition-variable wait.
        let guard = self
            .listener
            .pending
            .events
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        self.listener.active.store(false, Ordering::Release);
        self.listener.pending.ready.notify_one();
        drop(guard);
        if let Some(listeners) = self.listeners.upgrade() {
            listeners
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .retain(|listener| !Arc::ptr_eq(listener, &self.listener));
        }
    }
}

#[derive(Clone, Default)]
pub struct EventBus {
    listeners: Arc<Listeners>,
    action_generation: Arc<AtomicU64>,
}

impl EventBus {
    /// Deliver events in order on this subscription's worker thread. Slow or
    /// panicking callbacks cannot block or unwind through an emitting thread.
    pub fn subscribe(
        &self,
        listener: impl Fn(&CoreEvent) + Send + 'static,
    ) -> Result<Subscription, String> {
        self.subscribe_with_context(move |event, _| listener(event))
    }

    /// Subscribe with origin metadata for delivery through another asynchronous queue.
    pub fn subscribe_with_context(
        &self,
        listener: impl Fn(&CoreEvent, EventContext) + Send + 'static,
    ) -> Result<Subscription, String> {
        let pending = Arc::new(Pending::default());
        let receiving = pending.clone();
        let active = Arc::new(AtomicBool::new(true));
        let running = active.clone();
        let generation = self.action_generation.clone();
        std::thread::Builder::new()
            .name("tecloid-events".into())
            .spawn(move || {
                loop {
                    let event = {
                        let mut events = receiving.events.lock().unwrap_or_else(|e| e.into_inner());
                        while events.is_empty() && running.load(Ordering::Acquire) {
                            events = receiving
                                .ready
                                .wait(events)
                                .unwrap_or_else(|e| e.into_inner());
                        }
                        if !running.load(Ordering::Acquire) {
                            break;
                        }
                        let Some(event) = events.pop_front() else {
                            continue;
                        };
                        event
                    };
                    if matches!(event.event, CoreEvent::AppAction(_))
                        && (event.generation != generation.load(Ordering::Acquire)
                            || event.created.elapsed() > APP_ACTION_MAX_AGE)
                    {
                        continue;
                    }
                    if std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                        listener(
                            &event.event,
                            EventContext {
                                created: event.created,
                                generation: event.generation,
                            },
                        )
                    }))
                    .is_err()
                    {
                        log::error!("core event subscriber panicked");
                    }
                }
            })
            .map_err(|error| format!("start event subscriber: {error}"))?;
        let listener = Arc::new(Listener { pending, active });
        self.listeners
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .push(listener.clone());
        Ok(Subscription {
            listener,
            listeners: Arc::downgrade(&self.listeners),
        })
    }

    /// Invalidate application requests when their mapper is stopped or restarted.
    pub(crate) fn discard_app_actions(&self) {
        self.action_generation.fetch_add(1, Ordering::AcqRel);
    }

    fn action_generation(&self) -> u64 {
        self.action_generation.load(Ordering::Acquire)
    }

    pub fn emit(&self, event: CoreEvent) {
        if matches!(event, CoreEvent::MapperStopped(_)) {
            self.discard_app_actions();
        }
        let generation = self.action_generation();
        let created = Instant::now();
        let listeners = self
            .listeners
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .clone();
        for listener in listeners {
            if listener.active.load(Ordering::Acquire) {
                let mut events = listener
                    .pending
                    .events
                    .lock()
                    .unwrap_or_else(|e| e.into_inner());
                if let Some(key) = event.state_key() {
                    // Remove the older notification and append the latest one so
                    // retained requests keep their relative ordering.
                    events.retain(|queued| queued.event.state_key() != Some(key));
                }
                if events.len() >= PENDING_LIMIT {
                    // Preserve the latest system state; shed old work first.
                    let index = events
                        .iter()
                        .position(|queued| queued.event.state_key().is_none())
                        .unwrap_or(0);
                    events.remove(index);
                }
                events.push_back(PendingEvent {
                    event: event.clone(),
                    created,
                    generation,
                });
                listener.pending.ready.notify_one();
            }
        }
    }
}

/// Process-wide bus used by the core. Shells subscribe to it at startup.
pub fn bus() -> &'static EventBus {
    static BUS: OnceLock<EventBus> = OnceLock::new();
    BUS.get_or_init(EventBus::default)
}

pub fn emit(event: CoreEvent) {
    #[cfg(test)]
    if test_support::route(&event) {
        return;
    }
    bus().emit(event);
}

#[cfg(test)]
pub(crate) mod test_support;

#[cfg(test)]
mod tests {
    use super::*;
    use std::{sync::mpsc, time::Duration};

    #[test]
    fn action_context_expires_and_cannot_cross_mapper_sessions() {
        let bus = EventBus::default();
        let context = EventContext {
            created: Instant::now(),
            generation: bus.action_generation(),
        };
        assert!(context.action_is_current(&bus));
        let expired = EventContext {
            created: Instant::now() - APP_ACTION_MAX_AGE - Duration::from_millis(1),
            ..context
        };
        assert!(!expired.action_is_current(&bus));
        bus.discard_app_actions();
        assert!(!context.action_is_current(&bus));
    }

    #[test]
    fn overload_bounds_requests_and_discards_old_mapper_actions() {
        let bus = EventBus::default();
        let (entered, entry) = mpsc::channel();
        let (release, wait) = mpsc::channel();
        let (tx, rx) = mpsc::channel();
        let subscription = bus
            .subscribe(move |event| {
                if matches!(event, CoreEvent::LayerKeyPressed) {
                    entered.send(()).unwrap();
                    wait.recv().unwrap();
                } else {
                    tx.send(event.clone()).unwrap();
                }
            })
            .unwrap();
        bus.emit(CoreEvent::LayerKeyPressed);
        entry.recv_timeout(Duration::from_secs(1)).unwrap();
        for _ in 0..PENDING_LIMIT * 4 {
            bus.emit(CoreEvent::AppAction(
                crate::config::app_action::AppAction::ShowAppWindow,
            ));
            bus.emit(CoreEvent::ActionUnavailable("sys:test".into()));
        }
        assert_eq!(
            subscription.listener.pending.events.lock().unwrap().len(),
            PENDING_LIMIT
        );
        bus.discard_app_actions();
        bus.emit(CoreEvent::MapperDeviceChanged);
        release.send(()).unwrap();
        assert!(matches!(
            rx.recv_timeout(Duration::from_secs(1)).unwrap(),
            CoreEvent::ActionUnavailable(_)
        ));
        assert_eq!(
            rx.recv_timeout(Duration::from_secs(1)).unwrap(),
            CoreEvent::MapperDeviceChanged
        );
        assert!(rx.recv_timeout(Duration::from_millis(20)).is_err());
    }

    #[test]
    fn delivers_in_order_and_unsubscribes_on_drop() {
        let bus = EventBus::default();
        let (tx, rx) = mpsc::channel();
        let subscription = bus
            .subscribe(move |event| tx.send(event.clone()).unwrap())
            .unwrap();
        bus.emit(CoreEvent::MapperStopped("first".into()));
        bus.emit(CoreEvent::MapperStopped("second".into()));
        assert_eq!(
            rx.recv_timeout(Duration::from_secs(1)).unwrap(),
            CoreEvent::MapperStopped("first".into())
        );
        assert_eq!(
            rx.recv_timeout(Duration::from_secs(1)).unwrap(),
            CoreEvent::MapperStopped("second".into())
        );
        drop(subscription);
        assert!(bus.listeners.lock().unwrap().is_empty());
        bus.emit(CoreEvent::LayerKeyPressed);
        assert!(rx.recv_timeout(Duration::from_secs(1)).is_err());
    }

    #[test]
    fn blocked_subscriber_cannot_block_producers_or_other_subscribers() {
        let bus = EventBus::default();
        let (entered, entry) = mpsc::channel();
        let (release, wait) = mpsc::channel();
        let slow = bus
            .subscribe(move |_| {
                entered.send(()).unwrap();
                wait.recv().unwrap();
            })
            .unwrap();
        bus.emit(CoreEvent::LayerKeyPressed);
        entry.recv_timeout(Duration::from_secs(1)).unwrap();
        let (tx, rx) = mpsc::channel();
        let _fast = bus
            .subscribe(move |_| {
                tx.send(()).unwrap();
            })
            .unwrap();
        let producer_bus = bus.clone();
        let (done_tx, done_rx) = mpsc::channel();
        let producer = std::thread::spawn(move || {
            for _ in 0..2048 {
                producer_bus.emit(CoreEvent::LayerKeyPressed);
            }
            let _ = done_tx.send(());
        });
        let delivered = rx.recv_timeout(Duration::from_secs(2));
        let completed = done_rx.recv_timeout(Duration::from_secs(2));
        drop(slow);
        let _ = release.send(());
        delivered.expect("slow subscriber blocked another subscriber");
        completed.expect("slow subscriber blocked the producer");
        producer.join().unwrap();
    }

    #[test]
    fn panicking_callback_does_not_stop_later_delivery() {
        let bus = EventBus::default();
        let (tx, rx) = mpsc::channel();
        let _subscription = bus
            .subscribe(move |event| {
                if matches!(event, CoreEvent::LayerKeyPressed) {
                    panic!("subscriber failure");
                }
                tx.send(()).unwrap();
            })
            .unwrap();
        bus.emit(CoreEvent::LayerKeyPressed);
        bus.emit(CoreEvent::MapperDeviceChanged);
        rx.recv_timeout(Duration::from_secs(1)).unwrap();
    }
    #[test]
    fn overload_coalesces_state_without_dropping_requests() {
        let bus = EventBus::default();
        let (entered, entry) = mpsc::channel();
        let (release, wait) = mpsc::channel();
        let (tx, rx) = mpsc::channel();
        let _subscription = bus
            .subscribe(move |event| {
                if matches!(event, CoreEvent::LayerKeyPressed) {
                    entered.send(()).unwrap();
                    wait.recv().unwrap();
                } else {
                    tx.send(event.clone()).unwrap();
                }
            })
            .unwrap();
        bus.emit(CoreEvent::LayerKeyPressed);
        entry.recv_timeout(Duration::from_secs(1)).unwrap();
        for n in 0..64 {
            bus.emit(CoreEvent::ActiveLayerChanged(Some(n.to_string())));
            bus.emit(CoreEvent::MapperStopped(n.to_string()));
        }
        release.send(()).unwrap();
        let events: Vec<_> = (0..65)
            .map(|_| rx.recv_timeout(Duration::from_secs(2)).unwrap())
            .collect();
        let requests: Vec<_> = events
            .iter()
            .filter_map(|event| match event {
                CoreEvent::MapperStopped(reason) => Some(reason.clone()),
                _ => None,
            })
            .collect();
        assert_eq!(requests, (0..64).map(|n| n.to_string()).collect::<Vec<_>>());
        assert_eq!(
            events
                .iter()
                .filter(|event| matches!(event, CoreEvent::ActiveLayerChanged(_)))
                .count(),
            1
        );
    }
}
