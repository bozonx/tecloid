//! Regressions for delayed input batches and typing across layer deadlines.

use super::*;

fn nav_config() -> MapperConfig {
    serde_json::from_value(serde_json::json!({
        "rules": [{"key":"Space", "layerId":"nav"}],
        "layerKeymaps": {"nav":{"keys":{"KeyJ":"ArrowDown"}}}
    }))
    .unwrap()
}

#[test]
fn replayed_release_precedes_the_next_press_of_the_same_key() {
    let cfg: MapperConfig = serde_json::from_value(serde_json::json!({
        "rules": [
            {"key":"Space", "layerId":"nav"},
            {"key":"AltLeft", "layerId":"other", "tapDecision":"permissiveHold"}
        ],
        "settings":{"tapDecision":"holdOnOtherKeyPress"}
    }))
    .unwrap();
    let mut engine = Engine::new(&cfg);
    let out = run(
        &mut engine,
        &[
            (KeyCode::KEY_B, true),
            (KeyCode::KEY_SPACE, true),
            (KeyCode::KEY_LEFTALT, true),
            (KeyCode::KEY_B, false),
            (KeyCode::KEY_B, true),
            (KeyCode::KEY_B, false),
            (KeyCode::KEY_LEFTALT, false),
            (KeyCode::KEY_SPACE, false),
        ],
    );
    assert_eq!(
        raw_keys(&out),
        vec![
            (KeyCode::KEY_B, true),
            (KeyCode::KEY_B, false),
            (KeyCode::KEY_B, true),
            (KeyCode::KEY_B, false),
        ]
    );
    assert!(engine.pending.is_empty());
    assert!(engine.decision_buffer.is_empty());
    assert!(engine.virt.emitted.is_empty());
}

#[test]
fn first_ordinary_key_decides_both_nested_release_and_timeout() {
    for release_j in [90, 230] {
        let cfg = nav_config();
        let value = serde_json::to_value(cfg).unwrap();
        let events = [
            (KeyCode::KEY_SPACE, true, 0),
            (KeyCode::KEY_A, true, 30),
            (KeyCode::KEY_J, true, 60),
            (KeyCode::KEY_J, false, release_j),
            (KeyCode::KEY_A, false, 250),
            (KeyCode::KEY_SPACE, false, 270),
        ];
        for ticks in [vec![], vec![200]] {
            let trace = timeline(value.clone(), &events, &ticks);
            assert_eq!(
                trace,
                vec![
                    TraceEvent::Tap(KeyCode::KEY_SPACE, vec![]),
                    TraceEvent::Raw(KeyCode::KEY_A, true),
                    TraceEvent::Raw(KeyCode::KEY_J, true),
                    TraceEvent::Raw(KeyCode::KEY_J, false),
                    TraceEvent::Raw(KeyCode::KEY_A, false),
                ]
            );
        }
    }
}

#[test]
fn mapped_first_key_keeps_the_hold_when_a_later_unmapped_key_is_released() {
    let mut engine = Engine::new(&nav_config());
    run(
        &mut engine,
        &[
            (KeyCode::KEY_SPACE, true),
            (KeyCode::KEY_J, true),
            (KeyCode::KEY_A, true),
            (KeyCode::KEY_A, false),
        ],
    );
    assert_eq!(engine.top_layer(), Some("nav"));
}

#[test]
fn shortcuts_do_not_start_flow_tap_after_the_modifier_is_released() {
    let mut engine = Engine::new(&nav_config());
    run(
        &mut engine,
        &[
            (KeyCode::KEY_LEFTCTRL, true),
            (KeyCode::KEY_A, true),
            (KeyCode::KEY_A, false),
            (KeyCode::KEY_LEFTCTRL, false),
            (KeyCode::KEY_SPACE, true),
            (KeyCode::KEY_J, true),
            (KeyCode::KEY_J, false),
        ],
    );
    assert_eq!(engine.top_layer(), Some("nav"));
}

#[test]
fn flow_tap_only_applies_to_recent_typing_in_permissive_mode() {
    for mode in [
        TapDecision::PermissiveHold,
        TapDecision::HoldOnOtherKeyPress,
    ] {
        for gap in [134, 135, 200] {
            let mut cfg = nav_config();
            cfg.settings.tap_decision = mode;
            let mut engine = Engine::new(&cfg);
            let start = Instant::now();
            let mut out = vec![];
            engine.handle_key_event(KeyCode::KEY_A, true, start, &mut out);
            engine.handle_key_event(KeyCode::KEY_A, false, start, &mut out);
            out.clear();
            let at = start + Duration::from_millis(gap);
            engine.handle_key_event(KeyCode::KEY_SPACE, true, at, &mut out);
            engine.handle_key_event(KeyCode::KEY_J, true, at, &mut out);
            engine.handle_key_event(KeyCode::KEY_J, false, at, &mut out);
            let flow = gap < 135 && mode == TapDecision::PermissiveHold;
            assert_eq!(engine.top_layer().is_none(), flow);
            engine.handle_key_event(KeyCode::KEY_SPACE, false, at, &mut out);
            assert!(engine.pending.is_empty());
        }
    }
}

