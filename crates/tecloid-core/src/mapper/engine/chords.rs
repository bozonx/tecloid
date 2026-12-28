//! Chord recognition and deferred trigger-chord events.

use super::*;

impl Engine {
    pub(super) fn handle_chord(
        &mut self,
        key: KeyCode,
        down: bool,
        now: Instant,
        out: &mut Vec<EngineOutput>,
    ) -> bool {
        if !down {
            let owner = self
                .chords
                .active
                .iter()
                .find(|(_, keys)| keys.contains(&key))
                .map(|(owner, _)| *owner);
            if let Some(owner) = owner {
                let members = self.chords.active.remove(&owner).unwrap_or_default();
                self.on_release(owner, now, out);
                let suppressed = self.chords.suppressed.remove(&owner).unwrap_or_default();
                for (member, stroke) in &suppressed {
                    if self.physical_down.contains(member) {
                        self.emit_stroke_press(*member, stroke.clone(), false, out);
                    }
                }
                self.release_emitted(key, out);
                self.chords.consumed.remove(&key);
                if is_shortcut_chord(&members) {
                    self.restore_chord_modifiers(&members, &suppressed, now, out);
                }
                return true;
            }
            if self.chords.consumed.remove(&key) {
                self.release_emitted(key, out);
                return true;
            }
            return false;
        }
        if self.chords.consumed.contains(&key) {
            return true;
        }
        let buffered = self.buffered_chord_presses();
        let Some((keys, rule)) = self.complete_chord(Some(key), now, &buffered) else {
            return false;
        };
        // A longer chord that contains this one may still complete: wait for
        // it inside the combo window instead of firing the shorter one now
        // (A+S must not pre-empt A+S+D pressed in that order).
        if self.longer_chord_possible(&keys, now) {
            self.chords
                .buffer
                .push(BufferedEvent { key, down, at: now });
            return true;
        }
        self.fire_chord(keys, rule, now, out);
        true
    }

    /// Keys whose presses wait in the combo buffer.
    fn buffered_chord_presses(&self) -> HashSet<KeyCode> {
        self.chords
            .buffer
            .iter()
            .filter(|ev| ev.down)
            .map(|ev| ev.key)
            .collect()
    }

    /// The chord whose members are all down and pressed together at `at`:
    /// `key` (the press being handled), buffered presses, or held keys that
    /// produced no output and were pressed within the combo window.
    fn complete_chord(
        &self,
        key: Option<KeyCode>,
        at: Instant,
        buffered: &HashSet<KeyCode>,
    ) -> Option<(Vec<KeyCode>, RuleEntry)> {
        self.keymap
            .chord_rules
            .iter()
            .enumerate()
            // `max_by_key` returns the last element on ties, so reversing makes
            // the earliest matching rule in `chord_rules` win among equal lengths.
            .rev()
            .filter(|(index, (keys, rule))| {
                !rule.passthrough
                    && key.is_none_or(|key| keys.contains(&key))
                    && self.chord_eligible(keys, rule)
                    && !self.chord_shadowed(*index, keys)
                    && keys.iter().all(|member| {
                        Some(*member) == key
                            || buffered.contains(member)
                            || self.chord_member_ready(keys, *member, at)
                    })
                    && (!(is_shortcut_chord(keys) || self.is_layer_shortcut_chord(keys))
                        || self.only_chord_modifiers_held(keys))
            })
            .max_by_key(|(_, (keys, _))| keys.len())
            .map(|(_, entry)| entry.clone())
    }

    /// True when an earlier rule with the exact same chord keys currently
    /// matches (including a passthrough exception rule), shadowing `index`.
    pub(super) fn chord_shadowed(&self, index: usize, keys: &[KeyCode]) -> bool {
        self.keymap.chord_rules[..index]
            .iter()
            .any(|(earlier_keys, earlier)| {
                earlier_keys.len() == keys.len()
                    && earlier_keys.iter().all(|k| keys.contains(k))
                    && self.rule_allowed(earlier)
            })
    }

