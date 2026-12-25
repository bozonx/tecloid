//! Tap / hold / double-tap + layer state machine.
//!
//! Per-rule configuration (see `RuleEntry`):
//!   * `tap`        — TapMode::Native | Swallow | Action
//!   * `hold`       — HoldOutputMode::Native | Swallow | Layer | Keystroke
//!   * `double_tap` — Option<CompiledAction>
//!   * `hold_timeout`, `double_tap_window`
//!
//! Three-state "tap" / "hold" semantics:
//!   Native   — pass the physical key through on that event.
//!              For `tap`: emit a short press+release of the physical key.
//!              For `hold`: press physical key down on commit, release on
//!                          physical key up.
//!   Swallow  — do nothing on that event.
//!   Action   — user-defined action string (tap fires an action; hold
//!              presses the resolved keystroke down on commit and releases
//!              it on physical key up, so e.g. `hold: ControlLeft` makes
//!              the physical key behave like a held Ctrl modifier).
//!
//! Rules where `tap == Native`, `hold == Native` and no layer/keystroke
//! hold is configured are completely transparent — they are not
//! registered with the engine at all so the key passes through the kernel
//! → uinput path unchanged.
//!
//! Phases of a rule key's pending state:
//!   * WaitingDecision — key was pressed, we don't yet know if it is a
//!     tap or a hold. Transitions:
//!       - release before deadline, no double_tap configured → fire tap.
//!       - release before deadline, double_tap configured  → enter
//!         WaitingSecond (delay the tap by double_tap_window).
//!       - deadline expires while still held                → commit hold.
//!       - another key is pressed while we're still in this phase — behaviour
//!         depends on the rule’s `tap_decision`:
//!           * PermissiveHold (default, QMK-style): the interrupting key is
//!             buffered (see `permissive_intercept`). The hold commits only
//!             if that key is *released* before the rule key (nested
//!             press+release) or the hold timeout elapses; the buffered
//!             events then replay in order. If the rule key is released
//!             first, it is a tap and the buffer replays after it. This lets
//!             fast rolling overlaps during typing resolve as taps instead of
//!             swallowing them into a hold.
//!           * HoldOnOtherKeyPress: any other key press commits the
//!             hold immediately, then the new key flows through.
//!   * HoldActive — hold has been committed (layer pushed, native key or
//!     keystroke held). On release: undo the hold.
//!   * WaitingSecond — short press finished; waiting for a possible
//!     second press within `double_tap_window`. The second press fires the
//!     double-tap at once, unless the rule has a hold (layer, keystroke or
//!     the native key, i.e. anything but a swallowed hold):
//!     then it decides again — short is the double-tap, long is the hold.
//!
//! Fast paths skip WaitingDecision: a rule with `tap == Swallow` and no
//! `double_tap` commits the hold on key-down; a rule whose hold does nothing
//! (no layer, swallowed hold, no double or long press) fires its tap on
//! key-down instead.

mod builder;
mod chords;
mod holds;
mod macros;
mod model;
mod state;

pub use self::model::EngineOutput;
use self::model::{
    BufferedEvent, CompiledAction, HoldOutputMode, LayerTrigger, RuleEntry, RuleExecution,
    RulePhase, TapMode,
};
use self::state::{ChordState, CompiledKeymap, LayerStack, MacroRunner, VirtualKeys};
use super::action::Keystroke;
use super::config::GameModeCondition;
use crate::mapper::key_code::KeyCode;
use crate::config::app_match::any_matches_window;
use crate::config::auto_switch::AutoSwitchContext;
use std::collections::{HashMap, HashSet};
use std::time::{Duration, Instant};

pub struct Engine {
    /// Bindings compiled from the configuration; replaced as a whole by
    /// `reconfigure`.
    keymap: CompiledKeymap,
    physical_down: HashSet<KeyCode>,
    /// When each physical key in `physical_down` was pressed.
    press_at: HashMap<KeyCode, Instant>,
    last_typing_press: Option<Instant>,
    long_holds: HashMap<KeyCode, (Instant, CompiledAction)>,
    /// Events deferred while a rule key is in `WaitingDecision`
    /// (permissive-hold mode only). Replayed in order once the decision
    /// resolves.
    decision_buffer: Vec<BufferedEvent>,
    /// Events briefly deferred inside an already-used active layer so a
    /// cross-hand key pressed a few milliseconds before the layer trigger's
    /// physical release lands on the base layer instead of misfiring in the
    /// exiting layer.
    layer_exit_buffer: Vec<BufferedEvent>,
    /// Per-rule pending state (waiting for release/timeout decision).
    pending: HashMap<KeyCode, RuleExecution>,
    chords: ChordState,
    layers: LayerStack,
    virt: VirtualKeys,
    runner: MacroRunner,
    /// Time of the latest physical press, click or scroll; a layer hold
    /// with any input after its own press is not a late tap.
    last_activity: Option<Instant>,
    /// Where rule conditions read the observed system state from; the live
    /// watcher cache by default, a fixed snapshot in tests.
    context: ContextSource,
}

/// Source of the system state that rule conditions are evaluated against.
pub type ContextSource = Box<dyn Fn() -> AutoSwitchContext + Send>;

impl Engine {
    /// Replace the source of rule-condition state (window, game mode, keyboard layout).
    pub fn set_context_source(&mut self, source: ContextSource) {
        self.context = source;
    }

    /// Apply new bindings without releasing keys already held by the user.
    /// Pending decisions retain their original rule until physical release;
    /// events still deferred behind a decision replay with the new bindings.
    pub fn reconfigure(&mut self, cfg: &super::config::MapperConfig, out: &mut Vec<EngineOutput>) {
        self.flush_layer_exit_buffer(out);
        self.flush_trigger_chord_buffer(out);
        self.runner.cancel(&mut self.virt, out);
        if !cfg.settings.commands_enabled {
            fn revoke(action: &mut CompiledAction) {
                match action {
                    // Reported without an id: the command is off as a whole.
                    CompiledAction::Command(_) => {
                        *action = CompiledAction::Unavailable(
                            crate::config::actions::Action::Command(String::new())
                                .format()
                                .unwrap_or_default(),
                        )
                    }
                    CompiledAction::Macro(m)
                        if m.steps.iter().any(|step| {
                            matches!(step.item, crate::mapper::action::MacroStepItem::Command(_))
                        }) =>
                    {
                        *action = CompiledAction::Unavailable("cmd:".into());
                    }
                    _ => {}
                }
            }
            for pending in self.pending.values_mut() {
                if let TapMode::Action(action) = &mut pending.rule.tap {
                    revoke(action);
                }
                for action in [&mut pending.rule.double_tap, &mut pending.rule.long_hold]
                    .into_iter()
                    .flatten()
                {
                    revoke(action);
                }
            }
            for (_, action) in self.long_holds.values_mut() {
                revoke(action);
            }
        }
        let next = Self::new(cfg);
        self.keymap = next.keymap;
        self.runner.timeout = next.runner.timeout;
        self.runner.text_pending = false;
    }

