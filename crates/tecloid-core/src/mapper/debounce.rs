//! Hardware switch-chatter filter for grabbed keyboards.
//!
//! On Linux, `EVIOCGRAB` bypasses `libinput`'s `evdev-debounce` state machine,
//! so raw mechanical contact bounce (`1–8 ms` micro-breaks while holding a key,
//! or extra `down → up` pulses as a switch springs back) reaches the mapper
//! directly. This filter absorbs both without adding latency to normal key
//! presses:
//!   * **Initial press**: delivered immediately (`0 ms` delay) when the key is
//!     not in post-release cooldown.
//!   * **Release settle (`12 ms`)**: a key release waits briefly before
//!     delivery; if the same switch bounces back down within `12 ms` (matching
//!     `libinput`'s spurious-release threshold and covering 125 Hz / BLE
//!     polling intervals), both transitions cancel out so a held
//!     layer/modifier key never misfires its tap action.
//!   * **Post-release cooldown (`25 ms`, capped at `50 ms` across chains)**: a
//!     same-key press arriving within `25 ms` after a release waits until the
//!     cooldown ends; if it releases again before then, the chatter pulse
//!     cancels out and extends the cooldown (up to `50 ms` from the original
//!     release), whereas a genuine rapid re-press that remains held is
//!     delivered once the cooldown passes.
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
    cooldown: HashMap<KeyCode, Cooldown>,
}

