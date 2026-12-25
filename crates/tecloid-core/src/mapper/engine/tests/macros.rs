use super::*;

#[test]
fn text_actions_preserve_whitespace_in_remote_rules_and_macros() {
    for text in [" ", "   ", "  a  b  ", "one\ntwo\n", "\t\n", "Привет 👋 "] {
        let action = format!("text:{text}");
        let cfg = config_with_rule(serde_json::json!({
            "key": "KeyA", "tapAction": action,
        }));
        let mut engine = Engine::new(&cfg);
        let mut out = Vec::new();
        engine.execute_remote(&action, &mut out);
        assert!(matches!(out.as_slice(), [EngineOutput::Literal(value)] if value == text));
        out.clear();
        let now = Instant::now();
        engine.handle_key_event(KeyCode::KEY_A, true, now, &mut out);
        engine.handle_key_event(
            KeyCode::KEY_A,
            false,
            now + Duration::from_millis(1),
            &mut out,
        );
        engine.tick(now + Duration::from_secs(1), &mut out);
        assert!(
            out.iter()
                .any(|event| matches!(event, EngineOutput::Literal(value) if value == text))
        );

        let mut cfg = empty_cfg();
        cfg.macros.push(Macro {
            id: "text".into(),
            steps: vec![MacroStep { action }],
            step_pause_ms: Some(0),
            modifier_delay_ms: Some(0),
        });
        let mut engine = Engine::new(&cfg);
        out.clear();
        engine.execute_remote("macro:text", &mut out);
        engine.tick(Instant::now(), &mut out);
        assert!(matches!(out.as_slice(), [EngineOutput::RunMacroText(value, _)] if value == text));
    }
}

#[test]
fn macro_waits_for_text_completion_before_next_step_and_pause() {
    for pause in [false, true] {
        let mut cfg = empty_cfg();
        let mut steps = vec![MacroStep {
            action: "text:hello\n ".into(),
        }];
        if pause {
            steps.push(MacroStep {
                action: "pause:100".into(),
            });
        }
        steps.push(MacroStep {
            action: "Enter".into(),
        });
        cfg.macros.push(Macro {
            id: "text".into(),
            steps,
            step_pause_ms: Some(10),
            modifier_delay_ms: Some(0),
        });
        let mut engine = Engine::new(&cfg);
        let mut out = Vec::new();
        engine.execute_remote("macro:text", &mut out);
        let now = Instant::now();
        engine.tick(now, &mut out);
        let job = match out.as_slice() {
            [EngineOutput::RunMacroText(_, job)] => job.clone(),
            _ => panic!("expected a macro text request"),
        };
        out.clear();
        let completed = now + Duration::from_secs(5);
        engine.tick(completed, &mut out);
        assert!(out.is_empty());
        // Completion is polled independently of unrelated text requests.
        assert!(
            engine
                .next_deadline(completed)
                .is_some_and(|wait| wait <= Duration::from_millis(5))
        );
        job.complete(false);
        engine.set_text_pending(false, completed);
        engine.tick(completed, &mut out);
        assert!(out.is_empty());
        engine.tick(completed + Duration::from_millis(9), &mut out);
        assert!(out.is_empty());
        engine.tick(
            completed + Duration::from_millis(if pause { 110 } else { 10 }),
            &mut out,
        );
        assert!(out.iter().any(|event| matches!(
            event,
            EngineOutput::KeyRaw {
                key: KeyCode::KEY_ENTER,
                down: true
            }
        )));
    }
}

#[test]
fn pending_text_does_not_keep_macro_modifiers_pressed() {
    let mut cfg = empty_cfg();
    cfg.macros.push(Macro {
        id: "copy".into(),
        steps: vec![
            MacroStep {
                action: "Ctrl+KeyC".into(),
            },
            MacroStep {
                action: "Enter".into(),
            },
        ],
        step_pause_ms: Some(10),
        modifier_delay_ms: Some(10),
    });
    let mut engine = Engine::new(&cfg);
    let mut out = Vec::new();
    engine.execute_remote("macro:copy", &mut out);
    let now = Instant::now();
    engine.tick(now, &mut out);
    assert!(matches!(
        out.as_slice(),
        [EngineOutput::KeyRaw {
            key: KeyCode::KEY_LEFTCTRL,
            down: true
        }]
    ));
    out.clear();
    engine.set_text_pending(true, now);
    engine.tick(now + Duration::from_millis(10), &mut out);
    assert!(matches!(
        out.as_slice(),
        [
            EngineOutput::KeyRaw {
                key: KeyCode::KEY_C,
                down: true
            },
            EngineOutput::KeyRaw {
                key: KeyCode::KEY_C,
                down: false
            },
            EngineOutput::ClipboardWriteSent { copy: true },
        ]
    ));
    out.clear();
    engine.tick(now + Duration::from_millis(20), &mut out);
    assert!(matches!(
        out.as_slice(),
        [EngineOutput::KeyRaw {
            key: KeyCode::KEY_LEFTCTRL,
            down: false
        }]
    ));
    out.clear();
    engine.tick(now + Duration::from_secs(1), &mut out);
    assert!(out.is_empty());
}

