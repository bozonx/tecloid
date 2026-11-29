use super::*;

#[test]
fn mouse_button_commits_pending_hold() {
    // All pending WaitingDecision holds commit on mouse button press,
    // regardless of hold mode (Keystroke, Native, or Swallow).
    let mut cfg = empty_cfg();
    cfg.rules.push(Rule {
        enabled: true,
        condition_game_mode: None,
        condition_keyboard_layouts: None,
        condition_window_patterns: None,
        condition_excluded_window_patterns: None,
        key: "ShiftLeft".into(),
        layer_id: String::new(),
        tap_action: ActionSpec::Action("Escape".into()),
        hold_behavior: None,
        long_hold_action: String::new(),
        long_hold_timeout_ms: None,
        hold_action: ActionSpec::Action("ControlLeft".into()),
        hold_timeout_ms: None,
        retro_tap_ms: None,
        tap_decision: None,
        double_tap_action: String::new(),
        double_tap_timeout_ms: None,
    });
    let mut engine = Engine::new(&cfg);
    let mut out = Vec::new();
    let now = Instant::now();

    engine.handle_key_event(KeyCode::KEY_LEFTSHIFT, true, now, &mut out);
    // No hold committed yet — Shift is still in WaitingDecision.
    assert!(out.is_empty());

    // LMB click commits the pending hold (ControlLeft) so the physical
    // mouse event reaches the OS with the modifier active.
    engine.handle_key_event(
        KeyCode::BTN_LEFT,
        true,
        now + Duration::from_millis(10),
        &mut out,
    );
    engine.handle_key_event(
        KeyCode::BTN_LEFT,
        false,
        now + Duration::from_millis(11),
        &mut out,
    );

    // Releasing Shift releases the committed hold (ControlLeft).
    engine.handle_key_event(
        KeyCode::KEY_LEFTSHIFT,
        false,
        now + Duration::from_millis(20),
        &mut out,
    );
    assert!(matches!(
        out.as_slice(),
        [
            EngineOutput::ChordPress { ks, .. },
            EngineOutput::KeyRaw { key: k1, down: true },
            EngineOutput::KeyRaw { key: k2, down: false },
            EngineOutput::KeyRaw { key: ctrl, down: false },
        ] if ks.mods.is_empty()
            && ks.key == KeyCode::KEY_LEFTCTRL
            && *k1 == KeyCode::BTN_LEFT
            && *k2 == KeyCode::BTN_LEFT
            && *ctrl == KeyCode::KEY_LEFTCTRL
    ));
}

#[test]
fn extra_mouse_button_commits_pending_keystroke_hold() {
    let mut cfg = empty_cfg();
    cfg.rules.push(Rule {
        enabled: true,
        condition_game_mode: None,
        condition_keyboard_layouts: None,
        condition_window_patterns: None,
        condition_excluded_window_patterns: None,
        key: "ShiftLeft".into(),
        layer_id: String::new(),
        tap_action: ActionSpec::Action("Escape".into()),
        hold_behavior: None,
        long_hold_action: String::new(),
        long_hold_timeout_ms: None,
        hold_action: ActionSpec::Action("ControlLeft".into()),
        hold_timeout_ms: None,
        retro_tap_ms: None,
        tap_decision: None,
        double_tap_action: String::new(),
        double_tap_timeout_ms: None,
    });
    let mut engine = Engine::new(&cfg);
    let mut out = Vec::new();
    let now = Instant::now();

    engine.handle_key_event(KeyCode::KEY_LEFTSHIFT, true, now, &mut out);
    engine.handle_key_event(
        KeyCode::BTN_SIDE,
        true,
        now + Duration::from_millis(10),
        &mut out,
    );
    engine.handle_key_event(
        KeyCode::BTN_SIDE,
        false,
        now + Duration::from_millis(11),
        &mut out,
    );
    engine.handle_key_event(
        KeyCode::KEY_LEFTSHIFT,
        false,
        now + Duration::from_millis(20),
        &mut out,
    );

    // Any mouse button (not just primary) commits pending keystroke holds.
    assert!(matches!(
        out.as_slice(),
        [
            EngineOutput::ChordPress { ks, .. },
            EngineOutput::KeyRaw { key: k1, down: true },
            EngineOutput::KeyRaw { key: k2, down: false },
            EngineOutput::KeyRaw { key: ctrl, down: false },
        ] if ks.mods.is_empty()
            && ks.key == KeyCode::KEY_LEFTCTRL
            && *k1 == KeyCode::BTN_SIDE
            && *k2 == KeyCode::BTN_SIDE
            && *ctrl == KeyCode::KEY_LEFTCTRL
    ));
}

