//! Regression tests for settings.

use super::*;
use tecloid_core::config::model::{WINDOWS_KEYBOARD_DEVICE, WINDOWS_MOUSE_DEVICE};

const TEST_KEYBOARD: &str = if cfg!(target_os = "windows") {
    WINDOWS_KEYBOARD_DEVICE
} else {
    "/dev/input/new"
};

#[test]
fn matchers_are_added_changed_and_kept_unique() {
    let mut items = Vec::new();
    assert!(save_matcher(&mut items, -1, " Game.exe ", false, false));
    assert!(save_matcher(&mut items, -1, "steam", true, true));
    assert!(!save_matcher(&mut items, -1, "game.EXE", true, true));
    assert!(!save_matcher(&mut items, -1, "  ", true, false));
    assert!(!save_matcher(&mut items, 0, "Steam", false, false));
    assert!(save_matcher(&mut items, 0, "game.exe", true, false));
    assert!(!save_matcher(&mut items, 5, "other", true, false));
    assert!(save_matcher(&mut items, -1, "Игра", false, false));
    assert!(!save_matcher(&mut items, -1, "игра", false, true));
    items.pop();
    assert_eq!(items.len(), 2);
    assert_eq!(items[0].name, "game.exe");
    assert!(items[0].only_active_window && !items[0].is_blacklist);
    assert!(items[1].only_active_window && items[1].is_blacklist);
}

fn found(
    devices: Vec<tecloid_core::mapper::devices::InputDevice>,
) -> tecloid_core::mapper::devices::DeviceDiscovery {
    tecloid_core::mapper::devices::DeviceDiscovery {
        devices,
        unavailable: Vec::new(),
    }
}

use tecloid_core::mapper::devices::RoleIssue;

fn input_device(
    name: &str,
    path: &str,
    keyboard_issue: Option<RoleIssue>,
    mouse_issue: Option<RoleIssue>,
) -> tecloid_core::mapper::devices::InputDevice {
    tecloid_core::mapper::devices::InputDevice {
        name: name.into(),
        path: path.into(),
        is_keyboard: false,
        is_mouse: false,
        is_virtual: false,
        keyboard_issue,
        mouse_issue,
        access_denied: false,
        ..Default::default()
    }
}

/// A power button (a keyboard, not suggested), a mouse, a keyboard.
fn input_devices() -> Vec<tecloid_core::mapper::devices::InputDevice> {
    vec![
        input_device(
            "Power button",
            "/dev/input/event0",
            None,
            Some(RoleIssue::NotPointer),
        ),
        tecloid_core::mapper::devices::InputDevice {
            is_mouse: true,
            ..input_device(
                "Mouse",
                "/dev/input/event1",
                Some(RoleIssue::PointerInput),
                None,
            )
        },
        tecloid_core::mapper::devices::InputDevice {
            is_keyboard: true,
            ..input_device(
                "Клавиатура",
                "/dev/input/event2",
                None,
                Some(RoleIssue::NotPointer),
            )
        },
    ]
}

#[test]
fn pickers_list_only_devices_the_role_accepts() {
    let devices = input_devices();
    let keyboards = device_choices(&devices, false, "");
    let groups: Vec<_> = keyboards
        .iter()
        .map(|choice| (choice.group, choice.path.as_str()))
        .collect();
    assert_eq!(
        groups,
        [
            (DeviceGroup::Suggested, "/dev/input/event2"),
            (DeviceGroup::Other, "/dev/input/event0"),
            (DeviceGroup::Excluded, "/dev/input/event1"),
        ]
    );
    let mice = device_choices(&devices, true, "");
    let groups: Vec<_> = mice.iter().map(|choice| choice.group).collect();
    assert_eq!(
        groups,
        [
            DeviceGroup::Suggested,
            DeviceGroup::Excluded,
            DeviceGroup::Excluded
        ]
    );
    assert_eq!(mice[0].path, "/dev/input/event1");
    for (choices, all) in [(keyboards, 2), (mice, 1)] {
        let model = ModelRc::new(VecModel::from(choices));
        assert_eq!(filtered_devices(model.clone(), "", false).row_count(), 1);
        // Excluded devices are never listed, not even under all devices.
        assert_eq!(filtered_devices(model, "", true).row_count(), all);
    }
}

