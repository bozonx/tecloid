//! Integration: saved config and keymap files → `ConfigDocument` → runtime
//! config → `Engine` → emitted outputs. Real parsing, validation and keymap
//! activation; key events and time are synthetic and no evdev/uinput is used,
//! so the end of the chain is `EngineOutput`, not device events (see `mapper_e2e`).
#![cfg(any(target_os = "linux", target_os = "windows"))]

use std::time::{Duration, Instant};
use tecloid_core::{
    StoragePaths,
    config::auto_switch::AutoSwitchContext,
    config_document::ConfigDocument,
    mapper::{
        engine::{Engine, EngineOutput},
        key_code::KeyCode,
    },
};

const KEYMAP: &str = r#"{
  "version": 1,
  "layers": [{ "id": "nav", "keys": { "KeyH": "ArrowLeft", "KeyJ": "macro:copyLine" } }],
  "rules": [
    { "key": "CapsLock", "tap": "Escape", "hold": { "layer": "nav", "timeoutMs": 200 } },
    { "key": "KeyQ", "tap": "Ctrl+KeyZ", "when": { "keyboardLayouts": ["us"] } },
    { "key": "KeyW", "enabled": false, "tap": "KeyX" }
  ],
  "macros": [{ "id": "copyLine", "name": "Copy line", "steps": ["Home", "Shift+End", "Ctrl+KeyC"] }]
}"#;

fn document(config: &str) -> (tempfile::TempDir, ConfigDocument) {
    let directory = tempfile::tempdir().unwrap();
    let paths = StoragePaths::new(
        directory.path().join("settings"),
        directory.path().join("data"),
    );
    paths.save_user_keymap("Main", KEYMAP, true).unwrap();
    paths.save_config(config).unwrap();
    let document = ConfigDocument::load(paths).unwrap();
    (directory, document)
}

const MANUAL: &str = r#"{"version":1,"settings":{"keymaps":{"manualKeymap":"user:Main"}}}"#;

fn manual_engine() -> (tempfile::TempDir, Engine) {
    engine_for(MANUAL)
}

fn engine_for(config: &str) -> (tempfile::TempDir, Engine) {
    let (directory, document) = document(config);
    let runtime = document
        .runtime_config(&AutoSwitchContext::default())
        .unwrap();
    assert_eq!(runtime.keymap_id.as_deref(), Some("user:Main"));
    (directory, Engine::new(&runtime.mapper))
}

/// Feed `events` (key, down, ms since start), then run timers until idle.
fn run(engine: &mut Engine, events: &[(KeyCode, bool, u64)]) -> Vec<EngineOutput> {
    let start = Instant::now();
    let mut out = Vec::new();
    let mut now = start;
    for &(key, down, at) in events {
        let when = start + Duration::from_millis(at);
        while let Some(wait) = engine.next_deadline(now) {
            if now + wait > when {
                break;
            }
            now += wait;
            engine.tick(now, &mut out);
        }
        now = when;
        engine.handle_key_event(key, down, now, &mut out);
    }
    for _ in 0..100 {
        let Some(wait) = engine.next_deadline(now) else {
            break;
        };
        now += wait;
        engine.tick(now, &mut out);
    }
    out
}

/// Keys pressed by strokes and raw presses, in order (macros press modifiers raw).
fn pressed(out: &[EngineOutput]) -> Vec<KeyCode> {
    out.iter()
        .filter_map(|output| match output {
            EngineOutput::Stroke { ks, .. } | EngineOutput::ChordPress { ks, .. } => Some(ks.key),
            EngineOutput::KeyRaw { key, down: true } => Some(*key),
            _ => None,
        })
        .collect()
}

#[test]
fn tap_fires_the_configured_action() {
    let (_dir, mut engine) = manual_engine();
    let out = run(
        &mut engine,
        &[
            (KeyCode::KEY_CAPSLOCK, true, 0),
            (KeyCode::KEY_CAPSLOCK, false, 50),
        ],
    );
    assert_eq!(pressed(&out), [KeyCode::KEY_ESC]);
}

