//! Hardware switch-chatter filter for grabbed keyboards.
//!
//! On Linux, `EVIOCGRAB` bypasses `libinput`'s `evdev-debounce` state machine,
//! so raw mechanical contact bounce (`1–8 ms` micro-breaks while holding a key,
//! or extra `down → up` pulses as a switch springs back) reaches the mapper
//! directly. This filter absorbs both without adding latency to normal key
//! presses:
//!   * **Initial press**: delivered immediately (`0 ms` delay) when the key is
//!     not in post-release cooldown.
//!   * **Release settle (`8 ms`)**: a key release waits briefly before
//!     delivery; if the same switch bounces back down within `8 ms`, both
//!     transitions cancel out so a held layer/modifier key never misfires its
//!     tap action.
//!   * **Post-release cooldown (`20 ms`)**: a same-key press arriving within
//!     `20 ms` after a release waits until the cooldown ends; if it releases
//!     again before then, the chatter pulse cancels out, whereas a genuine
//!     rapid re-press that remains held is delivered once the cooldown passes.
//!
//! Subsequent keyboard events while a transition settles stay ordered behind it
//! with their original hardware timestamps preserved. Pointer movement and
//! mouse buttons bypass the queue so cursor motion and clickpad frame splitting
//! keep zero latency.

use super::key_code::KeyCode;
use super::keys::MOUSE_BUTTON_CODES;
use super::output::DriverInput;
use std::collections::{HashMap, VecDeque};
use std::time::{Duration, Instant};

/// Window during which a `up → down` micro-break on a held key cancels out.
pub(super) const RELEASE_SETTLE: Duration = Duration::from_millis(8);

/// Window after a physical release timestamp during which a short `down → up`
/// bounce pulse on the same switch is suppressed.
pub(super) const REPRESS_COOLDOWN: Duration = Duration::from_millis(20);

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
    cooldown_until: HashMap<KeyCode, Instant>,
}

impl KeyDebouncer {
    pub(super) fn clear(&mut self) {
        self.queue.clear();
        self.cooldown_until.clear();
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
        self.cooldown_until.retain(|_, until| *until > now);
        out
    }

    fn ingest(
        &mut self,
        input: DriverInput,
        physical_switch: bool,
        out: &mut Vec<DriverInput>,
    ) {
        if !physical_switch {
            if let DriverInput::Key { key, down, .. } = &input
                && !is_mouse_button(*key)
            {
                if !*down {
                    if self.cancel_settling_press(*key) {
                        return;
                    }
                    let _ = self.cancel_settling_release(*key);
                    self.cooldown_until.remove(key);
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
                    if let Some(&until) = self.cooldown_until.get(&key)
                        && at < until
                    {
                        self.queue.push_back(QueuedItem::SettlingPress {
                            key,
                            at,
                            settle_at: until,
                            #[cfg(target_os = "linux")]
                            source,
                        });
                        return;
                    }
                    self.cooldown_until.remove(&key);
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
                        let extended = self
                            .cooldown_until
                            .get(&key)
                            .copied()
                            .unwrap_or(at)
                            .max(at + RELEASE_SETTLE);
                        self.cooldown_until.insert(key, extended);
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
            // Pointer axes, overlapping mouse buttons and primary/extra mouse
            // buttons pass straight through without waiting on keyboard settle.
            passthrough => out.push(passthrough),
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
                        self.cooldown_until
                            .insert(key, (at + REPRESS_COOLDOWN).max(settle_at));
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
                        self.cooldown_until.remove(&key);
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

        // Real release at 300 ms settles cleanly 8 ms later.
        let out = debouncer.process(
            [key_input(KeyCode::KEY_CAPSLOCK, false, start, 300)],
            start + Duration::from_millis(300),
        );
        assert!(out.is_empty());
        assert_eq!(
            debouncer.settling_release_since(),
            Some(start + Duration::from_millis(300))
        );
        let out = debouncer.process([], start + Duration::from_millis(308));
        assert_eq!(edges(&out, start), [(KeyCode::KEY_CAPSLOCK, false, 300)]);
    }

    #[test]
    fn double_and_triple_release_chatter_collapses_into_one_tap() {
        let start = Instant::now();
        let mut debouncer = KeyDebouncer::default();
        let mut emitted = Vec::new();

        // CapsLock tapped with both fast (<8 ms) and slower (12 ms) post-release
        // chatter pulses that previously produced double or triple paste.
        for (down, ms) in [
            (true, 0),
            (false, 70),
            (true, 74),
            (false, 77),
            (true, 88),
            (false, 92),
            (true, 97),
            (false, 100),
        ] {
            emitted.extend(debouncer.process(
                [key_input(KeyCode::KEY_CAPSLOCK, down, start, ms)],
                start + Duration::from_millis(ms),
            ));
        }
        emitted.extend(debouncer.process([], start + Duration::from_millis(130)));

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
            start + Duration::from_millis(68),
        );
        // Re-pressed 12 ms after release (inside 20 ms cooldown) and held down.
        emitted.extend(debouncer.process(
            [key_input(KeyCode::KEY_CAPSLOCK, true, start, 72)],
            start + Duration::from_millis(72),
        ));
        assert_eq!(
            edges(&emitted, start),
            [
                (KeyCode::KEY_CAPSLOCK, true, 0),
                (KeyCode::KEY_CAPSLOCK, false, 60),
            ]
        );

        // Still held at 80 ms (end of cooldown) -> press is delivered.
        emitted.extend(debouncer.process([], start + Duration::from_millis(80)));
        assert_eq!(
            edges(&emitted, start),
            [
                (KeyCode::KEY_CAPSLOCK, true, 0),
                (KeyCode::KEY_CAPSLOCK, false, 60),
                (KeyCode::KEY_CAPSLOCK, true, 72),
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

        let out3 = debouncer.process([], start + Duration::from_millis(68));
        assert_eq!(
            edges(&out3, start),
            [
                (KeyCode::KEY_LEFTALT, false, 60),
                (KeyCode::KEY_L, true, 64),
            ]
        );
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