#[test]
fn inactive_rules_and_chords_do_not_make_a_layer_significant() {
    for trigger in [serde_json::json!("KeyA"), serde_json::json!("KeyA+KeyB")] {
        let mut cfg = nav_config();
        let mut rule = tap_hold_rule(
            "KeyA",
            ActionSpec::Native,
            ActionSpec::Action("ShiftLeft".into()),
        );
        rule.key = serde_json::from_value(trigger).unwrap();
        rule.condition_game_mode = Some(GameModeCondition::On);
        cfg.rules.push(rule);
        let mut engine = Engine::new(&cfg);
        engine.set_context_source(Box::new(AutoSwitchContext::default));
        let out = run(
            &mut engine,
            &[
                (KeyCode::KEY_SPACE, true),
                (KeyCode::KEY_A, true),
                (KeyCode::KEY_A, false),
                (KeyCode::KEY_SPACE, false),
            ],
        );
        assert!(
            out.iter().any(
                |o| matches!(o, EngineOutput::Stroke {ks, ..} if ks.key == KeyCode::KEY_SPACE)
            )
        );
    }
}

#[test]
fn double_tap_second_press_counts_as_layer_use() {
    let cfg: MapperConfig = serde_json::from_value(serde_json::json!({
        "rules":[{"key":"Space","layerId":"nav","tapAction":null},
                 {"key":"CapsLock","tapAction":"KeyA","doubleTapAction":"KeyB"}]
    }))
    .unwrap();
    let mut engine = Engine::new(&cfg);
    run(
        &mut engine,
        &[
            (KeyCode::KEY_SPACE, true),
            (KeyCode::KEY_CAPSLOCK, true),
            (KeyCode::KEY_CAPSLOCK, false),
            (KeyCode::KEY_CAPSLOCK, true),
        ],
    );
    assert_eq!(engine.layer_presses(), 2);
}

#[test]
fn seeded_batches_leave_no_pending_keys_modifiers_or_layers() {
    let mut cfg = switcher_cfg();
    cfg.rules.push(tap_hold_rule(
        "Space",
        ActionSpec::Native,
        ActionSpec::Action("ShiftLeft".into()),
    ));
    cfg.rules.push(serde_json::from_value(serde_json::json!({
        "key":"CapsLock", "tapAction":"KeyA", "doubleTapAction":"KeyB", "holdAction":"ControlLeft"
    })).unwrap());
    cfg.rules.push(
        serde_json::from_value(serde_json::json!({
            "key":"KeyD", "tapAction":"KeyD", "longHoldAction":"KeyE"
        }))
        .unwrap(),
    );
    let keys = [
        KeyCode::KEY_SPACE,
        KeyCode::KEY_LEFTALT,
        KeyCode::KEY_LEFTSHIFT,
        KeyCode::KEY_TAB,
        KeyCode::KEY_CAPSLOCK,
        KeyCode::KEY_B,
        KeyCode::KEY_D,
        KeyCode::BTN_LEFT,
    ];
    let mut seed = 0x127a_35bc_9876_4321u64;
    let mut random = || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        seed
    };
    for mode in [
        TapDecision::PermissiveHold,
        TapDecision::HoldOnOtherKeyPress,
    ] {
        cfg.settings.tap_decision = mode;
        for case in 0..20_000 {
            let mut engine = Engine::new(&cfg);
            let mut out = vec![];
            let mut at = Instant::now();
            let mut down = HashSet::new();
            for _ in 0..32 {
                at += Duration::from_millis(random() % 80);
                let key = keys[random() as usize % keys.len()];
                let press = if down.remove(&key) {
                    false
                } else {
                    down.insert(key);
                    true
                };
                engine.handle_key_event(key, press, at, &mut out);
                if random().is_multiple_of(7) {
                    engine.tick(at, &mut out);
                }
            }
            // Release in a fixed order, independently of HashSet iteration.
            for key in keys {
                if down.contains(&key) {
                    at += Duration::from_millis(1);
                    engine.handle_key_event(key, false, at, &mut out);
                }
            }
            engine.tick(at + Duration::from_secs(5), &mut out);
            let mut virtual_down = HashSet::new();
            for event in &out {
                let edges = if let EngineOutput::Stroke { ks, .. } = event {
                    ks.mods
                        .iter()
                        .copied()
                        .map(|key| (key, true))
                        .chain([(ks.key, true), (ks.key, false)])
                        .chain(ks.mods.iter().rev().copied().map(|key| (key, false)))
                        .collect()
                } else {
                    transitions(std::slice::from_ref(event))
                };
                for (key, down) in edges {
                    if down {
                        virtual_down.insert(key);
                    } else {
                        assert!(
                            virtual_down.remove(&key),
                            "orphan release {key:?}, mode {mode:?}, case {case}"
                        );
                    }
                }
            }
            assert!(
                virtual_down.is_empty(),
                "stuck output, mode {mode:?}, case {case}"
            );
            assert!(
                engine.pending.is_empty()
                    && engine.virt.emitted.is_empty()
                    && engine.decision_buffer.is_empty()
                    && engine.layer_exit_buffer.is_empty()
                    && engine.layers.active.is_empty()
                    && engine.virt.mod_refs.values().all(|count| *count == 0),
                "mode {mode:?}, case {case}"
            );
        }
    }
}