#[test]
fn unsuitable_devices_say_why_and_the_saved_one_stays_visible() {
    let mut devices = input_devices();
    // One node with keys and a touchpad: only a mouse.
    devices.push(input_device(
        "Mini keyboard",
        "/dev/input/event3",
        Some(RoleIssue::PointerInput),
        None,
    ));
    let issue = |mouse, path: &str| {
        let choices = device_choices(&devices, mouse, "");
        let model = ModelRc::new(VecModel::from(choices));
        unsuitable_choice(model, path).map(|issue| issue.id.to_string())
    };
    assert_eq!(
        issue(false, "/dev/input/event3").as_deref(),
        Some("device-select-as-mouse")
    );
    assert_eq!(
        issue(true, "/dev/input/event2").as_deref(),
        Some("device-select-as-keyboard")
    );
    assert_eq!(
        issue(true, "/dev/input/event0").as_deref(),
        Some("device-select-as-keyboard")
    );
    assert_eq!(issue(true, "/dev/input/event3"), None);
    assert_eq!(issue(false, "/dev/input/event2"), None);
    // Missing devices are checked once connected.
    assert_eq!(issue(false, "/dev/input/gone"), None);

    // A saved choice that no longer fits stays first, with its reason.
    let choices = device_choices(&devices, false, "/dev/input/event3");
    assert_eq!(choices[0].group, DeviceGroup::Unsuitable);
    assert_eq!(choices[0].issue.id, "device-select-as-mouse");
    assert_eq!(
        choices
            .iter()
            .filter(|c| c.path == "/dev/input/event3")
            .count(),
        1
    );
    let model = ModelRc::new(VecModel::from(choices));
    for all in [false, true] {
        let filtered = filtered_devices(model.clone(), "", all);
        assert_eq!(filtered.row_data(0).unwrap().path, "/dev/input/event3");
    }

    let lid = input_device(
        "Lid",
        "/dev/input/event4",
        Some(RoleIssue::NoKeys),
        Some(RoleIssue::NotPointer),
    );
    let choices = device_choices(std::slice::from_ref(&lid), false, "");
    assert_eq!(choices[0].issue.id, "device-no-keys");
    let choices = device_choices(std::slice::from_ref(&lid), true, "");
    assert_eq!(choices[0].issue.id, "mouse-unsupported");
    let pad = input_device(
        "Gamepad",
        "/dev/input/event5",
        Some(RoleIssue::PointerInput),
        Some(RoleIssue::NotPointer),
    );
    let choices = device_choices(std::slice::from_ref(&pad), false, "");
    assert_eq!(choices[0].issue.id, "device-pointer-input");
}

#[test]
fn denied_devices_are_listed_and_marked() {
    let mut devices = input_devices();
    devices[2].access_denied = true;
    let choices = device_choices(&devices, false, "");
    assert_eq!(choices[0].path, "/dev/input/event2");
    assert!(choices[0].denied && choices[0].group == DeviceGroup::Suggested);
}

#[test]
fn virtual_keyboards_are_not_suggested() {
    let mut devices = input_devices();
    devices[2].is_virtual = true;
    let choices = device_choices(&devices, false, "");
    let keyboard = choices.iter().find(|c| c.label == "Клавиатура").unwrap();
    assert_eq!(keyboard.group, DeviceGroup::VirtualDevice);
    let model = ModelRc::new(VecModel::from(choices));
    assert_eq!(filtered_devices(model, "", false).row_count(), 0);
}