#[test]
fn unrelated_text_does_not_reset_an_existing_macro_pause() {
    let mut cfg = empty_cfg();
    cfg.macros.push(Macro {
        id: "pause".into(),
        steps: vec![
            MacroStep {
                action: "pause:100".into(),
            },
            MacroStep {
                action: "Enter".into(),
            },
        ],
        step_pause_ms: Some(10),
        modifier_delay_ms: Some(0),
    });
    let mut engine = Engine::new(&cfg);
    let mut out = Vec::new();
    engine.execute_remote("macro:pause", &mut out);
    let now = Instant::now();
    engine.tick(now, &mut out);
    engine.set_text_pending(true, now + Duration::from_millis(20));
    engine.set_text_pending(false, now + Duration::from_millis(30));
    engine.tick(now + Duration::from_millis(99), &mut out);
    assert!(out.is_empty());
    engine.tick(now + Duration::from_millis(100), &mut out);
    assert!(out.iter().any(|event| matches!(
        event,
        EngineOutput::KeyRaw {
            key: KeyCode::KEY_ENTER,
            down: true
        }
    )));
}

#[test]
fn remote_execute_macro_uses_current_macro_table() {
    let mut cfg = empty_cfg();
    cfg.macros.push(Macro {
        id: "hello".into(),
        steps: vec![MacroStep {
            action: "KeyH".into(),
        }],
        step_pause_ms: None,
        modifier_delay_ms: None,
    });
    let mut engine = Engine::new(&cfg);
    let mut out = Vec::new();

    engine.execute_remote("macro:hello", &mut out);
    assert!(out.is_empty());

    engine.tick(Instant::now() + Duration::from_millis(1), &mut out);
    assert!(matches!(
        out.as_slice(),
        [
            EngineOutput::KeyRaw {
                key: KeyCode::KEY_H,
                down: true
            },
            EngineOutput::KeyRaw {
                key: KeyCode::KEY_H,
                down: false
            },
        ]
    ));
}

#[test]
fn macro_pause_step_delays_following_steps() {
    let mut cfg = empty_cfg();
    cfg.macros.push(Macro {
        id: "hello".into(),
        steps: vec![
            MacroStep {
                action: "KeyH".into(),
            },
            MacroStep {
                action: "pause:100".into(),
            },
            MacroStep {
                action: "KeyI".into(),
            },
        ],
        step_pause_ms: Some(1),
        modifier_delay_ms: None,
    });
    let mut engine = Engine::new(&cfg);
    let mut out = Vec::new();
    engine.execute_remote("macro:hello", &mut out);
    let now = Instant::now();
    engine.tick(now + Duration::from_millis(1), &mut out);
    assert!(matches!(
        out.as_slice(),
        [
            EngineOutput::KeyRaw {
                key: KeyCode::KEY_H,
                down: true
            },
            EngineOutput::KeyRaw {
                key: KeyCode::KEY_H,
                down: false
            },
        ]
    ));

    out.clear();
    engine.tick(now + Duration::from_millis(1), &mut out);
    assert!(out.is_empty());
    engine.tick(now + Duration::from_millis(100), &mut out);
    assert!(out.is_empty());
    engine.tick(now + Duration::from_millis(101), &mut out);
    assert!(matches!(
        out.as_slice(),
        [
            EngineOutput::KeyRaw {
                key: KeyCode::KEY_I,
                down: true
            },
            EngineOutput::KeyRaw {
                key: KeyCode::KEY_I,
                down: false
            },
        ]
    ));
}

#[test]
fn disabled_commands_reject_the_whole_macro_before_emitting_keys() {
    let mut cfg = empty_cfg();
    cfg.commands.push(Command {
        id: "blocked".into(),
        posix_script: "printf hello".into(),
        powershell_script: "printf hello".into(),
        working_directory: None,
    });
    cfg.macros.push(Macro {
        id: "sequence".into(),
        steps: vec![
            MacroStep {
                action: "KeyA".into(),
            },
            MacroStep {
                action: "cmd:blocked".into(),
            },
        ],
        step_pause_ms: None,
        modifier_delay_ms: None,
    });
    let mut engine = Engine::new(&cfg);
    let mut out = Vec::new();
    engine.execute_remote("macro:sequence", &mut out);
    engine.execute_remote("cmd:blocked", &mut out);
    engine.tick(Instant::now() + Duration::from_millis(1), &mut out);
    assert!(
        out.iter()
            .all(|item| !matches!(item, EngineOutput::RunCommand(_)))
    );
    assert!(out.is_empty());
    out.clear();
    engine.execute_remote("cmd:blocked", &mut out);
    assert!(out.is_empty());
    engine.execute_remote("KeyB", &mut out);
    assert!(!out.is_empty());
}

