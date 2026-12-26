//! Callback and debounce regressions run in CI without a desktop or real config.

use slint::{
    ComponentHandle, Model,
    platform::{EventLoopProxy, Platform, WindowAdapter, software_renderer::MinimalSoftwareWindow},
};
use slint_shell::{Document, bind_document, ui::*};
use std::{
    collections::VecDeque,
    rc::Rc,
    sync::{
        Arc, Mutex, OnceLock,
        atomic::{AtomicU64, Ordering},
    },
    time::{Duration, Instant},
};
use tecloid_core::{config::timing, storage::StoragePaths};

type Tasks = Arc<Mutex<VecDeque<Box<dyn FnOnce() + Send>>>>;
struct TestPlatform(Arc<AtomicU64>, Tasks);
struct Proxy(Tasks);
impl EventLoopProxy for Proxy {
    fn quit_event_loop(&self) -> Result<(), slint::EventLoopError> {
        Ok(())
    }
    fn invoke_from_event_loop(
        &self,
        event: Box<dyn FnOnce() + Send>,
    ) -> Result<(), slint::EventLoopError> {
        self.0.lock().unwrap().push_back(event);
        Ok(())
    }
}
fn drain(tasks: &Tasks) {
    loop {
        let task = tasks.lock().unwrap().pop_front();
        let Some(task) = task else { break };
        task();
    }
}
fn wait(tasks: &Tasks, ready: impl Fn() -> bool) {
    let deadline = Instant::now() + Duration::from_secs(5);
    loop {
        drain(tasks);
        slint::platform::update_timers_and_animations();
        if ready() {
            return;
        }
        assert!(Instant::now() < deadline, "background request timed out");
        std::thread::sleep(Duration::from_millis(5));
    }
}

impl Platform for TestPlatform {
    fn create_window_adapter(&self) -> Result<Rc<dyn WindowAdapter>, slint::PlatformError> {
        Ok(MinimalSoftwareWindow::new(Default::default()))
    }

    fn new_event_loop_proxy(&self) -> Option<Box<dyn EventLoopProxy>> {
        Some(Box::new(Proxy(self.1.clone())))
    }
    fn duration_since_start(&self) -> Duration {
        Duration::from_millis(self.0.load(Ordering::Relaxed))
    }
}

struct Harness {
    clock_ms: Arc<AtomicU64>,
    tasks: Tasks,
}

impl Harness {
    fn set_ms(&self, ms: u64) {
        self.clock_ms.store(ms, Ordering::Relaxed);
    }

    fn advance_ms(&self, delta: u64) {
        self.clock_ms.fetch_add(delta, Ordering::Relaxed);
    }
}

/// Run each test on one dedicated Slint UI thread (Slint's platform is thread-affine).
fn with_platform(test: impl FnOnce(&Harness) + Send + 'static) {
    type Job = Box<dyn FnOnce(&Harness) + Send>;
    static WORKER: OnceLock<
        std::sync::mpsc::Sender<(Job, std::sync::mpsc::Sender<std::thread::Result<()>>)>,
    > = OnceLock::new();
    let tx = WORKER.get_or_init(|| {
        let (tx, rx) =
            std::sync::mpsc::channel::<(Job, std::sync::mpsc::Sender<std::thread::Result<()>>)>();
        std::thread::Builder::new()
            .name("slint-test-ui".into())
            .spawn(move || {
                let clock_ms = Arc::new(AtomicU64::new(0));
                let tasks = Tasks::default();
                slint::platform::set_platform(Box::new(TestPlatform(
                    clock_ms.clone(),
                    tasks.clone(),
                )))
                .unwrap();
                let harness = Harness { clock_ms, tasks };
                while let Ok((job, done)) = rx.recv() {
                    drain(&harness.tasks);
                    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                        job(&harness);
                    }));
                    drain(&harness.tasks);
                    let _ = done.send(result);
                }
            })
            .unwrap();
        tx
    });
    let (done_tx, done_rx) = std::sync::mpsc::channel();
    tx.send((Box::new(test), done_tx)).unwrap();
    if let Err(payload) = done_rx.recv().unwrap() {
        std::panic::resume_unwind(payload);
    }
}

fn check_first_keymap_activation() -> Result<(), Box<dyn std::error::Error>> {
    for automatic in [false, true] {
        let dir = tempfile::tempdir()?;
        let paths = StoragePaths::new(dir.path().join("settings"), dir.path().join("data"));
        let document = Document::load(paths)?;
        let ui = SettingsWindow::new()?;
        bind_document(&ui, &document);
        let library = ui.global::<KeymapLibrary>();
        library.invoke_set_automatic(automatic);
        library.invoke_create("First".into(), "".into(), KeymapSource::Empty, 0);
        assert_eq!(
            document.read().settings().manual_keymap_id.as_deref(),
            if automatic { None } else { Some("user:First") }
        );
        library.invoke_create("Second".into(), "".into(), KeymapSource::Empty, 0);
        assert_eq!(
            document.read().settings().manual_keymap_id.as_deref(),
            if automatic { None } else { Some("user:First") }
        );
    }
    Ok(())
}