#[test]
fn search_matches_names_and_paths_within_the_tab() {
    let choices = device_choices(&input_devices(), false, "");
    let model = ModelRc::new(VecModel::from(choices.clone()));
    for query in [" КЛАВИАТУРА ", "event2"] {
        let filtered = filtered_devices(model.clone(), query, false);
        assert_eq!(filtered.row_count(), 1);
        assert_eq!(filtered.row_data(0), Some(choices[0].clone()));
    }
    assert_eq!(
        filtered_devices(model.clone(), "mouse", false).row_count(),
        0
    );
    // The mouse cannot be the keyboard, so it is not found at all.
    assert_eq!(
        filtered_devices(model.clone(), "mouse", true).row_count(),
        0
    );
    let filtered = filtered_devices(model, "power", true);
    assert_eq!(filtered.row_count(), 1);
    assert_eq!(filtered.row_data(0).unwrap().path, "/dev/input/event0");
}

#[test]
fn saved_unavailable_path_stays_listed_as_not_connected() {
    let choices = device_choices(&input_devices(), false, " /dev/input/missing ");
    assert_eq!(choices[0].group, DeviceGroup::Missing);
    assert_eq!(choices[0].path, "/dev/input/missing");
    let model = ModelRc::new(VecModel::from(choices));
    // Shown in both tabs, so the current choice is never hidden.
    assert_eq!(filtered_devices(model.clone(), "", false).row_count(), 2);
    assert_eq!(filtered_devices(model, "", true).row_count(), 3);
    let connected = device_choices(&input_devices(), false, "/dev/input/event2");
    assert!(connected.iter().all(|c| c.group != DeviceGroup::Missing));
}

#[cfg(unix)]
#[test]
fn typed_paths_find_the_device_they_open() {
    let temp = tempfile::tempdir().unwrap();
    let event = temp.path().join("event7");
    let link = temp.path().join("usb-Kbd-event-kbd");
    std::fs::write(&event, "").unwrap();
    std::os::unix::fs::symlink(&event, &link).unwrap();
    let mut devices = input_devices();
    devices[2].path = link.to_string_lossy().into_owned();
    let model = ModelRc::new(VecModel::from(device_choices(&devices, false, "")));
    let found = |path: &str| {
        let found = find_device(model.clone(), path);
        (found.index, found.exact)
    };

    let index = model
        .iter()
        .position(|c| c.path == devices[2].path)
        .unwrap() as i32;
    assert_eq!(found(&format!(" {} ", devices[2].path)), (index, true));
    // The event node is the same keyboard under its unstable name.
    assert_eq!(found(&event.to_string_lossy()), (index, false));
    assert_eq!(found("/dev/input/nothing-here"), (-1, false));
    assert_eq!(found("  "), (-1, false));
}

#[cfg(unix)]
#[test]
fn a_saved_link_to_a_listed_device_is_that_device() {
    let temp = tempfile::tempdir().unwrap();
    let event = temp.path().join("event7");
    let link = temp.path().join("usb-Kbd-event-kbd");
    std::fs::write(&event, "").unwrap();
    std::os::unix::fs::symlink(&event, &link).unwrap();
    let mut devices = input_devices();
    devices[2].path = link.to_string_lossy().into_owned();
    // Saved under the event node, listed under its stable link.
    let saved = event.to_string_lossy().into_owned();
    let choices = device_choices(&devices, false, &saved);
    assert!(choices.iter().all(|c| c.group != DeviceGroup::Missing));
    assert_eq!(
        choices.iter().filter(|c| c.path == devices[2].path).count(),
        1
    );
    let model = ModelRc::new(VecModel::from(choices));
    let row = find_device(model.clone(), &saved);
    assert!(row.index >= 0 && !row.exact);
    assert_eq!(
        model.row_data(row.index as usize).unwrap().group,
        DeviceGroup::Suggested
    );
}

#[test]
fn suggested_rows_sharing_a_name_keep_their_path() {
    let mut devices = input_devices();
    devices[0].name = "Клавиатура".into();
    devices[0].is_keyboard = true;
    let choices = device_choices(&devices, false, "");
    assert!(
        choices
            .iter()
            .filter(|c| c.group == DeviceGroup::Suggested)
            .all(|c| c.ambiguous)
    );
    let unique = device_choices(&input_devices(), false, "");
    assert!(unique.iter().all(|c| !c.ambiguous));
}