    /// The topmost active layer, if any layer is held.
    pub fn top_layer(&self) -> Option<&str> {
        self.layers.top()
    }

    /// Snapshot for delayed shell notifications; separate presses of the same
    /// trigger remain distinguishable even within one input batch.
    pub fn held_layer_state(&self) -> super::layer_state::HeldLayerState {
        super::layer_state::HeldLayerState {
            layer: self.top_layer().map(str::to_owned),
            hold_id: self.layers.hold_id,
            used: self.top_layer().is_some() && self.layers.used,
        }
    }

    /// Number of key presses handled while a layer was active; changes
    /// whenever a key is pressed inside a held layer.
    pub fn layer_presses(&self) -> u64 {
        self.layers.presses
    }

    /// Time until the nearest pending deadline (hold-decision,
    /// waiting-for-second-press, the next macro step wake-up or the macro
    /// timeout), or None.
    pub fn next_deadline(&self, now: Instant) -> Option<Duration> {
        self.pending
            .iter()
            .filter_map(|(key, p)| match p.phase {
                RulePhase::WaitingDecision { deadline } | RulePhase::WaitingSecond { deadline }
                    if !self.timer_blocked(*key, deadline) =>
                {
                    Some(deadline.saturating_duration_since(now))
                }
                _ => None,
            })
            .chain(
                self.long_holds
                    .iter()
                    .filter(|(key, (deadline, _))| !self.timer_blocked(**key, *deadline))
                    .map(|(_, (deadline, _))| deadline.saturating_duration_since(now)),
            )
            .chain(self.runner.next_deadline(now))
            .chain(
                self.trigger_chord_deadline()
                    .map(|deadline| deadline.saturating_duration_since(now)),
            )
            .chain(
                self.layer_exit_deadline()
                    .map(|deadline| deadline.saturating_duration_since(now)),
            )
            .min()
    }

    /// Modifiers currently held down on the virtual device.
    pub(super) fn held_modifiers(&self) -> Vec<KeyCode> {
        self.virt.held_modifiers()
    }

    /// True while a macro plays or runs wait behind it.
    pub fn macro_running(&self) -> bool {
        self.runner.active.is_some() || !self.runner.queue.is_empty()
    }

    /// Resume macro timing only after the text worker has completed injection.
    pub fn set_text_pending(&mut self, pending: bool, now: Instant) {
        self.runner.set_text_pending(pending, now);
    }

    /// Tick pending state machines. Commits holds whose decision window
    /// elapsed and fires taps whose double-tap window elapsed.
    pub fn tick(&mut self, now: Instant, out: &mut Vec<EngineOutput>) {
        if self
            .layer_exit_deadline()
            .is_some_and(|deadline| now >= deadline)
        {
            self.flush_layer_exit_buffer(out);
        }
        if self
            .trigger_chord_deadline()
            .is_some_and(|deadline| now >= deadline)
        {
            self.flush_trigger_chord_buffer(out);
        }
        let expired: Vec<_> = self
            .long_holds
            .iter()
            .filter(|(key, (deadline, _))| {
                now >= *deadline && !self.timer_blocked(**key, *deadline)
            })
            .map(|(key, _)| *key)
            .collect();
        for key in expired {
            if let Some((_, action)) = self.long_holds.remove(&key) {
                self.commit_hold(key, out);
                self.fire_action(Some(&action), self.keymap.default_mod_delay, now, out);
            }
        }
        if self.deciding_key().is_none() && !self.long_hold_undecided(KeyCode::KEY_RESERVED) {
            // Modifier releases deferred behind a long hold that just fired.
            self.drain_decision_buffer(now, out);
        }
        self.runner.tick(&mut self.virt, now, out);

        let mut expired_hold: Vec<KeyCode> = Vec::new();
        let mut expired_second: Vec<KeyCode> = Vec::new();
        for (k, p) in &self.pending {
            match p.phase {
                RulePhase::WaitingDecision { deadline }
                    if deadline <= now && !self.timer_blocked(*k, deadline) =>
                {
                    expired_hold.push(*k);
                }
                RulePhase::WaitingSecond { deadline }
                    if deadline <= now && !self.timer_blocked(*k, deadline) =>
                {
                    expired_second.push(*k);
                }
                _ => {}
            }
        }
        for k in expired_hold {
            if self.timeout_taps(k) {
                self.resolve_deciding_as_tap(k, now, out);
                continue;
            }
            self.commit_hold(k, out);
            // A hold that timed out while presses were buffered behind it
            // (permissive-hold mode) must now replay them in the held context.
            self.drain_decision_buffer(now, out);
        }
        for k in expired_second {
            let pending = self.pending.remove(&k);
            if let Some(pending) = pending {
                self.fire_tap(k, &pending.rule.tap, now, out);
            }
        }
    }

    /// Handle a raw key event from the grabbed device.
    pub fn handle_key_event(
        &mut self,
        key: KeyCode,
        down: bool,
        now: Instant,
        out: &mut Vec<EngineOutput>,
    ) {
        if down && self.currently_down(key) {
            return;
        }
        if self
            .layer_exit_deadline()
            .is_some_and(|deadline| now >= deadline)
        {
            self.flush_layer_exit_buffer(out);
        }
        if self.intercept_layer_exit(key, down, now, out) {
            return;
        }
        self.process_key_event(key, down, now, out);
    }