fn game_and_drag_callbacks() -> Result<(), Box<dyn std::error::Error>> {
    let dir = tempfile::tempdir()?;
    let paths = StoragePaths::new(dir.path().join("settings"), dir.path().join("data"));
    let document = Document::load(paths.clone())?;
    let ui = SettingsWindow::new()?;
    bind_document(&ui, &document);
    slint_shell::bind_game_mode(&ui);
    let game_mode_config = paths.load_config()?;
    let game_state = ui.global::<AppState>();
    // Game mode is an in-development feature: without the setting On does nothing.
    game_state.invoke_set_game_control(GameModeControl::On);
    assert!(!game_state.get_game_active());
    assert!(!tecloid_core::runtime_state::game_mode_active());
    tecloid_core::gamemode::set_settings(&document.read().settings().game_mode, true);
    for (control, active) in [(GameModeControl::On, true), (GameModeControl::Off, false)] {
        game_state.invoke_set_game_control(control);
        assert_eq!(game_state.get_game_control(), control);
        assert_eq!(game_state.get_game_active(), active);
        assert!(game_state.get_game_state_available());
        assert_eq!(tecloid_core::runtime_state::game_mode_active(), active);
    }
    game_state.invoke_set_game_control(GameModeControl::Auto);
    assert_eq!(game_state.get_game_control(), GameModeControl::Auto);
    assert_eq!(paths.load_config()?, game_mode_config);
    let drag = ui.global::<DragDrop>();
    for (index, y, height) in [(0, 0.0, 80.0), (1, 90.0, 240.0), (2, 340.0, 80.0)] {
        drag.invoke_row(99, index, y, height);
    }
    assert_eq!(drag.invoke_locate(99, 0, 340.0, 3), 2);
    assert_eq!(drag.invoke_locate(99, 2, -340.0, 3), 0);
    assert_eq!(drag.invoke_locate(99, 0, 6.0, 3), 0);
    // Scrolling the list under a stationary pointer moves the drop target too.
    drag.set_group(99);
    drag.set_source(0);
    drag.set_target(0);
    drag.set_count(3);
    drag.set_dragging(true);
    drag.invoke_scrolled(340.0);
    assert_eq!(drag.get_target(), 2);
    drag.invoke_scrolled(-340.0);
    assert_eq!(drag.get_target(), 0);
    drag.invoke_reset();
    // A shorter list ignores (and forgets) rows past its end.
    assert_eq!(drag.invoke_locate(99, 0, 340.0, 2), 1);
    Ok(())
}

#[test]
fn first_keymap_activation_respects_automatic_mode() {
    with_platform(|_| check_first_keymap_activation().unwrap());
}

#[test]
fn game_mode_and_drag_drop_callbacks() {
    with_platform(|_| game_and_drag_callbacks().unwrap());
}

#[test]
fn macro_editor_debounces_and_flushes_drafts() {
    with_platform(|harness| {
        harness.set_ms(0);
        let dir = tempfile::tempdir().unwrap();
        let paths = StoragePaths::new(dir.path().join("config"), dir.path().join("data"));
        let document = Document::load(paths).unwrap();
        let ui = SettingsWindow::new().unwrap();
        bind_document(&ui, &document);
        ui.global::<SettingsEditor>().set_in_development(true);
        ui.global::<SettingsEditor>().invoke_save();
        let editor = ui.global::<MacroEditor>();
        editor.invoke_add("Draft".into());
        let id = editor.get_macros().row_data(0).unwrap().id;
        editor.invoke_set_field(0, MacroField::Name, "Delayed".into());
        assert!(editor.get_has_unsaved_changes());
        harness.advance_ms(399);
        slint::platform::update_timers_and_animations();
        assert_eq!(document.read().keymap().macros[0].name, "Draft");
        // A new keystroke restarts the debounce deadline.
        editor.invoke_set_field(0, MacroField::Name, "Latest".into());
        harness.advance_ms(2);
        slint::platform::update_timers_and_animations();
        assert_eq!(document.read().keymap().macros[0].name, "Draft");
        harness.advance_ms(397);
        slint::platform::update_timers_and_animations();
        assert_eq!(document.read().keymap().macros[0].name, "Draft");
        harness.advance_ms(1);
        slint::platform::update_timers_and_animations();
        assert_eq!(document.read().keymap().macros[0].name, "Latest");
        assert!(!editor.get_has_unsaved_changes());

        editor.invoke_set_field(0, MacroField::Id, "invalid id".into());
        let library = ui.global::<KeymapLibrary>();
        assert!(!library.invoke_flush_drafts());
        assert_eq!(document.read().keymap().macros[0].id, id.as_str());
        assert!(editor.get_has_errors());
        editor.invoke_set_field(0, MacroField::Id, id);
        editor.invoke_set_field(0, MacroField::Name, "Saved without waiting".into());
        assert!(library.invoke_flush_drafts());
        assert_eq!(
            document.read().keymap().macros[0].name,
            "Saved without waiting"
        );
        let revision = document.revision();
        assert!(library.invoke_flush_drafts());
        assert_eq!(
            document.revision(),
            revision,
            "flushing an idle draft is a no-op"
        );
        harness.advance_ms(501);
        slint::platform::update_timers_and_animations();
        assert_eq!(
            document.revision(),
            revision,
            "flush cancels the pending save"
        );
    });
}