#[test]
fn virtual_group_rows_start_under_a_heading() {
    let mut devices = input_devices();
    devices.push(input_device(
        "Other keypad",
        "/dev/input/event9",
        None,
        None,
    ));
    devices[0].is_virtual = true;
    let model = ModelRc::new(VecModel::from(device_choices(&devices, false, "")));
    let model = filtered_devices(model, "", true);
    // Suggested, other, then the virtual group with its heading.
    assert_eq!(device_offset(model.clone(), 2, 44, 28), 88);
    assert_eq!(device_offset(model, 3, 44, 28), 88 + 44 + 28);
}

#[test]
fn saving_keeps_fields_changed_elsewhere() {
    let mut settings = AppSettings::default();
    let base = Form::from_settings(&settings);
    let mut form = base.clone();
    form.hold = "310".into();
    // Another process changed the double-tap timeout meanwhile.
    settings.default_double_tap_timeout_ms = 999;
    form.apply(&base, &mut settings).unwrap();
    assert_eq!(settings.default_hold_timeout_ms, 310);
    assert_eq!(settings.default_double_tap_timeout_ms, 999);
}

#[test]
fn invalid_numbers_are_rejected() {
    let mut settings = AppSettings::default();
    let base = Form::from_settings(&settings);
    let mut form = base.clone();
    form.macro_pause = "-5".into();
    assert_eq!(
        form.apply(&base, &mut settings)
            .map_err(|problem| problem.message),
        Err(Msg::SettingsTimingInvalid)
    );
}

#[test]
fn empty_device_paths_clear_the_local_selection() {
    let foreign_mouse = "/dev/old";
    let mut settings = AppSettings {
        input_mouse_device_paths: if cfg!(target_os = "windows") {
            vec![foreign_mouse.into(), WINDOWS_MOUSE_DEVICE.into()]
        } else {
            vec![foreign_mouse.into()]
        },
        ..AppSettings::default()
    };
    let base = Form::from_settings(&settings);
    let mut form = base.clone();
    form.keyboard = TEST_KEYBOARD.into();
    form.mouse = " ".into();
    form.apply(&base, &mut settings).unwrap();
    assert_eq!(settings.input_device_paths, [TEST_KEYBOARD]);
    assert!(Form::from_settings(&settings).mouse.is_empty());
    if cfg!(target_os = "windows") {
        assert_eq!(settings.input_mouse_device_paths, [foreign_mouse]);
    } else {
        assert!(settings.input_mouse_device_paths.is_empty());
    }
}

#[test]
fn out_of_range_timings_do_not_modify_settings() {
    let mut settings = AppSettings::default();
    let original = settings.clone();
    let base = Form::from_settings(&settings);
    for (field, value) in [(0, "0"), (1, "1001"), (2, "2001"), (3, "501"), (4, "999")] {
        let mut form = base.clone();
        match field {
            0 => form.hold = value.into(),
            1 => form.double_tap = value.into(),
            2 => form.macro_pause = value.into(),
            3 => form.trigger_chord = value.into(),
            _ => form.macro_timeout = value.into(),
        }
        assert_eq!(
            form.apply(&base, &mut settings)
                .map_err(|problem| problem.message),
            Err(Msg::SettingsTimingInvalid)
        );
        assert_eq!(settings, original);
    }
}

#[test]
fn saving_a_form_without_a_window_preserves_other_edits_and_rejects_invalid_input() {
    let (_dir, document) = super::super::test_document();
    let base = Form::from_settings(document.read().settings());
    let mut state = State {
        base: Some(base.clone()),
        ..State::default()
    };
    let mut form = base.clone();
    form.hold = "0".into();
    assert_eq!(
        persist(&document, &mut state, &form),
        (false, Msg::SettingsTimingInvalid)
    );
    assert!(state.base == Some(base.clone()));
    document
        .edit(View::Settings, |config| {
            config.update_settings(|settings| {
                settings.layer_hint = !settings.layer_hint;
            })
        })
        .unwrap();
    let layer_hint = document.read().settings().layer_hint;
    form.hold = "350".into();
    assert_eq!(persist(&document, &mut state, &form), (true, Msg::None));
    assert!(state.base.is_none());
    assert_eq!(document.read().settings().default_hold_timeout_ms, 350);
    assert_eq!(document.read().settings().layer_hint, layer_hint);
}