    pub(super) fn process_key_event(
        &mut self,
        key: KeyCode,
        down: bool,
        now: Instant,
        out: &mut Vec<EngineOutput>,
    ) {
        if down {
            if !self.physical_down.insert(key) {
                return;
            }
            self.press_at.insert(key, now);
            self.note_activity(now);
            if !self.layers.active.is_empty() {
                self.layers.used = true;
            }
        } else {
            self.physical_down.remove(&key);
            self.press_at.remove(&key);
        }
        // A press arriving after the trigger chord window but before the next tick
        // must not extend the stale combo.
        if self
            .trigger_chord_deadline()
            .is_some_and(|deadline| now >= deadline)
        {
            self.flush_trigger_chord_buffer(out);
        }
        if self.handle_chord(key, down, now, out) {
            return;
        }
        if self.intercept_trigger_chord(key, down, now, out) {
            return;
        }
        self.handle_event(key, down, now, out);
    }

    /// Record input that is not a key event of its own (a scroll), so a held
    /// layer key does not tap late after it.
    pub fn note_activity(&mut self, at: Instant) {
        self.last_activity = Some(self.last_activity.map_or(at, |last| last.max(at)));
    }

    /// A mouse wheel step. Like a click, it decides the undecided holds:
    /// modifiers are down before the scroll reaches the desktop (Ctrl+wheel
    /// zooms, Shift+wheel pans) and a layer key no longer taps afterwards.
    pub fn handle_scroll(&mut self, at: Instant, out: &mut Vec<EngineOutput>) {
        self.flush_layer_exit_buffer(out);
        self.flush_trigger_chord_buffer(out);
        self.note_activity(at);
        self.last_typing_press = None;
        self.flush_waiting_second(at, out);
        self.commit_waiting_decisions(out);
        // Keys pressed after the deciding key must not be overtaken by the
        // scroll either (a layer key, then Shift, then the wheel).
        if self.deciding_key().is_some() && !self.decision_buffer.is_empty() {
            self.resolve_deciding_as_hold(at, out);
        }
        if self.deciding_key().is_none() {
            self.drain_decision_buffer(at, out);
        }
        if !self.layers.active.is_empty() {
            self.layers.used = true;
        }
    }

    /// Auto-repeat of a held physical key, for backends whose OS does not
    /// repeat injected keys itself (Windows). Only a key that currently
    /// holds a virtual key down repeats it; undecided taps, layer triggers
    /// and one-shot actions do not.
    pub fn repeat(&self, key: KeyCode, out: &mut Vec<EngineOutput>) {
        if self
            .pending
            .get(&key)
            .is_some_and(|pending| !matches!(pending.phase, RulePhase::HoldActive))
        {
            return;
        }
        if let Some(ks) = self.virt.emitted.get(&key) {
            out.push(EngineOutput::KeyRaw {
                key: ks.key,
                down: true,
            });
        }
    }

    fn handle_event(
        &mut self,
        key: KeyCode,
        down: bool,
        now: Instant,
        out: &mut Vec<EngineOutput>,
    ) {
        if is_mouse_button(key) {
            // A button with its own rule is an ordinary key for a pending
            // permissive decision: buffered, not an eager hold commit.
            if self.keymap.rules.contains_key(&key)
                && self.lookup_mapping(key).is_none()
                && self.permissive_intercept(key, down, now, out)
            {
                return;
            }
            if down {
                self.last_typing_press = None;
                // The click decides undecided holds: modifiers are down
                // before it is emitted, and a layer key held through a click
                // does not type its tap afterwards (into the clicked field).
                self.flush_waiting_second(now, out);
                self.resolve_long_hold_decisions(key, now, out);
                self.commit_waiting_decisions(out);
                // Keys pressed after the deciding key wait in the buffer; a
                // click that passed them would arrive without them (Shift
                // pressed after a layer key, then a click). A key and a click
                // both inside the press make it a hold.
                if self.deciding_key().is_some() && !self.decision_buffer.is_empty() {
                    self.resolve_deciding_as_hold(now, out);
                }
                if self.deciding_key().is_none() {
                    self.drain_decision_buffer(now, out);
                }
                if !self.layers.active.is_empty() {
                    self.layers.used = true;
                }
            }
            if !self.should_handle_mouse_button(key, down) {
                out.push(EngineOutput::KeyRaw { key, down });
                if down {
                    // Tracked like a passed-through key: a dialog or shutdown
                    // releases it, and a mapped key sending the same button
                    // does not release it under the held physical button.
                    self.virt
                        .emitted
                        .insert(key, Keystroke { mods: vec![], key });
                }
                return;
            }
            // Fall through to normal key handling below.
        } else if self.permissive_intercept(key, down, now, out) {
            return;
        } else if !down && self.releases_modifier(key) {
            // A deferred tap was typed while this modifier was down; firing
            // it after the release would drop the modifier (Ctrl+A -> "a").
            self.flush_waiting_second(now, out);
        }

        if !down
            && !self.pending.contains_key(&key)
            && !self.virt.emitted.contains_key(&key)
            && !self.virt.oneshot.contains(&key)
        {
            if !self.virt.is_held(key) {
                out.push(EngineOutput::KeyRaw { key, down });
            }
            return;
        }

        if down {
            self.on_press(key, now, out);
        } else {
            self.on_release(key, now, out);
        }
    }