#[test]
fn command_invocations_use_configured_directory_and_timeout() {
    let mut cfg = empty_cfg();
    cfg.commands.push(Command {
        id: "hello".into(),
        posix_script: "pwd".into(),
        powershell_script: "pwd".into(),
        working_directory: Some("~/Documents".into()),
    });
    cfg.settings.commands_enabled = true;
    let mut engine = Engine::new(&cfg);
    let mut out = Vec::new();
    engine.execute_remote("cmd:hello", &mut out);
    assert!(matches!(out.as_slice(), [EngineOutput::RunCommand(cmd)]
        if cmd.working_directory.as_deref() == Some("~/Documents")));
}

#[test]
fn remote_execute_command_uses_current_command_table() {
    let mut cfg = empty_cfg();
    cfg.commands.push(Command {
        id: "play".into(),
        posix_script: "playerctl play-pause".into(),
        powershell_script: "playerctl play-pause".into(),
        working_directory: None,
    });
    cfg.settings.commands_enabled = true;
    let mut engine = Engine::new(&cfg);
    let mut out = Vec::new();

    engine.execute_remote("cmd:play", &mut out);

    let expected = crate::mapper::commands::shell_command(&cfg.commands[0], None).expect("script");
    assert!(matches!(
        out.as_slice(),
        [EngineOutput::RunCommand(cmd)] if cmd.program == expected.program && cmd.args == expected.args
    ));
}

#[test]
fn starting_macro_mid_stroke_queues_it_after_the_stroke() {
    // A macro started while another is between its mod-press and
    // mod-release phases waits: the running stroke completes first.
    let mut cfg = empty_cfg();
    cfg.macros.push(Macro {
        id: "a".into(),
        steps: vec![MacroStep {
            action: "Ctrl+KeyC".into(),
        }],
        step_pause_ms: Some(1),
        modifier_delay_ms: Some(5),
    });
    cfg.macros.push(Macro {
        id: "b".into(),
        steps: vec![MacroStep {
            action: "KeyH".into(),
        }],
        step_pause_ms: Some(1),
        modifier_delay_ms: Some(5),
    });
    let mut engine = Engine::new(&cfg);
    let mut out = Vec::new();
    let now = Instant::now();

    engine.execute_remote("macro:a", &mut out);
    // First tick presses Ctrl and enters the mod-delay phase.
    engine.tick(now + Duration::from_millis(1), &mut out);
    out.clear();

    engine.execute_remote("macro:b", &mut out);
    assert!(out.is_empty());
    for ms in [10, 20, 30] {
        engine.tick(now + Duration::from_millis(ms), &mut out);
    }
    assert_eq!(
        raw_keys(&out),
        [
            (KeyCode::KEY_C, true),
            (KeyCode::KEY_C, false),
            (KeyCode::KEY_LEFTCTRL, false),
            (KeyCode::KEY_H, true),
            (KeyCode::KEY_H, false),
        ]
    );
}

#[test]
fn macro_repeats_inside_a_held_layer_and_queues_at_most_three_runs() {
    let mut engine = Engine::new(&layer_macro_cfg(serde_json::json!([
        {"action": "KeyH"}, {"action": "KeyI"}
    ])));
    let now = Instant::now();
    let at = |ms| now + Duration::from_millis(ms);
    let mut out = Vec::new();
    engine.handle_key_event(KeyCode::KEY_SPACE, true, now, &mut out);
    engine.tick(at(60), &mut out);
    assert_eq!(engine.top_layer(), Some("nav"));

    // Five quick presses: one run, three queued, one dropped.
    for i in 0..5 {
        engine.handle_key_event(KeyCode::KEY_J, true, at(61 + 2 * i), &mut out);
        engine.handle_key_event(KeyCode::KEY_J, false, at(62 + 2 * i), &mut out);
    }
    run_ticks(&mut engine, at(71), at(500), &mut out);
    let presses = raw_keys(&out)
        .into_iter()
        .filter(|(key, down)| *down && [KeyCode::KEY_H, KeyCode::KEY_I].contains(key))
        .map(|(key, _)| key)
        .collect::<Vec<_>>();
    assert_eq!(presses, [KeyCode::KEY_H, KeyCode::KEY_I].repeat(4));
    assert_eq!(engine.top_layer(), Some("nav"));

    // Finished runs leave room: the layer is still held, so it runs again.
    out.clear();
    engine.handle_key_event(KeyCode::KEY_J, true, at(600), &mut out);
    engine.handle_key_event(KeyCode::KEY_J, false, at(601), &mut out);
    run_ticks(&mut engine, at(600), at(700), &mut out);
    assert_eq!(raw_keys(&out).len(), 4);
}