#[test]
fn hold_activates_the_layer_and_its_keys() {
    let (_dir, mut engine) = manual_engine();
    let out = run(
        &mut engine,
        &[
            (KeyCode::KEY_CAPSLOCK, true, 0),
            (KeyCode::KEY_H, true, 300),
            (KeyCode::KEY_H, false, 320),
            (KeyCode::KEY_CAPSLOCK, false, 400),
        ],
    );
    assert_eq!(pressed(&out), [KeyCode::KEY_LEFT]);
    assert_eq!(engine.top_layer(), None);
}

#[test]
fn layer_key_runs_the_macro_steps_in_order() {
    let press_j_in_layer = [
        (KeyCode::KEY_CAPSLOCK, true, 0),
        (KeyCode::KEY_J, true, 300),
        (KeyCode::KEY_J, false, 320),
        (KeyCode::KEY_CAPSLOCK, false, 2000),
    ];
    // User macros are an in-development feature: off by default.
    let (_dir, mut engine) = manual_engine();
    assert_eq!(
        pressed(&run(&mut engine, &press_j_in_layer)),
        [KeyCode::KEY_J]
    );

    let (_dir, mut engine) = engine_for(
        r#"{"version":1,"settings":{"experimental":true,"keymaps":{"manualKeymap":"user:Main"}}}"#,
    );
    let out = run(&mut engine, &press_j_in_layer);
    assert_eq!(
        pressed(&out),
        [
            KeyCode::KEY_HOME,
            KeyCode::KEY_LEFTSHIFT,
            KeyCode::KEY_END,
            KeyCode::KEY_LEFTCTRL,
            KeyCode::KEY_C
        ]
    );
}

#[test]
fn disabled_rules_pass_the_key_through() {
    let (_dir, mut engine) = manual_engine();
    let out = run(
        &mut engine,
        &[(KeyCode::KEY_W, true, 0), (KeyCode::KEY_W, false, 20)],
    );
    assert_eq!(pressed(&out), [KeyCode::KEY_W]);
}

#[test]
fn rule_conditions_follow_the_system_context() {
    let (_dir, mut engine) = manual_engine();
    let tap = [(KeyCode::KEY_Q, true, 0), (KeyCode::KEY_Q, false, 20)];
    engine.set_context_source(Box::new(|| AutoSwitchContext {
        system_layout: Some("ru".into()),
        ..Default::default()
    }));
    assert_eq!(pressed(&run(&mut engine, &tap)), [KeyCode::KEY_Q]);
    engine.set_context_source(Box::new(|| AutoSwitchContext {
        system_layout: Some("us".into()),
        ..Default::default()
    }));
    assert_eq!(pressed(&run(&mut engine, &tap)), [KeyCode::KEY_Z]);
}