    fn on_press(&mut self, key: KeyCode, now: Instant, out: &mut Vec<EngineOutput>) {
        let last_typing_press = self.last_typing_press.take();
        // Second press of a rule key that is currently waiting for a
        // double-tap. Compare the *event* time against the window deadline
        // rather than trusting the phase alone: a live press can arrive
        // after the deadline but before the next `tick` fires the tap, and a
        // permissive-hold replay carries an old timestamp. Only a press that
        // actually lands inside the window is a double-tap.
        let waiting_second_deadline = match self.pending.get(&key).map(|p| &p.phase) {
            Some(RulePhase::WaitingSecond { deadline }) => Some(*deadline),
            _ => None,
        };
        if let Some(deadline) = waiting_second_deadline {
            // Half-open window, as the timer sees it (`deadline <= now`
            // expires it): the outcome does not depend on whether the tick
            // or the press is handled first.
            if now < deadline {
                let pending = self.pending.remove(&key);
                // Other keys' deferred taps happened physically before this
                // second press — flush them first so output stays in order.
                self.flush_waiting_second(now, out);
                self.resolve_long_hold_decisions(key, now, out);
                // Permissive rules already intercepted this event above.
                self.commit_waiting_decisions(out);
                if !self.layers.active.is_empty() {
                    self.layers.presses += 1;
                    self.layers.used = true;
                }
                // A rule with a hold (layer, held keystroke or native key) lets the second
                // press decide too: released early it is the double-tap,
                // held it is the hold. The first short press is absorbed
                // either way (a quick Shift tap before Shift+H types "H", not
                // the tap action and "H").
                if let Some(pending) = pending.as_ref().filter(|p| p.rule.has_hold())
                {
                    let rule = pending.rule.clone();
                    self.start_rule(key, rule, now, out);
                    if let Some(p) = self.pending.get_mut(&key) {
                        p.second_press = true;
                    }
                    return;
                }
                let dtap = pending.and_then(|p| p.rule.double_tap);
                self.fire_action(dtap.as_ref(), self.keymap.default_mod_delay, now, out);
                // The matching release must not emit anything (fire-and-forget).
                self.virt.oneshot.insert(key);
                return;
            }
            // Window elapsed: emit the deferred first tap now, then fall
            // through and treat this key-down as a brand-new press (which may
            // itself open a fresh tap/hold/double-tap sequence).
            if let Some(pending) = self.pending.remove(&key) {
                self.fire_tap(key, &pending.rule.tap, now, out);
            }
        }

        // Any new key-down first commits currently deferred taps so
        // emitted events stay in natural press order (the deferred tap's
        // press happened before everything below).
        self.flush_waiting_second(now, out);
        self.resolve_long_hold_decisions(key, now, out);

        // Interrupt-on-other-key-press: any pending rule still in
        // WaitingDecision must resolve as hold before we let this new
        // event through. This is what makes Shift+KeyA, MetaLeft(hold=ControlLeft)+KeyC
        // and similar mod-tap patterns feel natural.
        //
        // In permissive-hold mode this is a no-op: interrupting presses are
        // buffered in `handle` before ever reaching `on_press`, so no rule is
        // in WaitingDecision here.
        self.commit_waiting_decisions(out);

        if !self.layers.active.is_empty() {
            self.layers.presses += 1;
            self.layers.used = true;
        }
        // The top layer's own entry wins; a key it leaves out is transparent
        // and keeps its base-level rule (including another layer's trigger,
        // which then replaces it until released).
        let mapped = self.lookup_mapping(key);
        if mapped.is_none()
            && let Some(rule) = self.active_rule_for_key(key)
        {
            // A layer key following ordinary typing is part of the same
            // word/space roll, even if the following key is released first.
            const FLOW_TAP: Duration = Duration::from_millis(135);
            if rule.tap_decision == super::config::TapDecision::PermissiveHold
                && is_typing_key(key)
                && rule.layer_id.is_some()
                && matches!(rule.hold, HoldOutputMode::Swallow)
                && rule.tap_types(key)
                && rule.long_hold.is_none()
                && rule.double_tap.is_none()
                && last_typing_press.is_some_and(|at| {
                    now.checked_duration_since(at).is_some_and(|gap| gap < FLOW_TAP)
                })
                && !self.modifiers_held()
            {
                self.fire_tap(key, &rule.tap, now, out);
                self.virt.oneshot.insert(key);
            } else {
                self.start_rule(key, rule, now, out);
            }
            return;
        }

        {
            match mapped {
                Some((layer_id, def)) => {
                    self.layers.top_presses += 1;
                    match def {
                    CompiledAction::Stroke(ks)
                        if !ks.mods.is_empty()
                            && self
                                .keymap
                                .layer_hold_mods
                                .get(&layer_id)
                                .is_some_and(|keys| keys.contains(&key)) =>
                    {
                        self.press_holding_mods(&layer_id, key, ks, out);
                    }
                    CompiledAction::Stroke(ks) => {
                        self.emit_stroke_press(key, ks, out);
                    }
                    CompiledAction::Literal(text) => {
                        out.push(EngineOutput::Literal(text));
                        self.virt.oneshot.insert(key);
                    }
                    CompiledAction::Macro(md) => {
                        self.runner.run(md, now);
                        self.virt.oneshot.insert(key);
                    }
                    CompiledAction::System(action) => {
                        out.push(self.virt.system_output(action, self.keymap.default_mod_delay));
                        self.virt.oneshot.insert(key);
                    }
                    CompiledAction::Command(command) => {
                        out.push(EngineOutput::RunCommand(command));
                        self.virt.oneshot.insert(key);
                    }
                    CompiledAction::Swallow => {
                        self.virt.oneshot.insert(key);
                    }
                    CompiledAction::Unavailable(action) => {
                        report_unavailable(&action);
                        self.virt.oneshot.insert(key);
                    }
                }
                }
                None => {
                    if is_letter_key(key) && !self.modifiers_held() {
                        self.last_typing_press = Some(now);
                    } else {
                        self.last_typing_press = None;
                    }
                    out.push(EngineOutput::KeyRaw { key, down: true });
                    self.virt
                        .emitted
                        .insert(key, Keystroke { mods: vec![], key });
                }
            }
        }
    }

