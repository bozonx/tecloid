//! Platform-independent half of the mapper loop: gating output behind
//! popups and text, turning engine output into key transitions, and one
//! loop iteration over an abstract input driver. Each OS backend supplies
//! an [`EventSink`], [`SideEffects`] and a [`LoopDriver`].

use super::action::Keystroke;
use super::engine::{Engine, EngineOutput};
use super::key_code::KeyCode;
use super::system::{ProcessInvocation, SystemAction};
use std::time::{Duration, Instant};

/// Gap inserted between a synthetic key-down and key-up so the receiving
/// app sees a non-zero hold duration. A bare down+up pair in a single
/// `EV_SYN` frame is treated as zero-duration by some apps and dropped.
const KEY_TAP_GAP: Duration = Duration::from_millis(1);

/// Longest modifier delay a keystroke outside a macro may wait for. Such
/// keystrokes are emitted synchronously, so the delay blocks all input;
/// macros pace their own steps without blocking and use the full setting.
const MAX_BLOCKING_MOD_DELAY: Duration = Duration::from_millis(15);

/// Longest time output stays held after an action opened a popup when the
/// shell never reports that the popup took the keyboard focus.
const POPUP_HOLD_MAX: Duration = Duration::from_millis(1000);

/// Longest time keys typed after a text wait for it to be typed. A backend
/// that takes longer (a stuck portal, a consent dialog) would otherwise
/// replay them much later, possibly into another window, so they are
/// discarded and the user is told.
const TEXT_HOLD_MAX: Duration = Duration::from_millis(4000);

/// Longest time keys typed during a macro wait for it to finish; a macro
/// with long pauses then lets typing through rather than stall it.
const MACRO_TYPING_HOLD_MAX: Duration = Duration::from_millis(2000);

/// How often the mapper loop checks whether held text has been typed.
const TEXT_HOLD_POLL: Duration = Duration::from_millis(5);

/// Longest time a focus-switching or clipboard-reading action waits after
/// Copy/Cut finishes emitting when a live clipboard-owner watcher can release
/// it early as soon as the app writes to the clipboard.
const COPY_HOLD_MAX: Duration = Duration::from_millis(200);

/// Fallback settle time after Copy/Cut finishes emitting when no live
/// clipboard-owner watcher is available on the current desktop/session.
const COPY_HOLD_FALLBACK: Duration = Duration::from_millis(100);

/// How often the mapper loop checks whether the clipboard owner changed while
/// an action is held behind Copy/Cut.
const COPY_HOLD_POLL: Duration = Duration::from_millis(5);

/// Output that follows a popup-opening action, held until the popup has the
/// keyboard focus. Keys typed right after the hotkey would otherwise reach
/// the window the popup is about to cover.
///
/// Output that follows text is held until the text worker has typed it, so
/// keys typed meanwhile land after the text instead of before it.
///
/// Focus-switching and clipboard-reading actions (Paste, clipboard-backed text
/// insertion, commands) that immediately follow Copy/Cut are held briefly until
/// the clipboard owner changes (or the settle deadline passes), so the focused
/// window finishes writing to the clipboard before losing focus or being read.
///
/// Output of keys typed while a macro plays is held until the macro ends,
/// so typing does not land between its steps.
#[derive(Default)]
pub(super) struct OutputHold {
    after_copy: Vec<EngineOutput>,
    /// Set when a Copy/Cut shortcut is emitted; cleared once the clipboard
    /// owner changes or the deadline passes.
    copy_until: Option<Instant>,
    /// Clipboard owner generation at the time Copy/Cut was emitted; `None`
    /// when no live clipboard watcher is available.
    copy_gen: Option<u64>,
    /// Set when `gate_copy` armed a Copy/Cut in the current flush batch;
    /// `finish_copy_emit` shifts `copy_until` to start after the synchronous
    /// stroke finishes (or clears it if the OS rejected the injection).
    copy_in_flight: bool,
    /// Virtual modifiers currently held down as outputs leave `gate_copy`,
    /// used to classify Copy/Cut/Paste/focus-switch chords within one batch.
    emitted_mods: Vec<KeyCode>,
    held: Vec<EngineOutput>,
    until: Option<Instant>,
    released: bool,
    after_text: Vec<EngineOutput>,
    /// Set while output is held behind text that is still being typed.
    text_until: Option<Instant>,
    /// When output held behind the text is discarded; measured from the
    /// first held key, not from the text.
    text_discard_at: Option<Instant>,
    typed: Vec<EngineOutput>,
    /// Set by the first key held during the current macro run; once it has
    /// passed, typing flows freely until the macro ends.
    typed_until: Option<Instant>,
}

impl OutputHold {
    /// The popup took the focus: replay held output on the next iteration.
    pub(super) fn release(&mut self) {
        self.released = true;
    }

    /// Stop holding and put held output in front of `buf`.
    pub(super) fn take(&mut self, buf: &mut Vec<EngineOutput>) {
        self.until = None;
        if !self.held.is_empty() {
            let mut held = std::mem::take(&mut self.held);
            held.append(buf);
            *buf = held;
        }
    }

    /// Shutdown must not replay input or actions waiting for popup focus.
    pub(super) fn discard(&mut self) {
        self.after_copy.clear();
        self.copy_until = None;
        self.copy_gen = None;
        self.copy_in_flight = false;
        self.emitted_mods.clear();
        self.held.clear();
        self.until = None;
        self.released = false;
        self.after_text.clear();
        self.text_until = None;
        self.text_discard_at = None;
        self.typed.clear();
        self.typed_until = None;
    }

    /// Drop pre-dialog input while retaining ordering behind the text request.
    #[cfg(target_os = "linux")]
    pub(super) fn suspend_for_permission(&mut self, now: Instant) {
        self.discard();
        self.text_until = Some(now);
    }

    /// Config changes revoke pending side effects, while key transitions
    /// must remain balanced with presses already emitted before the popup.
    pub(super) fn cancel_actions(&mut self, buf: &mut Vec<EngineOutput>) {
        let key_transition = |out: &EngineOutput| {
            !matches!(
                out,
                EngineOutput::Literal(_)
                    | EngineOutput::RunMacroText(_, _)
                    | EngineOutput::RunCommand(_)
                    | EngineOutput::RunMacroCommand(_, _)
                    | EngineOutput::RunSystem(_)
                    | EngineOutput::EditShortcut { .. }
            )
        };
        self.after_copy.retain(key_transition);
        self.held.retain(key_transition);
        self.after_text.retain(key_transition);
        self.typed.retain(key_transition);
        buf.retain(key_transition);
    }

    fn deadline(&self, now: Instant, macro_waiting_copy: bool) -> Option<Instant> {
        // Text and clipboard completion do not wake the loop, so poll while
        // output or a macro step is actually waiting behind them.
        let copy = if let Some(until) = self
            .copy_until
            .filter(|_| !self.after_copy.is_empty() || macro_waiting_copy)
        {
            Some(if self.copy_gen.is_some() {
                until.min(now + COPY_HOLD_POLL)
            } else {
                until
            })
        } else if !self.after_copy.is_empty() {
            // Copy wait was cancelled (e.g. rejected injection); drain at once.
            Some(now)
        } else {
            None
        };
        let text = self.text_until.map(|_| now + TEXT_HOLD_POLL);
        let typed = self.typed_until.filter(|_| !self.typed.is_empty());
        [self.until, copy, text, typed].into_iter().flatten().min()
    }

    /// Clear an active Copy/Cut settle window as soon as the clipboard updates
    /// or its deadline passes (when no queued output still needs draining).
    pub(super) fn poll_copy(&mut self, now: Instant, clipboard_gen: Option<u64>) {
        if self.after_copy.is_empty() && self.is_copy_done(now, clipboard_gen) {
            self.copy_until = None;
            self.copy_gen = None;
        }
    }

    /// Whether a preceding Copy/Cut is still settling.
    pub(super) fn copy_pending(&self) -> bool {
        self.copy_until.is_some()
    }

    /// Anchor the Copy/Cut settle deadline to the moment the shortcut actually
    /// finished emitting, or cancel the wait if the OS rejected the injection
    /// (e.g. Windows UIPI on an elevated window).
    pub(super) fn finish_copy_emit(&mut self, now: Instant, injection_ok: bool) {
        if !std::mem::take(&mut self.copy_in_flight) {
            return;
        }
        if !injection_ok {
            self.copy_until = None;
            self.copy_gen = None;
        } else if self.copy_until.is_some() {
            let timeout = if self.copy_gen.is_some() {
                COPY_HOLD_MAX
            } else {
                COPY_HOLD_FALLBACK
            };
            self.copy_until = Some(now + timeout);
        }
    }

    fn is_copy_done(&self, now: Instant, clipboard_gen: Option<u64>) -> bool {
        self.copy_until.is_some_and(|until| {
            now >= until
                || self
                    .copy_gen
                    .zip(clipboard_gen)
                    .is_some_and(|(start, current)| current != start)
        })
    }

    /// Hold the output of a key event handled while a macro plays (everything
    /// in `buf` from `start` on). Releases of keys pressed before the macro
    /// pass, so a modifier lifted meanwhile does not stay down under it.
    pub(super) fn hold_typed(&mut self, buf: &mut Vec<EngineOutput>, start: usize, now: Instant) {
        let until = *self.typed_until.get_or_insert(now + MACRO_TYPING_HOLD_MAX);
        if now >= until {
            let mut later = buf.split_off(start);
            buf.append(&mut self.typed);
            buf.append(&mut later);
            return;
        }
        for out in buf.split_off(start) {
            if is_mouse_button(&out) {
                buf.push(out);
            } else if is_release(&out) && !releases_held_press(&self.typed, &out) {
                preserve_released_modifiers(&mut self.typed, &out);
                buf.push(out);
            } else {
                self.typed.push(out);
            }
        }
    }

    /// Append typing held behind a macro once it has finished (or the hold
    /// timed out), after the macro's last output in `buf`.
    pub(super) fn release_typed(
        &mut self,
        buf: &mut Vec<EngineOutput>,
        now: Instant,
        macro_running: bool,
    ) {
        if !macro_running {
            self.typed_until = None;
        } else if !self.typed_until.is_some_and(|until| now >= until) {
            return;
        }
        buf.append(&mut self.typed);
    }

    /// Leave in `buf` only what may be emitted now. `text_pending` tells
    /// whether text sent to the text worker is still being typed;
    /// `clipboard_gen` is the live clipboard owner generation when available.
    #[cfg(test)]
    pub(super) fn gate(
        &mut self,
        buf: &mut Vec<EngineOutput>,
        now: Instant,
        text_pending: bool,
        clipboard_gen: Option<u64>,
    ) {
        self.gate_with_mods(buf, now, text_pending, clipboard_gen, &[]);
    }

    pub(super) fn gate_with_mods(
        &mut self,
        buf: &mut Vec<EngineOutput>,
        now: Instant,
        text_pending: bool,
        clipboard_gen: Option<u64>,
        held_mods: &[KeyCode],
    ) {
        self.gate_copy(buf, now, clipboard_gen, held_mods);
        self.gate_popup(buf, now);
        self.gate_text(buf, now, text_pending);
    }

    /// A click or scroll needs the current modifiers even while typing waits.
    /// Complete modifier gestures in the queues still belong to that typing.
    fn flush_pointer_modifiers(&mut self, buf: &mut Vec<EngineOutput>) {
        let insert_at = buf.iter().position(is_mouse_button).unwrap_or(buf.len());
        let mut modifiers = Vec::new();
        let mut released = Vec::new();
        // Output moves from the macro queue through the copy, popup and text gates.
        for queue in [
            &mut self.typed,
            &mut self.after_copy,
            &mut self.held,
            &mut self.after_text,
        ] {
            let mut index = queue.len();
            while index > 0 {
                index -= 1;
                let press = match &queue[index] {
                    EngineOutput::KeyRaw { key, down: true } if is_modifier(*key) => Some(*key),
                    EngineOutput::ChordPress { ks, .. } if is_modifier(ks.key) => Some(ks.key),
                    EngineOutput::KeyRaw { key, down: false } if is_modifier(*key) => {
                        released.push(*key);
                        None
                    }
                    EngineOutput::ChordRelease { key, mods, .. } => {
                        released.extend(mods);
                        released.push(*key);
                        None
                    }
                    EngineOutput::ReleaseMods(mods) => {
                        released.extend(mods);
                        None
                    }
                    _ => None,
                };
                if press.is_some_and(|key| !released.contains(&key)) {
                    modifiers.push(queue.remove(index));
                }
            }
        }
        buf.splice(insert_at..insert_at, modifiers.into_iter().rev());
    }

    fn gate_copy(
        &mut self,
        buf: &mut Vec<EngineOutput>,
        now: Instant,
        clipboard_gen: Option<u64>,
        held_mods: &[KeyCode],
    ) {
        if self.is_copy_done(now, clipboard_gen)
            || (self.copy_until.is_none() && !self.after_copy.is_empty())
        {
            self.copy_until = None;
            self.copy_gen = None;
            if !self.after_copy.is_empty() {
                let mut held = std::mem::take(&mut self.after_copy);
                held.append(buf);
                *buf = held;
            }
        }
        if !self.after_copy.is_empty() {
            let rest = std::mem::take(buf);
            self.hold_after_copy(buf, rest);
            for out in buf.iter() {
                apply_mod_transition(&mut self.emitted_mods, out);
            }
            return;
        }
        let mut mods = self.emitted_mods.clone();
        for &m in held_mods {
            if !mods.contains(&m) && !buf.iter().any(|out| presses_modifier(out, m)) {
                mods.push(m);
            }
        }
        let mut split_at = None;
        for (index, out) in buf.iter().enumerate() {
            if self.copy_until.is_some() && waits_for_copy(out, &mods) {
                split_at = Some(index);
                break;
            }
            if is_copy_or_cut_output(out, &mods) {
                self.arm_copy(now, clipboard_gen);
            }
            apply_mod_transition(&mut mods, out);
        }
        if let Some(index) = split_at {
            let rest = buf.split_off(index);
            self.hold_after_copy(buf, rest);
        }
        for out in buf.iter() {
            apply_mod_transition(&mut self.emitted_mods, out);
        }
    }

    fn arm_copy(&mut self, now: Instant, clipboard_gen: Option<u64>) {
        let timeout = if clipboard_gen.is_some() {
            COPY_HOLD_MAX
        } else {
            COPY_HOLD_FALLBACK
        };
        self.copy_until = Some(now + timeout);
        self.copy_gen = clipboard_gen;
        self.copy_in_flight = true;
    }

    fn hold_after_copy(&mut self, buf: &mut Vec<EngineOutput>, rest: Vec<EngineOutput>) {
        for out in rest {
            if is_mouse_button(&out) {
                buf.push(out);
            } else if is_release(&out) && !releases_held_press(&self.after_copy, &out) {
                preserve_released_modifiers(&mut self.after_copy, &out);
                buf.push(out);
            } else {
                self.after_copy.push(out);
            }
        }
    }

    fn gate_popup(&mut self, buf: &mut Vec<EngineOutput>, now: Instant) {
        if self
            .until
            .is_some_and(|until| self.released || now >= until)
        {
            self.take(buf);
        }
        // A release that arrives while nothing is held belongs to no popup.
        self.released = false;
        let rest = if self.until.is_some() {
            std::mem::take(buf)
        } else if let Some(index) = buf
            .iter()
            .position(|out| matches!(out, EngineOutput::RunSystem(action) if action.opens_popup()))
        {
            self.until = Some(now + POPUP_HOLD_MAX);
            buf.split_off(index + 1)
        } else {
            return;
        };
        for out in rest {
            // As for text: releases of keys pressed before the popup pass,
            // so the popup does not open with a modifier still down.
            if is_mouse_button(&out) {
                buf.push(out);
            } else if is_release(&out) && !releases_held_press(&self.held, &out) {
                preserve_released_modifiers(&mut self.held, &out);
                buf.push(out);
            } else {
                self.held.push(out);
            }
        }
    }