#[test]
fn macro_over_the_time_limit_is_aborted_and_the_queue_continues() {
    let mut engine = Engine::new(&layer_macro_cfg(serde_json::json!([
        {"action": "KeyH"}, {"action": "pause:5000"}, {"action": "KeyI"}
    ])));
    let now = Instant::now();
    let at = |ms| now + Duration::from_millis(ms);
    let mut out = Vec::new();
    engine.handle_key_event(KeyCode::KEY_SPACE, true, now, &mut out);
    engine.tick(at(60), &mut out);
    engine.handle_key_event(KeyCode::KEY_J, true, at(100), &mut out);
    engine.handle_key_event(KeyCode::KEY_J, false, at(101), &mut out);
    engine.handle_key_event(KeyCode::KEY_J, true, at(102), &mut out);
    engine.handle_key_event(KeyCode::KEY_J, false, at(103), &mut out);
    engine.tick(at(100), &mut out);
    engine.tick(at(110), &mut out);
    assert_eq!(
        engine.next_deadline(at(120)),
        Some(Duration::from_millis(980))
    );

    // The first run times out before KeyI; the queued run starts at once.
    engine.tick(at(1100), &mut out);
    engine.tick(at(1100), &mut out);
    assert_eq!(
        raw_keys(&out),
        [
            (KeyCode::KEY_H, true),
            (KeyCode::KEY_H, false),
            (KeyCode::KEY_H, true),
            (KeyCode::KEY_H, false),
        ]
    );
    assert!(engine.runner.active.is_some());
    assert!(engine.runner.queue.is_empty());
}

#[test]
fn shutdown_and_reconfigure_drop_queued_macro_runs() {
    let cfg = layer_macro_cfg(serde_json::json!([{"action": "KeyH"}, {"action": "KeyI"}]));
    for reconfigure in [false, true] {
        let mut engine = Engine::new(&cfg);
        let now = Instant::now();
        let mut out = Vec::new();
        engine.execute_remote("macro:m", &mut out);
        engine.execute_remote("macro:m", &mut out);
        assert_eq!(engine.runner.queue.len(), 1);
        if reconfigure {
            engine.reconfigure(&cfg, &mut out);
        } else {
            engine.shutdown(&mut out);
        }
        assert!(engine.runner.active.is_none());
        assert!(engine.runner.queue.is_empty());
        run_ticks(&mut engine, now, now + Duration::from_millis(100), &mut out);
        assert!(raw_keys(&out).is_empty());
    }
}

#[test]
fn shutdown_releases_mods_of_in_flight_macro() {
    let mut cfg = empty_cfg();
    cfg.macros.push(Macro {
        id: "a".into(),
        steps: vec![MacroStep {
            action: "Ctrl+KeyC".into(),
        }],
        step_pause_ms: Some(1),
        modifier_delay_ms: Some(5),
    });
    let mut engine = Engine::new(&cfg);
    let mut out = Vec::new();
    let now = Instant::now();

    engine.execute_remote("macro:a", &mut out);
    engine.tick(now + Duration::from_millis(1), &mut out);
    out.clear();

    engine.shutdown(&mut out);
    assert!(out.iter().any(|o| matches!(
        o,
        EngineOutput::KeyRaw {
            key: KeyCode::KEY_LEFTCTRL,
            down: false
        }
    )));
    assert!(engine.runner.active.is_none());
}

#[test]
fn next_deadline_includes_macro_wake() {
    let mut cfg = empty_cfg();
    cfg.macros.push(Macro {
        id: "a".into(),
        steps: vec![
            MacroStep {
                action: "KeyH".into(),
            },
            MacroStep {
                action: "KeyI".into(),
            },
        ],
        step_pause_ms: Some(20),
        modifier_delay_ms: None,
    });
    let mut engine = Engine::new(&cfg);
    let mut out = Vec::new();
    let now = Instant::now();

    engine.execute_remote("macro:a", &mut out);
    // First step fires; the next step is scheduled step_pause later —
    // the loop must be able to sleep exactly until then.
    engine.tick(now, &mut out);
    let deadline = engine.next_deadline(now).expect("macro wake deadline");
    assert!(deadline <= Duration::from_millis(20));
}

#[test]
fn empty_macro_does_not_crash() {
    let mut cfg = empty_cfg();
    cfg.macros.push(Macro {
        id: "empty".into(),
        steps: vec![],
        step_pause_ms: None,
        modifier_delay_ms: None,
    });
    cfg.rules.push(Rule {
        enabled: true,
        condition_game_mode: None,
        condition_keyboard_layouts: None,
        condition_window_patterns: None,
        condition_excluded_window_patterns: None,
        key: "KeyQ".into(),
        layer_id: String::new(),
        tap_action: ActionSpec::Action("macro:empty".into()),
        hold_behavior: None,
        long_hold_action: String::new(),
        long_hold_timeout_ms: None,
        hold_action: ActionSpec::Swallow,
        hold_timeout_ms: None,
        retro_tap: false,
        tap_decision: None,
        double_tap_action: String::new(),
        double_tap_timeout_ms: None,
    });
    let mut engine = Engine::new(&cfg);
    let mut out = Vec::new();
    let now = Instant::now();

    engine.handle_key_event(KeyCode::KEY_Q, true, now, &mut out);
    // Empty macro resolves to nothing → fast path Swallow+Swallow, no crash
    assert!(engine.runner.active.is_none());
}