    /// A held key that may still join a chord completed at `at`: pressed by
    /// then, within the combo window, and it printed nothing the chord cannot
    /// take back.
    /// A modifier can be held before the other keys of a chord, as in an
    /// ordinary shortcut. Chords made entirely of modifiers still time out.
    fn chord_member_ready(&self, keys: &[KeyCode], member: KeyCode, at: Instant) -> bool {
        let acts_as_layer_mod =
            self.is_layer_shortcut_chord(keys) && self.is_layer_trigger_key(member);
        self.physical_down.contains(&member)
            && self.press_at.get(&member).is_some_and(|pressed| *pressed <= at)
            && (acts_as_layer_mod || !self.chord_member_leaked(member))
            && (acts_as_layer_mod
                || (self.holds_modifier_for_chord(member)
                    && keys.iter().any(|key| !is_modifier_key(*key)))
                || !self.chord_member_late(member, at))
    }

    /// True when `key` is a non-modifier key whose active rule holds a layer.
    fn is_layer_trigger_key(&self, key: KeyCode) -> bool {
        !is_modifier_key(key)
            && self
                .active_rule_for_key(key)
                .is_some_and(|rule| rule.layer_id.is_some())
    }

    /// A modifier + held layer trigger + single main key (e.g. `Shift+Tab+KeyQ`
    /// where `Tab` holds a layer): acts like a shortcut over that layer rather
    /// than a simultaneous key combo, so the layer trigger may be held across
    /// multiple presses and is not subject to the combo window.
    fn is_layer_shortcut_chord(&self, keys: &[KeyCode]) -> bool {
        let mut has_mod = false;
        let mut has_layer = false;
        let mut main_keys = 0;
        for &key in keys {
            if self.holds_modifier_for_chord(key) {
                has_mod = true;
            } else if self.is_layer_trigger_key(key) {
                has_layer = true;
            } else {
                main_keys += 1;
            }
        }
        has_mod && has_layer && main_keys == 1
    }

    /// True when the topmost active layer was activated by a key in `keys`.
    fn top_layer_owned_by(&self, keys: &[KeyCode]) -> bool {
        let Some(top) = self.layers.top() else {
            return false;
        };
        self.layers
            .triggers
            .get(top)
            .and_then(|triggers| triggers.last())
            .is_some_and(|trigger| keys.contains(&trigger.key))
    }

    /// True when `member` is a physical modifier that still holds a modifier
    /// when held (no rule, or a rule whose hold is not swallowed into a pure
    /// layer/tap-only key). Pure layer keys on physical modifiers (e.g.
    /// `AltLeft` -> `desktop` layer) obey the chord combo timeout like ordinary keys.
    fn holds_modifier_for_chord(&self, member: KeyCode) -> bool {
        is_modifier_key(member)
            && self
                .active_rule_for_key(member)
                .is_none_or(|rule| !matches!(rule.hold, HoldOutputMode::Swallow))
    }

    /// A shortcut chord fires only with exactly its modifiers held, so
    /// `ControlLeft+KeyC` leaves Ctrl+Shift+C to the app.
    fn only_chord_modifiers_held(&self, keys: &[KeyCode]) -> bool {
        self.physical_down
            .iter()
            .all(|key| !is_modifier_key(*key) || keys.contains(key))
    }

    /// True when an eligible chord longer than `keys` contains all of them
    /// and its missing members can still arrive inside the combo window.
    fn longer_chord_possible(&self, keys: &[KeyCode], now: Instant) -> bool {
        if self
            .trigger_chord_deadline()
            .is_some_and(|deadline| now >= deadline)
        {
            return false;
        }
        let buffered = self.buffered_chord_presses();
        let has_main_key = keys.iter().any(|key| !is_modifier_key(*key));
        self.keymap
            .chord_rules
            .iter()
            .enumerate()
            .any(|(index, (longer, rule))| {
                // A shortcut's modifiers come before its main key, never after.
                !rule.passthrough
                    && !(has_main_key
                        && (is_shortcut_chord(longer) || self.is_layer_shortcut_chord(longer)))
                    && longer.len() > keys.len()
                    && keys.iter().all(|key| longer.contains(key))
                    && self.chord_eligible(longer, rule)
                    && !self.chord_shadowed(index, longer)
                    && longer.iter().all(|member| {
                        keys.contains(member)
                            || buffered.contains(member)
                            || !self.physical_down.contains(member)
                            || self.chord_member_ready(longer, *member, now)
                    })
            })
    }