/// CapsLock holding a navigation layer whose tap pastes.
fn paste_layer_cfg() -> serde_json::Value {
    serde_json::json!({
        "rules": [
            {"key": "CapsLock", "tapAction": "Ctrl+KeyV", "layerId": "nav", "holdTimeoutMs": 180},
            {"key": "Slash", "tapAction": "text:ё"},
            {"key": "ShiftLeft+Slash", "tapAction": "text:Ё"},
            {"key": "AltLeft", "tapAction": "Enter", "layerId": "desk"},
            {"key": "ShiftLeft", "tapAction": "Ctrl+KeyC", "doubleTapAction": "Ctrl+KeyX", "tapDecision": "holdOnOtherKeyPress"}
        ],
        "layerKeymaps": {
            "nav": {"keys": {"KeyH": "ArrowLeft"}},
            "desk": {"keys": {"KeyF": "Meta+Digit1"}}
        }
    })
}

#[test]
fn shortcut_tap_layer_key_after_typing_still_holds_its_layer() {
    use TraceEvent::*;
    let trace = timeline(
        paste_layer_cfg(),
        &[
            (KeyCode::KEY_A, true, 0),
            (KeyCode::KEY_A, false, 60),
            (KeyCode::KEY_CAPSLOCK, true, 100),
            (KeyCode::KEY_H, true, 400),
            (KeyCode::KEY_H, false, 450),
            (KeyCode::KEY_CAPSLOCK, false, 600),
        ],
        &[300, 500],
    );
    assert_eq!(
        trace,
        [
            Raw(KeyCode::KEY_A, true),
            Raw(KeyCode::KEY_A, false),
            Press(KeyCode::KEY_LEFT, vec![]),
            Raw(KeyCode::KEY_LEFT, false),
        ]
    );
}

/// CapsLock+H (or Period on a Russian layout, which would type "ю") pressed
/// quickly and released in the wrong order is still the layer, not a paste.
#[test]
fn shortcut_tap_layer_key_released_before_a_key_its_layer_maps_holds() {
    use TraceEvent::*;
    for ticks in [vec![], vec![100]] {
        let trace = timeline(
            paste_layer_cfg(),
            &[
                (KeyCode::KEY_CAPSLOCK, true, 0),
                (KeyCode::KEY_H, true, 80),
                (KeyCode::KEY_CAPSLOCK, false, 150),
                (KeyCode::KEY_H, false, 170),
            ],
            &ticks,
        );
        assert_eq!(
            trace,
            [Press(KeyCode::KEY_LEFT, vec![]), Raw(KeyCode::KEY_LEFT, false)]
        );
    }
}

#[test]
fn shortcut_tap_layer_key_rolled_into_the_next_key_still_taps() {
    use TraceEvent::*;
    // A short overlap is a typing roll; a key the layer leaves out is typing.
    for (key, pressed) in [(KeyCode::KEY_H, 120), (KeyCode::KEY_1, 80)] {
        let trace = timeline(
            paste_layer_cfg(),
            &[
                (KeyCode::KEY_CAPSLOCK, true, 0),
                (key, true, pressed),
                (KeyCode::KEY_CAPSLOCK, false, 150),
                (key, false, 200),
            ],
            &[],
        );
        assert_eq!(
            trace,
            [
                Tap(KeyCode::KEY_V, vec![KeyCode::KEY_LEFTCTRL]),
                Raw(key, true),
                Raw(key, false)
            ]
        );
    }
}

#[test]
fn typing_tap_layer_key_released_first_still_types() {
    use TraceEvent::*;
    let trace = timeline(
        serde_json::json!({
            "rules": [{"key": "Space", "tapAction": "", "layerId": "nav"}],
            "layerKeymaps": {"nav": {"keys": {"KeyH": "ArrowLeft"}}}
        }),
        &[
            (KeyCode::KEY_SPACE, true, 0),
            (KeyCode::KEY_H, true, 80),
            (KeyCode::KEY_SPACE, false, 150),
            (KeyCode::KEY_H, false, 170),
        ],
        &[],
    );
    assert_eq!(
        trace,
        [
            Tap(KeyCode::KEY_SPACE, vec![]),
            Raw(KeyCode::KEY_H, true),
            Raw(KeyCode::KEY_H, false)
        ]
    );
}

#[test]
fn shortcut_tap_layer_key_held_past_timeout_over_an_unmapped_key_is_a_hold() {
    use TraceEvent::*;
    let trace = timeline(
        paste_layer_cfg(),
        &[
            (KeyCode::KEY_CAPSLOCK, true, 0),
            (KeyCode::KEY_1, true, 80),
            (KeyCode::KEY_1, false, 300),
            (KeyCode::KEY_CAPSLOCK, false, 400),
        ],
        &[100, 200],
    );
    assert_eq!(trace, [Raw(KeyCode::KEY_1, true), Raw(KeyCode::KEY_1, false)]);
}