#[test]
fn failed_text_aborts_macro_before_enter() {
    let mut cfg = empty_cfg();
    cfg.macros.push(Macro {
        id: "text".into(),
        steps: vec![
            MacroStep {
                action: "text:hello".into(),
            },
            MacroStep {
                action: "Enter".into(),
            },
        ],
        step_pause_ms: Some(0),
        modifier_delay_ms: Some(0),
    });
    let mut engine = Engine::new(&cfg);
    let mut out = Vec::new();
    engine.execute_remote("macro:text", &mut out);
    let now = Instant::now();
    engine.tick(now, &mut out);
    let job = match out.as_slice() {
            [EngineOutput::RunMacroText(_, job)] => job.clone(),
            _ => panic!("expected a macro text request"),
        };
    out.clear();
    job.complete(true);
    engine.set_text_pending(false, now);
    engine.tick(now + Duration::from_secs(1), &mut out);
    assert!(out.is_empty());
}

#[test]
fn macro_and_physical_modifier_ownership_survives_either_release_order() {
    for physical_first in [false, true] {
        let cfg: MapperConfig = serde_json::from_value(serde_json::json!({"macros": [
            {"id": "m", "steps": [{"action": "Ctrl+KeyC"}], "modifierDelayMs": 20}
        ]}))
        .unwrap();
        let mut engine = Engine::new(&cfg);
        let mut out = Vec::new();
        let now = Instant::now();
        if physical_first {
            engine.handle_key_event(KeyCode::KEY_LEFTCTRL, true, now, &mut out);
        }
        engine.execute_remote("macro:m", &mut out);
        let now = Instant::now();
        engine.tick(now, &mut out);
        if physical_first {
            engine.handle_key_event(
                KeyCode::KEY_LEFTCTRL,
                false,
                now + Duration::from_millis(1),
                &mut out,
            );
            assert!(!out.iter().any(|o| matches!(
                o,
                EngineOutput::KeyRaw {
                    key: KeyCode::KEY_LEFTCTRL,
                    down: false
                }
            )));
        } else {
            engine.handle_key_event(
                KeyCode::KEY_LEFTCTRL,
                true,
                now + Duration::from_millis(1),
                &mut out,
            );
        }
        engine.tick(now + Duration::from_millis(25), &mut out);
        out.clear();
        engine.tick(now + Duration::from_millis(50), &mut out);
        assert_eq!(
            out.iter().any(|o| matches!(
                o,
                EngineOutput::KeyRaw {
                    key: KeyCode::KEY_LEFTCTRL,
                    down: false
                }
            )),
            physical_first
        );
        if !physical_first {
            engine.handle_key_event(
                KeyCode::KEY_LEFTCTRL,
                false,
                now + Duration::from_millis(60),
                &mut out,
            );
            assert!(matches!(
                out.last(),
                Some(EngineOutput::KeyRaw {
                    key: KeyCode::KEY_LEFTCTRL,
                    down: false
                })
            ));
        }
    }
}

#[test]
fn unchecked_exponential_macro_expansion_is_bounded() {
    let mut cfg = MapperConfig::default();
    for n in 0..11 {
        cfg.macros.push(Macro {
            id: format!("m{n}"),
            steps: (0..10)
                .map(|_| MacroStep {
                    action: if n == 0 {
                        "KeyA".into()
                    } else {
                        format!("macro:m{}", n - 1)
                    },
                })
                .collect(),
            step_pause_ms: None,
            modifier_delay_ms: None,
        });
    }
    assert!(
        crate::mapper::validation::validate_config(&cfg)
            .unwrap_err()
            .contains("expansion exceeds")
    );
    let engine = Engine::new(&cfg);
    assert!(engine.keymap.macros.values().all(|m| m.steps.len() <= 1000));
}

#[test]
fn cancelling_a_macro_keeps_a_new_physical_modifier_owner() {
    let cfg: MapperConfig = serde_json::from_value(serde_json::json!({"macros": [
        {"id": "m", "steps": [{"action": "Ctrl+KeyC"}], "modifierDelayMs": 20}
    ]}))
    .unwrap();
    let mut engine = Engine::new(&cfg);
    let mut out = Vec::new();
    engine.execute_remote("macro:m", &mut out);
    let now = Instant::now();
    engine.tick(now, &mut out);
    engine.handle_key_event(KeyCode::KEY_LEFTCTRL, true, now, &mut out);
    out.clear();
    engine.reconfigure(&MapperConfig::default(), &mut out);
    assert!(out.is_empty());
    engine.handle_key_event(KeyCode::KEY_LEFTCTRL, false, now, &mut out);
    assert!(matches!(
        out.as_slice(),
        [EngineOutput::KeyRaw {
            key: KeyCode::KEY_LEFTCTRL,
            down: false
        }]
    ));
}