    /// Claim the members of a completed chord and start its rule. `at` is
    /// when the chord completed.
    fn fire_chord(
        &mut self,
        keys: Vec<KeyCode>,
        rule: RuleEntry,
        at: Instant,
        out: &mut Vec<EngineOutput>,
    ) {
        // Buffered member presses never reached the app — drop them. Other
        // events replay around the chord in their physical order.
        let (before, after): (Vec<_>, Vec<_>) = std::mem::take(&mut self.chords.buffer)
            .into_iter()
            .filter(|ev| !keys.contains(&ev.key))
            .partition(|ev| ev.at <= at);
        for ev in before {
            self.handle_event(ev.key, ev.down, ev.at, out);
        }
        // A completed chord is a different trigger from any member's
        // pending single tap, even inside that member's double-tap window.
        self.flush_waiting_second(at, out);
        let layer_shortcut = self.is_layer_shortcut_chord(&keys);
        let mut chord_members = Vec::with_capacity(keys.len());
        let mut suppressed = Vec::new();
        self.decision_buffer
            .retain(|event| !keys.contains(&event.key));
        for member in &keys {
            // In a modified layer shortcut (`Shift+Tab+KeyQ`), keep the layer
            // trigger holding its layer so further layer presses or repeated
            // shortcuts continue to work while it stays down.
            if layer_shortcut
                && self.is_layer_trigger_key(*member)
                && let Some(pending) = self.pending.get_mut(member)
                && pending.rule.layer_id.is_some()
            {
                let needs_commit = !matches!(pending.phase, RulePhase::HoldActive);
                let hold_rule = needs_commit.then(|| pending.rule.clone());
                pending.phase = RulePhase::HoldActive;
                if let Some(hold_rule) = hold_rule {
                    self.commit_hold_with(&hold_rule, *member, out);
                }
                self.layers.used = true;
                self.layers.presses += 1;
                self.layers.top_presses += 1;
                continue;
            }
            self.long_holds.remove(member);
            let pending = self.pending.remove(member);
            if let Some(pending) = pending
                && matches!(pending.phase, RulePhase::HoldActive)
            {
                self.release_hold_with(&pending.rule, *member, out);
            }
            if let Some(stroke) = self.virt.emitted.get(member).cloned() {
                suppressed.push((*member, stroke));
            }
            self.release_emitted(*member, out);
            self.virt.oneshot.remove(member);
            self.chords.consumed.insert(*member);
            chord_members.push(*member);
        }
        let owner = chord_members[0];
        self.chords.active.insert(owner, chord_members);
        self.chords.suppressed.insert(owner, suppressed);
        self.start_rule(owner, rule, at, out);
        self.drain_decision_buffer(at, out);
        for ev in after {
            self.handle_event(ev.key, ev.down, ev.at, out);
        }
    }

    /// After a shortcut chord (Shift+Slash typing "Ё"), modifiers still held
    /// act as modifiers again: Shift held across "Ё" and "А" types "ЁА", and
    /// the next Shift+Slash completes the chord again. A modifier the chord
    /// suppressed was already pressed back above; one whose own rule was still
    /// undecided gets that rule's hold. A modifier whose hold is a layer or
    /// nothing stays consumed until its release, as before.
    fn restore_chord_modifiers(
        &mut self,
        members: &[KeyCode],
        suppressed: &[(KeyCode, Keystroke)],
        now: Instant,
        out: &mut Vec<EngineOutput>,
    ) {
        for &member in members {
            if !is_modifier_key(member)
                || !self.physical_down.contains(&member)
                || !self.chords.consumed.contains(&member)
            {
                continue;
            }
            if suppressed.iter().any(|(key, _)| *key == member) {
                self.chords.consumed.remove(&member);
                continue;
            }
            let Some(rule) = self.active_rule_for_key(member) else {
                continue;
            };
            if rule.layer_id.is_some() || matches!(rule.hold, HoldOutputMode::Swallow) {
                continue;
            }
            self.chords.consumed.remove(&member);
            self.pending.insert(
                member,
                RuleExecution {
                    rule: rule.clone(),
                    phase: RulePhase::HoldActive,
                    second_press: false,
                    pressed_at: now,
                },
            );
            self.commit_hold_with(&rule, member, out);
        }
    }