#[test]
fn mouse_button_commits_layer_trigger_enabling_layer_mapping() {
    // Layer trigger still in WaitingDecision when the mouse button is
    // pressed. commit_waiting_decisions fires first; should_handle_mouse_button
    // then finds the mapping in the now-active layer and routes the button
    // through on_press rather than the fast path.
    let mut cfg = empty_cfg();
    cfg.rules.push(Rule {
        enabled: true,
        condition_game_mode: None,
        condition_keyboard_layouts: None,
        condition_window_patterns: None,
        condition_excluded_window_patterns: None,
        key: "Space".into(),
        layer_id: "sp".into(),
        tap_action: ActionSpec::Native,
        hold_behavior: None,
        long_hold_action: String::new(),
        long_hold_timeout_ms: None,
        hold_action: ActionSpec::Swallow,
        hold_timeout_ms: None,
        retro_tap_ms: None,
        tap_decision: None,
        double_tap_action: String::new(),
        double_tap_timeout_ms: None,
    });
    let mut sp = crate::mapper::config::LayerKeymap {
        keys: HashMap::new(),
        ..Default::default()
    };
    sp.keys
        .insert("MouseBack".into(), Some("BrowserBack".into()));
    cfg.layer_keymaps.insert("sp".into(), sp);
    let mut engine = Engine::new(&cfg);
    let mut out = Vec::new();
    let now = Instant::now();

    engine.handle_key_event(KeyCode::KEY_SPACE, true, now, &mut out);
    assert!(out.is_empty()); // WaitingDecision, no output yet

    // BTN_SIDE pressed while Space is still in WaitingDecision.
    // commit_waiting_decisions commits Space (layer activates), then
    // should_handle_mouse_button sees the layer mapping and routes
    // BTN_SIDE through on_press → BrowserBack keystroke fires.
    engine.handle_key_event(
        KeyCode::BTN_SIDE,
        true,
        now + Duration::from_millis(10),
        &mut out,
    );
    assert!(matches!(
        out.as_slice(),
        [EngineOutput::ChordPress { ks, .. }] if ks.mods.is_empty() && ks.key == KeyCode::KEY_BACK
    ));

    out.clear();
    engine.handle_key_event(
        KeyCode::BTN_SIDE,
        false,
        now + Duration::from_millis(11),
        &mut out,
    );
    engine.handle_key_event(
        KeyCode::KEY_SPACE,
        false,
        now + Duration::from_millis(20),
        &mut out,
    );
    // BTN_SIDE release emits the mapped key (KEY_BACK) release.
    // Space hold release is silent (Swallow hold mode).
    assert!(matches!(
        out.as_slice(),
        [EngineOutput::KeyRaw { key: back, down: false }] if *back == KeyCode::KEY_BACK
    ));
}

#[test]
fn extra_mouse_button_can_be_rule_trigger() {
    let mut cfg = empty_cfg();
    cfg.rules.push(Rule {
        enabled: true,
        condition_game_mode: None,
        condition_keyboard_layouts: None,
        condition_window_patterns: None,
        condition_excluded_window_patterns: None,
        key: "MouseBack".into(),
        layer_id: String::new(),
        tap_action: ActionSpec::Action("BrowserBack".into()),
        hold_behavior: None,
        long_hold_action: String::new(),
        long_hold_timeout_ms: None,
        hold_action: ActionSpec::Native,
        hold_timeout_ms: None,
        retro_tap_ms: None,
        tap_decision: None,
        double_tap_action: String::new(),
        double_tap_timeout_ms: None,
    });
    let mut engine = Engine::new(&cfg);
    let mut out = Vec::new();
    let now = Instant::now();

    engine.handle_key_event(KeyCode::BTN_SIDE, true, now, &mut out);
    engine.handle_key_event(
        KeyCode::BTN_SIDE,
        false,
        now + Duration::from_millis(10),
        &mut out,
    );

    assert!(matches!(
        out.as_slice(),
        [EngineOutput::Stroke { ks, .. }] if ks.mods.is_empty() && ks.key == KeyCode::KEY_BACK
    ));
}

