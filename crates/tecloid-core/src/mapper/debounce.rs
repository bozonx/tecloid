//! Hardware switch-chatter filter for grabbed keyboards.
//!
//! On Linux, `EVIOCGRAB` bypasses `libinput`'s `evdev-debounce` state machine,
//! so raw mechanical contact bounce (`1–8 ms` micro-breaks while holding a key,
//! or extra `down → up` pulses as a switch springs back) reaches the mapper
//! directly. This filter absorbs both without adding latency to normal key
//! presses:
//!   * **Initial press**: delivered immediately (`0 ms` delay) when the key is
//!     not in post-release cooldown.
//!   * Releases settle for 12 ms (25 ms for Caps Lock). A re-press
//!     within this interval bridges a loss of contact during a hold.
//!   * Re-presses within 25 ms of release are checked for short pulses.
//!     Caps Lock and Backspace use a 50 ms window. A re-press starting
//!     inside it gets at least 12 ms to settle, even across the boundary.
//!     Backspace after a new modifier gets 20 ms.
//!
//! Subsequent keyboard events, mouse clicks, and scroll wheel frames while a
//! transition settles stay ordered behind it with their original hardware
//! timestamps preserved. Pure pointer motion bypasses the queue so cursor
//! movement keeps zero latency.

use super::key_code::KeyCode;
use super::keys::MOUSE_BUTTON_CODES;
use super::output::DriverInput;
use std::collections::{HashMap, VecDeque};
use std::time::{Duration, Instant};

/// Window during which a `up → down` micro-break on a held key cancels out.
/// Matches `libinput`'s `DEBOUNCE_TIME_SPURIOUS` (12 ms), covering 125 Hz USB
/// and BLE polling intervals without delaying initial key presses.
pub(super) const RELEASE_SETTLE: Duration = Duration::from_millis(12);

/// Window after a physical release timestamp during which a short `down → up`
/// bounce pulse on the same switch is suppressed (matches `libinput`'s 25 ms).
pub(super) const REPRESS_COOLDOWN: Duration = Duration::from_millis(25);

/// Maximum span from the original release across chained bounce extensions, so
/// a continuously chattering switch cannot lock out a genuine re-press.
pub(super) const MAX_COOLDOWN_SPAN: Duration = Duration::from_millis(50);

#[derive(Clone, Copy)]
struct Cooldown {
    until: Instant,
    max_until: Instant,
}

fn extended_cooldown(key: KeyCode) -> bool {
    matches!(key, KeyCode::KEY_CAPSLOCK | KeyCode::KEY_BACKSPACE)
}

enum QueuedItem {
    Ready(DriverInput),
    SettlingRelease {
        key: KeyCode,
        at: Instant,
        settle_at: Instant,
        #[cfg(target_os = "linux")]
        source: Option<usize>,
    },
    SettlingPress {
        key: KeyCode,
        at: Instant,
        settle_at: Instant,
        #[cfg(target_os = "linux")]
        source: Option<usize>,
    },
}

#[derive(Default)]
pub(super) struct KeyDebouncer {
    queue: VecDeque<QueuedItem>,
    last_modifier: Option<Instant>,
    cooldown: HashMap<KeyCode, Cooldown>,
}

impl KeyDebouncer {
    pub(super) fn clear(&mut self) {
        self.last_modifier = None;
        self.queue.clear();
        self.cooldown.clear();
    }

    /// Nearest instant at which a buffered press or release finishes settling.
    pub(super) fn next_deadline(&self) -> Option<Instant> {
        self.queue
            .iter()
            .filter_map(|item| match item {
                QueuedItem::SettlingRelease { settle_at, .. }
                | QueuedItem::SettlingPress { settle_at, .. } => Some(*settle_at),
                QueuedItem::Ready(_) => None,
            })
            .min()
    }

    /// Oldest transition still blocking delivery.
    /// A deferred re-press can decide a hold just like a release.
    pub(super) fn settling_since(&self) -> Option<Instant> {
        self.queue
            .iter()
            .filter_map(|item| match item {
                QueuedItem::SettlingRelease { at, .. } | QueuedItem::SettlingPress { at, .. } => {
                    Some(*at)
                }
                _ => None,
            })
            .min()
    }

    /// Filter one batch of raw driver inputs and flush everything settled by `now`.
    #[cfg(any(target_os = "windows", test))]
    pub(super) fn process(
        &mut self,
        inputs: impl IntoIterator<Item = DriverInput>,
        now: Instant,
    ) -> Vec<DriverInput> {
        self.process_tagged(inputs.into_iter().map(|input| (input, true)), now)
    }