    fn on_release(&mut self, key: KeyCode, now: Instant, out: &mut Vec<EngineOutput>) {
        // Releases can arrive through replay or a chord owner, bypassing
        // `handle`. Resolve only this key's timer at the event timestamp.
        if self
            .long_holds
            .get(&key)
            .is_some_and(|(deadline, _)| now >= *deadline)
            && let Some((_, action)) = self.long_holds.remove(&key)
        {
            self.commit_hold(key, out);
            self.fire_action(Some(&action), self.keymap.default_mod_delay, now, out);
        }
        if self.pending.get(&key).is_some_and(
            |p| matches!(p.phase, RulePhase::WaitingDecision { deadline } if now >= deadline),
        ) && !self.timeout_taps(key)
        {
            self.commit_hold(key, out);
            self.drain_decision_buffer(now, out);
        }
        if self.layer_chord_released_first(key, now) {
            // The buffered key replays inside the layer before it ends.
            self.commit_hold(key, out);
            self.drain_decision_buffer(now, out);
        }
        self.long_holds.remove(&key);
        if let Some(pending) = self.pending.get(&key).cloned() {
            match pending.phase {
                RulePhase::HoldActive => {
                    self.pending.remove(&key);
                    self.release_hold_with(&pending.rule, key, out);
                    if self.retro_taps(&pending, now) {
                        self.fire_tap(key, &pending.rule.tap, now, out);
                    }
                }
                RulePhase::WaitingDecision { .. } if pending.second_press => {
                    // Short second press of a tap-then-hold rule.
                    self.pending.remove(&key);
                    self.fire_action(
                        pending.rule.double_tap.as_ref(),
                        self.keymap.default_mod_delay,
                        now,
                        out,
                    );
                }
                RulePhase::WaitingDecision { .. } => {
                    // Short press. If double-tap is configured, delay the
                    // tap by double_tap_window to see if a second press
                    // follows; otherwise fire tap immediately.
                    let has_dtap = pending.rule.double_tap.is_some();
                    let rule_window = pending.rule.double_tap_window;
                    if has_dtap {
                        if let Some(p) = self.pending.get_mut(&key) {
                            p.phase = RulePhase::WaitingSecond {
                                deadline: now + rule_window,
                            };
                        }
                    } else {
                        self.pending.remove(&key);
                        self.fire_tap(key, &pending.rule.tap, now, out);
                    }
                }
                RulePhase::WaitingSecond { .. } => {
                    self.release_emitted(key, out);
                }
            }
            // The deciding key resolved as a tap (permissive-hold mode) —
            // replay any presses that were deferred behind its decision.
            // No-op in eager mode and for HoldActive/WaitingSecond releases.
            self.drain_decision_buffer(now, out);
            return;
        }

        if self.virt.oneshot.remove(&key) {
            // Macro / literal / double-tap fired on press — nothing to release.
            return;
        }

        if self.virt.emitted.contains_key(&key) {
            self.release_emitted(key, out);
        } else {
            // Unknown / orphan release — pass through as release to avoid stuck keys.
            out.push(EngineOutput::KeyRaw { key, down: false });
        }
    }

    /// Press a resolved keystroke and remember it so the matching
    /// release event (on physical key up) can emit the correct virtual
    /// key-up + mod-release.
    fn emit_stroke_press(&mut self, physical: KeyCode, ks: Keystroke, out: &mut Vec<EngineOutput>) {
        // Modifiers already down are not pressed again (and skip the delay);
        // the refcount still covers them so the release stays balanced.
        let press = Keystroke {
            mods: self.virt.mods_not_held(&ks.mods),
            key: ks.key,
        };
        let stripped_lost_copy_cut = (crate::mapper::action::is_copy_stroke(&ks)
            || crate::mapper::action::is_cut_stroke(&ks))
            && !crate::mapper::action::is_copy_stroke(&press)
            && !crate::mapper::action::is_cut_stroke(&press);
        for m in &ks.mods {
            *self.virt.mod_refs.entry(*m).or_insert(0) += 1;
        }
        out.push(EngineOutput::ChordPress {
            ks: press,
            mod_delay: self.keymap.default_mod_delay,
        });
        if stripped_lost_copy_cut {
            // `mods_not_held` stripped an already-held Ctrl/Shift from `press`;
            // mark the clipboard write explicitly so OutputHold still sees it.
            out.push(EngineOutput::ClipboardWriteSent);
        }
        self.virt.emitted.insert(physical, ks);
    }

    /// Press `ks` for a hold-modifiers layer key. Its modifiers stay down
    /// until the layer's trigger is released; only the main key follows the
    /// physical key. Modifiers left by an earlier such key and not used by
    /// this one are released, so Alt+Shift+Tab followed by Alt+Tab keeps Alt
    /// but drops Shift.
    fn press_holding_mods(
        &mut self,
        layer_id: &str,
        physical: KeyCode,
        ks: Keystroke,
        out: &mut Vec<EngineOutput>,
    ) {
        let Some(trigger) = self
            .layers
            .triggers
            .get_mut(layer_id)
            .and_then(|triggers| triggers.last_mut())
        else {
            self.emit_stroke_press(physical, ks, out);
            return;
        };
        let previous = std::mem::replace(&mut trigger.held_mods, ks.mods.clone());
        // Modifiers already down (Alt from the previous Tab) are not pressed
        // again, so repeated presses skip the modifier delay.
        let fresh = self.virt.mods_not_held(&ks.mods);
        for m in ks.mods.iter().filter(|m| !previous.contains(m)) {
            *self.virt.mod_refs.entry(*m).or_insert(0) += 1;
        }
        let dropped: Vec<KeyCode> = previous
            .into_iter()
            .filter(|m| !ks.mods.contains(m))
            .collect();
        let released = self.virt.take_releasable_mods(&dropped);
        if !released.is_empty() {
            out.push(EngineOutput::ReleaseMods(released));
        }
        out.push(EngineOutput::ChordPress {
            ks: Keystroke {
                mods: fresh,
                key: ks.key,
            },
            mod_delay: self.keymap.default_mod_delay,
        });
        self.virt.emitted.insert(
            physical,
            Keystroke {
                mods: Vec::new(),
                key: ks.key,
            },
        );
    }

    fn release_emitted(&mut self, physical: KeyCode, out: &mut Vec<EngineOutput>) {
        let Some(ks) = self.virt.emitted.remove(&physical) else {
            return;
        };
        let mods = self.virt.take_releasable_mods(&ks.mods);
        if self.virt.is_held(ks.key) {
            if !mods.is_empty() {
                out.push(EngineOutput::ReleaseMods(mods));
            }
            return;
        }
        if ks.mods.is_empty() {
            out.push(EngineOutput::KeyRaw {
                key: ks.key,
                down: false,
            });
            return;
        }
        out.push(EngineOutput::ChordRelease {
            key: ks.key,
            mods,
            mod_delay: self.keymap.default_mod_delay,
        });
    }