#[test]
fn menu_editor_flush_timing_bounds_and_activation() {
    with_platform(|_| {
        let dir = tempfile::tempdir().unwrap();
        let paths = StoragePaths::new(dir.path().join("config"), dir.path().join("data"));
        let document = Document::load(paths).unwrap();
        let ui = SettingsWindow::new().unwrap();
        bind_document(&ui, &document);

        let editor = ui.global::<MacroEditor>();
        editor.invoke_add("Draft".into());
        let library = ui.global::<KeymapLibrary>();
        library.set_save_as_name("Draft regression".into());
        library.invoke_save_as("Draft regression".into());
        editor.invoke_set_field(0, MacroField::Name, "Saved to library immediately".into());
        library.invoke_save_current();
        assert_eq!(
            document
                .read()
                .load_keymap("user:Draft regression")
                .unwrap()
                .macros[0]
                .name,
            "Saved to library immediately"
        );

        let menu = ui.global::<MenuEditor>();
        menu.invoke_open(MenuKind::Emoji);
        menu.set_page_name("Menu draft".into());
        menu.invoke_rename_page();
        assert!(menu.get_has_unsaved_changes());
        assert!(library.invoke_flush_drafts());
        assert_eq!(document.read().keymap().emoji_pages[0].name, "Menu draft");
        assert!(!menu.get_has_unsaved_changes());

        let bounds = ui.global::<Timing>();
        for (actual, expected) in [
            (bounds.get_tap_hold(), timing::TAP_HOLD),
            (bounds.get_long_hold(), timing::LONG_HOLD),
            (bounds.get_trigger_chord(), timing::TRIGGER_CHORD),
            (bounds.get_macro_delay(), timing::MACRO_DELAY),
            (bounds.get_pause(), timing::PAUSE),
            (bounds.get_macro_timeout(), timing::MACRO_TIMEOUT),
        ] {
            assert_eq!(actual.minimum, expected.min as f32);
            assert_eq!(actual.maximum, expected.max as f32);
        }
        // The activation callback must release its read guard before editing.
        library.invoke_activate_current();
        assert_eq!(
            document.read().settings().manual_keymap_id.as_deref(),
            Some("user:Draft regression")
        );
    });
}

#[test]
fn library_refresh_handles_corrupt_files_and_disk_failure() {
    with_platform(|harness| {
        let dir = tempfile::tempdir().unwrap();
        let paths = StoragePaths::new(dir.path().join("config"), dir.path().join("data"));
        let document = Document::load(paths).unwrap();
        let ui = SettingsWindow::new().unwrap();
        bind_document(&ui, &document);

        let editor = ui.global::<MacroEditor>();
        editor.invoke_add("Draft".into());
        let library = ui.global::<KeymapLibrary>();
        library.set_save_as_name("Draft regression".into());
        library.invoke_save_as("Draft regression".into());

        // A corrupt file is an error row, and an older refresh cannot overwrite
        // the metadata from a newer request.
        let path = document
            .read()
            .paths()
            .keymap_path("Draft regression")
            .unwrap();
        let original = std::fs::read_to_string(&path).unwrap();
        std::fs::write(&path, "not json").unwrap();
        library.invoke_refresh();
        wait(&harness.tasks, || {
            library
                .get_rows()
                .iter()
                .any(|row| row.loaded && !row.error.id.is_empty())
        });
        std::fs::write(&path, &original).unwrap();
        library.invoke_refresh();
        library.invoke_refresh();
        wait(&harness.tasks, || {
            library
                .get_rows()
                .iter()
                .all(|row| row.loaded && row.error.id.is_empty())
        });
        assert!(
            !library
                .get_rows()
                .row_data(0)
                .unwrap()
                .summary
                .macros
                .eq(&0)
        );

        // Disk failure is acknowledged by the inline callback without losing
        // the last successfully persisted library contents.
        std::fs::remove_file(&path).unwrap();
        assert!(!library.invoke_rename(0, "Cannot rename".into()));
        std::fs::write(&path, original).unwrap();
        // The failed rename re-read the library without the file: show it again.
        library.invoke_refresh();
        let ok = library.invoke_rename(0, "Renamed".into());
        assert!(ok, "{:?}", library.get_status());
    });
}