#[test]
fn primary_mouse_button_can_be_layer_mapping() {
    let mut cfg = empty_cfg();
    cfg.rules.push(Rule {
        enabled: true,
        condition_game_mode: None,
        condition_keyboard_layouts: None,
        condition_window_patterns: None,
        condition_excluded_window_patterns: None,
        key: "Space".into(),
        layer_id: "mouse".into(),
        tap_action: ActionSpec::Native,
        hold_behavior: None,
        long_hold_action: String::new(),
        long_hold_timeout_ms: None,
        hold_action: ActionSpec::Native,
        hold_timeout_ms: None,
        retro_tap_ms: None,
        tap_decision: None,
        double_tap_action: String::new(),
        double_tap_timeout_ms: None,
    });
    let mut mouse = LayerKeymap {
        keys: HashMap::new(),
        ..Default::default()
    };
    mouse.keys.insert("MouseLeft".into(), Some("Escape".into()));
    cfg.layer_keymaps.insert("mouse".into(), mouse);
    let mut engine = Engine::new(&cfg);
    let mut out = Vec::new();
    let now = Instant::now();

    engine.handle_key_event(KeyCode::KEY_SPACE, true, now, &mut out);
    engine.tick(now + Duration::from_millis(260), &mut out);
    engine.handle_key_event(
        KeyCode::BTN_LEFT,
        true,
        now + Duration::from_millis(270),
        &mut out,
    );
    engine.handle_key_event(
        KeyCode::BTN_LEFT,
        false,
        now + Duration::from_millis(271),
        &mut out,
    );

    assert!(matches!(
        out.as_slice(),
        [
            EngineOutput::ChordPress { ks: press, .. },
            EngineOutput::KeyRaw {
                key: KeyCode::KEY_ESC,
                down: false,
            }
        ] if press.mods.is_empty() && press.key == KeyCode::KEY_ESC
    ));
}

#[test]
fn explicit_null_mouse_key_in_layer_keymap_swallows_key() {
    let mut cfg = empty_cfg();
    cfg.rules.push(Rule {
        enabled: true,
        condition_game_mode: None,
        condition_keyboard_layouts: None,
        condition_window_patterns: None,
        condition_excluded_window_patterns: None,
        key: "Space".into(),
        layer_id: "mouse".into(),
        tap_action: ActionSpec::Native,
        hold_behavior: None,
        long_hold_action: String::new(),
        long_hold_timeout_ms: None,
        hold_action: ActionSpec::Native,
        hold_timeout_ms: None,
        retro_tap_ms: None,
        tap_decision: None,
        double_tap_action: String::new(),
        double_tap_timeout_ms: None,
    });
    let mut mouse = LayerKeymap {
        keys: HashMap::new(),
        ..Default::default()
    };
    mouse.keys.insert("MouseBack".into(), None);
    cfg.layer_keymaps.insert("mouse".into(), mouse);
    let mut engine = Engine::new(&cfg);
    let mut out = Vec::new();
    let now = Instant::now();

    engine.handle_key_event(KeyCode::KEY_SPACE, true, now, &mut out);
    engine.tick(now + Duration::from_millis(260), &mut out);
    out.clear();
    engine.handle_key_event(
        KeyCode::BTN_SIDE,
        true,
        now + Duration::from_millis(270),
        &mut out,
    );
    engine.handle_key_event(
        KeyCode::BTN_SIDE,
        false,
        now + Duration::from_millis(271),
        &mut out,
    );

    assert!(out.is_empty());
}