#[test]
fn write_failure_keeps_the_form_baseline_and_allows_retry() {
    let (dir, document) = super::super::test_document();
    let base = Form::from_settings(document.read().settings());
    let mut state = State {
        base: Some(base.clone()),
        ..State::default()
    };
    let mut form = base.clone();
    form.hold = "350".into();
    std::fs::remove_dir_all(dir.path().join("settings")).unwrap();
    std::fs::write(dir.path().join("settings"), "blocks directory creation").unwrap();
    assert!(!persist(&document, &mut state, &form).0);
    assert!(state.base == Some(base));
    assert_ne!(document.read().settings().default_hold_timeout_ms, 350);
    std::fs::remove_file(dir.path().join("settings")).unwrap();
    assert_eq!(persist(&document, &mut state, &form), (true, Msg::None));
    assert!(state.base.is_none());
    assert_eq!(document.read().settings().default_hold_timeout_ms, 350);
}

#[test]
fn invalid_timing_does_not_block_independent_settings_and_can_be_retried() {
    let (_dir, document) = super::super::test_document();
    let base = Form::from_settings(document.read().settings());
    let mut state = State {
        base: Some(base.clone()),
        ..State::default()
    };
    let mut form = base.clone();
    form.hold = String::new();
    form.high_contrast = (base.high_contrast + 1) % 3;
    form.keyboard = TEST_KEYBOARD.into();
    assert_eq!(
        persist(&document, &mut state, &form),
        (true, Msg::SettingsTimingInvalid)
    );
    let loaded = Form::from_settings(document.read().settings());
    assert_eq!(loaded.high_contrast, form.high_contrast);
    assert_eq!(loaded.keyboard, form.keyboard);
    assert_eq!(loaded.hold, base.hold);
    let mut rebased = form.rebase(&base, &loaded);
    assert!(rebased.hold.is_empty());
    state.base = Some(loaded);
    rebased.hold = "350".into();
    assert_eq!(persist(&document, &mut state, &rebased), (true, Msg::None));
    assert_eq!(document.read().settings().default_hold_timeout_ms, 350);
}

#[test]
fn document_updates_merge_into_untouched_fields_while_typing() {
    let base = Form::from_settings(&AppSettings::default());
    let mut draft = base.clone();
    draft.hold = String::new();
    let mut loaded = base.clone();
    loaded.double_tap = "999".into();
    loaded.reduce_motion = (base.reduce_motion + 1) % 3;
    let merged = draft.rebase(&base, &loaded);
    assert!(merged.hold.is_empty());
    assert_eq!(merged.double_tap, "999");
    assert_eq!(merged.reduce_motion, loaded.reduce_motion);
    let mut cancelled = merged;
    cancelled.hold = base.hold.clone();
    assert_eq!(cancelled.rebase(&loaded, &loaded), loaded);
}

#[test]
fn equivalent_numeric_input_is_normalized_without_a_write() {
    let (_dir, document) = super::super::test_document();
    let base = Form::from_settings(document.read().settings());
    let mut form = base.clone();
    form.hold = format!(" {} ", base.hold);
    let mut state = State {
        base: Some(base),
        ..State::default()
    };
    assert_eq!(persist(&document, &mut state, &form), (false, Msg::None));
    assert!(state.base.is_none());
}