    /// End a native-tap chord interrupted by another key before it did
    /// anything: its members were simply held together (Shift+ControlRight
    /// for Ctrl+Shift+X), so they are pressed again as themselves, in press
    /// order, and later released through the consumed-member path.
    pub(super) fn dissolve_chord(&mut self, owner: KeyCode, out: &mut Vec<EngineOutput>) {
        self.pending.remove(&owner);
        self.long_holds.remove(&owner);
        let mut members = self.chords.active.remove(&owner).unwrap_or_default();
        let suppressed = self.chords.suppressed.remove(&owner).unwrap_or_default();
        members.retain(|member| self.physical_down.contains(member));
        members.sort_by_key(|member| self.press_at.get(member).copied());
        for member in members {
            let stroke = suppressed
                .iter()
                .find(|(key, _)| *key == member)
                .map(|(_, stroke)| stroke.clone())
                .unwrap_or(Keystroke {
                    mods: Vec::new(),
                    key: member,
                });
            self.emit_stroke_press(member, stroke, false, out);
        }
    }

    /// Chords, like single-key rules, are transparent through a held layer:
    /// they act unless the top layer maps one of their members. They never
    /// reuse a key owned by an active chord and obey the rule's conditions.
    pub(super) fn chord_eligible(&self, keys: &[KeyCode], rule: &RuleEntry) -> bool {
        let owns_top_layer =
            self.is_layer_shortcut_chord(keys) && self.top_layer_owned_by(keys);
        (owns_top_layer || keys.iter().all(|member| self.lookup_mapping(*member).is_none()))
            && !keys
                .iter()
                .any(|member| self.chords.consumed.contains(member))
            // An unrelated deferred press must reach the old context first.
            // Claiming a chord now would overtake it or replay it in the new
            // layer. Keep typing buffered rather than force a tap/hold choice.
            && !self
                .decision_buffer
                .iter()
                .any(|event| event.down && !keys.contains(&event.key))
            // A tap-hold key outside the chord is still undecided: its
            // decision owns the following presses (a nested chord makes it a
            // hold), and firing the chord now would overtake its tap.
            && self.deciding_key().is_none_or(|key| keys.contains(&key))
            && self.rule_allowed(rule)
    }

    /// True when a held chord member already produced visible output (a
    /// passed-through character, a fired action, or a layer that already handled
    /// a key), so the chord can no longer take it back. Held modifiers are not
    /// output: the chord suppresses and later restores them.
    pub(super) fn chord_member_leaked(&self, member: KeyCode) -> bool {
        self.virt.oneshot.contains(&member)
            || (self.layers.used
                && self.pending.get(&member).is_some_and(|pending| {
                    pending.rule.layer_id.is_some()
                        && matches!(pending.phase, RulePhase::HoldActive)
                }))
            || (!is_modifier_key(member)
                && self
                    .virt
                    .emitted
                    .get(&member)
                    .is_some_and(|ks| !is_modifier_key(ks.key)))
    }

    /// True when a held member was pressed at least the trigger chord window
    /// before `at`. The keys were not pressed together: a modifier held for
    /// typing is part of a shortcut (Shift held, then ControlRight for
    /// Ctrl+Shift+X), and an undecided tap-hold key owns the later key as its
    /// own tap or hold (e.g. a layer), as for keys that already leaked. The
    /// boundary matches the combo buffer, which expires at the same instant.
    pub(super) fn chord_member_late(&self, member: KeyCode, at: Instant) -> bool {
        self.press_at.get(&member).is_some_and(|pressed| {
            at.saturating_duration_since(*pressed) >= self.keymap.trigger_chord_timeout
        })
    }

    pub(super) fn trigger_chord_deadline(&self) -> Option<Instant> {
        self.chords.deadline(self.keymap.trigger_chord_timeout)
    }