    fn gate_text(&mut self, buf: &mut Vec<EngineOutput>, now: Instant, text_pending: bool) {
        if self.text_until.is_some()
            && text_pending
            && self.text_discard_at.is_some_and(|at| now >= at)
        {
            // Keys pressed after the text never reached the OS, so dropping
            // them leaves nothing stuck; their later releases pass harmlessly.
            log::warn!(
                "[mapper] text still being typed after {} ms; discarded {} held outputs",
                TEXT_HOLD_MAX.as_millis(),
                self.after_text.len()
            );
            self.after_text.clear();
            self.text_discard_at = None;
            crate::events::emit(crate::events::CoreEvent::TypingDiscarded);
        }
        if self
            .text_until
            .is_some_and(|_| !text_pending)
        {
            self.text_until = None;
            self.text_discard_at = None;
            let mut held = std::mem::take(&mut self.after_text);
            held.append(buf);
            *buf = held;
        }
        let rest = if self.text_until.is_some() {
            std::mem::take(buf)
        } else if let Some(index) = buf
            .iter()
            .position(|out| matches!(out, EngineOutput::Literal(_) | EngineOutput::RunMacroText(_, _)))
        {
            self.text_until = Some(now + TEXT_HOLD_MAX);
            buf.split_off(index + 1)
        } else {
            return;
        };
        for out in rest {
            // Releases of keys pressed before the text pass: a modifier
            // still down in the compositor would make the text fail.
            if is_mouse_button(&out) {
                buf.push(out);
            } else if is_release(&out) && !releases_held_press(&self.after_text, &out) {
                preserve_released_modifiers(&mut self.after_text, &out);
                buf.push(out);
            } else {
                self.text_discard_at.get_or_insert(now + TEXT_HOLD_MAX);
                self.after_text.push(out);
            }
        }
    }
}

/// Release modifiers immediately for the side effect, but restore their
/// original lifetime around typing that was already queued under them.
fn preserve_released_modifiers(held: &mut Vec<EngineOutput>, release: &EngineOutput) {
    if held.is_empty() {
        return;
    }
    let mods: Vec<_> = match release {
        EngineOutput::KeyRaw { key, down: false } if is_modifier(*key) => vec![*key],
        EngineOutput::ReleaseMods(mods) | EngineOutput::ChordRelease { mods, .. } => mods.clone(),
        _ => return,
    };
    for key in mods {
        held.insert(0, EngineOutput::KeyRaw { key, down: true });
        held.push(EngineOutput::KeyRaw { key, down: false });
    }
}

fn presses_modifier(out: &EngineOutput, key: KeyCode) -> bool {
    match out {
        EngineOutput::KeyRaw { key: k, down: true } => *k == key,
        EngineOutput::ChordPress { ks, .. } => ks.key == key || ks.mods.contains(&key),
        _ => false,
    }
}

fn apply_mod_transition(mods: &mut Vec<KeyCode>, out: &EngineOutput) {
    match out {
        EngineOutput::KeyRaw { key, down: true } if is_modifier(*key) => {
            if !mods.contains(key) {
                mods.push(*key);
            }
        }
        EngineOutput::KeyRaw { key, down: false } if is_modifier(*key) => {
            mods.retain(|k| k != key);
        }
        EngineOutput::ChordPress { ks, .. } => {
            for m in &ks.mods {
                if !mods.contains(m) {
                    mods.push(*m);
                }
            }
            if is_modifier(ks.key) && !mods.contains(&ks.key) {
                mods.push(ks.key);
            }
        }
        EngineOutput::ChordRelease {
            key,
            mods: released,
            ..
        } => {
            mods.retain(|k| k != key && !released.contains(k));
        }
        EngineOutput::ReleaseMods(released) => {
            mods.retain(|k| !released.contains(k));
        }
        _ => {}
    }
}

fn is_copy_or_cut_output(out: &EngineOutput, held_mods: &[KeyCode]) -> bool {
    match out {
        EngineOutput::ClipboardWriteSent { .. } => true,
        EngineOutput::EditShortcut { command, .. } => matches!(
            command,
            super::shortcuts::EditCommand::Copy | super::shortcuts::EditCommand::Cut
        ),
        EngineOutput::Stroke { ks, .. } | EngineOutput::ChordPress { ks, .. } => {
            super::action::is_copy_stroke_with_held(ks, held_mods)
                || super::action::is_cut_stroke_with_held(ks, held_mods)
        }
        EngineOutput::KeyRaw { key, down: true } => {
            super::action::is_copy_stroke_with_held(
                &Keystroke {
                    mods: Vec::new(),
                    key: *key,
                },
                held_mods,
            ) || super::action::is_cut_stroke_with_held(
                &Keystroke {
                    mods: Vec::new(),
                    key: *key,
                },
                held_mods,
            )
        }
        _ => false,
    }
}

/// Output that must wait for a preceding Copy/Cut to update the clipboard:
/// focus-switching actions (so the source app does not lose focus mid-copy),
/// tab close/switch shortcuts (so the source tab is not closed/unfocused
/// mid-copy), Paste shortcuts (so the newly copied data is pasted instead of
/// stale contents), shell commands (which may read the clipboard or switch
/// focus), and clipboard-backed text insertion (which snapshots and restores
/// the clipboard).
fn waits_for_copy(out: &EngineOutput, held_mods: &[KeyCode]) -> bool {
    match out {
        EngineOutput::RunSystem(action) => action.switches_focus(),
        EngineOutput::RunCommand(_) | EngineOutput::RunMacroCommand(_, _) => true,
        EngineOutput::EditShortcut { command, .. } => matches!(
            command,
            super::shortcuts::EditCommand::Paste
                | super::shortcuts::EditCommand::CloseTab
                | super::shortcuts::EditCommand::NextTab
                | super::shortcuts::EditCommand::PreviousTab
                | super::shortcuts::EditCommand::NewTab
        ),
        EngineOutput::Literal(text) | EngineOutput::RunMacroText(text, _) => {
            crate::text_input::may_use_clipboard(text)
        }
        EngineOutput::Stroke { ks, .. } | EngineOutput::ChordPress { ks, .. } => {
            super::action::is_focus_switch_stroke_with_held(ks, held_mods)
                || super::action::is_paste_stroke_with_held(ks, held_mods)
        }
        EngineOutput::KeyRaw { key, down: true } => {
            let ks = Keystroke {
                mods: Vec::new(),
                key: *key,
            };
            super::action::is_focus_switch_stroke_with_held(&ks, held_mods)
                || super::action::is_paste_stroke_with_held(&ks, held_mods)
        }
        _ => false,
    }
}

/// A mouse button passed through as it is. Pointer movement is never held,
/// so a click held behind a macro, text or popup would replay at wherever
/// the pointer went meanwhile; it goes out at once instead.
fn is_mouse_button(out: &EngineOutput) -> bool {
    matches!(out, EngineOutput::KeyRaw { key, .. } if super::keys::MOUSE_BUTTON_CODES.contains(&key.code()))
}

fn is_release(out: &EngineOutput) -> bool {
    matches!(
        out,
        EngineOutput::KeyRaw { down: false, .. }
            | EngineOutput::ChordRelease { .. }
            | EngineOutput::ReleaseMods(_)
    )
}

/// Whether `release` belongs to a press that is itself held in `held`.
fn releases_held_press(held: &[EngineOutput], release: &EngineOutput) -> bool {
    let pressed = |key: KeyCode| {
        held.iter().any(|out| match out {
            EngineOutput::KeyRaw { key: k, down: true } => *k == key,
            EngineOutput::ChordPress { ks, .. } => ks.key == key || ks.mods.contains(&key),
            _ => false,
        })
    };
    match release {
        EngineOutput::KeyRaw { key, .. } => pressed(*key),
        EngineOutput::ChordRelease { key, .. } => pressed(*key),
        EngineOutput::ReleaseMods(mods) => mods.iter().any(|key| pressed(*key)),
        _ => false,
    }
}

/// Receives key transitions (`true` = press) that must reach the OS
/// together, in order.
pub(super) trait EventSink {
    fn emit(&mut self, events: &[(KeyCode, bool)]) -> Result<(), String>;
    /// Whether the most recent injection succeeded; `false` when the OS
    /// blocked synthetic input (for example, Windows UIPI on an elevated window).
    fn take_injection_ok(&mut self) -> bool {
        true
    }
    /// Suppress Start-menu / menu-bar activation before temporarily releasing
    /// a held `Meta` or `Alt` modifier (used on Windows).
    fn mask_modifier_release(&mut self) -> Result<(), String> {
        Ok(())
    }
    #[cfg(target_os = "linux")]
    fn physical_input(&mut self, _key: KeyCode, _source: Option<usize>) {}
    #[cfg(target_os = "linux")]
    fn overlapping_button(&mut self, _source: usize, _key: KeyCode, _down: bool) -> Result<(), String> {
        Ok(())
    }
    fn emit_action(&mut self, key: KeyCode, down: bool) -> Result<(), String> {
        self.emit(&[(key, down)])
    }
    #[cfg(target_os = "windows")]
    fn scroll(&mut self, _delta: i16, _horizontal: bool) -> Result<(), String> {
        Ok(())
    }
    #[cfg(target_os = "linux")]
    fn pointer(&mut self, _source: usize, _event: &[evdev::InputEvent]) -> Result<(), String> {
        Ok(())
    }
}

pub(super) trait SideEffects {
    fn held_layer_changed(&mut self, _state: super::layer_state::HeldLayerState) {}
    fn copy_command_sent(&mut self) {
        crate::events::emit(crate::events::CoreEvent::CopyCommandSent);
    }
    fn sleep(&mut self, duration: Duration);
    fn type_text(&mut self, text: &str);
    fn type_macro_text(&mut self, text: &str, job: &crate::text_input::MacroText);
    fn text_pending(&self) -> bool {
        false
    }
    /// Monotonic clipboard owner generation from the OS/compositor, when
    /// available, used to release focus-switching actions held behind Copy/Cut
    /// as soon as the focused app finishes writing to the clipboard.
    fn clipboard_generation(&self) -> Option<u64> {
        None
    }
    fn run_system(&mut self, action: &SystemAction);
    fn run_command(&mut self, command: &ProcessInvocation);
    fn run_macro_command(
        &mut self,
        command: &ProcessInvocation,
        job: &super::commands::MacroCommand,
    ) {
        job.spawn(command.clone());
    }
}

/// One input from a [`LoopDriver`], in arrival order.
pub(super) enum DriverInput {
    Key {
        key: KeyCode,
        down: bool,
        at: Instant,
        #[cfg(target_os = "linux")]
        source: Option<usize>,
    },
    /// Auto-repeat of a held key, for an OS that does not repeat injected
    /// keys itself.
    #[cfg_attr(not(target_os = "windows"), allow(dead_code))]
    Repeat(KeyCode),
    #[cfg(target_os = "linux")]
    OverlappingButton {
        source: usize,
        key: KeyCode,
        down: bool,
        at: Instant,
    },
    #[cfg(target_os = "linux")]
    Pointer {
        source: usize,
        event: Vec<evdev::InputEvent>,
        at: Instant,
    },
    #[cfg(target_os = "windows")]
    Scroll { delta: i16, horizontal: bool, at: Instant },
}

pub(super) trait LoopDriver {
    #[cfg(target_os = "linux")]
    fn waiting_for_inputs(&self) -> bool { false }