#[test]
fn device_selection_retries_write_errors_and_applies_only_saved_changes() {
    use slint::platform::software_renderer::{MinimalSoftwareWindow, RepaintBufferType};
    struct Platform;
    impl slint::platform::Platform for Platform {
        fn create_window_adapter(
            &self,
        ) -> Result<Rc<dyn slint::platform::WindowAdapter>, slint::PlatformError> {
            Ok(MinimalSoftwareWindow::new(RepaintBufferType::ReusedBuffer))
        }
    }
    slint::platform::set_platform(Box::new(Platform)).unwrap();
    let (dir, document) = super::super::test_document();
    let ui = SettingsWindow::new().unwrap();
    let e = ui.global::<SettingsEditor>();
    // Keep this test independent of the host's input devices and worker scheduling.
    e.set_devices_loading(true);
    bind(&ui, &document);
    discover_devices(&ui, || {
        panic!("a second discovery must not run while loading")
    });
    publish_devices(&ui, Err("discovery failed".into()));
    assert!(!e.get_devices_loading());
    assert_ne!(e.get_device_discovery_error().id, "");
    publish_devices(&ui, Ok(found(input_devices())));
    assert_eq!(e.get_device_discovery_error().id, "");
    assert_eq!(e.get_input_devices().row_count(), 3);
    e.set_devices_loading(true);
    let changes = Rc::new(std::cell::Cell::new(0));
    let observed = changes.clone();
    ui.global::<AppState>()
        .on_devices_changed(move || observed.set(observed.get() + 1));
    e.set_hold_timeout(String::new().into());
    std::fs::remove_dir_all(dir.path().join("settings")).unwrap();
    std::fs::write(dir.path().join("settings"), "blocks saving").unwrap();
    assert!(!e.invoke_select_device(TEST_KEYBOARD.into()));
    assert_eq!(changes.get(), 0);
    assert_eq!(e.get_keyboard_device_path(), "");
    std::fs::remove_file(dir.path().join("settings")).unwrap();
    assert!(e.invoke_select_device(TEST_KEYBOARD.into()));
    assert_eq!(changes.get(), 1);
    assert_eq!(
        document
            .read()
            .settings()
            .input_device_paths
            .first()
            .map(String::as_str),
        Some(TEST_KEYBOARD)
    );
    e.set_hold_timeout("350".into());
    e.invoke_save();
    assert_eq!(changes.get(), 1);
    e.set_devices_loading(false);
    e.set_reduce_motion_index((e.get_reduce_motion_index() + 1) % 3);
    e.invoke_save();
    assert!(
        !e.get_devices_loading(),
        "unrelated saves must not enumerate devices"
    );
    e.set_hold_timeout(String::new().into());
    e.set_tab(crate::ui::SettingsTab::General);
    assert!(!e.invoke_flush_pending());
    assert_eq!(e.get_tab(), crate::ui::SettingsTab::KeyBehavior);
}

fn bound_settings() -> (tempfile::TempDir, Rc<Document>, SettingsWindow) {
    use slint::platform::software_renderer::{MinimalSoftwareWindow, RepaintBufferType};
    struct Platform;
    impl slint::platform::Platform for Platform {
        fn create_window_adapter(
            &self,
        ) -> Result<Rc<dyn slint::platform::WindowAdapter>, slint::PlatformError> {
            Ok(MinimalSoftwareWindow::new(RepaintBufferType::ReusedBuffer))
        }
    }
    slint::platform::set_platform(Box::new(Platform)).unwrap();
    let (dir, document) = super::super::test_document();
    let ui = SettingsWindow::new().unwrap();
    ui.global::<SettingsEditor>().set_devices_loading(true);
    super::super::bind_document(&ui, &document);
    (dir, document, ui)
}

#[test]
fn hidden_long_hold_draft_routes_to_its_field_and_can_be_discarded() {
    let (_dir, document, ui) = bound_settings();
    let e = ui.global::<SettingsEditor>();
    let original = e.get_long_hold_timeout();
    e.set_in_development(true);
    e.invoke_save();
    e.set_long_hold_timeout("".into());
    e.invoke_save();
    assert_eq!(e.get_problem_field(), SettingsField::LongHold);
    e.set_in_development(false);
    e.invoke_save();
    assert!(!document.read().settings().in_development);
    e.set_tab(crate::ui::SettingsTab::General);
    assert!(!e.invoke_flush_pending());
    assert_eq!(e.get_tab(), crate::ui::SettingsTab::KeyBehavior);
    assert_eq!(e.get_problem_field(), SettingsField::LongHold);
    assert!(e.get_long_hold_timeout().is_empty());
    e.invoke_discard_pending();
    assert_eq!(e.get_long_hold_timeout(), original);
    assert_eq!(e.get_problem_field(), SettingsField::None);
    assert_eq!(e.get_message().id, "");
    assert!(e.invoke_flush_pending());
}