#[test]
fn click_decides_a_layer_key_as_held() {
    let trace = timeline(
        serde_json::json!({
            "rules": [{"key": "KeyF", "layerId": "nav", "holdTimeoutMs": 200}],
            "layerKeymaps": {"nav": {"keys": {"KeyJ": "ArrowLeft"}}}
        }),
        &[
            (KeyCode::KEY_F, true, 0),
            (KeyCode::BTN_LEFT, true, 50),
            (KeyCode::BTN_LEFT, false, 60),
            (KeyCode::KEY_F, false, 100),
        ],
        &[0, 50, 60, 100],
    );
    // The click used the held key: no "f" lands in the clicked field.
    assert_eq!(
        trace,
        [
            TraceEvent::Raw(KeyCode::BTN_LEFT, true),
            TraceEvent::Raw(KeyCode::BTN_LEFT, false),
        ]
    );
}

#[test]
fn click_after_buffered_shift_keeps_shift_and_press_order() {
    for mode in ["permissiveHold", "holdOnOtherKeyPress"] {
        let cfg: MapperConfig = serde_json::from_value(serde_json::json!({
            "settings": {"tapDecision": mode},
            "rules": [{"key": "Space", "layerId": "nav"}],
            "layerKeymaps": {"nav": {"keys": {"KeyJ": "ArrowLeft"}}}
        }))
        .unwrap();
        let mut engine = Engine::new(&cfg);
        let out = run(
            &mut engine,
            &[
                (KeyCode::KEY_SPACE, true),
                (KeyCode::KEY_LEFTSHIFT, true),
                (KeyCode::BTN_LEFT, true),
                (KeyCode::BTN_LEFT, false),
                (KeyCode::KEY_LEFTSHIFT, false),
                (KeyCode::KEY_SPACE, false),
            ],
        );
        assert_eq!(
            transitions(&out),
            [
                (KeyCode::KEY_LEFTSHIFT, true),
                (KeyCode::BTN_LEFT, true),
                (KeyCode::BTN_LEFT, false),
                (KeyCode::KEY_LEFTSHIFT, false),
            ],
            "{mode}"
        );
    }
}

#[test]
fn rule_mouse_button_is_buffered_by_permissive_decision() {
    let cfg: MapperConfig = serde_json::from_value(serde_json::json!({
        "rules": [
            {"key": "Space", "layerId": "nav"},
            {"key": "MouseBack", "tapAction": "Escape", "holdAction": null}
        ],
        "layerKeymaps": {"nav": {"keys": {"KeyJ": "ArrowLeft"}}}
    }))
    .unwrap();
    let mut engine = Engine::new(&cfg);
    // Space released first: a tap, then the button's own tap.
    let out = run(
        &mut engine,
        &[
            (KeyCode::KEY_SPACE, true),
            (KeyCode::BTN_SIDE, true),
            (KeyCode::KEY_SPACE, false),
            (KeyCode::BTN_SIDE, false),
        ],
    );
    let taps: Vec<_> = out
        .iter()
        .filter_map(|o| match o {
            EngineOutput::Stroke { ks, .. } => Some(ks.key),
            _ => None,
        })
        .collect();
    assert_eq!(taps, [KeyCode::KEY_SPACE, KeyCode::KEY_ESC]);
    assert!(engine.layers.active.is_empty());
}

#[test]
fn wheel_commits_pending_modifier_hold_and_suppresses_its_tap() {
    for mode in ["permissiveHold", "holdOnOtherKeyPress"] {
        let cfg: MapperConfig = serde_json::from_value(serde_json::json!({
            "settings": {"tapDecision": mode},
            "rules": [{
                "key": "CapsLock",
                "tapAction": "Escape",
                "holdAction": "ControlLeft",
                "holdTimeoutMs": 200
            }]
        }))
        .unwrap();
        let mut engine = Engine::new(&cfg);
        let now = Instant::now();
        let mut out = Vec::new();
        engine.handle_key_event(KeyCode::KEY_CAPSLOCK, true, now, &mut out);
        assert!(out.is_empty(), "{mode}");
        // Ctrl+wheel well before the hold timeout: Ctrl must already be down.
        engine.handle_scroll(now + Duration::from_millis(30), &mut out);
        assert_eq!(transitions(&out), [(KeyCode::KEY_LEFTCTRL, true)], "{mode}");
        engine.handle_key_event(
            KeyCode::KEY_CAPSLOCK,
            false,
            now + Duration::from_millis(60),
            &mut out,
        );
        // The release ends the hold; no Escape follows the zoom.
        assert_eq!(
            transitions(&out),
            [(KeyCode::KEY_LEFTCTRL, true), (KeyCode::KEY_LEFTCTRL, false)],
            "{mode}"
        );
        assert!(
            !out.iter().any(|o| matches!(o, EngineOutput::Stroke { .. })),
            "{mode}"
        );
    }
}