    /// A non-modifier key that belongs to an eligible chord starts a combo
    /// window. Modifiers pass through as before: a held modifier prints
    /// nothing and the chord suppresses it if it completes. Shortcut chords
    /// never wait: their main key either completes them at once or types.
    pub(super) fn starts_trigger_chord(&self, key: KeyCode) -> bool {
        !is_modifier_key(key)
            && self
                .keymap
                .chord_rules
                .iter()
                .enumerate()
                .any(|(index, (keys, rule))| {
                    !rule.passthrough
                        && keys.contains(&key)
                        && !is_shortcut_chord(keys)
                        && !self.is_layer_shortcut_chord(keys)
                        && self.chord_eligible(keys, rule)
                        && !self.chord_shadowed(index, keys)
                })
    }

    /// True when `key` together with every buffered press is still part of
    /// some eligible chord.
    pub(super) fn extends_trigger_chord(&self, key: KeyCode) -> bool {
        self.keymap
            .chord_rules
            .iter()
            .enumerate()
            .any(|(index, (keys, rule))| {
                !rule.passthrough
                    && keys.contains(&key)
                    && self
                        .chords
                        .buffer
                        .iter()
                        .filter(|ev| ev.down)
                        .all(|ev| keys.contains(&ev.key))
                    && self.chord_eligible(keys, rule)
                    && !self.chord_shadowed(index, keys)
            })
    }

    /// Combo interception, run after `handle_chord` found no complete chord.
    /// Presses that may still grow into a chord are buffered; anything that
    /// rules the chord out replays the buffer first so output keeps the
    /// physical order.
    ///
    /// Returns true when the event was consumed (buffered).
    pub(super) fn intercept_trigger_chord(
        &mut self,
        key: KeyCode,
        down: bool,
        now: Instant,
        out: &mut Vec<EngineOutput>,
    ) -> bool {
        if !self.chords.buffer.is_empty() {
            if down && self.extends_trigger_chord(key) {
                self.chords
                    .buffer
                    .push(BufferedEvent { key, down, at: now });
                return true;
            }
            if down || self.chords.buffer.iter().any(|ev| ev.key == key) {
                // A key outside the chord, or a buffered member released
                // before a longer chord completed: the buffer resolves now.
                // A chord it completed owns this member's release.
                if self.flush_trigger_chord_buffer(out) && !down {
                    return self.handle_chord(key, down, now, out);
                }
            } else if is_mouse_button(key) && !self.pending.contains_key(&key) {
                // The release of a button held before the combo (ending a
                // drag) belongs where the pointer is now; the buffered keys
                // cannot change its meaning.
                return false;
            } else {
                // Release of a key held before the combo started: keep it
                // ordered behind the buffered presses.
                self.chords
                    .buffer
                    .push(BufferedEvent { key, down, at: now });
                return true;
            }
        }
        if down && self.starts_trigger_chord(key) {
            self.chords
                .buffer
                .push(BufferedEvent { key, down, at: now });
            return true;
        }
        false
    }

    /// Resolve the trigger chord buffer: fire the chord its presses complete
    /// (one that waited for a longer chord), or replay it as ordinary key
    /// events with their original timestamps, so tap/hold deadlines stay
    /// anchored to the physical press. Returns true when a chord fired.
    pub(super) fn flush_trigger_chord_buffer(&mut self, out: &mut Vec<EngineOutput>) -> bool {
        let buffered = self.buffered_chord_presses();
        if let Some(completed) = self
            .chords
            .buffer
            .iter()
            .filter(|ev| ev.down)
            .map(|ev| ev.at)
            .max()
            && let Some((keys, rule)) = self.complete_chord(None, completed, &buffered)
            && keys.iter().any(|key| buffered.contains(key))
        {
            self.fire_chord(keys, rule, completed, out);
            return true;
        }
        for ev in std::mem::take(&mut self.chords.buffer) {
            self.handle_event(ev.key, ev.down, ev.at, out);
        }
        false
    }
}

/// Modifiers plus exactly one other key (`ControlLeft+KeyC`): pressed like an
/// ordinary shortcut, modifiers first, with no combo window.
fn is_shortcut_chord(keys: &[KeyCode]) -> bool {
    let main_keys = keys.iter().filter(|key| !is_modifier_key(**key)).count();
    main_keys == 1 && keys.len() > 1
}