#[test]
fn returning_an_invalid_field_to_the_saved_value_clears_its_problem() {
    let (_dir, _document, ui) = bound_settings();
    let e = ui.global::<SettingsEditor>();
    let saved = e.get_hold_timeout();
    e.set_hold_timeout("".into());
    assert!(!e.invoke_flush_pending());
    assert_eq!(e.get_problem_field(), SettingsField::Hold);
    e.set_hold_timeout(saved);
    assert!(e.invoke_flush_pending());
    assert_eq!(e.get_problem_field(), SettingsField::None);
}

#[test]
fn quitting_can_retry_a_write_failure_or_discard_only_unsaved_settings() {
    use crate::ui::{KeymapLibrary, LibraryDialog, PendingKeymapAction};
    use std::cell::Cell;
    let (dir, document, ui) = bound_settings();
    let e = ui.global::<SettingsEditor>();
    let original = e.get_hold_timeout();
    let quit = Rc::new(Cell::new(false));
    let requested = quit.clone();
    ui.global::<KeymapLibrary>()
        .on_quit(move || requested.set(true));
    std::fs::remove_dir_all(dir.path().join("settings")).unwrap();
    std::fs::write(dir.path().join("settings"), "blocks saving").unwrap();
    e.set_hold_timeout("350".into());
    assert!(!ui.invoke_prepare_quit());
    assert!(ui.get_settings_quit_dialog());
    ui.invoke_continue_settings_quit(false);
    assert!(!quit.get());
    assert!(ui.get_settings_quit_dialog());
    std::fs::remove_file(dir.path().join("settings")).unwrap();
    ui.invoke_continue_settings_quit(false);
    assert!(quit.get());
    assert_eq!(document.read().settings().default_hold_timeout_ms, 350);
    quit.set(false);

    // Discarding settings must still ask about independent keymap changes.
    document
        .edit(View::Rules, |config| config.create_layer("Keep me", ""))
        .unwrap();
    e.set_hold_timeout("".into());
    assert!(!ui.invoke_prepare_quit());
    ui.invoke_continue_settings_quit(true);
    assert!(!quit.get());
    assert_eq!(e.get_hold_timeout(), "350");
    assert_ne!(e.get_hold_timeout(), original);
    let library = ui.global::<KeymapLibrary>();
    assert_eq!(library.get_dialog(), LibraryDialog::Unsaved);
    assert_eq!(library.get_pending_action(), PendingKeymapAction::Quit);
    assert!(
        document
            .read()
            .keymap()
            .layers
            .iter()
            .any(|layer| layer.name == "Keep me")
    );
}

#[test]
#[cfg(target_os = "linux")]
fn discovery_updates_the_selected_device_summary() {
    let (_dir, document, ui) = bound_settings();
    document
        .edit(View::Settings, |config| {
            config.update_settings(|settings| {
                settings.input_device_paths = vec!["/dev/input/event2".into()];
            })
        })
        .unwrap();
    let dialog = ui.global::<crate::ui::DeviceDialog>();
    for (devices, missing) in [
        (input_devices(), false),
        (Vec::new(), true),
        (input_devices(), false),
    ] {
        publish_devices(&ui, Ok(found(devices)));
        let row = dialog.get_summary().row_data(0).unwrap();
        assert_eq!(row.path, "/dev/input/event2");
        assert_eq!(row.missing, missing);
    }
}