#[test]
fn disabling_commands_revokes_a_pending_tap_without_releasing_other_keys() {
    let cfg: MapperConfig = serde_json::from_value(serde_json::json!({
        "settings": {"commandsEnabled": true},
        "commands": [{"id": "test", "posixScript": "true"}],
        "rules": [{"key": "KeyA", "tapAction": "cmd:test"}]
    }))
    .unwrap();
    let mut engine = Engine::new(&cfg);
    let now = Instant::now();
    let mut out = Vec::new();
    engine.handle_key_event(KeyCode::KEY_A, true, now, &mut out);
    engine.reconfigure(&MapperConfig::default(), &mut out);
    engine.handle_key_event(
        KeyCode::KEY_A,
        false,
        now + Duration::from_millis(10),
        &mut out,
    );
    assert!(out.is_empty());
}

#[test]
fn layer_key_bound_to_an_empty_macro_swallows_the_key() {
    let cfg: MapperConfig = serde_json::from_value(serde_json::json!({
        "macros": [{"id": "empty", "steps": []}],
        "rules": [{"key": "Space", "layerId": "nav", "tapAction": "Space"}],
        "layerKeymaps": {"nav": {"keys": {"KeyQ": "macro:empty", "KeyW": ""}}}
    }))
    .unwrap();
    crate::mapper::validation::validate_config(&cfg).unwrap();
    let mut engine = Engine::new(&cfg);
    let now = Instant::now();
    let mut out = Vec::new();
    engine.handle_key_event(KeyCode::KEY_SPACE, true, now, &mut out);
    engine.tick(now + Duration::from_millis(300), &mut out);
    out.clear();
    let t = now + Duration::from_millis(310);
    engine.handle_key_event(KeyCode::KEY_Q, true, t, &mut out);
    engine.handle_key_event(KeyCode::KEY_Q, false, t, &mut out);
    // Like a tap bound to the same macro: the key does nothing.
    assert!(raw_keys(&out).is_empty());
    // An empty entry still leaves the key to the base keymap.
    engine.handle_key_event(KeyCode::KEY_W, true, t, &mut out);
    assert_eq!(raw_keys(&out), [(KeyCode::KEY_W, true)]);
}

#[test]
fn bindings_to_commands_that_cannot_run_report_instead_of_doing_nothing() {
    let bus = crate::events::test_support::isolated_bus();
    let (record, seen) = std::sync::mpsc::channel();
    let _events = bus
        .subscribe(move |event| {
            if matches!(event, crate::events::CoreEvent::ActionUnavailable(action)
            if action == "cmd:disabledHere" || action == "cmd:")
            {
                record.send(()).unwrap();
            }
        })
        .unwrap();
    let cfg: MapperConfig = serde_json::from_value(serde_json::json!({
        "settings": {"commandsEnabled": false},
        "commands": [{"id": "disabledHere", "posixScript": "true", "powershellScript": "dir"}],
        "rules": [{"key": "KeyQ", "tapAction": "cmd:disabledHere"}]
    }))
    .unwrap();
    let mut engine = Engine::new(&cfg);
    let now = Instant::now();
    let mut out = Vec::new();
    engine.handle_key_event(KeyCode::KEY_Q, true, now, &mut out);
    engine.handle_key_event(KeyCode::KEY_Q, false, now, &mut out);
    assert!(out.is_empty());
    seen.recv_timeout(Duration::from_secs(1)).unwrap();
    engine.execute_remote("cmd:disabledHere", &mut out);
    assert!(out.is_empty());
    seen.recv_timeout(Duration::from_secs(1)).unwrap();

    // A tap still waiting for its decision when commands are switched off
    // reports at release instead of silently doing nothing.
    let enabled: MapperConfig = serde_json::from_value(serde_json::json!({
        "settings": {"commandsEnabled": true},
        "commands": [{"id": "disabledHere", "posixScript": "true", "powershellScript": "dir"}],
        "rules": [{"key": "KeyQ", "tapAction": "cmd:disabledHere"}]
    }))
    .unwrap();
    let mut engine = Engine::new(&enabled);
    engine.handle_key_event(KeyCode::KEY_Q, true, now, &mut out);
    engine.reconfigure(&cfg, &mut out);
    engine.handle_key_event(KeyCode::KEY_Q, false, now, &mut out);
    assert!(out.is_empty());
    seen.recv_timeout(Duration::from_secs(1)).unwrap();
}