#[test]
fn held_text_chord_types_its_text_instead_of_the_native_keys() {
    use TraceEvent::*;
    let trace = timeline(
        paste_layer_cfg(),
        &[
            (KeyCode::KEY_LEFTSHIFT, true, 0),
            (KeyCode::KEY_SLASH, true, 80),
            (KeyCode::KEY_SLASH, false, 330),
            (KeyCode::KEY_LEFTSHIFT, false, 400),
        ],
        &[150, 280, 300],
    );
    // Shift is still held after the chord, so it acts as Shift again.
    assert_eq!(
        trace,
        [
            Text("Ё".into()),
            Raw(KeyCode::KEY_LEFTSHIFT, true),
            Raw(KeyCode::KEY_LEFTSHIFT, false)
        ]
    );
}

#[test]
fn text_chord_rolled_under_an_undecided_layer_key_is_still_the_chord() {
    use TraceEvent::*;
    let trace = timeline(
        paste_layer_cfg(),
        &[
            (KeyCode::KEY_LEFTALT, true, 0),
            (KeyCode::KEY_LEFTSHIFT, true, 40),
            (KeyCode::KEY_SLASH, true, 70),
            (KeyCode::KEY_LEFTALT, false, 90),
            (KeyCode::KEY_SLASH, false, 150),
            (KeyCode::KEY_LEFTSHIFT, false, 200),
        ],
        &[],
    );
    assert_eq!(
        trace,
        [
            Tap(KeyCode::KEY_ENTER, vec![]),
            Text("Ё".into()),
            Raw(KeyCode::KEY_LEFTSHIFT, true),
            Raw(KeyCode::KEY_LEFTSHIFT, false)
        ]
    );
}

#[test]
fn shift_held_across_a_text_chord_still_shifts_the_next_letter() {
    use TraceEvent::*;
    let trace = timeline(
        paste_layer_cfg(),
        &[
            (KeyCode::KEY_LEFTSHIFT, true, 0),
            (KeyCode::KEY_SLASH, true, 80),
            (KeyCode::KEY_SLASH, false, 150),
            (KeyCode::KEY_A, true, 250),
            (KeyCode::KEY_A, false, 320),
            (KeyCode::KEY_LEFTSHIFT, false, 400),
        ],
        &[100, 200, 300],
    );
    assert_eq!(
        trace,
        [
            Text("Ё".into()),
            Raw(KeyCode::KEY_LEFTSHIFT, true),
            Raw(KeyCode::KEY_A, true),
            Raw(KeyCode::KEY_A, false),
            Raw(KeyCode::KEY_LEFTSHIFT, false),
        ]
    );
}

#[test]
fn shift_held_across_two_text_chords_types_both() {
    use TraceEvent::*;
    let trace = timeline(
        paste_layer_cfg(),
        &[
            (KeyCode::KEY_LEFTSHIFT, true, 0),
            (KeyCode::KEY_SLASH, true, 80),
            (KeyCode::KEY_SLASH, false, 150),
            (KeyCode::KEY_SLASH, true, 250),
            (KeyCode::KEY_SLASH, false, 320),
            (KeyCode::KEY_LEFTSHIFT, false, 400),
        ],
        &[100, 200, 300],
    );
    let texts: Vec<_> = trace.iter().filter(|e| matches!(e, Text(_))).collect();
    assert_eq!(texts, [&Text("Ё".into()), &Text("Ё".into())]);
    // Shift ends released, never typed as Ctrl+C.
    assert!(!trace.iter().any(|e| matches!(e, Tap(KeyCode::KEY_C, _))));
}

#[test]
fn slow_press_of_a_rule_without_hold_still_fires_its_tap() {
    use TraceEvent::*;
    let cfg = serde_json::json!({
        "rules": [{"key": "Slash", "tapAction": "text:ё", "holdAction": null}]
    });
    let trace = timeline(
        cfg,
        &[(KeyCode::KEY_SLASH, true, 0), (KeyCode::KEY_SLASH, false, 600)],
        &[100, 250, 400],
    );
    assert_eq!(trace, [Text("ё".into())]);
}

fn retro_cfg(retro: bool) -> serde_json::Value {
    let mut rule = serde_json::json!(
        {"key": "CapsLock", "tapAction": "Ctrl+KeyV", "layerId": "nav", "holdTimeoutMs": 180}
    );
    if retro {
        rule["retroTap"] = true.into();
    }
    serde_json::json!({
        "rules": [rule, {"key": "MetaLeft", "tapAction": "KeyZ", "holdAction": "ControlLeft", "retroTap": true}],
        "layerKeymaps": {"nav": {"keys": {"KeyH": "ArrowLeft"}}}
    })
}

fn caps_held(ms: u64, retro: bool) -> Vec<TraceEvent> {
    timeline(
        retro_cfg(retro),
        &[(KeyCode::KEY_CAPSLOCK, true, 0), (KeyCode::KEY_CAPSLOCK, false, ms)],
        &[100, 190, 250, 350],
    )
}