#[test]
#[cfg(target_os = "linux")]
fn denied_hid_macropad_in_keyboard_tab_becomes_selectable() {
    use tecloid_core::mapper::devices::AccessHint;

    let (_dir, _document, ui) = bound_settings();
    let dialog = ui.global::<crate::ui::DeviceDialog>();
    dialog.set_open(true);
    dialog.set_tab(1);

    let mut macropad = input_device(
        "Macro pad",
        "/dev/input/event90",
        None,
        Some(RoleIssue::NotPointer),
    );
    macropad.hid_keyboard = true;
    for (denied, hint, message) in [
        (
            true,
            Some(AccessHint::InstallRules),
            "device-access-install",
        ),
        (
            true,
            Some(AccessHint::CheckSession),
            "device-access-session",
        ),
        (
            true,
            Some(AccessHint::OutsideRules),
            "device-access-outside",
        ),
        (false, None, ""),
    ] {
        macropad.access_denied = denied;
        macropad.access_hint = hint;
        publish_devices(&ui, Ok(found(vec![macropad.clone()])));
        let rows = dialog.get_rows();
        assert_eq!(rows.row_count(), 1);
        let row = rows.row_data(0).unwrap();
        assert_eq!(row.node.path, macropad.path.as_str());
        assert_eq!(row.node.access_hint.id, message);
        assert_eq!(row.node.denied, denied);
        assert!(row.node.supported && !row.selected);
        dialog.invoke_toggle(row);
        assert_eq!(dialog.get_rows().row_data(0).unwrap().selected, !denied);
    }
}

#[test]
fn discovery_failure_preserves_last_success_and_recovery_clears_the_error() {
    let (_dir, _document, ui) = bound_settings();
    let e = ui.global::<SettingsEditor>();
    publish_devices(&ui, Ok(found(input_devices())));
    let previous: Vec<_> = e.get_input_devices().iter().collect();
    e.set_devices_loading(true);
    publish_devices(&ui, Err("access denied".into()));
    assert!(!e.get_devices_loading());
    assert_eq!(e.get_input_devices().iter().collect::<Vec<_>>(), previous);
    assert_eq!(
        e.get_device_discovery_error().id,
        if cfg!(target_os = "linux") {
            "input-discovery-failed"
        } else {
            "mapper-unsupported"
        }
    );
    publish_devices(&ui, Ok(found(Vec::new())));
    assert_eq!(e.get_input_devices().row_count(), 0);
    assert_eq!(e.get_device_discovery_error().id, "");
}

#[test]
fn partially_denied_discovery_lists_open_devices_and_reports_access() {
    let (_dir, _document, ui) = bound_settings();
    let e = ui.global::<SettingsEditor>();
    let mut discovery = found(input_devices());
    discovery
        .unavailable
        .push(tecloid_core::mapper::devices::UnavailableDevice {
            path: "/dev/input/event3".into(),
            error: "open /dev/input/event3: Permission denied".into(),
            denied: true,
        });
    publish_devices(&ui, Ok(discovery));
    assert_eq!(e.get_input_devices().row_count(), 3);
    assert_eq!(
        e.get_device_discovery_error().id,
        "input-access-input-denied"
    );
}

#[test]
fn mapper_start_saves_valid_drafts_and_routes_invalid_drafts_to_settings() {
    let (_dir, document, ui) = bound_settings();
    let e = ui.global::<SettingsEditor>();
    e.set_hold_timeout("350".into());
    assert!(super::super::prepare_mapper_start(&ui));
    assert_eq!(document.read().settings().default_hold_timeout_ms, 350);
    e.set_hold_timeout("".into());
    ui.set_page(crate::ui::Page::Keymaps);
    assert!(!super::super::prepare_mapper_start(&ui));
    assert_eq!(ui.get_page(), crate::ui::Page::Settings);
    assert_eq!(e.get_tab(), crate::ui::SettingsTab::KeyBehavior);
    assert_eq!(document.read().settings().default_hold_timeout_ms, 350);
}

#[test]
fn about_tab_exposes_package_version() {
    let (_dir, _document, ui) = bound_settings();
    let e = ui.global::<SettingsEditor>();
    assert_eq!(e.get_app_version().as_str(), env!("CARGO_PKG_VERSION"));
}