    /// Filter one batch where each input states whether it came from a live
    /// physical switch (`true`) or a virtual/disconnect source (`false`).
    pub(super) fn process_tagged(
        &mut self,
        inputs: impl IntoIterator<Item = (DriverInput, bool)>,
        now: Instant,
    ) -> Vec<DriverInput> {
        let mut out = Vec::new();
        for (input, physical_switch) in inputs {
            if let DriverInput::Key { key, down, at, .. } = &input
                && physical_switch && !is_mouse_button(*key)
            {
                log::debug!(target: "tecloid_core::mapper::debounce", "raw {key:?} down={down} at={at:?}");
                if *down && super::output::is_modifier(*key) {
                    self.last_modifier = Some(*at);
                }
            }
            self.ingest(input, physical_switch, &mut out);
        }
        self.flush_settled(now, &mut out);
        self.cooldown.retain(|_, cd| cd.until > now);
        if log::log_enabled!(target: "tecloid_core::mapper::debounce", log::Level::Debug) {
            for input in &out {
                if let DriverInput::Key { key, down, at, .. } = input {
                    log::debug!(target: "tecloid_core::mapper::debounce", "accepted {key:?} down={down} at={at:?}");
                }
            }
        }
        out
    }

    fn ingest(&mut self, input: DriverInput, physical_switch: bool, out: &mut Vec<DriverInput>) {
        if is_pure_pointer_motion(&input) {
            out.push(input);
            return;
        }
        // A single hardware frame can report several keys at the same
        // timestamp. Give every switch a chance to cancel its bounce at
        // the deadline before settling that timestamp at the end of the batch.
        if let Some(at) = input_timestamp(&input) {
            self.flush_settled_before(at, out);
        }
        if !physical_switch {
            if let DriverInput::Key { key, down, .. } = &input
                && !is_mouse_button(*key)
            {
                if !*down {
                    if self.cancel_settling_press(*key) {
                        return;
                    }
                    let _ = self.cancel_settling_release(*key);
                    self.cooldown.remove(key);
                } else {
                    let _ = self.cancel_settling_release(*key);
                }
            }
            if self.queue.is_empty() {
                out.push(input);
            } else {
                self.queue.push_back(QueuedItem::Ready(input));
            }
            return;
        }
        match input {
            DriverInput::Key {
                key,
                down,
                at,
                #[cfg(target_os = "linux")]
                source,
            } if !is_mouse_button(key) => {
                if down {
                    if self.cancel_settling_release(key) {
                        return;
                    }
                    if self.has_settling_press(key) {
                        return;
                    }
                    if let Some(cd) = self.cooldown.get_mut(&key)
                        && at < cd.until
                    {
                        // A bouncing Backspace can become a shortcut on a newly
                        // pressed modifier. Leave ordinary repeats unchanged.
                        let stable = if key == KeyCode::KEY_BACKSPACE
                            && self.last_modifier.is_some_and(|m| m + MAX_COOLDOWN_SPAN >= cd.max_until)
                        {
                            at + Duration::from_millis(20)
                        } else {
                            at + RELEASE_SETTLE
                        };
                        let settle_at = if extended_cooldown(key) {
                            // Only this pulse may outlive the window. A later
                            // press must not inherit its extended deadline.
                            stable
                        } else {
                            cd.until = cd.until.max(stable.min(cd.max_until));
                            cd.until
                        };
                        self.queue.push_back(QueuedItem::SettlingPress {
                            key,
                            at,
                            settle_at,
                            #[cfg(target_os = "linux")]
                            source,
                        });
                        return;
                    }
                    self.cooldown.remove(&key);
                    let ready = DriverInput::Key {
                        key,
                        down: true,
                        at,
                        #[cfg(target_os = "linux")]
                        source,
                    };
                    if self.queue.is_empty() {
                        out.push(ready);
                    } else {
                        self.queue.push_back(QueuedItem::Ready(ready));
                    }
                } else {
                    if self.cancel_settling_press(key) {
                        if let Some(cd) = self.cooldown.get_mut(&key) {
                            cd.until = cd.until.max((at + REPRESS_COOLDOWN).min(cd.max_until));
                        }
                        return;
                    }
                    if self.has_settling_release(key) {
                        return;
                    }
                    self.queue.push_back(QueuedItem::SettlingRelease {
                        key,
                        at,
                        settle_at: at
                            + if key == KeyCode::KEY_CAPSLOCK {
                                REPRESS_COOLDOWN
                            } else {
                                RELEASE_SETTLE
                            },
                        #[cfg(target_os = "linux")]
                        source,
                    });
                }
            }
            DriverInput::Repeat(key) if !is_mouse_button(key) => {
                if self.has_settling_release(key) || self.has_settling_press(key) {
                    return;
                }
                if self.queue.is_empty() {
                    out.push(DriverInput::Repeat(key));
                } else {
                    self.queue
                        .push_back(QueuedItem::Ready(DriverInput::Repeat(key)));
                }
            }
            // Mouse clicks, scrolls and touchpad taps stay ordered behind any
            // settling keyboard release so they cannot overtake modifier up.
            other => {
                if self.queue.is_empty() {
                    out.push(other);
                } else {
                    self.queue.push_back(QueuedItem::Ready(other));
                }
            }
        }
    }