#[test]
fn wheel_commits_modifier_waiting_for_a_keyboard_combo() {
    let cfg = serde_json::from_value(serde_json::json!({
        "rules": [
            {"key": "KeyF", "tapAction": "Escape", "holdAction": "ControlLeft"},
            {"key": "KeyF+KeyJ", "tapAction": "KeyX"}
        ]
    }))
    .unwrap();
    let mut engine = Engine::new(&cfg);
    let now = Instant::now();
    let mut out = Vec::new();
    engine.handle_key_event(KeyCode::KEY_F, true, now, &mut out);
    assert!(out.is_empty());
    engine.handle_scroll(now + Duration::from_millis(3), &mut out);
    assert_eq!(transitions(&out), [(KeyCode::KEY_LEFTCTRL, true)]);
    engine.handle_key_event(KeyCode::KEY_F, false, now + Duration::from_millis(6), &mut out);
    assert_eq!(
        transitions(&out),
        [(KeyCode::KEY_LEFTCTRL, true), (KeyCode::KEY_LEFTCTRL, false)]
    );
    assert!(!out.iter().any(|out| matches!(out, EngineOutput::Stroke { .. })));
}

#[test]
fn wheel_decides_a_layer_key_as_held() {
    let mut engine = Engine::new(&config_with_rule(serde_json::json!({
        "key": "KeyF", "layerId": "nav", "holdTimeoutMs": 200
    })));
    let now = Instant::now();
    let mut out = Vec::new();
    engine.handle_key_event(KeyCode::KEY_F, true, now, &mut out);
    engine.handle_scroll(now + Duration::from_millis(30), &mut out);
    assert_eq!(engine.layers.active, vec!["nav"]);
    assert!(engine.held_layer_state().used);
    engine.handle_key_event(KeyCode::KEY_F, false, now + Duration::from_millis(60), &mut out);
    // Released inside the hold timeout, yet no "f" follows the scroll.
    assert!(out.is_empty());
}

#[test]
fn passed_through_click_is_released_by_a_dialog_and_not_under_a_mapped_click() {
    let cfg: MapperConfig = serde_json::from_value(serde_json::json!({
        "rules": [{"key": "CapsLock", "layerId": "m"}],
        "layerKeymaps": {"m": {"keys": {"KeyJ": "MouseLeft"}}}
    }))
    .unwrap();
    let mut engine = Engine::new(&cfg);
    // Physical drag; a system dialog suspends input in the middle of it.
    let mut out = run(&mut engine, &[(KeyCode::BTN_LEFT, true)]);
    engine.suspend_input(&mut out);
    assert_eq!(
        transitions(&out),
        [(KeyCode::BTN_LEFT, true), (KeyCode::BTN_LEFT, false)]
    );

    // Both release orders must hold the button until its last owner releases.
    for releases in [
        [KeyCode::KEY_J, KeyCode::BTN_LEFT],
        [KeyCode::BTN_LEFT, KeyCode::KEY_J],
    ] {
        let mut engine = Engine::new(&cfg);
        let now = Instant::now();
        let presses = [KeyCode::KEY_CAPSLOCK, KeyCode::BTN_LEFT, KeyCode::KEY_J];
        let mut out = Vec::new();
        for (index, key) in presses.into_iter().enumerate() {
            engine.handle_key_event(key, true, now + Duration::from_millis(index as u64 * 10), &mut out);
        }
        let left = |out: &[EngineOutput]| {
            transitions(out).into_iter().filter(|(key, _)| *key == KeyCode::BTN_LEFT)
                .map(|(_, down)| down).collect::<Vec<_>>()
        };
        assert_eq!(left(&out), [true, true]);
        out.clear();
        engine.handle_key_event(releases[0], false, now + Duration::from_millis(30), &mut out);
        assert!(left(&out).is_empty(), "{releases:?}");
        engine.handle_key_event(releases[1], false, now + Duration::from_millis(40), &mut out);
        assert_eq!(left(&out), [false], "{releases:?}");
    }
}