#[test]
fn auto_mode_without_a_match_passes_keys_through() {
    let (_dir, document) = document(r#"{"version":1,"settings":{"keymaps":{"mode":"auto"}}}"#);
    let runtime = document
        .runtime_config(&AutoSwitchContext::default())
        .unwrap();
    assert_eq!(runtime.keymap_id, None);
    let mut engine = Engine::new(&runtime.mapper);
    let out = run(
        &mut engine,
        &[
            (KeyCode::KEY_CAPSLOCK, true, 0),
            (KeyCode::KEY_CAPSLOCK, false, 50),
        ],
    );
    assert_eq!(pressed(&out), [KeyCode::KEY_CAPSLOCK]);
}

#[test]
fn auto_switch_selects_keymap_by_active_window_context() {
    let directory = tempfile::tempdir().unwrap();
    let paths = StoragePaths::new(
        directory.path().join("settings"),
        directory.path().join("data"),
    );
    paths.save_user_keymap("Main", KEYMAP, true).unwrap();
    paths
        .save_user_keymap(
            "Browser",
            r#"{"version":1,"rules":[{"key":"CapsLock","tap":"F1"}]}"#,
            true,
        )
        .unwrap();
    paths
        .save_config(
            r#"{
              "version": 1,
              "settings": {
                "experimental": true,
                "keymaps": {
                  "mode": "auto",
                  "auto": {
                    "fallback": "user:Main",
                    "rules": [
                      {
                        "keymap": "user:Browser",
                        "when": { "windows": ["firefox"] }
                      }
                    ]
                  }
                }
              }
            }"#,
        )
        .unwrap();

    let document = ConfigDocument::load(paths).unwrap();
    let tap_caps = [
        (KeyCode::KEY_CAPSLOCK, true, 0),
        (KeyCode::KEY_CAPSLOCK, false, 50),
    ];

    let default_runtime = document
        .runtime_config(&AutoSwitchContext::default())
        .unwrap();
    assert_eq!(default_runtime.keymap_id.as_deref(), Some("user:Main"));
    let mut engine = Engine::new(&default_runtime.mapper);
    assert_eq!(pressed(&run(&mut engine, &tap_caps)), [KeyCode::KEY_ESC]);

    let browser_ctx = AutoSwitchContext {
        window: Some(tecloid_core::runtime_state::ActiveWindow {
            app_id: "firefox".into(),
            ..Default::default()
        }),
        ..Default::default()
    };
    let browser_runtime = document.runtime_config(&browser_ctx).unwrap();
    assert_eq!(browser_runtime.keymap_id.as_deref(), Some("user:Browser"));
    let mut browser_engine = Engine::new(&browser_runtime.mapper);
    assert_eq!(
        pressed(&run(&mut browser_engine, &tap_caps)),
        [KeyCode::KEY_F1]
    );
    assert_eq!(browser_engine.top_layer(), None);
}

#[test]
fn corrupt_config_is_not_overwritten_and_recovers_after_repair() {
    let directory = tempfile::tempdir().unwrap();
    let paths = StoragePaths::new(
        directory.path().join("settings"),
        directory.path().join("data"),
    );
    paths.save_user_keymap("Main", KEYMAP, true).unwrap();
    paths.save_config("{broken").unwrap();

    assert!(ConfigDocument::load(paths.clone()).is_err());
    assert_eq!(paths.load_config().unwrap(), "{broken");

    // Repairing the file on disk lets a fresh load succeed and drive the engine.
    paths.save_config(MANUAL).unwrap();
    let document = ConfigDocument::load(paths).unwrap();
    let runtime = document
        .runtime_config(&AutoSwitchContext::default())
        .unwrap();
    assert_eq!(runtime.keymap_id.as_deref(), Some("user:Main"));
    let mut engine = Engine::new(&runtime.mapper);
    let out = run(
        &mut engine,
        &[
            (KeyCode::KEY_CAPSLOCK, true, 0),
            (KeyCode::KEY_CAPSLOCK, false, 50),
        ],
    );
    assert_eq!(pressed(&out), [KeyCode::KEY_ESC]);
}

#[test]
fn corrupt_active_keymap_is_preserved_and_recovers_after_repair() {
    let directory = tempfile::tempdir().unwrap();
    let paths = StoragePaths::new(
        directory.path().join("settings"),
        directory.path().join("data"),
    );
    paths.save_config(MANUAL).unwrap();
    paths.save_user_keymap("Main", "{broken", true).unwrap();

    // Valid config.json with a corrupt active keymap must not overwrite the keymap file.
    let document = ConfigDocument::load(paths.clone()).unwrap();
    assert!(
        document
            .runtime_config(&AutoSwitchContext::default())
            .is_err()
    );
    assert_eq!(paths.load_user_keymap("Main").unwrap(), "{broken");

    // Repairing the keymap file lets a fresh load activate it and drive the engine.
    paths.save_user_keymap("Main", KEYMAP, true).unwrap();
    let repaired = ConfigDocument::load(paths).unwrap();
    let runtime = repaired
        .runtime_config(&AutoSwitchContext::default())
        .unwrap();
    assert_eq!(runtime.keymap_id.as_deref(), Some("user:Main"));
    let mut engine = Engine::new(&runtime.mapper);
    let out = run(
        &mut engine,
        &[
            (KeyCode::KEY_CAPSLOCK, true, 0),
            (KeyCode::KEY_CAPSLOCK, false, 50),
        ],
    );
    assert_eq!(pressed(&out), [KeyCode::KEY_ESC]);
}