    fn cancel_settling_release(&mut self, key: KeyCode) -> bool {
        if let Some(pos) = self.queue.iter().position(
            |item| matches!(item, QueuedItem::SettlingRelease { key: k, .. } if *k == key),
        ) {
            self.queue.remove(pos);
            return true;
        }
        false
    }

    fn cancel_settling_press(&mut self, key: KeyCode) -> bool {
        if let Some(pos) = self
            .queue
            .iter()
            .position(|item| matches!(item, QueuedItem::SettlingPress { key: k, .. } if *k == key))
        {
            self.queue.remove(pos);
            return true;
        }
        false
    }

    fn has_settling_release(&self, key: KeyCode) -> bool {
        self.queue
            .iter()
            .any(|item| matches!(item, QueuedItem::SettlingRelease { key: k, .. } if *k == key))
    }

    fn has_settling_press(&self, key: KeyCode) -> bool {
        self.queue
            .iter()
            .any(|item| matches!(item, QueuedItem::SettlingPress { key: k, .. } if *k == key))
    }

    fn flush_settled(&mut self, now: Instant, out: &mut Vec<DriverInput>) {
        self.flush_with(now, true, out);
    }

    fn flush_settled_before(&mut self, now: Instant, out: &mut Vec<DriverInput>) {
        self.flush_with(now, false, out);
    }

    fn flush_with(&mut self, now: Instant, inclusive: bool, out: &mut Vec<DriverInput>) {
        let settled = |settle_at: Instant| {
            if inclusive {
                now >= settle_at
            } else {
                now > settle_at
            }
        };
        // Settle independently of delivery order. A long settle at the
        // front must not extend another key's cancellation window.
        for item in &mut self.queue {
            let (key, down, at) = match *item {
                QueuedItem::SettlingRelease {
                    key, at, settle_at, ..
                } if settled(settle_at) => {
                    let max_until = at + MAX_COOLDOWN_SPAN;
                    let until = if extended_cooldown(key) {
                        max_until
                    } else {
                        at + REPRESS_COOLDOWN
                    };
                    self.cooldown.insert(key, Cooldown { until, max_until });
                    (key, false, at)
                }
                QueuedItem::SettlingPress {
                    key, at, settle_at, ..
                } if settled(settle_at) => {
                    self.cooldown.remove(&key);
                    (key, true, at)
                }
                _ => continue,
            };
            #[cfg(target_os = "linux")]
            let source = match *item {
                QueuedItem::SettlingRelease { source, .. }
                | QueuedItem::SettlingPress { source, .. } => source,
                QueuedItem::Ready(_) => unreachable!(),
            };
            *item = QueuedItem::Ready(DriverInput::Key {
                key,
                down,
                at,
                #[cfg(target_os = "linux")]
                source,
            });
        }
        while matches!(self.queue.front(), Some(QueuedItem::Ready(_))) {
            if let Some(QueuedItem::Ready(input)) = self.queue.pop_front() {
                out.push(input);
            }
        }
    }
}

fn is_mouse_button(key: KeyCode) -> bool {
    MOUSE_BUTTON_CODES.contains(&key.code())
}

fn input_timestamp(input: &DriverInput) -> Option<Instant> {
    match input {
        DriverInput::Key { at, .. } => Some(*at),
        DriverInput::Repeat(_) => None,
        #[cfg(target_os = "linux")]
        DriverInput::Pointer { at, .. } | DriverInput::OverlappingButton { at, .. } => Some(*at),
        #[cfg(target_os = "windows")]
        DriverInput::Scroll { at, .. } => Some(*at),
    }
}