#[test]
fn layer_hold_released_alone_taps_late_only_when_enabled() {
    let paste = [TraceEvent::Tap(KeyCode::KEY_V, vec![KeyCode::KEY_LEFTCTRL])];
    // Off by default: past the hold timeout, releasing cancels the hold.
    assert_eq!(caps_held(120, false), paste);
    assert_eq!(caps_held(237, false), []);
    // Enabled: releasing within twice the hold timeout still runs the tap.
    assert_eq!(caps_held(120, true), paste);
    assert_eq!(caps_held(237, true), paste);
    assert_eq!(caps_held(360, true), paste);
    assert_eq!(caps_held(361, true), []);
}

#[test]
fn layer_hold_used_by_any_key_does_not_tap_late() {
    use TraceEvent::*;
    // A key the layer maps, one it leaves out, and a click.
    for key in [KeyCode::KEY_H, KeyCode::KEY_1, KeyCode::BTN_LEFT] {
        let trace = timeline(
            retro_cfg(true),
            &[
                (KeyCode::KEY_CAPSLOCK, true, 0),
                (key, true, 200),
                (key, false, 220),
                (KeyCode::KEY_CAPSLOCK, false, 250),
            ],
            &[190],
        );
        assert!(
            !trace.contains(&Tap(KeyCode::KEY_V, vec![KeyCode::KEY_LEFTCTRL])),
            "{key:?}: {trace:?}"
        );
    }
}

#[test]
fn scrolling_during_a_layer_hold_cancels_the_late_tap() {
    let cfg: MapperConfig = serde_json::from_value(retro_cfg(true)).unwrap();
    let mut engine = Engine::new(&cfg);
    let start = Instant::now();
    let mut out = Vec::new();
    engine.handle_key_event(KeyCode::KEY_CAPSLOCK, true, start, &mut out);
    engine.tick(start + Duration::from_millis(190), &mut out);
    engine.note_activity(start + Duration::from_millis(200));
    engine.handle_key_event(
        KeyCode::KEY_CAPSLOCK,
        false,
        start + Duration::from_millis(250),
        &mut out,
    );
    assert!(out.is_empty());
}

#[test]
fn modifier_holds_never_tap_late() {
    use TraceEvent::*;
    let trace = timeline(
        retro_cfg(true),
        &[(KeyCode::KEY_LEFTMETA, true, 0), (KeyCode::KEY_LEFTMETA, false, 250)],
        &[210],
    );
    assert_eq!(
        trace,
        [Press(KeyCode::KEY_LEFTCTRL, vec![]), Raw(KeyCode::KEY_LEFTCTRL, false)]
    );
}

#[test]
fn retro_tap_round_trips_through_the_keymap_file() {
    use crate::config::keymap_file::{parse, serialize};
    let file = serde_json::json!({
        "version": 1,
        "meta": {"name": "T"},
        "rules": [{"key": "CapsLock", "tap": "Ctrl+KeyV",
                   "hold": {"layer": "nav", "retroTap": true}}]
    })
    .to_string();
    let preset = parse(&file).unwrap().unwrap();
    assert!(preset.rules[0].retro_tap);
    let again = parse(&serialize(&preset)).unwrap().unwrap();
    assert!(again.rules[0].retro_tap);
}