    /// True when a released layer hold still counts as a tap: released
    /// within its late-tap window and nothing else was pressed, clicked or
    /// scrolled since its own press.
    fn retro_taps(&self, pending: &RuleExecution, now: Instant) -> bool {
        !pending.second_press
            && pending.rule.retro_tap.is_some_and(|window| {
                now.saturating_duration_since(pending.pressed_at) <= window
            })
            && self
                .last_activity
                .is_none_or(|last| last <= pending.pressed_at)
    }

    /// True while an event of `key` at or before `deadline` still waits in
    /// the combo or decision buffer. The key's timer must not fire before
    /// that event replays: a buffered release or second press decides it.
    fn timer_blocked(&self, key: KeyCode, deadline: Instant) -> bool {
        self.chords
            .buffer
            .iter()
            .chain(&self.decision_buffer)
            .chain(&self.layer_exit_buffer)
            .any(|event| event.key == key && event.at <= deadline)
    }

    /// True when releasing `key` releases a modifier: a physical modifier
    /// or a key that currently holds one (e.g. `hold: ControlLeft`).
    fn releases_modifier(&self, key: KeyCode) -> bool {
        is_modifier_key(key)
            || self
                .virt
                .emitted
                .get(&key)
                .is_some_and(|ks| is_modifier_key(ks.key))
    }

    fn modifiers_held(&self) -> bool {
        self.virt.mod_refs.values().any(|count| *count > 0)
            || self.virt.emitted.values().any(|ks| is_modifier_key(ks.key) || !ks.mods.is_empty())
    }

    fn lookup_mapping(&self, key: KeyCode) -> Option<(String, CompiledAction)> {
        self.layers.lookup(&self.keymap.layer_maps, key)
    }

    fn start_rule(
        &mut self,
        key: KeyCode,
        rule: RuleEntry,
        now: Instant,
        out: &mut Vec<EngineOutput>,
    ) {
        if rule.taps_on_press() {
            // Nothing to decide: holding does nothing and no double or long
            // press waits, so the tap fires now, however long the key is held.
            self.fire_tap(key, &rule.tap, now, out);
            self.virt.oneshot.insert(key);
            return;
        }
        if let Some(action) = rule.long_hold.clone() {
            self.long_holds
                .insert(key, (now + rule.long_hold_timeout, action));
        }
        if matches!(rule.tap, TapMode::Swallow) && rule.double_tap.is_none() {
            self.pending.insert(
                key,
                RuleExecution {
                    rule: rule.clone(),
                    phase: RulePhase::HoldActive,
                    second_press: false,
                    pressed_at: now,
                },
            );
            self.commit_hold_with(&rule, key, out);
        } else {
            let deadline = now + rule.hold_timeout;
            self.pending.insert(
                key,
                RuleExecution {
                    rule,
                    phase: RulePhase::WaitingDecision { deadline },
                    second_press: false,
                    pressed_at: now,
                },
            );
        }
    }

    fn active_rule_for_key(&self, key: KeyCode) -> Option<RuleEntry> {
        let mut ctx = None;
        self.keymap.rules.get(&key).and_then(|rules| {
            rules
                .iter()
                .find(|rule| {
                    !rule_has_conditions(rule) || {
                        let ctx = ctx.get_or_insert_with(|| (self.context)());
                        rule_passes_apps(rule, ctx) && rule_passes_conditions(rule, ctx)
                    }
                })
                .filter(|rule| !rule.passthrough)
                .cloned()
        })
    }

    /// Whether the rule's conditions hold now. The system state is read only
    /// for a rule that has conditions: chords check this on every press.
    fn rule_allowed(&self, rule: &RuleEntry) -> bool {
        !rule_has_conditions(rule) || {
            let ctx = (self.context)();
            rule_passes_apps(rule, &ctx) && rule_passes_conditions(rule, &ctx)
        }
    }

    fn should_handle_mouse_button(&self, key: KeyCode, down: bool) -> bool {
        if !down
            && (self.pending.contains_key(&key)
                || self.virt.emitted.contains_key(&key)
                || self.virt.oneshot.contains(&key))
        {
            return true;
        }

        if self.lookup_mapping(key).is_some() {
            return true;
        }

        !is_primary_mouse_button(key) && self.keymap.rules.contains_key(&key)
    }

    fn fire_action(
        &mut self,
        action: Option<&CompiledAction>,
        mod_delay: Duration,
        now: Instant,
        out: &mut Vec<EngineOutput>,
    ) {
        match action {
            Some(CompiledAction::Stroke(ks)) => {
                if self.virt.is_held(ks.key) {
                    // A held modifier stays held: releasing it would break
                    // the hold; only the stroke's other modifiers are tapped.
                    // A held ordinary key is lifted and tapped again, so the
                    // tap is not lost.
                    if is_modifier_key(ks.key) {
                        let mods = self.virt.mods_not_held(&ks.mods);
                        out.extend(mods.iter().map(|&key| EngineOutput::KeyRaw { key, down: true }));
                        out.extend(
                            mods.iter()
                                .rev()
                                .map(|&key| EngineOutput::KeyRaw { key, down: false }),
                        );
                        return;
                    }
                    out.push(EngineOutput::KeyRaw {
                        key: ks.key,
                        down: false,
                    });
                    let ks = Keystroke {
                        mods: self.virt.mods_not_held(&ks.mods),
                        key: ks.key,
                    };
                    let key = ks.key;
                    out.push(EngineOutput::Stroke { ks, mod_delay });
                    // Still physically held by its owner: press it again so
                    // the app keeps seeing it down (and repeating).
                    out.push(EngineOutput::KeyRaw { key, down: true });
                    return;
                }
                // Don't press — and above all don't release — modifiers that
                // are already virtually held (hold rules, active chords):
                // the stroke's trailing mod-release would break the hold.
                let is_copy_or_cut = crate::mapper::action::is_copy_stroke(ks)
                    || crate::mapper::action::is_cut_stroke(ks);
                let ks_stripped = Keystroke {
                    mods: self.virt.mods_not_held(&ks.mods),
                    key: ks.key,
                };
                let stripped_lost_copy_cut = is_copy_or_cut
                    && !crate::mapper::action::is_copy_stroke(&ks_stripped)
                    && !crate::mapper::action::is_cut_stroke(&ks_stripped);
                out.push(EngineOutput::Stroke {
                    ks: ks_stripped,
                    mod_delay,
                });
                if stripped_lost_copy_cut {
                    out.push(EngineOutput::ClipboardWriteSent);
                }
            }
            Some(CompiledAction::Literal(text)) => out.push(EngineOutput::Literal(text.clone())),
            Some(CompiledAction::Macro(md)) => self.runner.run(md.clone(), now),
            Some(CompiledAction::System(action)) => {
                out.push(self.virt.system_output(action.clone(), mod_delay))
            }
            Some(CompiledAction::Command(command)) => {
                out.push(EngineOutput::RunCommand(command.clone()))
            }
            Some(CompiledAction::Swallow) => {}
            Some(CompiledAction::Unavailable(action)) => report_unavailable(action),
            None => {}
        }
    }