#[test]
fn final_pause_delays_completion_and_queued_runs() {
    for actions in [
        serde_json::json!([{"action":"pause:5000"}]),
        serde_json::json!([{"action":"KeyA"},{"action":"pause:5000"}]),
    ] {
        let cfg: MapperConfig = serde_json::from_value(serde_json::json!({
            "macros":[{"id":"m","stepPauseMs":0,"steps":actions}]
        }))
        .unwrap();
        let mut engine = Engine::new(&cfg);
        let mut out = Vec::new();
        engine.execute_remote("macro:m", &mut out);
        engine.execute_remote("macro:m", &mut out);
        let now = Instant::now();
        engine.tick(now, &mut out);
        engine.tick(now, &mut out);
        assert!(engine.macro_running());
        out.clear();
        engine.tick(now + Duration::from_millis(4999), &mut out);
        assert!(out.is_empty());
        assert_eq!(engine.runner.queue.len(), 1);
        engine.tick(now + Duration::from_millis(5000), &mut out);
        assert!(engine.runner.queue.is_empty());
        assert!(engine.macro_running());
    }
}

#[test]
fn nested_macro_uses_its_own_step_and_modifier_delays() {
    let cfg: MapperConfig = serde_json::from_value(serde_json::json!({
        "macros":[
            {"id":"inner","stepPauseMs":100,"modifierDelayMs":30,
             "steps":[{"action":"KeyA"},{"action":"Ctrl+KeyB"}]},
            {"id":"outer","stepPauseMs":0,"modifierDelayMs":0,
             "steps":[{"action":"macro:inner"},{"action":"KeyC"}]}
        ]
    }))
    .unwrap();
    let mut engine = Engine::new(&cfg);
    let mut out = Vec::new();
    engine.execute_remote("macro:outer", &mut out);
    let now = Instant::now();
    engine.tick(now, &mut out);
    out.clear();
    engine.tick(now + Duration::from_millis(99), &mut out);
    assert!(out.is_empty());
    engine.tick(now + Duration::from_millis(100), &mut out);
    assert_eq!(raw_keys(&out), [(KeyCode::KEY_LEFTCTRL, true)]);
    out.clear();
    engine.tick(now + Duration::from_millis(129), &mut out);
    assert!(out.is_empty());
    engine.tick(now + Duration::from_millis(130), &mut out);
    assert_eq!(
        raw_keys(&out),
        [(KeyCode::KEY_B, true), (KeyCode::KEY_B, false)]
    );
    out.clear();
    engine.tick(now + Duration::from_millis(160), &mut out);
    engine.tick(now + Duration::from_millis(160), &mut out);
    assert_eq!(
        raw_keys(&out),
        [
            (KeyCode::KEY_LEFTCTRL, false),
            (KeyCode::KEY_C, true),
            (KeyCode::KEY_C, false)
        ]
    );
}

fn command_macro_cfg() -> MapperConfig {
    serde_json::from_value(serde_json::json!({
        "settings":{"commandsEnabled":true},
        "commands":[{"id":"test","posixScript": "true","powershellScript": "exit 0"}],
        "macros":[{"id":"m","stepPauseMs":20,
            "steps":[{"action":"cmd:test"},{"action":"Enter"}]}]
    }))
    .unwrap()
}

#[test]
fn macro_waits_for_command_success_and_then_starts_the_step_delay() {
    let mut engine = Engine::new(&command_macro_cfg());
    let mut out = Vec::new();
    engine.execute_remote("macro:m", &mut out);
    let now = Instant::now();
    engine.tick(now, &mut out);
    let [EngineOutput::RunMacroCommand(_, job)] = out.as_slice() else {
        panic!("command expected")
    };
    let job = job.clone();
    out.clear();
    engine.tick(now + Duration::from_secs(1), &mut out);
    assert!(out.is_empty());
    job.complete(Ok(()));
    engine.tick(now + Duration::from_secs(1), &mut out);
    engine.tick(now + Duration::from_millis(1019), &mut out);
    assert!(out.is_empty());
    engine.tick(now + Duration::from_millis(1020), &mut out);
    assert_eq!(
        raw_keys(&out),
        [(KeyCode::KEY_ENTER, true), (KeyCode::KEY_ENTER, false)]
    );
}

#[test]
fn command_failure_cancels_following_steps_and_queued_runs() {
    let mut engine = Engine::new(&command_macro_cfg());
    let mut out = Vec::new();
    engine.execute_remote("macro:m", &mut out);
    engine.execute_remote("macro:m", &mut out);
    let now = Instant::now();
    engine.tick(now, &mut out);
    let [EngineOutput::RunMacroCommand(_, job)] = out.as_slice() else {
        panic!("command expected")
    };
    job.complete(Err("command failed".into()));
    out.clear();
    engine.tick(now, &mut out);
    assert!(out.is_empty());
    assert!(!engine.macro_running());
}