#[test]
fn layer_exit_cross_hand_press_lands_on_base_layer_while_nested_tap_stays_in_layer() {
    use TraceEvent::*;
    let cfg = serde_json::json!({
        "rules": [
            {"key": "AltLeft", "tapAction": "Ctrl+KeyC", "doubleTapAction": "Ctrl+KeyX", "layerId": "desktop"},
            {"key": "CapsLock", "tapAction": "Ctrl+KeyV", "layerId": "edit", "holdTimeoutMs": 250}
        ],
        "layerKeymaps": {
            "desktop": {"keys": {"KeyC": "F13", "KeyL": "Meta+ArrowRight"}},
            "edit": {"keys": {"KeyL": "ArrowRight", "Space": "Backspace"}}
        }
    });

    // AltLeft + KeyC (switch layout), then right-hand KeyL ("д") arrives 15 ms
    // before left-hand AltLeft release -> types KeyL on base layer, not tileWindowRight.
    let trace = timeline(
        cfg.clone(),
        &[
            (KeyCode::KEY_LEFTALT, true, 0),
            (KeyCode::KEY_C, true, 40),
            (KeyCode::KEY_C, false, 85),
            (KeyCode::KEY_L, true, 130),
            (KeyCode::KEY_LEFTALT, false, 145),
            (KeyCode::KEY_L, false, 195),
        ],
        &[100, 140, 160],
    );
    assert_eq!(
        trace,
        [
            Press(KeyCode::KEY_F13, vec![]),
            Raw(KeyCode::KEY_F13, false),
            Raw(KeyCode::KEY_L, true),
            Raw(KeyCode::KEY_L, false),
        ]
    );

    // CapsLock + KeyL (ArrowRight), then Space arrives 12 ms before CapsLock
    // release -> types Space on base layer, not Backspace.
    let trace = timeline(
        cfg.clone(),
        &[
            (KeyCode::KEY_CAPSLOCK, true, 0),
            (KeyCode::KEY_L, true, 50),
            (KeyCode::KEY_L, false, 95),
            (KeyCode::KEY_SPACE, true, 140),
            (KeyCode::KEY_CAPSLOCK, false, 152),
            (KeyCode::KEY_SPACE, false, 210),
        ],
        &[100, 145, 170],
    );
    assert_eq!(
        trace,
        [
            Press(KeyCode::KEY_RIGHT, vec![]),
            Raw(KeyCode::KEY_RIGHT, false),
            Raw(KeyCode::KEY_SPACE, true),
            Raw(KeyCode::KEY_SPACE, false),
        ]
    );

    // Intentional second tap inside the layer (KeyL pressed AND released while
    // AltLeft stays held) still executes the layer action.
    let trace = timeline(
        cfg.clone(),
        &[
            (KeyCode::KEY_LEFTALT, true, 0),
            (KeyCode::KEY_C, true, 40),
            (KeyCode::KEY_C, false, 85),
            (KeyCode::KEY_L, true, 130),
            (KeyCode::KEY_L, false, 145),
            (KeyCode::KEY_LEFTALT, false, 180),
        ],
        &[],
    );
    assert_eq!(
        trace,
        [
            Press(KeyCode::KEY_F13, vec![]),
            Raw(KeyCode::KEY_F13, false),
            Press(KeyCode::KEY_RIGHT, vec![KeyCode::KEY_LEFTMETA]),
            Release(KeyCode::KEY_RIGHT, vec![KeyCode::KEY_LEFTMETA]),
        ]
    );

    // Cross-hand release lag of 35 ms (within 40 ms LAYER_EXIT_GRACE) still
    // lands KeyL on the base layer.
    let trace = timeline(
        cfg.clone(),
        &[
            (KeyCode::KEY_LEFTALT, true, 0),
            (KeyCode::KEY_C, true, 40),
            (KeyCode::KEY_C, false, 85),
            (KeyCode::KEY_L, true, 130),
            (KeyCode::KEY_LEFTALT, false, 165),
            (KeyCode::KEY_L, false, 200),
        ],
        &[100, 150, 175],
    );
    assert_eq!(
        trace,
        [
            Press(KeyCode::KEY_F13, vec![]),
            Raw(KeyCode::KEY_F13, false),
            Raw(KeyCode::KEY_L, true),
            Raw(KeyCode::KEY_L, false),
        ]
    );

    // Fast roll where right-hand KeyL lands before left-hand KeyC releases
    // while AltLeft is still in WaitingDecision: KeyC↑ commits the layer for
    // KeyC, and KeyL waits for AltLeft↑ (23 ms later) instead of firing
    // tileWindowRight.
    let trace = timeline(
        cfg.clone(),
        &[
            (KeyCode::KEY_LEFTALT, true, 0),
            (KeyCode::KEY_C, true, 35),
            (KeyCode::KEY_L, true, 85),
            (KeyCode::KEY_C, false, 92),
            (KeyCode::KEY_LEFTALT, false, 115),
            (KeyCode::KEY_L, false, 160),
        ],
        &[100, 130],
    );
    assert_eq!(
        trace,
        [
            Press(KeyCode::KEY_F13, vec![]),
            Raw(KeyCode::KEY_F13, false),
            Raw(KeyCode::KEY_L, true),
            Raw(KeyCode::KEY_L, false),
        ]
    );

    // Same fast roll in `edit` layer (`CapsLock + KeyL` -> `Space` before
    // `KeyL↑` and `CapsLock↑`): types Space on base layer instead of Backspace.
    let trace = timeline(
        cfg,
        &[
            (KeyCode::KEY_CAPSLOCK, true, 0),
            (KeyCode::KEY_L, true, 35),
            (KeyCode::KEY_SPACE, true, 85),
            (KeyCode::KEY_L, false, 92),
            (KeyCode::KEY_CAPSLOCK, false, 115),
            (KeyCode::KEY_SPACE, false, 160),
        ],
        &[100, 130],
    );
    assert_eq!(
        trace,
        [
            Press(KeyCode::KEY_RIGHT, vec![]),
            Raw(KeyCode::KEY_RIGHT, false),
            Raw(KeyCode::KEY_SPACE, true),
            Raw(KeyCode::KEY_SPACE, false),
        ]
    );

    // Already-active layer (`AltLeft` held past timeout) where `KeyC` fires a
    // oneshot action (`text:`) and `KeyL↓` overlaps the tail of `KeyC` before
    // `KeyC↑` and `AltLeft↑`: still lands on the base layer.
    let oneshot_cfg = serde_json::json!({
        "rules": [
            {"key": "AltLeft", "tapAction": "Ctrl+KeyC", "layerId": "desktop", "holdTimeoutMs": 150}
        ],
        "layerKeymaps": {
            "desktop": {"keys": {"KeyC": "text:ok", "KeyL": "Meta+ArrowRight"}}
        }
    });
    let trace = timeline(
        oneshot_cfg,
        &[
            (KeyCode::KEY_LEFTALT, true, 0),
            (KeyCode::KEY_C, true, 210),
            (KeyCode::KEY_L, true, 245),
            (KeyCode::KEY_C, false, 250),
            (KeyCode::KEY_LEFTALT, false, 270),
            (KeyCode::KEY_L, false, 310),
        ],
        &[160, 260, 285],
    );
    assert_eq!(
        trace,
        [
            Text("ok".into()),
            Raw(KeyCode::KEY_L, true),
            Raw(KeyCode::KEY_L, false),
        ]
    );
}