    fn fire_tap(
        &mut self,
        physical: KeyCode,
        tap: &TapMode,
        now: Instant,
        out: &mut Vec<EngineOutput>,
    ) {
        match tap {
            TapMode::Native => {
                // Short native press+release of the physical key.
                out.push(EngineOutput::Stroke {
                    ks: Keystroke {
                        mods: vec![],
                        key: physical,
                    },
                    mod_delay: self.keymap.default_mod_delay,
                });
            }
            TapMode::NativeChord(keys) => {
                let keys: Vec<_> = keys
                    .iter()
                    .filter(|key| !self.virt.is_held(**key))
                    .copied()
                    .collect();
                for key in &keys {
                    out.push(EngineOutput::KeyRaw {
                        key: *key,
                        down: true,
                    });
                }
                for key in keys.iter().rev() {
                    out.push(EngineOutput::KeyRaw {
                        key: *key,
                        down: false,
                    });
                }
            }
            TapMode::Swallow => {}
            TapMode::Action(a) => {
                self.fire_action(Some(a), self.keymap.default_mod_delay, now, out);
            }
        }
    }

    /// Fire all pending taps whose double-tap window is still open — used
    /// when another key is pressed, so the deferred tap is committed
    /// before the new key's action. Preserves ordering.
    fn flush_waiting_second(&mut self, now: Instant, out: &mut Vec<EngineOutput>) {
        let keys: Vec<KeyCode> = self
            .pending
            .iter()
            .filter(|(_, p)| matches!(p.phase, RulePhase::WaitingSecond { .. }))
            .map(|(k, _)| *k)
            .collect();
        for k in keys {
            let pending = self.pending.remove(&k);
            if let Some(pending) = pending {
                self.fire_tap(k, &pending.rule.tap, now, out);
            }
        }
    }

    /// Generic shutdown helper — release everything that is currently held.
    pub fn shutdown(&mut self, out: &mut Vec<EngineOutput>) {
        self.runner.cancel(&mut self.virt, out);
        self.suspend_input(out);
    }

    /// Release mapped holds for a system permission dialog without cancelling its text step.
    pub(crate) fn suspend_input(&mut self, out: &mut Vec<EngineOutput>) {
        if !self.runner.active.as_ref().is_some_and(|active| matches!(active.phase, model::MacroPhase::Text(_))) {
            self.runner.cancel(&mut self.virt, out);
        }
        // HashMap drain order is arbitrary; release plain keys before
        // modifier keys so a chord's main key never outlives its modifier.
        let mut held: Vec<KeyCode> = self.virt.emitted.drain().map(|(_, ks)| ks.key).collect();
        held.sort_by_key(|k| is_modifier_key(*k));
        for key in held {
            out.push(EngineOutput::KeyRaw { key, down: false });
        }
        let mods: Vec<KeyCode> = self
            .virt
            .mod_refs
            .drain()
            .filter(|(_, r)| *r > 0)
            .map(|(k, _)| k)
            .collect();
        if !mods.is_empty() {
            out.push(EngineOutput::ReleaseMods(mods));
        }
        self.layers.active.clear();
        self.pending.clear();
        // Buffered presses were never emitted to uinput, so there is nothing
        // to release — drop them rather than replaying into a tearing-down
        // engine.
        self.decision_buffer.clear();
        self.layer_exit_buffer.clear();
        self.chords.buffer.clear();
        self.virt.oneshot.clear();
        self.layers.triggers.clear();
        self.long_holds.clear();
        self.chords.active.clear();
        self.chords.suppressed.clear();
        self.chords.consumed.clear();
        self.physical_down.clear();
        self.press_at.clear();
    }

    #[cfg(target_os = "linux")]
    pub(crate) fn resume_after_permission(&mut self, elapsed: Duration) {
        if let Some(active) = &mut self.runner.active {
            active.deadline += elapsed;
            active.next_wake += elapsed;
        }
    }

    pub fn execute_remote(&mut self, action: &str, out: &mut Vec<EngineOutput>) {
        if !self.keymap.in_development && crate::config::actions::Action::parse(Some(action)).development_only() {
            return;
        }
        let resolved =
            builder::resolve_action(action, &self.keymap.macros, &self.keymap.commands, "remote");
        self.fire_action(
            resolved.as_ref(),
            self.keymap.default_mod_delay,
            Instant::now(),
            out,
        );
    }
}

fn report_unavailable(action: &str) {
    log::debug!("[mapper] {action:?} is unavailable on this system");
    crate::events::emit(crate::events::CoreEvent::ActionUnavailable(action.into()));
}

/// Evaluates the apps whitelist / blacklist for a rule.
/// Blacklist takes precedence: a match blocks the rule. Whitelist, when
/// non-empty, must match for the rule to fire.
fn rule_passes_apps(rule: &RuleEntry, ctx: &AutoSwitchContext) -> bool {
    let bl = rule
        .condition_excluded_window_patterns
        .as_deref()
        .filter(|l| !l.is_empty());
    let wl = rule
        .condition_window_patterns
        .as_deref()
        .filter(|l| !l.is_empty());
    if bl.is_none() && wl.is_none() {
        return true;
    }
    let aw = &ctx.window;
    if aw.is_none() {
        // Without active-window detection (e.g. KDE Wayland missing
        // `kdotool`) app-conditioned rules silently never fire (whitelist)
        // or are always blocked (blacklist) — say so once, loudly.
        use std::sync::atomic::{AtomicBool, Ordering};
        static WARNED: AtomicBool = AtomicBool::new(false);
        if !WARNED.swap(true, Ordering::Relaxed) {
            log::warn!(
                "[mapper] rules have app conditions but the active window is unknown \
                 (active-window detection unavailable on this desktop?); \
                 whitelist rules will not fire and blacklist rules stay blocked"
            );
        }
    }
    if let Some(bl) = bl {
        match aw {
            Some(aw) if any_matches_window(bl, aw) => return false,
            Some(_) => {}
            None => return false, // fail-closed: unknown window + blacklist -> block
        }
    }
    if let Some(wl) = wl {
        match aw {
            Some(aw) if any_matches_window(wl, aw) => {}
            _ => return false,
        }
    }
    true
}