#[test]
fn shutdown_and_timeout_revoke_a_command_even_before_output_is_flushed() {
    for timeout in [false, true] {
        let mut cfg = command_macro_cfg();
        cfg.settings.macro_timeout_ms = 1000;
        let mut engine = Engine::new(&cfg);
        let mut out = Vec::new();
        engine.execute_remote("macro:m", &mut out);
        let now = Instant::now();
        engine.tick(now, &mut out);
        let [EngineOutput::RunMacroCommand(_, job)] = out.as_slice() else {
            panic!("command expected")
        };
        let job = job.clone();
        out.clear();
        if timeout {
            engine.tick(now + Duration::from_secs(2), &mut out);
        } else {
            engine.shutdown(&mut out);
        }
        assert!(job.cancelled());
        assert!(out.is_empty());
        assert!(!engine.macro_running());
    }
}

fn text_macro_engine() -> Engine {
    let mut cfg = empty_cfg();
    cfg.settings.macro_timeout_ms = 1000;
    cfg.macros.push(Macro {
        id: "text".into(),
        steps: vec![MacroStep { action: "text:hello".into() }],
        step_pause_ms: Some(0),
        modifier_delay_ms: Some(0),
    });
    cfg.macros.push(Macro {
        id: "next".into(),
        steps: vec![MacroStep { action: "KeyB".into() }],
        step_pause_ms: Some(0),
        modifier_delay_ms: Some(0),
    });
    Engine::new(&cfg)
}

fn take_macro_text(out: &mut Vec<EngineOutput>) -> crate::text_input::MacroText {
    match out.pop() {
        Some(EngineOutput::RunMacroText(_, job)) => job,
        _ => panic!("expected a macro text request"),
    }
}

#[test]
fn final_text_waits_for_its_own_completion_before_starting_queued_run() {
    let mut engine = text_macro_engine();
    let mut out = Vec::new();
    engine.execute_remote("macro:text", &mut out);
    engine.execute_remote("macro:next", &mut out);
    let now = Instant::now();
    engine.tick(now, &mut out);
    let job = take_macro_text(&mut out);
    assert!(engine.macro_running());
    assert_eq!(engine.runner.queue.len(), 1);
    // A global pending flag cannot acknowledge this particular text step.
    engine.set_text_pending(false, now);
    engine.tick(now + Duration::from_millis(500), &mut out);
    assert!(out.is_empty());
    job.complete(false);
    engine.tick(now + Duration::from_millis(500), &mut out);
    engine.tick(now + Duration::from_millis(501), &mut out);
    assert_eq!(raw_keys(&out), [(KeyCode::KEY_B, true), (KeyCode::KEY_B, false)]);
    assert!(!engine.macro_running());
}

#[test]
fn failed_final_text_does_not_abort_the_next_run() {
    let mut engine = text_macro_engine();
    let mut out = Vec::new();
    engine.execute_remote("macro:text", &mut out);
    engine.execute_remote("macro:next", &mut out);
    let now = Instant::now();
    engine.tick(now, &mut out);
    let job = take_macro_text(&mut out);
    job.complete(true);
    engine.tick(now, &mut out);
    assert_eq!(raw_keys(&out), [(KeyCode::KEY_B, true), (KeyCode::KEY_B, false)]);
    assert!(!engine.macro_running());
    // Late completion of an old token cannot change the next request.
    engine.execute_remote("macro:text", &mut out);
    engine.tick(Instant::now(), &mut out);
    let next = take_macro_text(&mut out);
    job.complete(false);
    assert_eq!(next.result(), None);
}

#[test]
fn timeout_shutdown_and_reconfigure_cancel_pending_macro_text() {
    for cancel in ["timeout", "shutdown", "reconfigure"] {
        let mut engine = text_macro_engine();
        let mut out = Vec::new();
        engine.execute_remote("macro:text", &mut out);
        let now = Instant::now();
        engine.tick(now, &mut out);
        let job = take_macro_text(&mut out);
        match cancel {
            "timeout" => engine.tick(now + Duration::from_secs(2), &mut out),
            "shutdown" => engine.shutdown(&mut out),
            _ => engine.reconfigure(&empty_cfg(), &mut out),
        }
        assert!(job.cancelled(), "{cancel} did not revoke text delivery");
        assert!(!engine.macro_running());
    }
}

#[cfg(target_os = "linux")]
#[test]
fn permission_pause_releases_inputs_without_cancelling_the_waiting_text() {
    let mut engine = text_macro_engine();
    let mut out = Vec::new();
    engine.execute_remote("macro:text", &mut out);
    let now = Instant::now();
    engine.tick(now, &mut out);
    let job = take_macro_text(&mut out);
    engine.handle_key_event(KeyCode::KEY_LEFTCTRL, true, now, &mut out);
    out.clear();
    engine.suspend_input(&mut out);
    assert!(!job.cancelled());
    assert!(!engine.physical_down.contains(&KeyCode::KEY_LEFTCTRL));
    assert!(engine.virt.emitted.is_empty());
    let deadline = engine.runner.active.as_ref().unwrap().deadline;
    engine.resume_after_permission(Duration::from_secs(60));
    assert_eq!(engine.runner.active.as_ref().unwrap().deadline, deadline + Duration::from_secs(60));
}