    /// Temporarily return physical devices to the desktop for a system dialog.
    #[cfg(target_os = "linux")]
    fn suspend_capture(&mut self, _suspended: bool) -> Result<bool, String> {
        Ok(true)
    }
    fn now(&mut self) -> Instant;
    /// Timestamp read after a synchronous `flush_out` finishes, used to anchor
    /// Copy/Cut settle timers after `emit_stroke_tap` sleeps complete. Real OS
    /// drivers return `Instant::now()`; deterministic test drivers keep `before`.
    fn after_flush_now(&mut self, before: Instant) -> Instant {
        before
    }
    /// Nearest instant when a hardware-debounced transition finishes settling.
    fn debounce_deadline(&self) -> Option<Instant> {
        None
    }
    /// Earliest hardware timestamp of a transition still settling in
    /// hardware debounce, so hold timers do not expire past queued input.
    fn settling_since(&self) -> Option<Instant> {
        None
    }
    fn wait(&mut self, timeout: Duration) -> Result<bool, String>;
    /// Nonblocking: called after every wait, including timeout and control wakes.
    fn fetch_key_events(&mut self) -> Result<Vec<(KeyCode, bool)>, String>;
    fn fetch_timed_key_events(&mut self) -> Result<Vec<(KeyCode, bool, Instant)>, String> {
        let events = self.fetch_key_events()?;
        Ok(events
            .into_iter()
            .map(|(key, down)| (key, down, self.now()))
            .collect())
    }
    /// Everything received since the last fetch, repeats in their place
    /// among the transitions.
    fn fetch_inputs(&mut self) -> Result<Vec<DriverInput>, String> {
        Ok(self
            .fetch_timed_key_events()?
            .into_iter()
            .map(|(key, down, at)| DriverInput::Key { key, down, at, #[cfg(target_os = "linux")] source: None })
            .collect())
    }
}

/// Log target of the key trace: every physical key event and everything the
/// engine emits, with millisecond times. Enable it with
/// `RUST_LOG=info,tecloid_core::mapper::trace=debug`.
const TRACE: &str = "tecloid_core::mapper::trace";

fn trace_enabled() -> bool {
    log::log_enabled!(target: TRACE, log::Level::Debug)
}

/// Milliseconds since the first traced event, so gaps read directly.
fn trace_ms(at: Instant) -> u128 {
    static START: std::sync::OnceLock<Instant> = std::sync::OnceLock::new();
    let start = *START.get_or_init(|| at);
    at.saturating_duration_since(start).as_millis()
}

fn trace_output(out: &EngineOutput) -> String {
    match out {
        EngineOutput::KeyRaw { key, down } => {
            format!("key {key:?} {}", if *down { "down" } else { "up" })
        }
        EngineOutput::Stroke { ks, .. } => format!("tap {:?}+{:?}", ks.mods, ks.key),
        EngineOutput::ChordPress { ks, .. } => format!("press {:?}+{:?}", ks.mods, ks.key),
        EngineOutput::ChordRelease { key, mods, .. } => format!("release {key:?} mods {mods:?}"),
        EngineOutput::ReleaseMods(mods) => format!("release mods {mods:?}"),
        EngineOutput::RunSystem(_) => "system action".into(),
        EngineOutput::EditShortcut { command, .. } => format!("shortcut {command:?}"),
        EngineOutput::RunCommand(_) | EngineOutput::RunMacroCommand(_, _) => "command".into(),
        // Only the length: typed text may be private.
        EngineOutput::Literal(text) | EngineOutput::RunMacroText(text, _) => {
            format!("text ({} chars)", text.chars().count())
        }
        EngineOutput::ClipboardWriteSent { .. } => "clipboard write".into(),
    }
}

pub(super) fn process_iteration_with<D: LoopDriver, S: EventSink, E: SideEffects>(
    driver: &mut D,
    engine: &mut Engine,
    hold: &mut OutputHold,
    sink: &mut S,
    effects: &mut E,
    out_buf: &mut Vec<EngineOutput>,
) -> Result<(), String> {
    const MAX_WAIT: Duration = Duration::from_millis(100);

    let now = driver.now();
    let pending = effects.text_pending();
    engine.set_text_pending(pending, now);
    hold.poll_copy(now, effects.clipboard_generation());
    engine.set_copy_pending(hold.copy_pending());
    let tick_now = driver.settling_since().map_or(now, |at| now.min(at));
    let debounce_wait = driver
        .debounce_deadline()
        .map(|until| until.saturating_duration_since(now));
    let engine_wait = engine.next_deadline(tick_now).map(|d| {
        if d.is_zero() || driver.settling_since().is_none() {
            d
        } else {
            // While `tick_now` is clamped to a settling transition,
            // future engine deadlines cannot fire until debounce settles.
            let remaining = (tick_now + d).saturating_duration_since(now);
            debounce_wait.map_or(remaining, |deb| remaining.max(deb))
        }
    });
    let mut wait = engine_wait.map(|d| d.min(MAX_WAIT)).unwrap_or(MAX_WAIT);
    if let Some(until) = hold.deadline(now, engine.macro_waiting_for_copy()) {
        wait = wait.min(until.saturating_duration_since(now));
    }
    if let Some(deb) = debounce_wait {
        wait = wait.min(deb);
    }

    driver.wait(wait)?;
    // Nonblocking fetch also covers events arriving just as poll times out.
    {
        for input in driver.fetch_inputs()? {
            // The hold behind a macro is measured from when the input
            // arrived, not from before the wait.
            let arrived = match &input {
                DriverInput::Key { at, .. } => (*at).max(now),
                DriverInput::Repeat(_) => now,
                #[cfg(target_os = "linux")]
                DriverInput::Pointer { at, .. } | DriverInput::OverlappingButton { at, .. } => (*at).max(now),
                #[cfg(target_os = "windows")]
                DriverInput::Scroll { at, .. } => (*at).max(now),
            };
            let during_macro = engine.macro_running();
            let start = out_buf.len();
            let mut click = false;
            match input {
                DriverInput::Key { key, down, at, #[cfg(target_os = "linux")] source } => {
                    #[cfg(target_os = "linux")]
                    sink.physical_input(key, source);
                    click = (down || cfg!(target_os = "linux")) && super::keys::MOUSE_BUTTON_CODES.contains(&key.code());
                    if trace_enabled() {
                        log::debug!(
                            target: TRACE,
                            "{:>8} ms  in  {key:?} {}{}",
                            trace_ms(at),
                            if down { "down" } else { "up" },
                            engine.top_layer().map(|l| format!("  [layer {l}]")).unwrap_or_default()
                        );
                    }
                    engine.handle_key_event(key, down, at, out_buf);
                    effects.held_layer_changed(engine.held_layer_state());
                }
                DriverInput::Repeat(key) => engine.repeat(key, out_buf),
                #[cfg(target_os = "windows")]
                DriverInput::Scroll { delta, horizontal, at } => {
                    engine.handle_scroll(at, out_buf);
                    hold.gate_with_mods(
                        out_buf,
                        arrived,
                        effects.text_pending(),
                        effects.clipboard_generation(),
                        &engine.held_modifiers(),
                    );
                    hold.flush_pointer_modifiers(out_buf);
                    let ok = flush_out_tracked(sink, effects, out_buf)?;
                    hold.finish_copy_emit(driver.after_flush_now(arrived), ok);
                    sink.scroll(delta, horizontal)?;
                    continue;
                }
                #[cfg(target_os = "linux")]
                DriverInput::OverlappingButton { source, key, down, at } => {
                    if down {
                        engine.note_activity(at);
                    }
                    hold.gate_with_mods(
                        out_buf,
                        arrived,
                        effects.text_pending(),
                        effects.clipboard_generation(),
                        &engine.held_modifiers(),
                    );
                    hold.flush_pointer_modifiers(out_buf);
                    let ok = flush_out_tracked(sink, effects, out_buf)?;
                    hold.finish_copy_emit(driver.after_flush_now(arrived), ok);
                    sink.overlapping_button(source, key, down)?;
                    continue;
                }
                #[cfg(target_os = "linux")]
                DriverInput::Pointer { source, event, at } => {
                    let scroll = event.iter().any(|ev| {
                        ev.event_type() == evdev::EventType::RELATIVE
                            && matches!(
                                evdev::RelativeAxisCode(ev.code()),
                                evdev::RelativeAxisCode::REL_WHEEL
                                    | evdev::RelativeAxisCode::REL_HWHEEL
                                    | evdev::RelativeAxisCode::REL_WHEEL_HI_RES
                                    | evdev::RelativeAxisCode::REL_HWHEEL_HI_RES
                            )
                    });
                    let touchpad_action = event.iter().any(|ev| {
                        ev.event_type() == evdev::EventType::KEY
                            && ev.value() == 1
                            && matches!(
                                evdev::KeyCode::new(ev.code()),
                                evdev::KeyCode::BTN_TOUCH
                                    | evdev::KeyCode::BTN_TOOL_DOUBLETAP
                                    | evdev::KeyCode::BTN_TOOL_TRIPLETAP
                                    | evdev::KeyCode::BTN_TOOL_QUADTAP
                            )
                    });
                    if scroll {
                        // Ctrl+scroll and the like: the held key was used.
                        engine.handle_scroll(at, out_buf);
                    } else if touchpad_action {
                        // Touchpad tap-to-click or multi-finger scroll cancels
                        // a pending late tap without committing undecided holds.
                        engine.note_activity(at);
                    }
                    // Deliver earlier modifiers/buttons before pointer movement.
                    hold.gate_with_mods(
                        out_buf,
                        arrived,
                        effects.text_pending(),
                        effects.clipboard_generation(),
                        &engine.held_modifiers(),
                    );
                    if scroll {
                        hold.flush_pointer_modifiers(out_buf);
                    }
                    let ok = flush_out_tracked(sink, effects, out_buf)?;
                    hold.finish_copy_emit(driver.after_flush_now(arrived), ok);
                    sink.pointer(source, &event)?;
                    continue;
                }
            }
            if during_macro {
                hold.hold_typed(out_buf, start, arrived);
            }
            // Dispatch a layout change before evaluating the next key's
            // layout conditions, even when both arrived in one read.
            if !click && out_buf[start..].iter().any(|event|
                matches!(event, EngineOutput::RunSystem(action) if action.switches_layout()))
            {
                hold.gate_with_mods(
                    out_buf,
                    arrived,
                    effects.text_pending(),
                    effects.clipboard_generation(),
                    &engine.held_modifiers(),
                );
                let ok = flush_out_tracked(sink, effects, out_buf)?;
                hold.finish_copy_emit(driver.after_flush_now(arrived), ok);
            }
            if click {
                hold.gate_with_mods(
                    out_buf,
                    arrived,
                    effects.text_pending(),
                    effects.clipboard_generation(),
                    &engine.held_modifiers(),
                );
                hold.flush_pointer_modifiers(out_buf);
                let ok = flush_out_tracked(sink, effects, out_buf)?;
                hold.finish_copy_emit(driver.after_flush_now(arrived), ok);
                #[cfg(target_os = "linux")]
                sink.physical_input(KeyCode::KEY_RESERVED, None);
            }
        }
    }

    let now = driver.now();
    hold.poll_copy(now, effects.clipboard_generation());
    engine.set_copy_pending(hold.copy_pending());
    let tick_now = driver.settling_since().map_or(now, |at| now.min(at));
    engine.tick(tick_now, out_buf);
    hold.release_typed(out_buf, now, engine.macro_running());
    effects.held_layer_changed(engine.held_layer_state());
    hold.gate_with_mods(
        out_buf,
        now,
        effects.text_pending(),
        effects.clipboard_generation(),
        &engine.held_modifiers(),
    );
    let ok = flush_out_tracked(sink, effects, out_buf)?;
    hold.finish_copy_emit(driver.after_flush_now(now), ok);
    Ok(())
}

pub(super) fn is_modifier(key: KeyCode) -> bool {
    matches!(
        key,
        KeyCode::KEY_LEFTCTRL
            | KeyCode::KEY_RIGHTCTRL
            | KeyCode::KEY_LEFTSHIFT
            | KeyCode::KEY_RIGHTSHIFT
            | KeyCode::KEY_LEFTALT
            | KeyCode::KEY_RIGHTALT
            | KeyCode::KEY_LEFTMETA
            | KeyCode::KEY_RIGHTMETA
    )
}

fn emit_stroke_tap<S: EventSink, E: SideEffects>(
    sink: &mut S,
    effects: &mut E,
    ks: &Keystroke,
    mod_delay: Duration,
) -> Result<(), String> {
    let mod_delay = mod_delay.min(MAX_BLOCKING_MOD_DELAY);
    if !ks.mods.is_empty() {
        let mut ev = Vec::with_capacity(ks.mods.len());
        for m in &ks.mods {
            ev.push((*m, true));
        }
        sink.emit(&ev)?;
        effects.sleep(mod_delay);
    }

    // Down and up go in separate `EV_SYN` frames (with a tiny gap) so the
    // tap isn't seen as a zero-duration event and dropped.
    sink.emit_action(ks.key, true)?;
    effects.sleep(KEY_TAP_GAP);
    sink.emit_action(ks.key, false)?;

    if !ks.mods.is_empty() {
        effects.sleep(mod_delay);
        let mut ev = Vec::with_capacity(ks.mods.len());
        for m in ks.mods.iter().rev() {
            ev.push((*m, false));
        }
        sink.emit(&ev)?;
    }

    Ok(())
}

fn emit_chord_press<S: EventSink, E: SideEffects>(
    sink: &mut S,
    effects: &mut E,
    ks: &Keystroke,
    mod_delay: Duration,
) -> Result<(), String> {
    let mod_delay = mod_delay.min(MAX_BLOCKING_MOD_DELAY);
    if !ks.mods.is_empty() {
        let mut ev = Vec::with_capacity(ks.mods.len());
        for m in &ks.mods {
            ev.push((*m, true));
        }
        sink.emit(&ev)?;
        effects.sleep(mod_delay);
    }
    sink.emit_action(ks.key, true)?;
    Ok(())
}

fn emit_chord_release<S: EventSink, E: SideEffects>(
    sink: &mut S,
    effects: &mut E,
    key: KeyCode,
    mods: &[KeyCode],
    mod_delay: Duration,
) -> Result<(), String> {
    let mod_delay = mod_delay.min(MAX_BLOCKING_MOD_DELAY);
    sink.emit(&[(key, false)])?;

    if !mods.is_empty() {
        effects.sleep(mod_delay);
        let mut ev = Vec::with_capacity(mods.len());
        for m in mods.iter().rev() {
            ev.push((*m, false));
        }
        sink.emit(&ev)?;
    }
    Ok(())
}

#[cfg(any(target_os = "windows", test))]
pub(super) fn flush_out_with<S: EventSink, E: SideEffects>(
    sink: &mut S,
    effects: &mut E,
    buf: &mut Vec<EngineOutput>,
) -> Result<(), String> {
    flush_out_tracked(sink, effects, buf).map(|_| ())
}

/// Emit `buf` through `sink` and `effects`, returning `false` if the OS
/// rejected any key injection in this batch (for example, Windows UIPI).
pub(super) fn flush_out_tracked<S: EventSink, E: SideEffects>(
    sink: &mut S,
    effects: &mut E,
    buf: &mut Vec<EngineOutput>,
) -> Result<bool, String> {
    if buf.is_empty() {
        return Ok(true);
    }
    // We emit in chunks: most EngineOutput variants go into a single atomic batch, while
    // chords, literals, and side effects need ordered flush boundaries.
    let mut events: Vec<(KeyCode, bool)> = Vec::with_capacity(buf.len() * 3);
    let mut all_ok = true;

    fn flush_events<S: EventSink>(
        sink: &mut S,
        events: &mut Vec<(KeyCode, bool)>,
        all_ok: &mut bool,
    ) -> Result<(), String> {
        if events.is_empty() {
            return Ok(());
        }
        sink.emit(events)?;
        events.clear();
        *all_ok &= sink.take_injection_ok();
        Ok(())
    }

    if trace_enabled() {
        let ms = trace_ms(Instant::now());
        for out in buf.iter() {
            log::debug!(target: TRACE, "{ms:>8} ms  out {}", trace_output(out));
        }
    }
    for out in buf.drain(..) {
        match out {
            EngineOutput::KeyRaw { key, down } => {
                let code = key.code();
                // Two transitions of the same key must not share one
                // `EV_SYN` frame — some apps coalesce them and lose the
                // first transition (a press+release becomes a no-op). A
                // replayed buffer emits both at once, so give them the same
                // gap as a synthetic tap.
                if events.iter().any(|ev| ev.0.code() == code) {
                    flush_events(sink, &mut events, &mut all_ok)?;
                    effects.sleep(KEY_TAP_GAP);
                }
                events.push((key, down));
            }
            EngineOutput::Stroke { ks, mod_delay } => {
                flush_events(sink, &mut events, &mut all_ok)?;
                emit_stroke_tap(sink, effects, &ks, mod_delay)?;
                let ok = sink.take_injection_ok();
                all_ok &= ok;
                if ok && super::action::is_copy_stroke(&ks) {
                    effects.copy_command_sent();
                }
            }
            EngineOutput::ChordPress { ks, mod_delay } => {
                flush_events(sink, &mut events, &mut all_ok)?;
                emit_chord_press(sink, effects, &ks, mod_delay)?;
                let ok = sink.take_injection_ok();
                all_ok &= ok;
                if ok && super::action::is_copy_stroke(&ks) {
                    effects.copy_command_sent();
                }
            }
            EngineOutput::ChordRelease {
                key,
                mods,
                mod_delay,
            } => {
                flush_events(sink, &mut events, &mut all_ok)?;
                emit_chord_release(sink, effects, key, &mods, mod_delay)?;
                all_ok &= sink.take_injection_ok();
            }
            EngineOutput::ReleaseMods(mods) => {
                for m in mods {
                    let code = m.code();
                    // Same rule as KeyRaw: two transitions of one key must
                    // not share an `EV_SYN` frame or they may coalesce.
                    if events.iter().any(|ev| ev.0.code() == code) {
                        flush_events(sink, &mut events, &mut all_ok)?;
                        effects.sleep(KEY_TAP_GAP);
                    }
                    events.push((m, false));
                }
            }
            EngineOutput::RunSystem(action) => {
                flush_events(sink, &mut events, &mut all_ok)?;
                if let SystemAction::Keys(ks) = &action {
                    emit_stroke_tap(sink, effects, ks, Duration::ZERO)?;
                    all_ok &= sink.take_injection_ok();
                    continue;
                }
                effects.run_system(&action);
            }
            EngineOutput::EditShortcut {
                command,
                held,
                mod_delay,
            } => {
                flush_events(sink, &mut events, &mut all_ok)?;
                // `None`: no safe shortcut in the focused window.
                let resolved = super::shortcuts::edit_keystroke(command);
                if trace_enabled() {
                    log::debug!(
                        target: TRACE,
                        "shortcut {command:?} -> {:?} (held {held:?})",
                        resolved.as_ref().map(|ks| (&ks.mods, ks.key)),
                    );
                }
                let Some(mut ks) = resolved else {
                    continue;
                };
                let is_ctrl = |k: KeyCode| {
                    matches!(k, KeyCode::KEY_LEFTCTRL | KeyCode::KEY_RIGHTCTRL)
                };
                let is_shift = |k: KeyCode| {
                    matches!(k, KeyCode::KEY_LEFTSHIFT | KeyCode::KEY_RIGHTSHIFT)
                };
                let is_alt = |k: KeyCode| {
                    matches!(k, KeyCode::KEY_LEFTALT | KeyCode::KEY_RIGHTALT)
                };
                let is_meta = |k: KeyCode| {
                    matches!(k, KeyCode::KEY_LEFTMETA | KeyCode::KEY_RIGHTMETA)
                };
                let wants_ctrl = ks.mods.iter().copied().any(is_ctrl);
                let wants_shift = ks.mods.iter().copied().any(is_shift);
                let wants_alt = ks.mods.iter().copied().any(is_alt);
                let wants_meta = ks.mods.iter().copied().any(is_meta);
                let held_ctrl = held.iter().copied().any(is_ctrl);
                let held_shift = held.iter().copied().any(is_shift);
                let held_alt = held.iter().copied().any(is_alt);
                let held_meta = held.iter().copied().any(is_meta);
                // Temporarily release held modifiers that the resolved edit
                // shortcut does not want (e.g. held Shift must not turn
                // sys:undo into Ctrl+Shift+Z, and held Alt/Meta must not turn
                // sys:copy into Alt+Ctrl+C).
                let suppressed: Vec<KeyCode> = held
                    .iter()
                    .copied()
                    .filter(|&m| {
                        (!wants_ctrl && is_ctrl(m))
                            || (!wants_shift && is_shift(m))
                            || (!wants_alt && is_alt(m))
                            || (!wants_meta && is_meta(m))
                    })
                    .collect();
                if !suppressed.is_empty() {
                    if suppressed.iter().copied().any(|m| is_alt(m) || is_meta(m)) {
                        sink.mask_modifier_release()?;
                        all_ok &= sink.take_injection_ok();
                    }
                    let release: Vec<_> = suppressed.iter().map(|&m| (m, false)).collect();
                    sink.emit(&release)?;
                    all_ok &= sink.take_injection_ok();
                    effects.sleep(KEY_TAP_GAP);
                }
                ks.mods.retain(|&m| {
                    !(is_ctrl(m) && held_ctrl)
                        && !(is_shift(m) && held_shift)
                        && !(is_alt(m) && held_alt)
                        && !(is_meta(m) && held_meta)
                });
                emit_stroke_tap(sink, effects, &ks, mod_delay)?;
                let ok = sink.take_injection_ok();
                all_ok &= ok;
                if !suppressed.is_empty() {
                    effects.sleep(KEY_TAP_GAP);
                    let restore: Vec<_> = suppressed.iter().map(|&m| (m, true)).collect();
                    sink.emit(&restore)?;
                    all_ok &= sink.take_injection_ok();
                }
                if ok && command == super::shortcuts::EditCommand::Copy {
                    effects.copy_command_sent();
                }
            }
            EngineOutput::RunCommand(command) => {
                flush_events(sink, &mut events, &mut all_ok)?;
                effects.run_command(&command);
            }
            EngineOutput::RunMacroCommand(command, job) => {
                flush_events(sink, &mut events, &mut all_ok)?;
                if !job.cancelled() {
                    effects.run_macro_command(&command, &job);
                }
            }
            EngineOutput::RunMacroText(text, job) => {
                flush_events(sink, &mut events, &mut all_ok)?;
                if !job.cancelled() {
                    effects.type_macro_text(&text, &job);
                }
            }
            EngineOutput::Literal(text) => {
                flush_events(sink, &mut events, &mut all_ok)?;
                effects.type_text(&text);
            }
            EngineOutput::ClipboardWriteSent { copy } => {
                flush_events(sink, &mut events, &mut all_ok)?;
                if copy && all_ok {
                    effects.copy_command_sent();
                }
            }
        }
    }
    flush_events(sink, &mut events, &mut all_ok)?;
    Ok(all_ok)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mapper::config::{ActionSpec, MapperConfig, Rule, Settings};
    use std::collections::{HashMap, VecDeque};
    #[derive(Default)]
    struct FakeSink {
        batches: Vec<Vec<(u16, i32)>>,
        fail_after: Option<usize>,
        reject_injection: bool,
        masked_releases: usize,
    }

    impl EventSink for FakeSink {
        fn take_injection_ok(&mut self) -> bool {
            !self.reject_injection
        }

        fn mask_modifier_release(&mut self) -> Result<(), String> {
            self.masked_releases += 1;
            Ok(())
        }

        fn emit(&mut self, events: &[(KeyCode, bool)]) -> Result<(), String> {
            if self.fail_after == Some(self.batches.len()) {
                return Err("output disconnected".into());
            }
            self.batches.push(
                events
                    .iter()
                    .map(|&(key, down)| (key.code(), i32::from(down)))
                    .collect(),
            );
            Ok(())
        }
    }

    #[derive(Default)]
    struct FakeEffects {
        sleeps: Vec<Duration>,
        texts: Vec<String>,
        systems: Vec<String>,
        commands: Vec<String>,
        held_layers: Vec<crate::mapper::layer_state::HeldLayerState>,
        layout_changed: std::sync::Arc<std::sync::atomic::AtomicBool>,
        copies_sent: usize,
        text_pending: bool,
        clipboard_gen: Option<u64>,
    }

    impl SideEffects for FakeEffects {
        fn text_pending(&self) -> bool {
            self.text_pending
        }

        fn clipboard_generation(&self) -> Option<u64> {
            self.clipboard_gen
        }

        fn held_layer_changed(&mut self, state: crate::mapper::layer_state::HeldLayerState) {
            self.held_layers.push(state);
        }

        fn copy_command_sent(&mut self) {
            self.copies_sent += 1;
        }

        fn sleep(&mut self, duration: Duration) {
            if !duration.is_zero() {
                self.sleeps.push(duration);
            }
        }

        fn type_text(&mut self, text: &str) {
            self.texts.push(text.to_string());
        }

        fn type_macro_text(&mut self, text: &str, job: &crate::text_input::MacroText) {
            self.type_text(text);
            job.complete(false);
        }

        fn run_system(&mut self, action: &SystemAction) {
            if action.switches_layout() {
                self.layout_changed.store(true, std::sync::atomic::Ordering::Relaxed);
            }
            let label = match action {
                SystemAction::Edit(command) => format!("edit:{command:?}"),
                SystemAction::Keys(ks) => format!("keys:{ks:?}"),
                #[cfg(target_os = "linux")]
                SystemAction::Dbus(call) => format!("dbus:{}:{}", call.destination, call.method),
                #[cfg(target_os = "linux")]
                SystemAction::Process(process) => format!("process:{}", process.program),
                #[cfg(target_os = "linux")]
                SystemAction::DetachedProcess(process) => format!("detached:{}", process.program),
                #[cfg(target_os = "linux")]
                SystemAction::X11(action) => format!("x11:{action:?}"),
                #[cfg(target_os = "windows")]
                SystemAction::Windows(action) => format!("windows:{action:?}"),
                SystemAction::AppEvent(event) => format!("app:{event:?}"),
            };
            self.systems.push(label);
        }

        fn run_command(&mut self, command: &ProcessInvocation) {
            self.commands
                .push(format!("cmd:{}:{:?}", command.program, command.args));
        }
    }

    fn key_events(batch: &[(u16, i32)]) -> Vec<(u16, i32)> {
        batch.to_vec()
    }

    struct FakeDriver {
        now_values: VecDeque<Instant>,
        waits: VecDeque<Result<bool, String>>,
        fetches: VecDeque<Result<Vec<(KeyCode, bool)>, String>>,
        seen_waits: Vec<Duration>,
        debounce_until: Option<Instant>,
        settling_at: Option<Instant>,
    }

    impl FakeDriver {
        fn new(
            now_values: Vec<Instant>,
            waits: Vec<Result<bool, String>>,
            fetches: Vec<Result<Vec<(KeyCode, bool)>, String>>,
        ) -> Self {
            Self {
                now_values: now_values.into(),
                waits: waits.into(),
                fetches: fetches.into(),
                seen_waits: Vec::new(),
                debounce_until: None,
                settling_at: None,
            }
        }
    }

    impl LoopDriver for FakeDriver {
        fn now(&mut self) -> Instant {
            self.now_values.pop_front().expect("now value")
        }

        fn debounce_deadline(&self) -> Option<Instant> {
            self.debounce_until
        }

        fn settling_since(&self) -> Option<Instant> {
            self.settling_at
        }

        fn wait(&mut self, timeout: Duration) -> Result<bool, String> {
            self.seen_waits.push(timeout);
            self.waits.pop_front().expect("wait result")
        }

        fn fetch_key_events(&mut self) -> Result<Vec<(KeyCode, bool)>, String> {
            self.fetches.pop_front().unwrap_or_else(|| Ok(Vec::new()))
        }
    }


    #[cfg(target_os = "linux")]
    #[test]
    fn layout_switch_precedes_conditional_chord_in_one_read() {
        use std::sync::atomic::Ordering;
        let cfg = serde_json::from_value(serde_json::json!({
            "rules":[
                {"key":"AltLeft","layerId":"desktop"},
                {"key":"ShiftLeft+Slash","tapAction":"text:Ё","conditionKeyboardLayouts":["ru"]}
            ],
            "layerKeymaps":{"desktop":{"keys":{"KeyC":"F14","KeyL":"F15"}}}
        }))
        .unwrap();
        let mut engine = Engine::new(&cfg);
        engine.install_test_layout_switch();
        let mut effects = FakeEffects::default();
        let changed = effects.layout_changed.clone();
        engine.set_context_source(Box::new(move || {
            crate::config::auto_switch::AutoSwitchContext {
                system_layout: Some(
                    if changed.load(Ordering::Relaxed) {
                        "ru"
                    } else {
                        "us"
                    }
                    .into(),
                ),
                ..Default::default()
            }
        }));
        let keys = vec![
            (KeyCode::KEY_LEFTALT, true),
            (KeyCode::KEY_C, true),
            (KeyCode::KEY_C, false),
            (KeyCode::KEY_LEFTALT, false),
            (KeyCode::KEY_LEFTSHIFT, true),
            (KeyCode::KEY_SLASH, true),
            (KeyCode::KEY_SLASH, false),
            (KeyCode::KEY_LEFTSHIFT, false),
        ];
        let mut driver = FakeDriver::new(
            vec![Instant::now(); keys.len() + 2],
            vec![Ok(true)],
            vec![Ok(keys)],
        );
        let mut sink = FakeSink::default();
        process_iteration_with(
            &mut driver,
            &mut engine,
            &mut OutputHold::default(),
            &mut sink,
            &mut effects,
            &mut vec![],
        )
        .unwrap();
        assert_eq!(effects.systems.len(), 1);
        assert_eq!(effects.texts, ["Ё"]);
        assert!(
            sink.batches
                .iter()
                .flatten()
                .all(|&(code, _)| code == KeyCode::KEY_LEFTSHIFT.code()),
            "{:?}",
            sink.batches
        );
    }

    fn empty_cfg() -> MapperConfig {
        MapperConfig {
            rules: Vec::new(),
            layer_keymaps: HashMap::new(),
            macros: Vec::new(),
            commands: Vec::new(),
            settings: Settings::default(),
        }
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn consent_discards_old_input_but_restores_text_ordering_afterwards() {
        let now = Instant::now();
        let key = |key| EngineOutput::KeyRaw { key, down: true };
        let mut hold = OutputHold::default();
        let mut output = vec![EngineOutput::Literal("❓".into()), key(KeyCode::KEY_A)];
        hold.gate(&mut output, now, true, None);
        output.clear(); // The text request was dispatched to its worker.
        hold.suspend_for_permission(now);
        let after_dialog = now + Duration::from_secs(60);
        output.push(key(KeyCode::KEY_B));
        hold.gate(&mut output, after_dialog, true, None);
        assert!(output.is_empty(), "typing waits for the actual insertion");
        hold.gate(&mut output, after_dialog, false, None);
        assert!(matches!(output.as_slice(), [EngineOutput::KeyRaw { key: KeyCode::KEY_B, down: true }]));
    }

    #[test]
    fn output_failure_stops_before_later_side_effects() {
        for successful_batches in [0, 1] {
            let mut sink = FakeSink {
                fail_after: Some(successful_batches),
                ..Default::default()
            };
            let mut effects = FakeEffects::default();
            // Repeated codes force separate output batches.
            let mut buf = vec![
                EngineOutput::KeyRaw {
                    key: KeyCode::KEY_A,
                    down: true,
                },
                EngineOutput::KeyRaw {
                    key: KeyCode::KEY_A,
                    down: false,
                },
                EngineOutput::Literal("must not type".into()),
                EngineOutput::RunSystem(SystemAction::AppEvent(
                    crate::config::app_action::AppAction::parse("showAppWindow").unwrap(),
                )),
                EngineOutput::RunCommand(ProcessInvocation {
                    program: "unused".into(),
                    args: vec![],
                    working_directory: None,
                }),
            ];
            assert_eq!(
                flush_out_with(&mut sink, &mut effects, &mut buf),
                Err("output disconnected".into())
            );
            assert_eq!(sink.batches.len(), successful_batches);
            if successful_batches == 1 {
                assert_eq!(sink.batches[0], [(KeyCode::KEY_A.code(), 1)]);
            }
            assert!(effects.texts.is_empty());
            assert!(effects.systems.is_empty());
            assert!(effects.commands.is_empty());
            assert!(buf.is_empty());
        }
    }

    #[test]
    fn iteration_propagates_input_and_output_failures_without_side_effects() {
        for failure in ["wait", "fetch", "emit"] {
            let now = Instant::now();
            let mut driver = FakeDriver::new(
                vec![now, now, now],
                vec![if failure == "wait" {
                    Err("wait failed".into())
                } else {
                    Ok(true)
                }],
                vec![if failure == "fetch" {
                    Err("fetch failed".into())
                } else {
                    Ok(vec![(KeyCode::KEY_A, true)])
                }],
            );
            let mut engine = Engine::new(&empty_cfg());
            let mut hold = OutputHold::default();
            let mut sink = FakeSink {
                fail_after: Some(0),
                ..Default::default()
            };
            let mut effects = FakeEffects::default();
            let mut buf = vec![];
            let result = process_iteration_with(
                &mut driver,
                &mut engine,
                &mut hold,
                &mut sink,
                &mut effects,
                &mut buf,
            );
            let expected = match failure {
                "wait" => "wait failed",
                "fetch" => "fetch failed",
                _ => "output disconnected",
            };
            assert_eq!(result, Err(expected.into()), "{failure}");
            assert!(sink.batches.is_empty());
            assert!(effects.texts.is_empty());
            assert!(effects.systems.is_empty());
            assert!(effects.commands.is_empty());
            if failure == "wait" {
                assert_eq!(driver.fetches.len(), 1, "fetched after wait failed");
            }
        }
    }

    #[test]
    fn flush_out_routes_key_batches_literals_and_systems() {
        let mut sink = FakeSink::default();
        let mut effects = FakeEffects::default();
        let mut buf = vec![
            EngineOutput::KeyRaw {
                key: KeyCode::KEY_A,
                down: true,
            },
            EngineOutput::ReleaseMods(vec![KeyCode::KEY_LEFTSHIFT]),
            EngineOutput::Stroke {
                ks: Keystroke {
                    mods: vec![KeyCode::KEY_LEFTCTRL],
                    key: KeyCode::KEY_C,
                },
                mod_delay: Duration::from_millis(2),
            },
            EngineOutput::Literal("tail".into()),
            EngineOutput::RunSystem(SystemAction::AppEvent(
                crate::config::app_action::AppAction::parse("showAppWindow").unwrap(),
            )),
            EngineOutput::RunCommand(ProcessInvocation {
                program: "sh".into(),
                working_directory: None,
                args: vec!["-lc".into(), "notify-send done".into()],
            }),
        ];

        flush_out_with(&mut sink, &mut effects, &mut buf).expect("flush");

        assert!(buf.is_empty());
        assert_eq!(sink.batches.len(), 5);
        assert_eq!(
            key_events(&sink.batches[0]),
            vec![
                (KeyCode::KEY_A.code(), 1),
                (KeyCode::KEY_LEFTSHIFT.code(), 0)
            ]
        );
        assert_eq!(
            key_events(&sink.batches[1]),
            vec![(KeyCode::KEY_LEFTCTRL.code(), 1)]
        );
        assert_eq!(
            key_events(&sink.batches[2]),
            vec![(KeyCode::KEY_C.code(), 1)]
        );
        assert_eq!(
            key_events(&sink.batches[3]),
            vec![(KeyCode::KEY_C.code(), 0)]
        );
        assert_eq!(
            key_events(&sink.batches[4]),
            vec![(KeyCode::KEY_LEFTCTRL.code(), 0)]
        );
        assert_eq!(
            effects.sleeps,
            vec![
                Duration::from_millis(2),
                Duration::from_millis(1),
                Duration::from_millis(2)
            ]
        );
        assert_eq!(effects.texts, vec!["tail".to_string()]);
        assert_eq!(effects.systems, vec!["app:ShowAppWindow".to_string()]);
        assert_eq!(
            effects.commands,
            vec!["cmd:sh:[\"-lc\", \"notify-send done\"]".to_string()]
        );
    }

    #[test]
    fn flush_out_preserves_chord_press_and_release_order() {
        let mut sink = FakeSink::default();
        let mut effects = FakeEffects::default();
        let mut buf = vec![
            EngineOutput::ChordPress {
                ks: Keystroke {
                    mods: vec![KeyCode::KEY_LEFTALT],
                    key: KeyCode::KEY_TAB,
                },
                mod_delay: Duration::from_millis(3),
            },
            EngineOutput::ChordRelease {
                key: KeyCode::KEY_TAB,
                mods: vec![KeyCode::KEY_LEFTALT],
                mod_delay: Duration::from_millis(3),
            },
        ];

        flush_out_with(&mut sink, &mut effects, &mut buf).expect("flush");

        assert_eq!(sink.batches.len(), 4);
        assert_eq!(
            key_events(&sink.batches[0]),
            vec![(KeyCode::KEY_LEFTALT.code(), 1)]
        );
        assert_eq!(
            key_events(&sink.batches[1]),
            vec![(KeyCode::KEY_TAB.code(), 1)]
        );
        assert_eq!(
            key_events(&sink.batches[2]),
            vec![(KeyCode::KEY_TAB.code(), 0)]
        );
        assert_eq!(
            key_events(&sink.batches[3]),
            vec![(KeyCode::KEY_LEFTALT.code(), 0)]
        );
        assert_eq!(
            effects.sleeps,
            vec![Duration::from_millis(3), Duration::from_millis(3)]
        );
    }

    /// Delivers one batch of inputs, repeats included.
    struct InputDriver(Vec<DriverInput>);

    impl LoopDriver for InputDriver {
        fn now(&mut self) -> Instant {
            Instant::now()
        }

        fn wait(&mut self, _timeout: Duration) -> Result<bool, String> {
            Ok(!self.0.is_empty())
        }

        fn fetch_key_events(&mut self) -> Result<Vec<(KeyCode, bool)>, String> {
            unreachable!("fetch_inputs is overridden")
        }

        fn fetch_inputs(&mut self) -> Result<Vec<DriverInput>, String> {
            Ok(std::mem::take(&mut self.0))
        }
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn pointer_motion_does_not_resolve_a_pending_tap_as_hold() {
        let cfg = serde_json::from_value(serde_json::json!({
            "rules": [{"key": "KeyA", "tapAction": "Escape", "holdAction": "ControlLeft"}]
        })).unwrap();
        let at = Instant::now();
        let key = |down, ms| DriverInput::Key {
            key: KeyCode::KEY_A, down, at: at + Duration::from_millis(ms), source: Some(2)
        };
        let motion = DriverInput::Pointer {
            source: 3,
            at: at + Duration::from_millis(10),
            event: vec![evdev::InputEvent::new(
                evdev::EventType::RELATIVE.0, evdev::RelativeAxisCode::REL_X.0, 4,
            )],
        };
        let mut sink = FakeSink::default();
        process_iteration_with(
            &mut InputDriver(vec![key(true, 0), motion, key(false, 20)]),
            &mut Engine::new(&cfg),
            &mut OutputHold::default(),
            &mut sink,
            &mut FakeEffects::default(),
            &mut Vec::new(),
        ).unwrap();
        assert_eq!(sink.batches.into_iter().flatten().collect::<Vec<_>>(), [(KeyCode::KEY_ESC.code(), 1), (KeyCode::KEY_ESC.code(), 0)]);
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn mouse_input_uses_a_modifier_queued_by_an_earlier_iteration() {
        #[derive(Default)]
        struct PointerSink(Vec<(u16, bool)>);

        impl EventSink for PointerSink {
            fn emit(&mut self, events: &[(KeyCode, bool)]) -> Result<(), String> {
                self.0.extend(events.iter().map(|(key, down)| (key.code(), *down)));
                Ok(())
            }

            fn pointer(&mut self, _source: usize, event: &[evdev::InputEvent]) -> Result<(), String> {
                assert_eq!(event[0].value(), -60);
                self.0.push((KeyCode::KEY_RESERVED.code(), false));
                Ok(())
            }
        }

        for scroll in [false, true] {
            let mut hold = OutputHold::default();
            let mut buf = vec![EngineOutput::Literal("waiting".into())];
            let mut effects = FakeEffects { text_pending: true, ..Default::default() };
            let mut sink = PointerSink::default();
            let mut engine = Engine::new(&empty_cfg());
            let key = |key, down| DriverInput::Key { key, down, at: Instant::now(), source: None };
            process_iteration_with(
                &mut InputDriver(vec![key(KeyCode::KEY_LEFTCTRL, true)]),
                &mut engine, &mut hold, &mut sink, &mut effects, &mut buf,
            ).unwrap();
            assert!(sink.0.is_empty());

            let pointer = if scroll {
                DriverInput::Pointer {
                    source: 1,
                    event: vec![evdev::InputEvent::new(
                        evdev::EventType::RELATIVE.0,
                        evdev::RelativeAxisCode::REL_HWHEEL_HI_RES.0,
                        -60,
                    )],
                    at: Instant::now(),
                }
            } else {
                key(KeyCode::BTN_LEFT, true)
            };
            process_iteration_with(
                &mut InputDriver(vec![pointer, key(KeyCode::KEY_LEFTCTRL, false)]),
                &mut engine, &mut hold, &mut sink, &mut effects, &mut buf,
            ).unwrap();
            let ctrl = KeyCode::KEY_LEFTCTRL.code();
            let pointer = if scroll { (KeyCode::KEY_RESERVED.code(), false) } else { (KeyCode::BTN_LEFT.code(), true) };
            assert_eq!(sink.0, [(ctrl, true), pointer, (ctrl, false)]);
        }
    }

    #[test]
    fn repeat_is_handled_in_its_place_among_transitions() {
        let at = Instant::now();
        let key = |key, down| DriverInput::Key { key, down, at, #[cfg(target_os = "linux")] source: None };
        // A repeat of A that arrived before its release repeats A; a repeat
        // handled after the whole batch would come after the release.
        let mut driver = InputDriver(vec![
            key(KeyCode::KEY_A, true),
            DriverInput::Repeat(KeyCode::KEY_A),
            key(KeyCode::KEY_A, false),
            key(KeyCode::KEY_B, true),
            key(KeyCode::KEY_B, false),
        ]);
        let mut engine = Engine::new(&empty_cfg());
        let mut sink = FakeSink::default();
        process_iteration_with(
            &mut driver,
            &mut engine,
            &mut OutputHold::default(),
            &mut sink,
            &mut FakeEffects::default(),
            &mut Vec::new(),
        )
        .expect("iteration");
        let events: Vec<_> = sink.batches.iter().flat_map(|b| key_events(b)).collect();
        let (a, b) = (KeyCode::KEY_A.code(), KeyCode::KEY_B.code());
        assert_eq!(events, vec![(a, 1), (a, 1), (a, 0), (b, 1), (b, 0)]);
    }

    #[test]
    fn process_iteration_filters_repeats_at_driver_boundary_and_flushes_press_release() {
        let start = Instant::now();
        let mut driver = FakeDriver::new(
            vec![start, start, start, start],
            vec![Ok(true)],
            vec![Ok(vec![(KeyCode::KEY_A, true), (KeyCode::KEY_A, false)])],
        );
        let mut engine = Engine::new(&empty_cfg());
        let mut sink = FakeSink::default();
        let mut effects = FakeEffects::default();
        let mut out_buf = Vec::new();

        process_iteration_with(
            &mut driver,
            &mut engine,
            &mut OutputHold::default(),
            &mut sink,
            &mut effects,
            &mut out_buf,
        )
        .expect("iteration");

        assert_eq!(driver.seen_waits, vec![Duration::from_millis(100)]);
        assert_eq!(sink.batches.len(), 2);
        assert_eq!(
            key_events(&sink.batches[0]),
            vec![(KeyCode::KEY_A.code(), 1)]
        );
        assert_eq!(
            key_events(&sink.batches[1]),
            vec![(KeyCode::KEY_A.code(), 0)]
        );
        // Press and release delivered together still get a tap's gap.
        assert_eq!(effects.sleeps, vec![KEY_TAP_GAP]);
        assert!(effects.texts.is_empty());
        assert!(out_buf.is_empty());
    }

    #[test]
    fn output_after_popup_action_waits_for_focus_or_timeout() {
        let start = Instant::now();
        let key_a = |down| EngineOutput::KeyRaw {
            key: KeyCode::KEY_A,
            down,
        };
        let mut hold = OutputHold::default();
        let mut sink = FakeSink::default();
        let mut effects = FakeEffects::default();
        fn run(
            hold: &mut OutputHold,
            sink: &mut FakeSink,
            effects: &mut FakeEffects,
            now: Instant,
            mut out_buf: Vec<EngineOutput>,
        ) -> Duration {
            let mut driver = FakeDriver::new(vec![now, now], vec![Ok(false)], Vec::new());
            let mut engine = Engine::new(&empty_cfg());
            process_iteration_with(&mut driver, &mut engine, hold, sink, effects, &mut out_buf)
                .expect("iteration");
            driver.seen_waits[0]
        }
        macro_rules! iterate {
            ($hold:expr, $now:expr, $out:expr) => {
                run($hold, &mut sink, &mut effects, $now, $out)
            };
        }

        let popup = EngineOutput::RunSystem(SystemAction::AppEvent(
            crate::config::app_action::AppAction::parse("showQuickMenu1").unwrap(),
        ));
        iterate!(&mut hold, start, vec![popup, key_a(true)]);
        let wait = iterate!(&mut hold, start, vec![key_a(false)]);
        assert_eq!(effects.systems, vec!["app:ShowMenu { menu: Quick, page: Some(1) }"]);
        assert!(sink.batches.is_empty(), "keys wait for the popup");
        assert_eq!(wait, Duration::from_millis(100));

        hold.release();
        iterate!(&mut hold, start + Duration::from_millis(5), Vec::new());
        assert_eq!(
            sink.batches,
            vec![
                vec![(KeyCode::KEY_A.code(), 1)],
                vec![(KeyCode::KEY_A.code(), 0)]
            ]
        );

        let popup = EngineOutput::RunSystem(SystemAction::AppEvent(
            crate::config::app_action::AppAction::parse("showEmojiMenuRecent").unwrap(),
        ));
        iterate!(&mut hold, start, vec![popup, key_a(true)]);
        assert_eq!(sink.batches.len(), 2);
        iterate!(&mut hold, start + Duration::from_secs(1), Vec::new());
        assert_eq!(sink.batches.len(), 3, "released after the timeout");

        // Other app actions and releases with nothing held change nothing.
        hold.release();
        let settings = EngineOutput::RunSystem(SystemAction::AppEvent(
            crate::config::app_action::AppAction::parse("showAppWindow").unwrap(),
        ));
        iterate!(&mut hold, start, vec![settings, key_a(false)]);
        assert_eq!(sink.batches.len(), 4);
    }

    #[test]
    fn popup_hold_lets_releases_of_earlier_presses_through() {
        let key = |key, down| EngineOutput::KeyRaw { key, down };
        let start = Instant::now();
        let mut hold = OutputHold::default();
        let popup = EngineOutput::RunSystem(SystemAction::AppEvent(
            crate::config::app_action::AppAction::parse("showQuickMenu1").unwrap(),
        ));
        let mut buf = vec![
            popup,
            key(KeyCode::KEY_B, true),
            key(KeyCode::KEY_LEFTCTRL, false),
            EngineOutput::ReleaseMods(vec![KeyCode::KEY_LEFTALT]),
        ];
        hold.gate(&mut buf, start, false, None);
        assert!(matches!(
            buf.as_slice(),
            [
                EngineOutput::RunSystem(_),
                EngineOutput::KeyRaw {
                    key: KeyCode::KEY_LEFTCTRL,
                    down: false
                },
                EngineOutput::ReleaseMods(_)
            ]
        ));
        // A release of a press that is itself held stays behind it.
        let mut buf = vec![
            key(KeyCode::KEY_B, false),
            key(KeyCode::KEY_LEFTSHIFT, false),
        ];
        hold.gate(&mut buf, start, false, None);
        assert!(matches!(
            buf.as_slice(),
            [EngineOutput::KeyRaw {
                key: KeyCode::KEY_LEFTSHIFT,
                down: false
            }]
        ));
        hold.release();
        let mut buf = Vec::new();
        hold.gate(&mut buf, start, false, None);
        assert_eq!(
            transitions_of(&buf),
            [(KeyCode::KEY_LEFTSHIFT, true), (KeyCode::KEY_LEFTALT, true), (KeyCode::KEY_LEFTCTRL, true), (KeyCode::KEY_B, true), (KeyCode::KEY_LEFTCTRL, false), (KeyCode::KEY_LEFTALT, false), (KeyCode::KEY_B, false), (KeyCode::KEY_LEFTSHIFT, false)]
        );
    }

    fn transitions_of(buf: &[EngineOutput]) -> Vec<(KeyCode, bool)> {
        buf.iter()
            .filter_map(|out| match out {
                EngineOutput::KeyRaw { key, down } => Some((*key, *down)),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn modifier_delay_outside_macros_never_blocks_input_for_long() {
        let mut sink = FakeSink::default();
        let mut effects = FakeEffects::default();
        let ks = Keystroke {
            mods: vec![KeyCode::KEY_LEFTCTRL],
            key: KeyCode::KEY_C,
        };
        let long = Duration::from_millis(2000);
        let mut buf = vec![
            EngineOutput::Stroke {
                ks: ks.clone(),
                mod_delay: long,
            },
            EngineOutput::ChordPress {
                ks,
                mod_delay: long,
            },
            EngineOutput::ChordRelease {
                key: KeyCode::KEY_C,
                mods: vec![KeyCode::KEY_LEFTCTRL],
                mod_delay: long,
            },
        ];
        flush_out_with(&mut sink, &mut effects, &mut buf).expect("flush");
        assert!(!effects.sleeps.is_empty());
        assert!(effects.sleeps.iter().all(|d| *d <= MAX_BLOCKING_MOD_DELAY));
    }

    #[test]
    fn output_after_text_waits_until_it_is_typed() {
        let start = Instant::now();
        let key = |key, down| EngineOutput::KeyRaw { key, down };
        let mut hold = OutputHold::default();
        let mut sink = FakeSink::default();
        let mut effects = FakeEffects::default();
        fn run(
            hold: &mut OutputHold,
            sink: &mut FakeSink,
            effects: &mut FakeEffects,
            now: Instant,
            mut out_buf: Vec<EngineOutput>,
        ) -> Duration {
            let mut driver = FakeDriver::new(vec![now, now], vec![Ok(false)], Vec::new());
            let mut engine = Engine::new(&empty_cfg());
            process_iteration_with(&mut driver, &mut engine, hold, sink, effects, &mut out_buf)
                .expect("iteration");
            driver.seen_waits[0]
        }
        macro_rules! iterate {
            ($now:expr, $out:expr $(,)?) => {
                run(&mut hold, &mut sink, &mut effects, $now, $out)
            };
        }

        // Shift was pressed before the text, A after it.
        iterate!(
            start,
            vec![
                EngineOutput::Literal("🙂".into()),
                key(KeyCode::KEY_A, true),
                key(KeyCode::KEY_LEFTSHIFT, false),
            ],
        );
        effects.text_pending = true;
        let wait = iterate!(start, vec![key(KeyCode::KEY_A, false)],);
        assert_eq!(effects.texts, vec!["🙂"]);
        assert_eq!(
            sink.batches,
            vec![vec![(KeyCode::KEY_LEFTSHIFT.code(), 0)]],
            "only the earlier press is released"
        );
        assert_eq!(wait, Duration::from_millis(5), "polls for the text");

        effects.text_pending = false;
        iterate!(start, Vec::new());
        assert_eq!(
            sink.batches[1..],
            [
                vec![(KeyCode::KEY_LEFTSHIFT.code(), 1), (KeyCode::KEY_A.code(), 1)],
                vec![(KeyCode::KEY_LEFTSHIFT.code(), 0), (KeyCode::KEY_A.code(), 0)]
            ]
        );

        effects.text_pending = true;
        iterate!(
            start,
            vec![EngineOutput::Literal("x".into()), key(KeyCode::KEY_B, true)],
        );
        iterate!(start, Vec::new());
        assert_eq!(sink.batches.len(), 3);
        iterate!(start + Duration::from_secs(2), Vec::new(),);
        assert_eq!(sink.batches.len(), 3, "still waits for text completion");
        effects.text_pending = false;
        iterate!(start + Duration::from_secs(2), Vec::new());
        assert_eq!(sink.batches.len(), 4);

        // Text that hangs: keys typed after it are dropped once they waited
        // TEXT_HOLD_MAX, instead of replaying later into whatever has focus.
        let later = start + Duration::from_secs(10);
        effects.text_pending = true;
        iterate!(
            later,
            vec![EngineOutput::Literal("y".into()), key(KeyCode::KEY_C, true)],
        );
        iterate!(later + Duration::from_millis(500), vec![key(KeyCode::KEY_D, true)]);
        iterate!(later + TEXT_HOLD_MAX - Duration::from_millis(1), Vec::new());
        assert_eq!(sink.batches.len(), 4, "held until the limit");
        iterate!(later + TEXT_HOLD_MAX, Vec::new());
        assert_eq!(sink.batches.len(), 4, "discarded, not emitted");
        // Releases of the dropped presses pass without a matching press.
        iterate!(later + TEXT_HOLD_MAX, vec![key(KeyCode::KEY_C, false)]);
        effects.text_pending = false;
        iterate!(later + TEXT_HOLD_MAX + Duration::from_millis(10), Vec::new());
        assert!(
            !sink.batches[4..]
                .iter()
                .flatten()
                .any(|&(code, value)| value == 1 && (code == KeyCode::KEY_C.code() || code == KeyCode::KEY_D.code())),
            "dropped presses never reach the OS: {:?}",
            &sink.batches[4..]
        );
    }

    #[test]
    fn single_character_literals_use_the_text_backend() {
        let mut sink = FakeSink::default();
        let mut effects = FakeEffects::default();
        let mut buf = vec![EngineOutput::Literal(",".into())];
        flush_out_with(&mut sink, &mut effects, &mut buf).unwrap();
        assert_eq!(effects.texts, [","]);
        assert!(sink.batches.is_empty());
    }

    #[test]
    fn flush_out_handles_mouse_buttons_for_backend() {
        let mut sink = FakeSink::default();
        let mut effects = FakeEffects::default();
        let mut buf = vec![
            EngineOutput::KeyRaw {
                key: KeyCode::BTN_LEFT,
                down: true,
            },
            EngineOutput::KeyRaw {
                key: KeyCode::BTN_RIGHT,
                down: true,
            },
            EngineOutput::KeyRaw {
                key: KeyCode::KEY_A,
                down: true,
            },
        ];

        flush_out_with(&mut sink, &mut effects, &mut buf).expect("flush");

        assert_eq!(sink.batches.len(), 1);
        assert_eq!(key_events(&sink.batches[0]), vec![
            (KeyCode::BTN_LEFT.code(), 1), (KeyCode::BTN_RIGHT.code(), 1),
            (KeyCode::KEY_A.code(), 1),
        ]);
    }

    #[test]
    fn flush_out_splits_same_key_code_to_avoid_coalesce() {
        let mut sink = FakeSink::default();
        let mut effects = FakeEffects::default();
        let mut buf = vec![
            EngineOutput::KeyRaw {
                key: KeyCode::KEY_A,
                down: true,
            },
            EngineOutput::KeyRaw {
                key: KeyCode::KEY_A,
                down: false,
            },
        ];

        flush_out_with(&mut sink, &mut effects, &mut buf).expect("flush");

        assert_eq!(sink.batches.len(), 2);
        assert_eq!(
            key_events(&sink.batches[0]),
            vec![(KeyCode::KEY_A.code(), 1)]
        );
        assert_eq!(
            key_events(&sink.batches[1]),
            vec![(KeyCode::KEY_A.code(), 0)]
        );
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn pointer_movement_during_a_macro_does_not_reclassify_flushed_output() {
        struct PointerDriver(Instant);
        impl LoopDriver for PointerDriver {
            fn now(&mut self) -> Instant {
                self.0
            }
            fn wait(&mut self, _: Duration) -> Result<bool, String> {
                Ok(true)
            }
            fn fetch_key_events(&mut self) -> Result<Vec<(KeyCode, bool)>, String> {
                unreachable!()
            }
            fn fetch_inputs(&mut self) -> Result<Vec<DriverInput>, String> {
                Ok(vec![DriverInput::Pointer {
                    source: 1,
                    at: self.0,
                    event: vec![evdev::InputEvent::new(
                        evdev::EventType::RELATIVE.0,
                        evdev::RelativeAxisCode::REL_X.0,
                        1,
                    )],
                }])
            }
        }
        let cfg = serde_json::from_value(serde_json::json!({
            "macros":[{"id":"waiting", "steps":[{"action":"pause:200"}, {"action":"KeyB"}]}]
        }))
        .unwrap();
        let mut engine = Engine::new(&cfg);
        let mut buf = vec![];
        engine.execute_remote("macro:waiting", &mut buf);
        assert!(engine.macro_running());
        buf.push(EngineOutput::KeyRaw {
            key: KeyCode::KEY_A,
            down: true,
        });
        process_iteration_with(
            &mut PointerDriver(Instant::now()),
            &mut engine,
            &mut OutputHold::default(),
            &mut FakeSink::default(),
            &mut FakeEffects::default(),
            &mut buf,
        )
        .unwrap();
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn touchpad_touch_during_a_layer_hold_cancels_the_late_tap() {
        struct ScriptDriver {
            now: Instant,
            steps: std::collections::VecDeque<(Instant, Vec<DriverInput>)>,
        }
        impl LoopDriver for ScriptDriver {
            fn now(&mut self) -> Instant {
                self.now
            }
            fn wait(&mut self, _: Duration) -> Result<bool, String> {
                Ok(!self.steps.is_empty())
            }
            fn fetch_key_events(&mut self) -> Result<Vec<(KeyCode, bool)>, String> {
                unreachable!()
            }
            fn fetch_inputs(&mut self) -> Result<Vec<DriverInput>, String> {
                if let Some((at, inputs)) = self.steps.pop_front() {
                    self.now = at;
                    Ok(inputs)
                } else {
                    Ok(vec![])
                }
            }
        }
        let cfg = serde_json::from_value(serde_json::json!({
            "rules": [{"key": "CapsLock", "tapAction": "KeyZ", "layerId": "nav", "holdTimeoutMs": 180, "retroTap": true}],
            "layerKeymaps": {"nav": {"keys": {"KeyH": "ArrowLeft"}}}
        }))
        .unwrap();
        let start = Instant::now();
        let mut engine = Engine::new(&cfg);
        let mut driver = ScriptDriver {
            now: start,
            steps: std::collections::VecDeque::from([
                (
                    start,
                    vec![DriverInput::Key {
                        key: KeyCode::KEY_CAPSLOCK,
                        down: true,
                        at: start,
                        source: Some(0),
                    }],
                ),
                (
                    start + Duration::from_millis(200),
                    vec![DriverInput::Pointer {
                        source: 1,
                        at: start + Duration::from_millis(200),
                        event: vec![evdev::InputEvent::new(
                            evdev::EventType::KEY.0,
                            evdev::KeyCode::BTN_TOUCH.0,
                            1,
                        )],
                    }],
                ),
                (
                    start + Duration::from_millis(250),
                    vec![DriverInput::Key {
                        key: KeyCode::KEY_CAPSLOCK,
                        down: false,
                        at: start + Duration::from_millis(250),
                        source: Some(0),
                    }],
                ),
            ]),
        };
        let mut hold = OutputHold::default();
        let mut sink = FakeSink::default();
        let mut effects = FakeEffects::default();
        let mut buf = vec![];
        for _ in 0..3 {
            process_iteration_with(&mut driver, &mut engine, &mut hold, &mut sink, &mut effects, &mut buf)
                .unwrap();
        }
        assert!(sink.batches.is_empty(), "touchpad touch must cancel late tap");
    }

    #[test]
    fn timeout_fetches_input_before_committing_the_hold() {
        struct DeadlineDriver {
            start: Instant,
            calls: usize,
        }
        impl LoopDriver for DeadlineDriver {
            fn now(&mut self) -> Instant {
                self.calls += 1;
                self.start + Duration::from_millis(if self.calls == 1 { 0 } else { 210 })
            }
            fn wait(&mut self, _: Duration) -> Result<bool, String> {
                Ok(false)
            }
            fn fetch_key_events(&mut self) -> Result<Vec<(KeyCode, bool)>, String> {
                unreachable!()
            }
            fn fetch_timed_key_events(&mut self) -> Result<Vec<(KeyCode, bool, Instant)>, String> {
                Ok(vec![(
                    KeyCode::KEY_A,
                    true,
                    self.start + Duration::from_millis(180),
                )])
            }
        }
        let cfg = serde_json::from_value(serde_json::json!({
            "rules":[{"key":"Space","layerId":"nav"}],
            "layerKeymaps":{"nav":{"keys":{"KeyJ":"ArrowDown"}}}
        }))
        .unwrap();
        let mut engine = Engine::new(&cfg);
        let start = Instant::now();
        let mut buf = vec![];
        engine.handle_key_event(KeyCode::KEY_SPACE, true, start, &mut buf);
        let mut driver = DeadlineDriver { start, calls: 0 };
        let mut sink = FakeSink::default();
        process_iteration_with(
            &mut driver,
            &mut engine,
            &mut OutputHold::default(),
            &mut sink,
            &mut FakeEffects::default(),
            &mut buf,
        )
        .unwrap();
        assert_eq!(engine.top_layer(), None);
        assert_eq!(sink.batches[0], vec![(KeyCode::KEY_SPACE.code(), 1)]);
    }

    #[test]
    fn process_iteration_uses_tick_to_commit_hold_without_input_ready() {
        let mut cfg = empty_cfg();
        cfg.rules.push(Rule {
            enabled: true,
            condition_game_mode: None,
            condition_keyboard_layouts: None,
            condition_window_patterns: None,
            condition_excluded_window_patterns: None,
            key: "AltLeft".into(),
            layer_id: String::new(),
            tap_action: ActionSpec::Action("Escape".into()),
            hold_behavior: None,
            long_hold_action: String::new(),
            long_hold_timeout_ms: None,
            hold_action: ActionSpec::Action("ControlLeft".into()),
            hold_timeout_ms: Some(10),
            retro_tap: false,
            tap_decision: None,
            double_tap_action: String::new(),
            double_tap_timeout_ms: None,
        });
        let mut engine = Engine::new(&cfg);
        let mut pending = Vec::new();
        let start = Instant::now();
        engine.handle_key_event(KeyCode::KEY_LEFTALT, true, start, &mut pending);

        let mut driver = FakeDriver::new(
            vec![start, start + Duration::from_millis(20)],
            vec![Ok(false)],
            Vec::new(),
        );
        let mut sink = FakeSink::default();
        let mut effects = FakeEffects::default();

        process_iteration_with(
            &mut driver,
            &mut engine,
            &mut OutputHold::default(),
            &mut sink,
            &mut effects,
            &mut pending,
        )
        .expect("iteration");

        assert_eq!(driver.seen_waits, vec![Duration::from_millis(10)]);
        assert_eq!(sink.batches.len(), 1);
        assert_eq!(
            key_events(&sink.batches[0]),
            vec![(KeyCode::KEY_LEFTCTRL.code(), 1)]
        );
    }

    #[test]
    fn one_input_batch_reports_release_repress_and_usage_separately() {
        let cfg: MapperConfig = serde_json::from_value(serde_json::json!({"rules": [
            {"key": "Space", "layerId": "nav", "tapAction": null}
        ]}))
        .unwrap();
        let now = Instant::now();
        let mut driver = FakeDriver::new(
            vec![now; 6],
            vec![Ok(true)],
            vec![Ok(vec![
                (KeyCode::KEY_SPACE, true),
                (KeyCode::KEY_SPACE, false),
                (KeyCode::KEY_SPACE, true),
                (KeyCode::KEY_J, true),
            ])],
        );
        let mut engine = Engine::new(&cfg);
        let mut effects = FakeEffects::default();
        process_iteration_with(
            &mut driver,
            &mut engine,
            &mut OutputHold::default(),
            &mut FakeSink::default(),
            &mut effects,
            &mut Vec::new(),
        )
        .unwrap();
        let states = &effects.held_layers;
        assert_eq!(states.len(), 5);
        assert_eq!(states[0].layer.as_deref(), Some("nav"));
        assert!(states[1].layer.is_none());
        assert_eq!(states[2].layer, states[0].layer);
        assert_ne!(states[2].hold_id, states[0].hold_id);
        assert!(!states[2].used);
        assert!(states[3].used);
        assert!(states[4].used);
    }

    #[test]
    fn config_changes_revoke_buffered_actions_without_losing_key_releases() {
        let command = || {
            EngineOutput::RunCommand(ProcessInvocation {
                program: "sh".into(),
                args: vec!["-c".into(), "true".into()],
                working_directory: None,
            })
        };
        let mut hold = OutputHold::default();
        let mut out = vec![
            EngineOutput::RunSystem(SystemAction::AppEvent(
                crate::config::app_action::AppAction::parse("showQuickMenu1").unwrap(),
            )),
            EngineOutput::KeyRaw {
                key: KeyCode::KEY_B,
                down: true,
            },
            EngineOutput::KeyRaw {
                key: KeyCode::KEY_LEFTCTRL,
                down: false,
            },
            EngineOutput::Literal("stale".into()),
            EngineOutput::RunMacroText("stale macro".into(), crate::text_input::MacroText::default()),
            command(),
            EngineOutput::RunSystem(SystemAction::AppEvent(
                crate::config::app_action::AppAction::parse("toggleGameMode").unwrap(),
            )),
        ];
        let now = Instant::now();
        hold.gate(&mut out, now, false, None);
        // The release of an earlier press is not held for the popup.
        assert!(matches!(
            out.as_slice(),
            [
                EngineOutput::RunSystem(_),
                EngineOutput::KeyRaw {
                    key: KeyCode::KEY_LEFTCTRL,
                    down: false
                }
            ]
        ));
        out.clear();
        out.push(command());
        hold.cancel_actions(&mut out);
        hold.release();
        hold.gate(&mut out, now, false, None);
        assert!(matches!(
            out.as_slice(),
            [EngineOutput::KeyRaw { key: KeyCode::KEY_LEFTCTRL, down: true }, EngineOutput::KeyRaw {
                key: KeyCode::KEY_B,
                down: true
            }, EngineOutput::KeyRaw { key: KeyCode::KEY_LEFTCTRL, down: false }]
        ));
    }

    #[test]
    fn shutdown_discards_actions_waiting_for_popup_focus() {
        let mut hold = OutputHold::default();
        let mut out = vec![
            EngineOutput::RunSystem(SystemAction::AppEvent(
                crate::config::app_action::AppAction::parse("showQuickMenu1").unwrap(),
            )),
            EngineOutput::Literal("must not be typed on shutdown".into()),
        ];
        hold.gate(&mut out, Instant::now(), false, None);
        out.clear();
        hold.discard();
        hold.take(&mut out);
        assert!(out.is_empty());
    }

    /// Delivers scripted batches at a clock the test advances.
    struct ClockDriver {
        now: Instant,
        batches: VecDeque<Vec<(KeyCode, bool)>>,
    }

    impl LoopDriver for ClockDriver {
        fn now(&mut self) -> Instant {
            self.now
        }

        fn wait(&mut self, _timeout: Duration) -> Result<bool, String> {
            Ok(self.batches.front().is_some_and(|batch| !batch.is_empty()))
        }

        fn fetch_key_events(&mut self) -> Result<Vec<(KeyCode, bool)>, String> {
            Ok(self.batches.pop_front().unwrap_or_default())
        }
    }

    #[test]
    fn typing_during_a_macro_lands_after_it_and_releases_still_pass() {
        let cfg: MapperConfig = serde_json::from_value(serde_json::json!({
            "rules": [{"key": "F1", "tapAction": "macro:m"}],
            "macros": [{"id": "m", "steps": [
                {"action": "KeyX"}, {"action": "pause:100"}, {"action": "KeyY"}
            ]}],
        }))
        .unwrap();
        let mut engine = Engine::new(&cfg);
        let mut hold = OutputHold::default();
        let mut sink = FakeSink::default();
        let mut effects = FakeEffects::default();
        let mut buf = Vec::new();
        let start = Instant::now();
        let mut driver = ClockDriver {
            now: start,
            batches: VecDeque::from([
                // Shift is down before the macro and lifted during it.
                vec![(KeyCode::KEY_LEFTSHIFT, true)],
                vec![(KeyCode::KEY_F1, true), (KeyCode::KEY_F1, false)],
                vec![
                    (KeyCode::KEY_A, true),
                    (KeyCode::KEY_A, false),
                    (KeyCode::KEY_LEFTSHIFT, false),
                ],
                vec![],
            ]),
        };
        for at in [0, 1, 10, 300] {
            driver.now = start + Duration::from_millis(at);
            process_iteration_with(
                &mut driver,
                &mut engine,
                &mut hold,
                &mut sink,
                &mut effects,
                &mut buf,
            )
            .expect("iteration");
        }
        let events: Vec<_> = sink.batches.iter().flat_map(|b| key_events(b)).collect();
        let code = |key: KeyCode| key.code();
        assert_eq!(
            events,
            vec![
                (code(KeyCode::KEY_LEFTSHIFT), 1),
                (code(KeyCode::KEY_X), 1),
                (code(KeyCode::KEY_X), 0),
                (code(KeyCode::KEY_LEFTSHIFT), 0),
                (code(KeyCode::KEY_Y), 1),
                (code(KeyCode::KEY_Y), 0),
                (code(KeyCode::KEY_LEFTSHIFT), 1),
                (code(KeyCode::KEY_A), 1),
                (code(KeyCode::KEY_A), 0),
                (code(KeyCode::KEY_LEFTSHIFT), 0),
            ]
        );
    }

    #[test]
    fn typing_at_macro_deadline_cannot_overtake_earlier_typing() {
        let mut hold = OutputHold::default();
        let now = Instant::now();
        let key = |key| EngineOutput::KeyRaw { key, down: true };
        let mut buf = vec![key(KeyCode::KEY_A)];
        hold.hold_typed(&mut buf, 0, now);
        buf.push(key(KeyCode::KEY_SPACE));
        hold.hold_typed(&mut buf, 0, now + MACRO_TYPING_HOLD_MAX);
        assert!(matches!(buf.as_slice(), [
            EngineOutput::KeyRaw { key: KeyCode::KEY_A, .. },
            EngineOutput::KeyRaw { key: KeyCode::KEY_SPACE, .. }
        ]));
    }

    #[test]
    fn typing_held_behind_a_long_macro_flows_after_the_limit() {
        let mut hold = OutputHold::default();
        let start = Instant::now();
        let key_a = |down| EngineOutput::KeyRaw {
            key: KeyCode::KEY_A,
            down,
        };
        let mut buf = vec![key_a(true)];
        hold.hold_typed(&mut buf, 0, start);
        hold.release_typed(&mut buf, start, true);
        assert!(buf.is_empty());
        let late = start + MACRO_TYPING_HOLD_MAX;
        hold.release_typed(&mut buf, late, true);
        assert!(matches!(buf.as_slice(), [EngineOutput::KeyRaw { down: true, .. }]));
        // Still the same macro: later typing is no longer held.
        buf = vec![key_a(false)];
        hold.hold_typed(&mut buf, 0, late);
        assert_eq!(buf.len(), 1);
    }
    #[test]
    fn pointer_uses_queued_modifier_but_leaves_typing_and_completed_gestures_queued() {
        let key = |key, down| EngineOutput::KeyRaw { key, down };
        for queue in [0, 1, 2] {
            let mut hold = OutputHold::default();
            let queued = match queue {
                0 => &mut hold.typed,
                1 => &mut hold.held,
                _ => &mut hold.after_text,
            };
            queued.extend([
                key(KeyCode::KEY_LEFTALT, true),
                key(KeyCode::KEY_A, true),
                key(KeyCode::KEY_LEFTALT, false),
                EngineOutput::ChordPress {
                    ks: Keystroke { mods: vec![], key: KeyCode::KEY_LEFTCTRL },
                    mod_delay: Duration::ZERO,
                },
            ]);
            let mut buf = vec![key(KeyCode::BTN_LEFT, true)];
            hold.flush_pointer_modifiers(&mut buf);
            assert!(matches!(
                buf.as_slice(),
                [EngineOutput::ChordPress { ks, .. }, EngineOutput::KeyRaw { key: KeyCode::BTN_LEFT, .. }]
                    if ks.key == KeyCode::KEY_LEFTCTRL
            ));
            let queued = match queue {
                0 => &hold.typed,
                1 => &hold.held,
                _ => &hold.after_text,
            };
            assert_eq!(
                transitions_of(queued),
                [(KeyCode::KEY_LEFTALT, true), (KeyCode::KEY_A, true), (KeyCode::KEY_LEFTALT, false)]
            );
        }
    }

    #[test]
    fn clicks_are_not_held_behind_macros_text_or_popups() {
        let click = |down| EngineOutput::KeyRaw {
            key: KeyCode::BTN_LEFT,
            down,
        };
        let key_a = || EngineOutput::KeyRaw {
            key: KeyCode::KEY_A,
            down: true,
        };
        let now = Instant::now();
        // Typed during a macro: the key waits, the click goes out.
        let mut hold = OutputHold::default();
        let mut buf = vec![key_a(), click(true), click(false)];
        hold.hold_typed(&mut buf, 0, now);
        assert_eq!(
            transitions_of(&buf),
            [(KeyCode::BTN_LEFT, true), (KeyCode::BTN_LEFT, false)]
        );
        // Behind text that is still being typed.
        let mut hold = OutputHold::default();
        let mut buf = vec![EngineOutput::Literal("x".into()), key_a(), click(true)];
        hold.gate(&mut buf, now, true, None);
        assert!(matches!(
            buf.as_slice(),
            [
                EngineOutput::Literal(_),
                EngineOutput::KeyRaw { key: KeyCode::BTN_LEFT, down: true }
            ]
        ));
        // Behind a popup that has not taken the focus yet.
        let mut hold = OutputHold::default();
        let popup = SystemAction::AppEvent(crate::config::app_action::AppAction::ShowMenu {
            menu: crate::config::app_action::Menu::Emoji,
            page: None,
        });
        let mut buf = vec![EngineOutput::RunSystem(popup), key_a(), click(true)];
        hold.gate(&mut buf, now, false, None);
        assert!(matches!(
            buf.as_slice(),
            [
                EngineOutput::RunSystem(_),
                EngineOutput::KeyRaw { key: KeyCode::BTN_LEFT, down: true }
            ]
        ));
    }

    #[test]
    fn cancelled_macro_text_is_not_submitted_when_buffered_output_is_flushed() {
        let job = crate::text_input::MacroText::default();
        let mut out = vec![EngineOutput::RunMacroText("cancelled".into(), job.clone())];
        job.cancel();
        let mut effects = FakeEffects::default();
        flush_out_with(&mut FakeSink::default(), &mut effects, &mut out).unwrap();
        assert!(effects.texts.is_empty());
        assert_eq!(job.result(), None);
    }

    #[test]
    fn blocked_injection_suppresses_copy_command_sent_event() {
        let copy_stroke = || {
            vec![EngineOutput::Stroke {
                ks: Keystroke {
                    mods: vec![KeyCode::KEY_LEFTCTRL],
                    key: KeyCode::KEY_C,
                },
                mod_delay: Duration::ZERO,
            }]
        };

        let mut blocked = FakeSink {
            reject_injection: true,
            ..Default::default()
        };
        let mut effects = FakeEffects::default();
        flush_out_with(&mut blocked, &mut effects, &mut copy_stroke()).unwrap();
        assert_eq!(effects.copies_sent, 0);

        flush_out_with(&mut FakeSink::default(), &mut effects, &mut copy_stroke()).unwrap();
        assert_eq!(effects.copies_sent, 1);
    }

    #[test]
    fn process_iteration_waits_for_debounce_instead_of_spinning_on_clamped_deadline() {
        let start = Instant::now();
        let cfg: MapperConfig = serde_json::from_value(serde_json::json!({
            "rules": [
                {"key": "CapsLock", "tapAction": "Ctrl+KeyV", "holdTimeoutMs": 155}
            ]
        }))
        .unwrap();
        let mut engine = Engine::new(&cfg);
        let mut out = Vec::new();
        // Hold deadline is at start + 155 ms.
        engine.handle_key_event(KeyCode::KEY_CAPSLOCK, true, start, &mut out);

        // Physical release arrived at 152 ms and settles at 164 ms; wall clock is
        // already at 155 ms (past the engine hold deadline, but clamped to 152 ms).
        let now = start + Duration::from_millis(155);
        let mut driver = FakeDriver::new(vec![now, now], vec![Ok(false)], vec![Ok(Vec::new())]);
        driver.settling_at = Some(start + Duration::from_millis(152));
        driver.debounce_until = Some(start + Duration::from_millis(164));

        let mut hold = OutputHold::default();
        let mut sink = FakeSink::default();
        let mut effects = FakeEffects::default();
        process_iteration_with(&mut driver, &mut engine, &mut hold, &mut sink, &mut effects, &mut out)
            .unwrap();

        assert_eq!(driver.seen_waits, vec![Duration::from_millis(9)]);
    }

    #[test]
    fn copy_gate_releases_focus_switch_early_on_clipboard_change() {
        let now = Instant::now();
        let mut hold = OutputHold::default();
        let copy = EngineOutput::EditShortcut {
            command: super::super::shortcuts::EditCommand::Copy,
            held: Vec::new(),
            mod_delay: Duration::ZERO,
        };
        let switch_window = EngineOutput::ChordPress {
            ks: Keystroke {
                mods: vec![KeyCode::KEY_LEFTALT],
                key: KeyCode::KEY_TAB,
            },
            mod_delay: Duration::ZERO,
        };

        // Copy and window switch in the same batch: Copy goes out at once,
        // Alt+Tab waits behind it while clipboard generation is unchanged.
        let mut buf = vec![copy, switch_window];
        hold.gate(&mut buf, now, false, Some(10));
        assert!(matches!(
            buf.as_slice(),
            [EngineOutput::EditShortcut {
                command: super::super::shortcuts::EditCommand::Copy,
                ..
            }]
        ));
        assert_eq!(hold.deadline(now, false), Some(now + COPY_HOLD_POLL));

        // 20 ms later the clipboard owner changes: Alt+Tab releases at once.
        buf.clear();
        hold.gate(&mut buf, now + Duration::from_millis(20), false, Some(11));
        assert!(matches!(
            buf.as_slice(),
            [EngineOutput::ChordPress { ks, .. }]
                if ks.key == KeyCode::KEY_TAB && ks.mods == [KeyCode::KEY_LEFTALT]
        ));
        assert_eq!(hold.deadline(now + Duration::from_millis(20), false), None);
    }

    #[test]
    fn copy_gate_falls_back_to_timeout_when_clipboard_does_not_change() {
        let now = Instant::now();
        let mut hold = OutputHold::default();
        let copy = EngineOutput::EditShortcut {
            command: super::super::shortcuts::EditCommand::Cut,
            held: Vec::new(),
            mod_delay: Duration::ZERO,
        };
        let focus_action = EngineOutput::RunSystem(SystemAction::AppEvent(
            crate::config::app_action::AppAction::ShowAppWindow,
        ));

        // Batch 1: Cut alone arms the window with zero idle wakeups.
        let mut buf = vec![copy];
        hold.gate(&mut buf, now, false, Some(5));
        assert_eq!(buf.len(), 1);
        assert_eq!(hold.deadline(now, false), None);

        // Batch 2 (10 ms later): focus-switching action arrives and waits.
        buf = vec![focus_action];
        hold.gate(&mut buf, now + Duration::from_millis(10), false, Some(5));
        assert!(buf.is_empty());

        // Before COPY_HOLD_MAX with unchanged generation: still held.
        hold.gate(
            &mut buf,
            now + COPY_HOLD_MAX - Duration::from_millis(1),
            false,
            Some(5),
        );
        assert!(buf.is_empty());

        // At COPY_HOLD_MAX: released even if nothing was selected.
        hold.gate(&mut buf, now + COPY_HOLD_MAX, false, Some(5));
        assert!(matches!(buf.as_slice(), [EngineOutput::RunSystem(_)]));
    }

    #[test]
    fn copy_gate_uses_shorter_fallback_without_clipboard_watcher() {
        let now = Instant::now();
        let mut hold = OutputHold::default();
        let copy = EngineOutput::EditShortcut {
            command: super::super::shortcuts::EditCommand::Copy,
            held: Vec::new(),
            mod_delay: Duration::ZERO,
        };
        let switch_window = EngineOutput::Stroke {
            ks: Keystroke {
                mods: vec![KeyCode::KEY_LEFTALT],
                key: KeyCode::KEY_TAB,
            },
            mod_delay: Duration::ZERO,
        };

        let mut buf = vec![copy, switch_window];
        hold.gate(&mut buf, now, false, None);
        assert_eq!(buf.len(), 1);
        // Without a live watcher, wake once at the fallback deadline.
        assert_eq!(hold.deadline(now, false), Some(now + COPY_HOLD_FALLBACK));

        buf.clear();
        hold.gate(
            &mut buf,
            now + COPY_HOLD_FALLBACK - Duration::from_millis(1),
            false,
            None,
        );
        assert!(buf.is_empty());

        hold.gate(&mut buf, now + COPY_HOLD_FALLBACK, false, None);
        assert!(matches!(buf.as_slice(), [EngineOutput::Stroke { .. }]));
    }

    #[test]
    fn copy_gate_does_not_delay_ordinary_keys_or_switches_without_copy() {
        let now = Instant::now();
        let mut hold = OutputHold::default();
        let switch_window = EngineOutput::Stroke {
            ks: Keystroke {
                mods: vec![KeyCode::KEY_LEFTALT],
                key: KeyCode::KEY_TAB,
            },
            mod_delay: Duration::ZERO,
        };

        // Without a recent Copy/Cut, window switching passes immediately.
        let mut buf = vec![switch_window];
        hold.gate(&mut buf, now, false, Some(1));
        assert_eq!(buf.len(), 1);

        // After Copy, ordinary typing still passes immediately.
        let mut buf = vec![
            EngineOutput::EditShortcut {
                command: super::super::shortcuts::EditCommand::Copy,
                held: Vec::new(),
                mod_delay: Duration::ZERO,
            },
            EngineOutput::KeyRaw {
                key: KeyCode::KEY_A,
                down: true,
            },
        ];
        hold.gate(&mut buf, now, false, Some(1));
        assert_eq!(buf.len(), 2);
        assert_eq!(hold.deadline(now, false), None);
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn copy_gate_holds_desktop_switch_and_subsequent_keys_in_order() {
        let now = Instant::now();
        let mut hold = OutputHold::default();
        let copy = EngineOutput::EditShortcut {
            command: super::super::shortcuts::EditCommand::Copy,
            held: Vec::new(),
            mod_delay: Duration::ZERO,
        };
        let switch_desktop = EngineOutput::RunSystem(SystemAction::X11(
            crate::platform::x11::X11Action::SwitchToDesktop(1),
        ));
        let paste = EngineOutput::EditShortcut {
            command: super::super::shortcuts::EditCommand::Paste,
            held: Vec::new(),
            mod_delay: Duration::ZERO,
        };

        let mut buf = vec![copy, switch_desktop];
        hold.gate(&mut buf, now, false, Some(2));
        assert_eq!(buf.len(), 1);

        // Paste arriving while desktop switch is waiting stays queued behind it.
        buf = vec![paste];
        hold.gate(&mut buf, now + Duration::from_millis(10), false, Some(2));
        assert!(buf.is_empty());

        // Once clipboard updates, desktop switch and paste release in order.
        hold.gate(&mut buf, now + Duration::from_millis(25), false, Some(3));
        assert!(matches!(
            buf.as_slice(),
            [
                EngineOutput::RunSystem(_),
                EngineOutput::EditShortcut {
                    command: super::super::shortcuts::EditCommand::Paste,
                    ..
                }
            ]
        ));
    }

    #[test]
    fn copy_gate_holds_paste_macro_command_and_clipboard_text_without_focus_switch() {
        let now = Instant::now();
        let copy = || EngineOutput::EditShortcut {
            command: super::super::shortcuts::EditCommand::Copy,
            held: Vec::new(),
            mod_delay: Duration::ZERO,
        };

        // Direct Paste after Copy waits until clipboard generation advances.
        let mut hold = OutputHold::default();
        let paste = EngineOutput::EditShortcut {
            command: super::super::shortcuts::EditCommand::Paste,
            held: Vec::new(),
            mod_delay: Duration::ZERO,
        };
        let mut buf = vec![copy(), paste];
        hold.gate(&mut buf, now, false, Some(10));
        assert_eq!(buf.len(), 1);
        buf.clear();
        hold.gate(&mut buf, now + Duration::from_millis(15), false, Some(11));
        assert!(matches!(
            buf.as_slice(),
            [EngineOutput::EditShortcut {
                command: super::super::shortcuts::EditCommand::Paste,
                ..
            }]
        ));

        // Raw Ctrl+V after Copy waits too (including when Ctrl is already held).
        let mut hold = OutputHold::default();
        let mut buf = vec![
            EngineOutput::KeyRaw {
                key: KeyCode::KEY_C,
                down: true,
            },
            EngineOutput::KeyRaw {
                key: KeyCode::KEY_V,
                down: true,
            },
        ];
        hold.gate_with_mods(&mut buf, now, false, Some(20), &[KeyCode::KEY_LEFTCTRL]);
        assert!(matches!(
            buf.as_slice(),
            [EngineOutput::KeyRaw {
                key: KeyCode::KEY_C,
                down: true
            }]
        ));
        buf.clear();
        hold.gate_with_mods(
            &mut buf,
            now + Duration::from_millis(10),
            false,
            Some(21),
            &[KeyCode::KEY_LEFTCTRL],
        );
        assert!(matches!(
            buf.as_slice(),
            [EngineOutput::KeyRaw {
                key: KeyCode::KEY_V,
                down: true
            }]
        ));

        // Macro command and clipboard-backed text wait; direct text modes pass.
        let mut hold = OutputHold::default();
        let long_text = EngineOutput::Literal("line1\nline2".into());
        let mut buf = vec![copy(), long_text];
        hold.gate(&mut buf, now, false, Some(30));
        assert!(matches!(
            buf.as_slice(),
            [EngineOutput::EditShortcut { .. }]
        ));
        buf.clear();
        hold.gate(&mut buf, now + Duration::from_millis(10), false, Some(31));
        assert!(matches!(
            buf.as_slice(),
            [EngineOutput::Literal(t)] if t == "line1\nline2"
        ));

        let mut hold = OutputHold::default();
        let macro_cmd = EngineOutput::RunMacroCommand(
            ProcessInvocation {
                program: "sh".into(),
                args: vec!["-c".into(), "wl-paste".into()],
                working_directory: None,
            },
            crate::mapper::commands::MacroCommand::default(),
        );
        let mut buf = vec![EngineOutput::ClipboardWriteSent { copy: true }, macro_cmd];
        hold.gate(&mut buf, now, false, Some(40));
        assert!(matches!(
            buf.as_slice(),
            [EngineOutput::ClipboardWriteSent { copy: true }]
        ));
        buf.clear();
        hold.gate(&mut buf, now + Duration::from_millis(10), false, Some(41));
        assert!(matches!(buf.as_slice(), [EngineOutput::RunMacroCommand(_, _)]));
    }

    #[test]
    fn copy_gate_tracks_modifiers_step_by_step_within_single_batch() {
        let now = Instant::now();
        let mut hold = OutputHold::default();
        // Raw Ctrl down, C down, C up, V down in a single batch (with no
        // prior held modifiers): step-by-step tracking must recognise Ctrl+C
        // as Copy and hold Ctrl+V behind it.
        let mut buf = vec![
            EngineOutput::KeyRaw {
                key: KeyCode::KEY_LEFTCTRL,
                down: true,
            },
            EngineOutput::KeyRaw {
                key: KeyCode::KEY_C,
                down: true,
            },
            EngineOutput::KeyRaw {
                key: KeyCode::KEY_C,
                down: false,
            },
            EngineOutput::KeyRaw {
                key: KeyCode::KEY_V,
                down: true,
            },
            EngineOutput::KeyRaw {
                key: KeyCode::KEY_V,
                down: false,
            },
            EngineOutput::KeyRaw {
                key: KeyCode::KEY_LEFTCTRL,
                down: false,
            },
        ];
        hold.gate(&mut buf, now, false, Some(5));
        // Ctrl up releases immediately so Ctrl does not stay stuck while Paste
        // waits, and is re-wrapped around the held Paste in `after_copy`.
        assert_eq!(
            transitions_of(&buf),
            [
                (KeyCode::KEY_LEFTCTRL, true),
                (KeyCode::KEY_C, true),
                (KeyCode::KEY_C, false),
                (KeyCode::KEY_LEFTCTRL, false),
            ]
        );
        buf.clear();
        hold.gate(&mut buf, now + Duration::from_millis(10), false, Some(6));
        assert_eq!(
            transitions_of(&buf),
            [
                (KeyCode::KEY_LEFTCTRL, true),
                (KeyCode::KEY_V, true),
                (KeyCode::KEY_V, false),
                (KeyCode::KEY_LEFTCTRL, false),
            ]
        );
    }

    #[test]
    fn copy_gate_anchors_deadline_after_flush_and_cancels_on_rejected_injection() {
        let t0 = Instant::now();
        let copy = || EngineOutput::EditShortcut {
            command: super::super::shortcuts::EditCommand::Copy,
            held: Vec::new(),
            mod_delay: Duration::ZERO,
        };
        let paste = || EngineOutput::EditShortcut {
            command: super::super::shortcuts::EditCommand::Paste,
            held: Vec::new(),
            mod_delay: Duration::ZERO,
        };

        // Flushing Copy took 35 ms (e.g. mod_delay sleeps): deadline is anchored
        // to t0 + 35 ms, not t0, while pre-emit generation 10 is preserved.
        let mut hold = OutputHold::default();
        let mut buf = vec![copy(), paste()];
        hold.gate(&mut buf, t0, false, Some(10));
        assert_eq!(buf.len(), 1);
        let after_emit = t0 + Duration::from_millis(35);
        hold.finish_copy_emit(after_emit, true);
        buf.clear();
        // Still held at t0 + COPY_HOLD_MAX (only COPY_HOLD_MAX - 35 ms elapsed since emit).
        hold.gate(&mut buf, t0 + COPY_HOLD_MAX, false, Some(10));
        assert!(buf.is_empty());
        // Releases at after_emit + COPY_HOLD_MAX.
        hold.gate(&mut buf, after_emit + COPY_HOLD_MAX, false, Some(10));
        assert_eq!(buf.len(), 1);

        // If the OS rejected the Copy injection (e.g. Windows UIPI), cancel the
        // wait immediately so queued actions are not stalled.
        let mut hold = OutputHold::default();
        let mut buf = vec![copy(), paste()];
        hold.gate(&mut buf, t0, false, Some(10));
        assert_eq!(buf.len(), 1);
        hold.finish_copy_emit(t0 + Duration::from_millis(5), false);
        assert!(!hold.copy_pending());
        buf.clear();
        hold.gate(&mut buf, t0 + Duration::from_millis(5), false, Some(10));
        assert!(matches!(
            buf.as_slice(),
            [EngineOutput::EditShortcut {
                command: super::super::shortcuts::EditCommand::Paste,
                ..
            }]
        ));
    }

    #[test]
    fn copy_gate_holds_tab_shortcuts_after_copy() {
        let now = Instant::now();
        for command in [
            super::super::shortcuts::EditCommand::CloseTab,
            super::super::shortcuts::EditCommand::NextTab,
            super::super::shortcuts::EditCommand::PreviousTab,
            super::super::shortcuts::EditCommand::NewTab,
        ] {
            let mut hold = OutputHold::default();
            let mut buf = vec![
                EngineOutput::EditShortcut {
                    command: super::super::shortcuts::EditCommand::Copy,
                    held: Vec::new(),
                    mod_delay: Duration::ZERO,
                },
                EngineOutput::EditShortcut {
                    command,
                    held: Vec::new(),
                    mod_delay: Duration::ZERO,
                },
            ];
            hold.gate(&mut buf, now, false, Some(1));
            assert_eq!(buf.len(), 1, "{command:?} should wait behind Copy");
            buf.clear();
            hold.gate(&mut buf, now + Duration::from_millis(10), false, Some(2));
            assert_eq!(buf.len(), 1, "{command:?} should release once clipboard updates");
        }
    }

    #[test]
    fn macro_duplicate_line_waits_for_clipboard_before_paste_only() {
        let start = Instant::now();
        let cfg: MapperConfig = serde_json::from_value(serde_json::json!({
            "settings": { "defaultMacroStepPauseMs": 0, "defaultMacroModifierDelayMs": 0 },
            "rules": [
                { "key": "KeyD", "tapAction": "builtin:duplicateLine" }
            ]
        }))
        .unwrap();
        let mut engine = Engine::new(&cfg);
        let mut hold = OutputHold::default();
        let mut sink = FakeSink::default();
        let mut effects = FakeEffects {
            clipboard_gen: Some(10),
            ..Default::default()
        };
        let mut buf = Vec::new();

        // Trigger builtin:duplicateLine (Home -> Shift+End -> sys:copy -> End -> Enter -> sys:paste).
        let mut driver = FakeDriver::new(
            vec![start; 6],
            vec![Ok(true)],
            vec![Ok(vec![
                (KeyCode::KEY_D, true),
                (KeyCode::KEY_D, false),
            ])],
        );
        process_iteration_with(&mut driver, &mut engine, &mut hold, &mut sink, &mut effects, &mut buf)
            .unwrap();

        // Advance through Home, Shift+End, sys:copy, End, Enter while clipboard is still 10;
        // Paste stays paused inside MacroRunner until clipboard advances.
        for ms in 1..=10 {
            let t = start + Duration::from_millis(ms);
            let mut driver = FakeDriver::new(vec![t, t], vec![Ok(false)], vec![Ok(Vec::new())]);
            process_iteration_with(&mut driver, &mut engine, &mut hold, &mut sink, &mut effects, &mut buf)
                .unwrap();
        }
        assert_eq!(effects.copies_sent, 1);
        assert!(hold.copy_pending());
        assert!(engine.macro_waiting_for_copy());
        let before_paste_batches = sink.batches.len();

        // Clipboard updates: MacroRunner resumes and emits Paste on the next tick.
        effects.clipboard_gen = Some(11);
        let t = start + Duration::from_millis(15);
        let mut driver = FakeDriver::new(vec![t, t], vec![Ok(false)], vec![Ok(Vec::new())]);
        process_iteration_with(&mut driver, &mut engine, &mut hold, &mut sink, &mut effects, &mut buf)
            .unwrap();
        assert!(!engine.macro_waiting_for_copy());
        assert!(!engine.macro_running());
        assert!(sink.batches.len() > before_paste_batches);
    }

    #[test]
    fn macro_raw_copy_then_paste_pauses_before_paste_and_handles_rejected_injection() {
        let start = Instant::now();
        let cfg: MapperConfig = serde_json::from_value(serde_json::json!({
            "settings": { "defaultMacroStepPauseMs": 0, "defaultMacroModifierDelayMs": 0 },
            "macros": [{
                "id": "cp",
                "steps": [
                    { "action": "Ctrl+KeyC" },
                    { "action": "Ctrl+KeyV" },
                    { "action": "Enter" }
                ]
            }],
            "rules": [
                { "key": "KeyF", "tapAction": "macro:cp" }
            ]
        }))
        .unwrap();

        // 1. Normal path: Ctrl+C emits, MacroRunner waits for clipboard before Ctrl+V.
        let mut engine = Engine::new(&cfg);
        let mut hold = OutputHold::default();
        let mut sink = FakeSink::default();
        let mut effects = FakeEffects {
            clipboard_gen: Some(50),
            ..Default::default()
        };
        let mut buf = Vec::new();
        let mut driver = FakeDriver::new(
            vec![start; 6],
            vec![Ok(true)],
            vec![Ok(vec![
                (KeyCode::KEY_F, true),
                (KeyCode::KEY_F, false),
            ])],
        );
        process_iteration_with(&mut driver, &mut engine, &mut hold, &mut sink, &mut effects, &mut buf)
            .unwrap();
        for ms in [1, 2, 3, 4] {
            let t = start + Duration::from_millis(ms);
            let mut driver = FakeDriver::new(vec![t, t], vec![Ok(false)], vec![Ok(Vec::new())]);
            process_iteration_with(&mut driver, &mut engine, &mut hold, &mut sink, &mut effects, &mut buf)
                .unwrap();
        }
        assert_eq!(effects.copies_sent, 1);
        assert!(engine.macro_waiting_for_copy());
        let events_before: Vec<_> = sink.batches.iter().flat_map(|b| key_events(b)).collect();
        assert!(!events_before.iter().any(|&(code, _)| code == KeyCode::KEY_V.code()));

        effects.clipboard_gen = Some(51);
        for ms in [10, 11, 12, 13, 14] {
            let t = start + Duration::from_millis(ms);
            let mut driver = FakeDriver::new(vec![t, t], vec![Ok(false)], vec![Ok(Vec::new())]);
            process_iteration_with(&mut driver, &mut engine, &mut hold, &mut sink, &mut effects, &mut buf)
                .unwrap();
        }
        assert!(!engine.macro_running());
        let events_after: Vec<_> = sink.batches.iter().flat_map(|b| key_events(b)).collect();
        assert!(events_after.iter().any(|&(code, _)| code == KeyCode::KEY_V.code()));
        assert!(events_after.iter().any(|&(code, _)| code == KeyCode::KEY_ENTER.code()));

        // 2. Rejected injection (e.g. Windows UIPI): no CopyCommandSent OSD and
        // no stall waiting for a clipboard update that will never happen.
        let mut engine = Engine::new(&cfg);
        let mut hold = OutputHold::default();
        let mut sink = FakeSink {
            reject_injection: true,
            ..Default::default()
        };
        let mut effects = FakeEffects {
            clipboard_gen: Some(50),
            ..Default::default()
        };
        let mut buf = Vec::new();
        let mut driver = FakeDriver::new(
            vec![start; 6],
            vec![Ok(true)],
            vec![Ok(vec![
                (KeyCode::KEY_F, true),
                (KeyCode::KEY_F, false),
            ])],
        );
        process_iteration_with(&mut driver, &mut engine, &mut hold, &mut sink, &mut effects, &mut buf)
            .unwrap();
        for ms in 1..=10 {
            let t = start + Duration::from_millis(ms);
            let mut driver = FakeDriver::new(vec![t, t], vec![Ok(false)], vec![Ok(Vec::new())]);
            process_iteration_with(&mut driver, &mut engine, &mut hold, &mut sink, &mut effects, &mut buf)
                .unwrap();
        }
        assert_eq!(effects.copies_sent, 0);
        assert!(!hold.copy_pending());
        assert!(!engine.macro_running());
    }

    #[test]
    fn edit_shortcut_suppresses_unwanted_held_shift_and_respects_right_ctrl() {
        let mut sink = FakeSink::default();
        let mut effects = FakeEffects::default();
        // Use a Ctrl-only command that does not depend on the focused window
        // (terminals skip Undo, which would make the test depend on host focus).
        let mut buf = vec![EngineOutput::EditShortcut {
            command: crate::mapper::shortcuts::EditCommand::ZoomOut,
            held: vec![KeyCode::KEY_RIGHTCTRL, KeyCode::KEY_LEFTSHIFT],
            mod_delay: Duration::ZERO,
        }];
        flush_out_with(&mut sink, &mut effects, &mut buf).unwrap();
        let events: Vec<_> = sink.batches.iter().flat_map(|b| key_events(b)).collect();
        // Held Shift is released before the shortcut and restored afterwards,
        // and RightCtrl satisfies Ctrl without pressing a duplicate LeftCtrl.
        assert_eq!(events.first(), Some(&(KeyCode::KEY_LEFTSHIFT.code(), 0)));
        assert_eq!(events.last(), Some(&(KeyCode::KEY_LEFTSHIFT.code(), 1)));
        assert!(
            !events
                .iter()
                .any(|&(code, _)| code == KeyCode::KEY_LEFTCTRL.code()),
            "should not press LeftCtrl while RightCtrl is held: {events:?}"
        );
        assert_eq!(sink.masked_releases, 0);
    }

    #[test]
    fn edit_shortcut_suppresses_unwanted_held_alt_and_meta() {
        let mut sink = FakeSink::default();
        let mut effects = FakeEffects::default();
        let mut buf = vec![EngineOutput::EditShortcut {
            command: crate::mapper::shortcuts::EditCommand::ZoomOut,
            held: vec![KeyCode::KEY_LEFTALT, KeyCode::KEY_LEFTMETA],
            mod_delay: Duration::ZERO,
        }];
        flush_out_with(&mut sink, &mut effects, &mut buf).unwrap();
        let events: Vec<_> = sink.batches.iter().flat_map(|b| key_events(b)).collect();
        // Alt and Meta are masked and released before Ctrl+- and restored afterwards.
        assert_eq!(sink.masked_releases, 1);
        assert_eq!(
            &events[..2],
            &[(KeyCode::KEY_LEFTALT.code(), 0), (KeyCode::KEY_LEFTMETA.code(), 0)]
        );
        assert_eq!(
            &events[events.len() - 2..],
            &[(KeyCode::KEY_LEFTALT.code(), 1), (KeyCode::KEY_LEFTMETA.code(), 1)]
        );
        assert!(
            events
                .iter()
                .any(|&(code, val)| code == KeyCode::KEY_LEFTCTRL.code() && val == 1),
            "should press LeftCtrl: {events:?}"
        );
    }
}