impl KeyDebouncer {
    pub(super) fn clear(&mut self) {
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

    /// Earliest hardware timestamp among releases still waiting to settle.
    /// Engine hold timers do not advance past an unsettled physical release.
    pub(super) fn settling_release_since(&self) -> Option<Instant> {
        self.queue
            .iter()
            .filter_map(|item| match item {
                QueuedItem::SettlingRelease { at, .. } => Some(*at),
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
            self.ingest(input, physical_switch, &mut out);
        }
        self.flush_settled(now, &mut out);
        self.cooldown.retain(|_, cd| cd.until > now);
        out
    }

    fn ingest(
        &mut self,
        input: DriverInput,
        physical_switch: bool,
        out: &mut Vec<DriverInput>,
    ) {
        if is_pure_pointer_motion(&input) {
            out.push(input);
            return;
        }
        if !physical_switch {
            if let Some(at) = input_timestamp(&input) {
                self.flush_settled(at, out);
            }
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
                // Settle strictly earlier transitions inside a batch first, so
                // an opposite transition arriving at the exact `settle_at`
                // millisecond still cancels its bounce pair.
                self.flush_settled_before(at, out);
                if down {
                    if self.cancel_settling_release(key) {
                        self.flush_settled(at, out);
                        return;
                    }
                    self.flush_settled(at, out);
                    if self.has_settling_press(key) {
                        return;
                    }
                    if let Some(&cd) = self.cooldown.get(&key)
                        && at < cd.until
                    {
                        self.queue.push_back(QueuedItem::SettlingPress {
                            key,
                            at,
                            settle_at: cd.until,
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
                        self.flush_settled(at, out);
                        return;
                    }
                    self.flush_settled(at, out);
                    if self.has_settling_release(key) {
                        return;
                    }
                    self.queue.push_back(QueuedItem::SettlingRelease {
                        key,
                        at,
                        settle_at: at + RELEASE_SETTLE,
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
                if let Some(at) = input_timestamp(&other) {
                    self.flush_settled(at, out);
                }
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
        while let Some(front) = self.queue.front() {
            match front {
                QueuedItem::Ready(_) => {
                    if let Some(QueuedItem::Ready(input)) = self.queue.pop_front() {
                        out.push(input);
                    }
                }
                QueuedItem::SettlingRelease { settle_at, .. } if settled(*settle_at) => {
                    if let Some(QueuedItem::SettlingRelease {
                        key,
                        at,
                        settle_at,
                        #[cfg(target_os = "linux")]
                        source,
                    }) = self.queue.pop_front()
                    {
                        let until = (at + REPRESS_COOLDOWN).max(settle_at);
                        let max_until = (at + MAX_COOLDOWN_SPAN).max(until);
                        self.cooldown.insert(key, Cooldown { until, max_until });
                        out.push(DriverInput::Key {
                            key,
                            down: false,
                            at,
                            #[cfg(target_os = "linux")]
                            source,
                        });
                    }
                }
                QueuedItem::SettlingPress { settle_at, .. } if settled(*settle_at) => {
                    if let Some(QueuedItem::SettlingPress {
                        key,
                        at,
                        #[cfg(target_os = "linux")]
                        source,
                        ..
                    }) = self.queue.pop_front()
                    {
                        self.cooldown.remove(&key);
                        out.push(DriverInput::Key {
                            key,
                            down: true,
                            at,
                            #[cfg(target_os = "linux")]
                            source,
                        });
                    }
                }
                QueuedItem::SettlingRelease { .. } | QueuedItem::SettlingPress { .. } => break,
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
                DriverInput::Key { key, down, at, .. } => {
                    Some((*key, *down, at.saturating_duration_since(start).as_millis() as u64))
                }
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

        // Real release at 300 ms settles cleanly 12 ms later.
        let out = debouncer.process(
            [key_input(KeyCode::KEY_CAPSLOCK, false, start, 300)],
            start + Duration::from_millis(300),
        );
        assert!(out.is_empty());
        assert_eq!(
            debouncer.settling_release_since(),
            Some(start + Duration::from_millis(300))
        );
        let out = debouncer.process([], start + Duration::from_millis(312));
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
                (KeyCode::KEY_CAPSLOCK, false, 77),
            ]
        );
    }

    #[test]
    fn rapid_genuine_repress_and_hold_is_preserved_after_cooldown() {
        let start = Instant::now();
        let mut debouncer = KeyDebouncer::default();

        let mut emitted = debouncer.process(
            [
                key_input(KeyCode::KEY_CAPSLOCK, true, start, 0),
                key_input(KeyCode::KEY_CAPSLOCK, false, start, 60),
            ],
            start + Duration::from_millis(72),
        );
        // Re-pressed 15 ms after release (inside 25 ms cooldown) and held down.
        emitted.extend(debouncer.process(
            [key_input(KeyCode::KEY_CAPSLOCK, true, start, 75)],
            start + Duration::from_millis(75),
        ));
        assert_eq!(
            edges(&emitted, start),
            [
                (KeyCode::KEY_CAPSLOCK, true, 0),
                (KeyCode::KEY_CAPSLOCK, false, 60),
            ]
        );

        // Still held at 85 ms (end of 25 ms cooldown) -> press is delivered.
        emitted.extend(debouncer.process([], start + Duration::from_millis(85)));
        assert_eq!(
            edges(&emitted, start),
            [
                (KeyCode::KEY_CAPSLOCK, true, 0),
                (KeyCode::KEY_CAPSLOCK, false, 60),
                (KeyCode::KEY_CAPSLOCK, true, 75),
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
                [key_input(KeyCode::KEY_CAPSLOCK, down, start, ms)],
                start + Duration::from_millis(ms),
            ));
        }
        // Delivered at cap (110 ms), never locked out.
        emitted.extend(debouncer.process([], start + Duration::from_millis(110)));
        assert_eq!(
            edges(&emitted, start),
            [
                (KeyCode::KEY_CAPSLOCK, true, 0),
                (KeyCode::KEY_CAPSLOCK, false, 60),
                (KeyCode::KEY_CAPSLOCK, true, 105),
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
            let out_motion = debouncer.process_tagged(
                [(motion, false)],
                start + Duration::from_millis(65),
            );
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
            let out_wheel = debouncer.process_tagged(
                [(wheel, false)],
                start + Duration::from_millis(66),
            );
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
}