#[test]
fn flow_tap_does_not_suppress_non_typing_layer_triggers() {
    use TraceEvent::*;
    let cfg = serde_json::json!({
        "rules": [
            {"key": "Tab", "layerId": "select"},
            {"key": "ContextMenu", "tapAction": "text:.", "layerId": "fkeys", "retroTap": true}
        ],
        "layerKeymaps": {
            "select": {"keys": {"KeyJ": "Shift+ArrowDown"}},
            "fkeys": {"keys": {"KeyW": "F2"}}
        }
    });

    // Holding Tab 60 ms (< 135 ms FLOW_TAP) after typing KeyA activates `select`.
    let trace = timeline(
        cfg.clone(),
        &[
            (KeyCode::KEY_A, true, 0),
            (KeyCode::KEY_A, false, 40),
            (KeyCode::KEY_TAB, true, 60),
            (KeyCode::KEY_J, true, 100),
            (KeyCode::KEY_J, false, 140),
            (KeyCode::KEY_TAB, false, 180),
        ],
        &[],
    );
    assert_eq!(
        trace,
        [
            Raw(KeyCode::KEY_A, true),
            Raw(KeyCode::KEY_A, false),
            Press(KeyCode::KEY_DOWN, vec![KeyCode::KEY_LEFTSHIFT]),
            Release(KeyCode::KEY_DOWN, vec![KeyCode::KEY_LEFTSHIFT]),
        ]
    );

    // Holding ContextMenu (`tap: "text:."`) 60 ms after KeyA activates `fkeys`.
    let trace = timeline(
        cfg,
        &[
            (KeyCode::KEY_A, true, 0),
            (KeyCode::KEY_A, false, 40),
            (KeyCode::KEY_COMPOSE, true, 60),
            (KeyCode::KEY_W, true, 100),
            (KeyCode::KEY_W, false, 140),
            (KeyCode::KEY_COMPOSE, false, 180),
        ],
        &[],
    );
    assert_eq!(
        trace,
        [
            Raw(KeyCode::KEY_A, true),
            Raw(KeyCode::KEY_A, false),
            Press(KeyCode::KEY_F2, vec![]),
            Raw(KeyCode::KEY_F2, false),
        ]
    );
}

#[test]
fn simultaneous_two_hand_layer_chord_and_tab_layer_released_first_hold_layer() {
    use TraceEvent::*;
    let cfg = serde_json::json!({
        "rules": [
            {"key": "CapsLock", "tapAction": "Ctrl+KeyV", "layerId": "edit", "holdTimeoutMs": 250},
            {"key": "Tab", "layerId": "select"}
        ],
        "layerKeymaps": {
            "edit": {"keys": {"Period": "Ctrl+ArrowRight"}},
            "select": {"keys": {"Period": "Ctrl+Shift+ArrowRight"}}
        }
    });

    // Fast two-hand flick of CapsLock + Period (15 ms apart, 30 ms overlap)
    // released out of order still jumps a word instead of pasting + typing "ю".
    let trace = timeline(
        cfg.clone(),
        &[
            (KeyCode::KEY_CAPSLOCK, true, 0),
            (KeyCode::KEY_DOT, true, 15),
            (KeyCode::KEY_CAPSLOCK, false, 45),
            (KeyCode::KEY_DOT, false, 65),
        ],
        &[],
    );
    assert_eq!(
        trace,
        [
            Press(KeyCode::KEY_RIGHT, vec![KeyCode::KEY_LEFTCTRL]),
            Release(KeyCode::KEY_RIGHT, vec![KeyCode::KEY_LEFTCTRL]),
        ]
    );

    // Tab (`tap: Native`, non-printable) + Period released out of order after
    // 60 ms overlap selects a word instead of typing "\t" + "ю".
    let trace = timeline(
        cfg,
        &[
            (KeyCode::KEY_TAB, true, 0),
            (KeyCode::KEY_DOT, true, 30),
            (KeyCode::KEY_TAB, false, 90),
            (KeyCode::KEY_DOT, false, 115),
        ],
        &[],
    );
    assert_eq!(
        trace,
        [
            Press(
                KeyCode::KEY_RIGHT,
                vec![KeyCode::KEY_LEFTCTRL, KeyCode::KEY_LEFTSHIFT]
            ),
            Release(
                KeyCode::KEY_RIGHT,
                vec![KeyCode::KEY_LEFTCTRL, KeyCode::KEY_LEFTSHIFT]
            ),
        ]
    );
}