/// True when the rule has a window, game-mode or keyboard-layout condition.
fn rule_has_conditions(rule: &RuleEntry) -> bool {
    let non_empty = |list: &Option<Vec<String>>| list.as_ref().is_some_and(|l| !l.is_empty());
    rule.condition_game_mode
        .as_ref()
        .is_some_and(|m| *m != GameModeCondition::Ignore)
        || non_empty(&rule.condition_keyboard_layouts)
        || non_empty(&rule.condition_window_patterns)
        || non_empty(&rule.condition_excluded_window_patterns)
}

fn rule_passes_conditions(rule: &RuleEntry, ctx: &AutoSwitchContext) -> bool {
    let has_gm_cond = rule
        .condition_game_mode
        .as_ref()
        .is_some_and(|m| *m != GameModeCondition::Ignore);
    let has_keymap_cond = rule
        .condition_keyboard_layouts
        .as_ref()
        .is_some_and(|l| !l.is_empty());

    if !has_gm_cond && !has_keymap_cond {
        return true;
    }
    if has_gm_cond {
        // Undetectable game mode counts as off, so desktop rules keep working.
        let gm_active = ctx.game_mode_active;
        if !match rule.condition_game_mode {
            Some(GameModeCondition::On) => gm_active,
            Some(GameModeCondition::Off) => !gm_active,
            _ => false,
        } {
            return false;
        }
    }
    if has_keymap_cond {
        let Some(current) = &ctx.system_layout else {
            return false;
        };
        // Same comparison as keymap auto-switch conditions.
        if !rule
            .condition_keyboard_layouts
            .as_ref()
            .is_some_and(|keymaps| {
                keymaps
                    .iter()
                    .any(|keymap| crate::config::auto_switch::keyboard_layout_matches(keymap, current))
            })
        {
            return false;
        }
    }
    true
}

fn is_primary_mouse_button(key: KeyCode) -> bool {
    matches!(
        key,
        KeyCode::BTN_LEFT | KeyCode::BTN_RIGHT | KeyCode::BTN_MIDDLE
    )
}

fn is_modifier_key(key: KeyCode) -> bool {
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

fn is_mouse_button(key: KeyCode) -> bool {
    super::keys::MOUSE_BUTTON_CODES.contains(&key.code())
}

fn is_letter_key(key: KeyCode) -> bool {
    matches!(
        key,
        KeyCode::KEY_A
            | KeyCode::KEY_B
            | KeyCode::KEY_C
            | KeyCode::KEY_D
            | KeyCode::KEY_E
            | KeyCode::KEY_F
            | KeyCode::KEY_G
            | KeyCode::KEY_H
            | KeyCode::KEY_I
            | KeyCode::KEY_J
            | KeyCode::KEY_K
            | KeyCode::KEY_L
            | KeyCode::KEY_M
            | KeyCode::KEY_N
            | KeyCode::KEY_O
            | KeyCode::KEY_P
            | KeyCode::KEY_Q
            | KeyCode::KEY_R
            | KeyCode::KEY_S
            | KeyCode::KEY_T
            | KeyCode::KEY_U
            | KeyCode::KEY_V
            | KeyCode::KEY_W
            | KeyCode::KEY_X
            | KeyCode::KEY_Y
            | KeyCode::KEY_Z
    )
}

fn is_typing_key(key: KeyCode) -> bool {
    is_letter_key(key) || key == KeyCode::KEY_SPACE
}

fn is_printable_key(key: KeyCode) -> bool {
    is_typing_key(key)
        || matches!(
            key,
            KeyCode::KEY_1
                | KeyCode::KEY_2
                | KeyCode::KEY_3
                | KeyCode::KEY_4
                | KeyCode::KEY_5
                | KeyCode::KEY_6
                | KeyCode::KEY_7
                | KeyCode::KEY_8
                | KeyCode::KEY_9
                | KeyCode::KEY_0
                | KeyCode::KEY_MINUS
                | KeyCode::KEY_EQUAL
                | KeyCode::KEY_LEFTBRACE
                | KeyCode::KEY_RIGHTBRACE
                | KeyCode::KEY_SEMICOLON
                | KeyCode::KEY_APOSTROPHE
                | KeyCode::KEY_GRAVE
                | KeyCode::KEY_BACKSLASH
                | KeyCode::KEY_COMMA
                | KeyCode::KEY_DOT
                | KeyCode::KEY_SLASH
                | KeyCode::KEY_102ND
                | KeyCode::KEY_KPASTERISK
                | KeyCode::KEY_KP7
                | KeyCode::KEY_KP8
                | KeyCode::KEY_KP9
                | KeyCode::KEY_KPMINUS
                | KeyCode::KEY_KP4
                | KeyCode::KEY_KP5
                | KeyCode::KEY_KP6
                | KeyCode::KEY_KPPLUS
                | KeyCode::KEY_KP1
                | KeyCode::KEY_KP2
                | KeyCode::KEY_KP3
                | KeyCode::KEY_KP0
                | KeyCode::KEY_KPDOT
                | KeyCode::KEY_KPSLASH
                | KeyCode::KEY_KPEQUAL
        )
}

#[cfg(test)]
mod tests;

#[cfg(all(test, target_os = "linux"))]
impl Engine {
    pub(super) fn install_test_layout_switch(&mut self) {
        self.keymap.layer_maps.get_mut("desktop").expect("test desktop layer").insert(
            KeyCode::KEY_C,
            CompiledAction::System(crate::mapper::system::SystemAction::X11(
                crate::platform::x11::X11Action::SwitchLayout(1),
            )),
        );
    }
}