/// Pure cursor movement (no wheel axes or touchpad tap tools) does not
/// interact with engine modifier/layer state and bypasses keyboard settle.
fn is_pure_pointer_motion(input: &DriverInput) -> bool {
    #[cfg(target_os = "linux")]
    if let DriverInput::Pointer { event, .. } = input {
        let affects_engine = event.iter().any(|ev| {
            (ev.event_type() == evdev::EventType::RELATIVE
                && matches!(
                    evdev::RelativeAxisCode(ev.code()),
                    evdev::RelativeAxisCode::REL_WHEEL
                        | evdev::RelativeAxisCode::REL_HWHEEL
                        | evdev::RelativeAxisCode::REL_WHEEL_HI_RES
                        | evdev::RelativeAxisCode::REL_HWHEEL_HI_RES
                ))
                || (ev.event_type() == evdev::EventType::KEY
                    && ev.value() == 1
                    && matches!(
                        evdev::KeyCode::new(ev.code()),
                        evdev::KeyCode::BTN_TOUCH
                            | evdev::KeyCode::BTN_TOOL_DOUBLETAP
                            | evdev::KeyCode::BTN_TOOL_TRIPLETAP
                            | evdev::KeyCode::BTN_TOOL_QUADTAP
                    ))
        });
        return !affects_engine;
    }
    #[cfg(not(target_os = "linux"))]
    let _ = input;
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key_input(key: KeyCode, down: bool, start: Instant, ms: u64) -> DriverInput {
        DriverInput::Key {
            key,
            down,
            at: start + Duration::from_millis(ms),
            #[cfg(target_os = "linux")]
            source: Some(0),
        }
    }

    fn edges(inputs: &[DriverInput], start: Instant) -> Vec<(KeyCode, bool, u64)> {
        inputs
            .iter()
            .filter_map(|input| match input {
                DriverInput::Key { key, down, at, .. } => Some((
                    *key,
                    *down,
                    at.saturating_duration_since(start).as_millis() as u64,
                )),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn mid_hold_bounce_is_absorbed_without_delaying_initial_press() {
        let start = Instant::now();
        let mut debouncer = KeyDebouncer::default();

        // Initial press at 0 ms arrives immediately with zero delay.
        let out = debouncer.process([key_input(KeyCode::KEY_CAPSLOCK, true, start, 0)], start);
        assert_eq!(edges(&out, start), [(KeyCode::KEY_CAPSLOCK, true, 0)]);

        // Contact micro-break at 3 ms..6 ms while holding CapsLock cancels out,
        // even when both events arrive in one delayed kernel read at 25 ms.
        let out = debouncer.process(
            [
                key_input(KeyCode::KEY_CAPSLOCK, false, start, 3),
                key_input(KeyCode::KEY_CAPSLOCK, true, start, 6),
            ],
            start + Duration::from_millis(25),
        );
        assert!(out.is_empty());
        assert!(debouncer.next_deadline().is_none());

        // Real release at 300 ms settles cleanly 25 ms later.
        let out = debouncer.process(
            [key_input(KeyCode::KEY_CAPSLOCK, false, start, 300)],
            start + Duration::from_millis(300),
        );
        assert!(out.is_empty());
        assert_eq!(
            debouncer.settling_since(),
            Some(start + Duration::from_millis(300))
        );
        let out = debouncer.process([], start + Duration::from_millis(325));
        assert_eq!(edges(&out, start), [(KeyCode::KEY_CAPSLOCK, false, 300)]);
    }

    #[test]
    fn micro_break_of_10ms_is_absorbed() {
        let start = Instant::now();
        let mut debouncer = KeyDebouncer::default();

        let out = debouncer.process([key_input(KeyCode::KEY_CAPSLOCK, true, start, 0)], start);
        assert_eq!(edges(&out, start), [(KeyCode::KEY_CAPSLOCK, true, 0)]);

        // 10 ms micro-break (e.g. 125 Hz USB / BLE single missed poll) cancels.
        let out1 = debouncer.process(
            [key_input(KeyCode::KEY_CAPSLOCK, false, start, 50)],
            start + Duration::from_millis(50),
        );
        let out2 = debouncer.process(
            [key_input(KeyCode::KEY_CAPSLOCK, true, start, 60)],
            start + Duration::from_millis(60),
        );
        assert!(out1.is_empty() && out2.is_empty());
        assert!(debouncer.next_deadline().is_none());
    }

    #[test]
    fn double_and_triple_release_chatter_collapses_into_one_tap() {
        let start = Instant::now();
        let mut debouncer = KeyDebouncer::default();
        let mut emitted = Vec::new();

        // CapsLock tapped with both fast (<12 ms) and spaced (12–15 ms apart)
        // post-release chatter pulses that previously produced double/triple paste.
        for (down, ms) in [
            (true, 0),
            (false, 70),
            (true, 74),
            (false, 77),
            (true, 92),
            (false, 96),
            (true, 108),
            (false, 112),
        ] {
            emitted.extend(debouncer.process(
                [key_input(KeyCode::KEY_CAPSLOCK, down, start, ms)],
                start + Duration::from_millis(ms),
            ));
        }
        emitted.extend(debouncer.process([], start + Duration::from_millis(160)));

        assert_eq!(
            edges(&emitted, start),
            [
                (KeyCode::KEY_CAPSLOCK, true, 0),
                (KeyCode::KEY_CAPSLOCK, false, 112),
            ]
        );
    }

    #[test]
    fn rapid_genuine_repress_and_hold_is_preserved_after_cooldown() {
        let start = Instant::now();
        let mut debouncer = KeyDebouncer::default();

        let mut emitted = debouncer.process(
            [
                key_input(KeyCode::KEY_B, true, start, 0),
                key_input(KeyCode::KEY_B, false, start, 60),
            ],
            start + Duration::from_millis(72),
        );
        // Re-pressed 15 ms after release (inside 25 ms cooldown) and held down.
        emitted.extend(debouncer.process(
            [key_input(KeyCode::KEY_B, true, start, 75)],
            start + Duration::from_millis(75),
        ));
        assert_eq!(
            edges(&emitted, start),
            [(KeyCode::KEY_B, true, 0), (KeyCode::KEY_B, false, 60),]
        );

        // Still held at 87 ms (12 ms stable) -> press is delivered.
        emitted.extend(debouncer.process([], start + Duration::from_millis(87)));
        assert_eq!(
            edges(&emitted, start),
            [
                (KeyCode::KEY_B, true, 0),
                (KeyCode::KEY_B, false, 60),
                (KeyCode::KEY_B, true, 75),
            ]
        );
    }

    #[test]
    fn chained_chatter_cooldown_is_capped_for_genuine_repress() {
        let start = Instant::now();
        let mut debouncer = KeyDebouncer::default();
        let mut emitted = Vec::new();

        // Release at 60 ms -> max cooldown cap at 60 + 50 = 110 ms.
        for (down, ms) in [
            (true, 0),
            (false, 60),
            (true, 76),
            (false, 80),
            (true, 95),
            (false, 98),
            // Genuine re-press at 105 ms held down.
            (true, 105),
        ] {
            emitted.extend(debouncer.process(
                [key_input(KeyCode::KEY_B, down, start, ms)],
                start + Duration::from_millis(ms),
            ));
        }
        // Delivered at cap (110 ms), never locked out.
        emitted.extend(debouncer.process([], start + Duration::from_millis(110)));
        assert_eq!(
            edges(&emitted, start),
            [
                (KeyCode::KEY_B, true, 0),
                (KeyCode::KEY_B, false, 60),
                (KeyCode::KEY_B, true, 105),
            ]
        );
    }

    #[test]
    fn cross_key_order_is_preserved_while_release_settles() {
        let start = Instant::now();
        let mut debouncer = KeyDebouncer::default();

        let _ = debouncer.process([key_input(KeyCode::KEY_LEFTALT, true, start, 0)], start);
        // AltLeft released at 60 ms, KeyL pressed 4 ms later at 64 ms.
        let out1 = debouncer.process(
            [key_input(KeyCode::KEY_LEFTALT, false, start, 60)],
            start + Duration::from_millis(60),
        );
        let out2 = debouncer.process(
            [key_input(KeyCode::KEY_L, true, start, 64)],
            start + Duration::from_millis(64),
        );
        assert!(out1.is_empty() && out2.is_empty());

        let out3 = debouncer.process([], start + Duration::from_millis(72));
        assert_eq!(
            edges(&out3, start),
            [
                (KeyCode::KEY_LEFTALT, false, 60),
                (KeyCode::KEY_L, true, 64),
            ]
        );
    }

    #[test]
    fn mouse_click_and_scroll_wait_behind_settling_release_while_motion_bypasses() {
        let start = Instant::now();
        let mut debouncer = KeyDebouncer::default();

        let _ = debouncer.process([key_input(KeyCode::KEY_LEFTCTRL, true, start, 0)], start);
        // Ctrl released at 60 ms -> settles at 72 ms.
        let out1 = debouncer.process(
            [key_input(KeyCode::KEY_LEFTCTRL, false, start, 60)],
            start + Duration::from_millis(60),
        );
        assert!(out1.is_empty());

        // Mouse click at 64 ms must stay ordered behind Ctrl release.
        let out_click = debouncer.process(
            [key_input(KeyCode::BTN_LEFT, true, start, 64)],
            start + Duration::from_millis(64),
        );
        assert!(out_click.is_empty());

        // Pure pointer motion on Linux bypasses the queue immediately.
        #[cfg(target_os = "linux")]
        {
            let motion = DriverInput::Pointer {
                source: 1,
                event: vec![evdev::InputEvent::new(
                    evdev::EventType::RELATIVE.0,
                    evdev::RelativeAxisCode::REL_X.0,
                    5,
                )],
                at: start + Duration::from_millis(65),
            };
            let out_motion =
                debouncer.process_tagged([(motion, false)], start + Duration::from_millis(65));
            assert_eq!(out_motion.len(), 1);
            assert!(matches!(out_motion[0], DriverInput::Pointer { .. }));

            // Scroll wheel frame stays ordered behind Ctrl release.
            let wheel = DriverInput::Pointer {
                source: 1,
                event: vec![evdev::InputEvent::new(
                    evdev::EventType::RELATIVE.0,
                    evdev::RelativeAxisCode::REL_WHEEL.0,
                    1,
                )],
                at: start + Duration::from_millis(66),
            };
            let out_wheel =
                debouncer.process_tagged([(wheel, false)], start + Duration::from_millis(66));
            assert!(out_wheel.is_empty());
        }

        let settled = debouncer.process([], start + Duration::from_millis(72));
        assert_eq!(
            edges(&settled, start),
            [
                (KeyCode::KEY_LEFTCTRL, false, 60),
                (KeyCode::BTN_LEFT, true, 64),
            ]
        );
        #[cfg(target_os = "linux")]
        assert!(matches!(settled.last(), Some(DriverInput::Pointer { .. })));
    }

    #[test]
    fn disconnect_or_virtual_release_flushes_immediately_without_orphan_release() {
        let start = Instant::now();
        let mut debouncer = KeyDebouncer::default();

        let _ = debouncer.process([key_input(KeyCode::KEY_B, true, start, 0)], start);
        // Disconnect release (`physical_switch = false`) bypasses the 8 ms settle.
        let out = debouncer.process_tagged(
            [(key_input(KeyCode::KEY_B, false, start, 10), false)],
            start + Duration::from_millis(10),
        );
        assert_eq!(edges(&out, start), [(KeyCode::KEY_B, false, 10)]);
    }
    #[test]
    fn independent_deadlines_preserve_order_and_freeze_timers_on_repress() {
        let start = Instant::now();
        let at = |ms| start + Duration::from_millis(ms);
        let mut d = KeyDebouncer::default();
        let caps = KeyCode::KEY_CAPSLOCK;
        let b = KeyCode::KEY_B;
        let events = [
            (caps, true, 0),
            (b, true, 5),
            (caps, false, 50),
            (b, false, 51),
            (b, true, 68),
        ];
        let inputs = events.map(|(key, down, ms)| key_input(key, down, start, ms));
        assert_eq!(edges(&d.process(inputs, at(68)), start), events[..2]);
        assert_eq!(d.next_deadline(), Some(at(75)));
        assert_eq!(edges(&d.process([], at(75)), start), events[2..4]);
        assert_eq!(d.settling_since(), Some(at(68)));
        assert_eq!(edges(&d.process([], at(80)), start), events[4..]);
    }

    // Use harmless stand-ins for screen off, layout switch, tiling and voice input.
    fn mapped_presses(events: &[(KeyCode, bool, u64)], interval: u64) -> Vec<KeyCode> {
        use crate::mapper::engine::{Engine, EngineOutput};
        let cfg = serde_json::from_value(serde_json::json!({
            "rules":[
                {"key":"CapsLock","tapAction":"Ctrl+KeyV","layerId":"edit","holdTimeoutMs":250},
                {"key":"AltLeft","tapAction":"Ctrl+KeyC","doubleTapAction":"Ctrl+KeyX","layerId":"desktop"}
            ],
            "layerKeymaps":{
                "desktop":{"keys":{"Backspace":"F13","KeyC":"F14","KeyL":"F15","MetaLeft":"F16"}},
                "edit":{"keys":{"Period":"Ctrl+ArrowRight","Space":"Backspace"}}
            }
        })).unwrap();
        let mut engine = Engine::new(&cfg);
        let mut d = KeyDebouncer::default();
        let start = Instant::now();
        let mut out = vec![];
        let mut pending = events.iter().copied().peekable();
        for ms in (0..=1000).step_by(interval as usize) {
            let now = start + Duration::from_millis(ms);
            let inputs = std::iter::from_fn(|| pending.next_if(|e| e.2 <= ms))
                .map(|(key, down, t)| key_input(key, down, start, t));
            for input in d.process(inputs, now) {
                if let DriverInput::Key { key, down, at, .. } = input {
                    engine.handle_key_event(key, down, at, &mut out);
                }
            }
            engine.tick(d.settling_since().unwrap_or(now), &mut out);
        }
        assert!(engine.top_layer().is_none() && d.next_deadline().is_none());
        out.into_iter()
            .filter_map(|o| match o {
                EngineOutput::Stroke { ks, .. } | EngineOutput::ChordPress { ks, .. } => {
                    Some(ks.key)
                }
                EngineOutput::KeyRaw { key, down: true } => Some(key),
                EngineOutput::KeyRaw { down: false, .. } | EngineOutput::ChordRelease { .. } => {
                    None
                }
                _ => panic!("unexpected side effect"),
            })
            .collect()
    }

    #[test]
    fn chatter_does_not_paste_during_navigation_or_repeat_a_tap() {
        let caps = KeyCode::KEY_CAPSLOCK;
        let dot = KeyCode::KEY_DOT;
        for interval in [1, 8, 1000] {
            for gap in 13..25 {
                assert_eq!(
                    mapped_presses(
                        &[
                            (caps, true, 0),
                            (caps, false, 40),
                            (caps, true, 40 + gap),
                            (dot, true, 90),
                            (dot, false, 155),
                            (caps, false, 300)
                        ],
                        interval
                    ),
                    [KeyCode::KEY_RIGHT]
                );
            }
            assert_eq!(
                mapped_presses(
                    &[
                        (caps, true, 0),
                        (caps, false, 70),
                        (caps, true, 93),
                        (caps, false, 98),
                        (caps, true, 125),
                        (caps, false, 130)
                    ],
                    interval
                ),
                [KeyCode::KEY_V]
            );
            assert_eq!(
                mapped_presses(
                    &[
                        (caps, true, 0),
                        (caps, false, 70),
                        (caps, true, 105),
                        (caps, false, 160)
                    ],
                    interval
                ),
                [KeyCode::KEY_V; 2]
            );
        }
    }

    #[test]
    fn backspace_pulse_crossing_cooldown_does_not_trigger_desktop() {
        let b = KeyCode::KEY_BACKSPACE;
        let alt = KeyCode::KEY_LEFTALT;
        let c = KeyCode::KEY_C;
        let l = KeyCode::KEY_L;
        let space = KeyCode::KEY_SPACE;
        for interval in [1, 8, 1000] {
            assert_eq!(
                mapped_presses(
                    &[
                        (b, true, 0),
                        (b, false, 70),
                        (alt, true, 88),
                        (b, true, 93),
                        (b, false, 98),
                        (c, true, 125),
                        (c, false, 165),
                        (alt, false, 180),
                        (l, true, 181),
                        (l, false, 212),
                        (space, true, 215),
                        (space, false, 246),
                        (l, true, 251),
                        (l, false, 310)
                    ],
                    interval
                ),
                [b, KeyCode::KEY_F14, l, space, l]
            );
            assert_eq!(
                mapped_presses(
                    &[
                        (alt, true, 0),
                        (b, true, 65),
                        (b, false, 100),
                        (alt, false, 120)
                    ],
                    interval
                ),
                [KeyCode::KEY_F13]
            );
        }
    }

    #[test]
    fn sequential_alt_and_meta_stay_separate_but_nested_tap_runs_voice_action() {
        let alt = KeyCode::KEY_LEFTALT;
        let meta = KeyCode::KEY_LEFTMETA;
        for interval in [1, 8, 1000] {
            assert_eq!(
                mapped_presses(
                    &[
                        (alt, true, 0),
                        (alt, false, 70),
                        (meta, true, 71),
                        (meta, false, 130)
                    ],
                    interval
                ),
                [KeyCode::KEY_C, meta]
            );
            assert_eq!(
                mapped_presses(
                    &[
                        (alt, true, 0),
                        (meta, true, 35),
                        (meta, false, 70),
                        (alt, false, 130)
                    ],
                    interval
                ),
                [KeyCode::KEY_F16]
            );
        }
    }

    #[test]
    fn navigation_released_first_uses_physical_overlap_before_debounce() {
        let caps = KeyCode::KEY_CAPSLOCK;
        let dot = KeyCode::KEY_DOT;
        for interval in [1, 8, 1000] {
            for overlap in [24, 25, 26, 35, 39, 40, 41] {
                let presses = mapped_presses(
                    &[
                        (caps, true, 0),
                        (dot, true, 45),
                        (caps, false, 45 + overlap),
                        (dot, false, 110),
                    ],
                    interval,
                );
                if overlap < 25 {
                    assert_eq!(presses, [KeyCode::KEY_V, dot]);
                } else {
                    assert_eq!(presses, [KeyCode::KEY_RIGHT]);
                }
            }
        }
    }

    #[test]
    fn same_frame_key_order_does_not_split_a_caps_hold_or_repeat_a_paste() {
        let caps = KeyCode::KEY_CAPSLOCK;
        let dot = KeyCode::KEY_DOT;
        let space = KeyCode::KEY_SPACE;
        for interval in [1, 8, 1000] {
            for reverse in [false, true] {
                let mut hold = [
                    (caps, true, 0),
                    (caps, false, 40),
                    (dot, true, 65),
                    (caps, true, 65),
                    (dot, false, 125),
                    (caps, false, 300),
                ];
                let mut tap = [
                    (caps, true, 0),
                    (caps, false, 70),
                    (caps, true, 100),
                    (space, true, 112),
                    (caps, false, 112),
                    (space, false, 170),
                ];
                if reverse {
                    hold.swap(2, 3);
                    tap.swap(3, 4);
                }
                assert_eq!(mapped_presses(&hold, interval), [KeyCode::KEY_RIGHT]);
                assert_eq!(mapped_presses(&tap, interval), [KeyCode::KEY_V, space]);
            }
        }
    }

    #[test]
    fn same_frame_backspace_bounce_does_not_switch_off_screen() {
        let b = KeyCode::KEY_BACKSPACE;
        let alt = KeyCode::KEY_LEFTALT;
        let c = KeyCode::KEY_C;
        for interval in [1, 8, 1000] {
            assert_eq!(
                mapped_presses(
                    &[
                        (b, true, 0),
                        (b, false, 70),
                        (alt, true, 85),
                        (b, true, 93),
                        (c, true, 105),
                        (b, false, 105),
                        (c, false, 165),
                        (alt, false, 180)
                    ],
                    interval
                ),
                [b, KeyCode::KEY_F14]
            );
        }
    }

    #[test]
    fn layout_switch_then_typing_keeps_space_and_letters_on_base_layer() {
        let alt = KeyCode::KEY_LEFTALT;
        let c = KeyCode::KEY_C;
        let l = KeyCode::KEY_L;
        let space = KeyCode::KEY_SPACE;
        for interval in [1, 8, 1000] {
            for release_c in [80, 110, 135] {
                for gap in [0, 1, 11, 12, 13, 40] {
                    let mut events = [
                        (alt, true, 0),
                        (c, true, 45),
                        (c, false, release_c),
                        (alt, false, 100),
                        (l, true, 100 + gap),
                        (space, true, 155),
                        (l, false, 170),
                        (l, true, 195),
                        (space, false, 205),
                        (l, false, 235),
                    ];
                    events.sort_by_key(|e| e.2);
                    assert_eq!(
                        mapped_presses(&events, interval),
                        [KeyCode::KEY_F14, l, space, l],
                        "interval={interval}, release_c={release_c}, gap={gap}"
                    );
                }
            }
        }
    }

    #[test]
    fn repeated_backspace_without_a_new_modifier_keeps_fast_typing() {
        let b = KeyCode::KEY_BACKSPACE;
        for interval in [1, 8, 1000] {
            assert_eq!(
                mapped_presses(
                    &[(b, true, 0), (b, false, 70), (b, true, 90), (b, false, 103)],
                    interval
                ),
                [b, b]
            );
        }
    }

    #[test]
    fn seeded_chatter_preserves_exact_paste_and_space_order() {
        let caps = KeyCode::KEY_CAPSLOCK;
        let space = KeyCode::KEY_SPACE;
        let mut seed = 7919u32;
        for _ in 0..128 {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            let gap = 26 + u64::from(seed % 24);
            let pulse = 1 + u64::from((seed >> 8) % 12);
            let events = [
                (caps, true, 0),
                (caps, false, 60),
                (caps, true, 60 + gap),
                (space, true, 61 + gap),
                (caps, false, 60 + gap + pulse),
                (space, false, 160),
                (KeyCode::KEY_L, true, 165),
                (KeyCode::KEY_L, false, 210),
            ];
            for interval in [1, 8, 1000] {
                assert_eq!(
                    mapped_presses(&events, interval),
                    [KeyCode::KEY_V, space, KeyCode::KEY_L]
                );
            }
        }
    }

    #[test]
    fn overlap_with_layout_key_released_before_alt_keeps_next_letter() {
        let alt = KeyCode::KEY_LEFTALT;
        let c = KeyCode::KEY_C;
        let l = KeyCode::KEY_L;
        for interval in [1, 8, 1000] {
            assert_eq!(
                mapped_presses(
                    &[
                        (alt, true, 0),
                        (c, true, 45),
                        (l, true, 90),
                        (c, false, 95),
                        (alt, false, 105),
                        (l, false, 150)
                    ],
                    interval
                ),
                [KeyCode::KEY_F14, l]
            );
        }
    }

    #[test]
    fn late_pulses_get_a_full_settle_without_extending_the_repress_window() {
        let caps = KeyCode::KEY_CAPSLOCK;
        let b = KeyCode::KEY_BACKSPACE;
        let alt = KeyCode::KEY_LEFTALT;
        for interval in [1, 8, 1000] {
            for (gap, duration, genuine) in [
                (25, 6, false),
                (45, 6, false),
                (49, 12, false),
                (49, 13, true),
                (49, 20, true),
                (49, 21, true),
                (50, 6, true),
            ] {
                let down = 70 + gap;
                let up = down + duration;
                let paste = mapped_presses(
                    &[
                        (caps, true, 0),
                        (caps, false, 70),
                        (caps, true, down),
                        (caps, false, up),
                    ],
                    interval,
                );
                assert_eq!(paste, vec![KeyCode::KEY_V; if genuine { 2 } else { 1 }]);
                let desktop = mapped_presses(
                    &[
                        (b, true, 0),
                        (b, false, 70),
                        (alt, true, 85),
                        (b, true, down),
                        (b, false, up),
                        (alt, false, 210),
                    ],
                    interval,
                );
                let expected = if gap >= 50 || duration > 20 {
                    KeyCode::KEY_F13
                } else {
                    KeyCode::KEY_C
                };
                assert_eq!(desktop, [b, expected]);
            }
        }
    }
}