#[test]
fn rolling_layer_tap_into_held_modifier_or_space_does_not_misfire_tyco() {
    use TraceEvent::*;
    let cfg = serde_json::json!({
        "rules": [
            {"key": "AltLeft", "tapAction": "Ctrl+KeyC", "doubleTapAction": "Ctrl+KeyX", "layerId": "desktop"},
            {"key": "MetaLeft", "tapAction": "F14", "holdAction": "ControlLeft", "holdTimeoutMs": 350},
            {"key": "AltLeft+Space", "tapAction": "F15"}
        ],
        "layerKeymaps": {
            "desktop": {
                "keys": {
                    "MetaLeft": "Ctrl+Alt+Shift+KeyV",
                    "KeyC": "F13"
                }
            }
        }
    });

    // Tapping AltLeft (Copy) and quickly rolling into holding MetaLeft (Ctrl)
    // for Ctrl+Z must NOT fire `desktop[MetaLeft]` (Tyco) when AltLeft releases first.
    let trace = timeline(
        cfg.clone(),
        &[
            (KeyCode::KEY_LEFTALT, true, 0),
            (KeyCode::KEY_LEFTMETA, true, 30),
            (KeyCode::KEY_LEFTALT, false, 95),
            (KeyCode::KEY_Z, true, 410),
            (KeyCode::KEY_Z, false, 450),
            (KeyCode::KEY_LEFTMETA, false, 480),
        ],
        &[300, 400],
    );
    assert_eq!(
        trace,
        [
            Tap(KeyCode::KEY_C, vec![KeyCode::KEY_LEFTCTRL]),
            Press(KeyCode::KEY_LEFTCTRL, vec![]),
            Raw(KeyCode::KEY_Z, true),
            Raw(KeyCode::KEY_Z, false),
            Raw(KeyCode::KEY_LEFTCTRL, false),
        ]
    );

    // Intentional nested tap AltLeft↓ -> MetaLeft↓ -> MetaLeft↑ -> AltLeft↑ still fires Tyco.
    let trace = timeline(
        cfg.clone(),
        &[
            (KeyCode::KEY_LEFTALT, true, 0),
            (KeyCode::KEY_LEFTMETA, true, 30),
            (KeyCode::KEY_LEFTMETA, false, 70),
            (KeyCode::KEY_LEFTALT, false, 110),
        ],
        &[],
    );
    assert_eq!(
        trace,
        [
            Press(
                KeyCode::KEY_V,
                vec![
                    KeyCode::KEY_LEFTCTRL,
                    KeyCode::KEY_LEFTALT,
                    KeyCode::KEY_LEFTSHIFT,
                ]
            ),
            Release(
                KeyCode::KEY_V,
                vec![
                    KeyCode::KEY_LEFTCTRL,
                    KeyCode::KEY_LEFTALT,
                    KeyCode::KEY_LEFTSHIFT,
                ]
            ),
        ]
    );

    // Sequential AltLeft (Copy) followed 80 ms later (> 50 ms chordMs) by Space
    // does NOT misfire `AltLeft+Space -> F15`.
    let trace = timeline(
        cfg,
        &[
            (KeyCode::KEY_LEFTALT, true, 0),
            (KeyCode::KEY_SPACE, true, 80),
            (KeyCode::KEY_LEFTALT, false, 110),
            (KeyCode::KEY_SPACE, false, 140),
        ],
        &[350],
    );
    assert_eq!(
        trace,
        [
            Tap(KeyCode::KEY_C, vec![KeyCode::KEY_LEFTCTRL]),
            Raw(KeyCode::KEY_SPACE, true),
            Raw(KeyCode::KEY_SPACE, false),
        ]
    );
}

#[test]
fn russian_shift_chords_do_not_send_copy_or_native_punctuation() {
    let cfg: MapperConfig = serde_json::from_value(serde_json::json!({
        "rules": [
            {"key":"ShiftLeft","tapAction":"Ctrl+KeyC","tapDecision":"holdOnOtherKeyPress"},
            {"key":"Slash","tapAction":"text:ё","conditionKeyboardLayouts":["ru"]},
            {"key":"ShiftLeft+Slash","tapAction":"text:Ё","conditionKeyboardLayouts":["ru"]},
            {"key":"ShiftLeft+KeyM","tapAction":"text:ъ","conditionKeyboardLayouts":["ru"]}
        ]
    })).unwrap();
    let mut engine = Engine::new(&cfg);
    engine.set_context_source(Box::new(|| AutoSwitchContext {
        system_layout: Some("ru".into()),
        ..Default::default()
    }));
    let out = run(&mut engine, &[
        (KeyCode::KEY_LEFTSHIFT, true),
        (KeyCode::KEY_SLASH, true),
        (KeyCode::KEY_SLASH, false),
        (KeyCode::KEY_M, true),
        (KeyCode::KEY_LEFTSHIFT, false),
        (KeyCode::KEY_M, false),
    ]);
    let text: Vec<_> = out.iter().filter_map(|event| match event {
        EngineOutput::Literal(s) => Some(s.as_str()),
        EngineOutput::KeyRaw { key: KeyCode::KEY_LEFTSHIFT, .. } => None,
        _ => panic!("unexpected output from text chord"),
    }).collect();
    assert_eq!(text, ["Ё", "ъ"]);
}
