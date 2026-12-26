mod support;
use slint::{ComponentHandle, Model};
use slint_shell::ui::{
    ActionPicker, DragDrop, MenuEditor, MenuKind, Page, PickerBehavior, PickerCategory,
    PickerTarget, SettingsEditor, Theme,
};
use std::time::Duration;
use support::quick_action;
use support::{Fixture, wait_until};

/// Locate the actual control after keymap, independent of toolbars and translations.
fn control_center(
    ui: &slint_shell::ui::SettingsWindow,
    property: i_slint_core::accessibility::AccessibleStringProperty,
    value: &str,
) -> (f32, f32) {
    use i_slint_core::{item_tree::ItemRc, window::WindowInner};
    let window = WindowInner::from_pub(ui.window());
    window.ensure_tree_instantiated();
    let mut pending = vec![ItemRc::new_root(window.component())];
    while let Some(item) = pending.pop() {
        if !item.is_visible() {
            continue;
        }
        if item.accessible_string_property(property).as_deref() == Some(value) {
            let geometry = item.geometry();
            let origin = item.map_to_window(geometry.origin);
            return (
                origin.x + geometry.width() / 2.,
                origin.y + geometry.height() / 2.,
            );
        }
        let mut child = item.first_child();
        while let Some(next) = child {
            child = next.next_sibling();
            pending.push(next);
        }
    }
    panic!("menu control not found: {value}");
}

fn check_cell_shortcuts(ui: &slint_shell::ui::SettingsWindow) {
    use i_slint_core::accessibility::AccessibleStringProperty::ItemIndex;
    use slint::platform::{Key, PointerEventButton, WindowEvent};
    use slint::winit_030::winit::dpi::PhysicalPosition;
    use slint::winit_030::winit::event::{
        DeviceId, ElementState, MouseButton, WindowEvent as NativeEvent,
    };
    use slint_shell::{pages::WindowInput, ui::KeyboardFocus};

    let input = WindowInput::default();
    let click = |index: i32| {
        let (x, y) = control_center(ui, ItemIndex, &index.to_string());
        let position = slint::LogicalPosition::new(x, y);
        let scale = f64::from(ui.window().scale_factor());
        input.observe(
            ui,
            &NativeEvent::CursorMoved {
                device_id: DeviceId::dummy(),
                position: PhysicalPosition::new(f64::from(x) * scale, f64::from(y) * scale),
            },
        );
        ui.window()
            .dispatch_event(WindowEvent::PointerMoved { position });
        for (state, event) in [
            (
                ElementState::Pressed,
                WindowEvent::PointerPressed {
                    position,
                    button: PointerEventButton::Left,
                },
            ),
            (
                ElementState::Released,
                WindowEvent::PointerReleased {
                    position,
                    button: PointerEventButton::Left,
                },
            ),
        ] {
            assert!(!input.observe(
                ui,
                &NativeEvent::MouseInput {
                    device_id: DeviceId::dummy(),
                    state,
                    button: MouseButton::Left,
                }
            ));
            ui.window().dispatch_event(event);
        }
        // The native event observer schedules this for after pointer dispatch.
        ui.global::<KeyboardFocus>().invoke_reset_pointer_focus();
        assert_eq!(ui.global::<MenuEditor>().get_selected_cell(), index);
    };
    let shortcut = |letter: &str| {
        for text in [Key::Control.into(), letter.into()] {
            ui.window().dispatch_event(WindowEvent::KeyPressed { text });
        }
        for text in [letter.into(), Key::Control.into()] {
            ui.window()
                .dispatch_event(WindowEvent::KeyReleased { text });
        }
    };
    let editor = ui.global::<MenuEditor>();
    for kind in [MenuKind::Emoji, MenuKind::Quick] {
        ui.invoke_navigate(Page::Menus, kind);
        editor.invoke_add_page("Cell shortcut test".into());
        editor.invoke_select_cell(0);
        let value = if kind == MenuKind::Emoji {
            editor.set_value("🙂".into());
            editor.invoke_set_cell();
            "🙂"
        } else {
            editor.invoke_set_action(0, "text:shortcut".into(), "Shortcut".into());
            "text:shortcut"
        };
        let cell_value = |index| editor.get_cells().row_data(index).unwrap().value;
        click(0);
        shortcut("c");
        click(1);
        shortcut("v");
        assert_eq!(cell_value(0), value);
        assert_eq!(cell_value(1), value);
        shortcut("x");
        click(2);
        shortcut("v");
        assert_eq!(cell_value(1), "");
        assert_eq!(cell_value(2), value);
        shortcut("x");
        ui.window().dispatch_event(WindowEvent::KeyPressed {
            text: Key::Escape.into(),
        });
        click(1);
        shortcut("v");
        assert_eq!(cell_value(1), "");
        assert_eq!(cell_value(2), value);
    }
}

fn snapshot_emoji_library(ui: &slint_shell::ui::SettingsWindow) {
    use i_slint_core::accessibility::AccessibleStringProperty::{ItemIndex, Label};
    use slint::platform::{PointerEventButton, WindowEvent};
    use slint_shell::ui::NotificationCenter;

    let notifications = ui.global::<NotificationCenter>();
    let toasts: Vec<_> = notifications.get_items().iter().collect();
    for toast in toasts {
        notifications.invoke_dismiss(toast.token);
    }
    ui.invoke_navigate(Page::Menus, MenuKind::Emoji);
    let editor = ui.global::<MenuEditor>();
    editor.invoke_add_page("Emoji glyphs".into());
    for (index, value) in [
        "",
        "⌄",
        "✕",
        "⌥",
        "⌫",
        "≽^•⩊•^≼",
        "(っ◕‿◕)っ",
        "(╯ರ ~ ರ）╯︵ ┻━┻ ",
        "(ﾉ◕ヮ◕)ﾉ*:･ﾟ✧",
        "🙂",
    ]
    .into_iter()
    .enumerate()
    {
        editor.invoke_select_cell(index as i32);
        editor.set_value(value.into());
        editor.invoke_set_cell();
    }
    // Capture the palette both before and after scrolling to its lower sections.
    support::snapshot(ui, "emoji-library-color");
    let (x, y) = control_center(ui, Label, "😀");
    let position = slint::LogicalPosition::new(x, y);
    let scroll = |delta_y| {
        ui.window().dispatch_event(WindowEvent::PointerScrolled {
            position,
            delta_x: 0.0,
            delta_y,
        })
    };
    scroll(-10000.0);
    support::snapshot(ui, "emoji-library-kaomoji");
    scroll(460.0);
    support::snapshot(ui, "emoji-library-symbols");
    let (x, y) = control_center(ui, Label, "⌃");
    let position = slint::LogicalPosition::new(x, y);
    let preview_position = slint::LogicalPosition::new(x - 30.0, y + 30.0);
    ui.window()
        .dispatch_event(WindowEvent::PointerMoved { position });
    ui.window().dispatch_event(WindowEvent::PointerPressed {
        position,
        button: PointerEventButton::Left,
    });
    ui.window().dispatch_event(WindowEvent::PointerMoved {
        position: preview_position,
    });
    support::snapshot(ui, "emoji-library-drag");
    let (x, y) = control_center(ui, ItemIndex, "0");
    let position = slint::LogicalPosition::new(x, y);
    ui.window()
        .dispatch_event(WindowEvent::PointerMoved { position });
    ui.window().dispatch_event(WindowEvent::PointerReleased {
        position,
        button: PointerEventButton::Left,
    });
    assert_eq!(editor.get_cells().row_data(0).unwrap().value, "⌃");
    assert!(editor.invoke_show_page());
    editor.set_preview_visible(true);
    support::snapshot(ui, "emoji-library-popup");
    editor.set_preview_visible(false);
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let Fixture {
        dir: _dir,
        paths,
        document,
        ui,
    } = Fixture::new()?;
    let development = ui.global::<slint_shell::ui::SettingsEditor>();
    development.set_in_development(true);
    development.invoke_save();
    ui.global::<slint_shell::ui::AppState>()
        .set_in_development(true);
    ui.set_page(Page::Menus);
    ui.global::<Theme>().invoke_apply();
    let e = ui.global::<MenuEditor>();
    let loaded = || document.read();
    // Commands are allowed per library keymap, so save the edited one first.
    document.edit_library(|config| config.save_current_keymap_as("Menus"))?;
    let allow_commands = |allowed: bool| {
        ui.global::<SettingsEditor>()
            .invoke_set_commands_allowed("user:Menus".into(), allowed);
        assert_eq!(document.read().settings().commands_enabled(), allowed);
    };

    e.invoke_open(MenuKind::Emoji);
    let cells = e.get_cells();
    document.edit(slint_shell::document::View::Layers, |config| {
        config.create_layer("Navigation", "")
    })?;
    assert!(
        e.get_cells() == cells,
        "unrelated edits must retain the menu model"
    );
    e.set_value("Привет 👋".into());
    e.invoke_set_cell();
    e.set_page_name("Мои эмоджи".into());
    e.invoke_rename_page();
    wait_until("menu autosave", || !e.get_has_unsaved_changes());
    assert_eq!(loaded().keymap().emoji_pages[0].cells["KeyQ"], "Привет 👋");
    assert_eq!(loaded().keymap().emoji_pages[0].name, "Мои эмоджи");
    e.invoke_add_page("Страница 2".into());
    assert_eq!(e.get_selected_page(), 1);
    e.set_value("✨".into());
    e.invoke_set_cell();
    e.invoke_move_cell(1, 0, 2);
    assert_eq!(loaded().keymap().emoji_pages[1].cells["KeyE"], "✨");
    e.invoke_select_page(0);
    e.invoke_swap_cell(1, 2, 0);
    assert_eq!(loaded().keymap().emoji_pages[0].cells["KeyQ"], "✨");
    assert_eq!(loaded().keymap().emoji_pages[1].cells["KeyE"], "Привет 👋");
    e.invoke_swap_cell(1, 2, 0);
    e.invoke_reorder_page(1, 0);
    assert_eq!(e.get_selected_page(), 1);
    e.invoke_reorder_page(0, 1);
    e.invoke_select_page(1);
    e.invoke_reorder_page(1, 0);
    assert_eq!(loaded().keymap().emoji_pages[0].cells["KeyE"], "✨");
    e.invoke_select_cell(2);
    e.invoke_clear_cell();
    assert!(!loaded().keymap().emoji_pages[0].cells.contains_key("KeyE"));
    e.invoke_remove_page();
    assert_eq!(loaded().keymap().emoji_pages.len(), 1);
    // The only page is cleared instead of removed, and keeps its id.
    let id = loaded().keymap().emoji_pages[0].id.clone();
    e.set_value("\u{a0}".into());
    e.invoke_set_cell();
    wait_until("menu autosave", || !e.get_has_unsaved_changes());
    assert_eq!(loaded().keymap().emoji_pages[0].cells["KeyQ"], "\u{a0}");
    assert!(!e.get_only_page_empty());
    e.invoke_remove_page();
    assert_eq!(loaded().keymap().emoji_pages[0].id, id);
    assert!(loaded().keymap().emoji_pages[0].cells.is_empty());
    assert!(e.get_only_page_empty());

    assert!(!loaded().settings().commands_enabled());
    allow_commands(true);
    let picker = ui.global::<ActionPicker>();
    picker.invoke_open(PickerTarget::QuickAction, 0, "".into(), false);
    picker.invoke_select_behavior(PickerBehavior::Action);
    picker.set_category(PickerCategory::Commands);
    picker.set_command_name("Привет".into());
    picker.set_command_script("printf hello".into());
    picker.invoke_edit_command();
    picker.invoke_dismiss_picker();
    assert!(loaded().keymap().commands.is_empty());
    picker.invoke_open(PickerTarget::QuickAction, 0, "".into(), false);
    picker.invoke_select_behavior(PickerBehavior::Action);
    picker.set_category(PickerCategory::Commands);
    picker.set_command_name("Привет".into());
    picker.set_command_script("printf hello".into());
    picker.invoke_edit_command();
    let reference = picker.get_value().to_string();
    picker.invoke_apply();
    assert_eq!(loaded().keymap().commands.len(), 1);
    assert_eq!(quick_action(loaded().keymap(), 0, "KeyQ"), reference);
    allow_commands(false);
    picker.invoke_open(
        PickerTarget::QuickAction,
        0,
        reference.clone().into(),
        false,
    );
    assert!(!picker.get_commands_enabled());
    assert_eq!(picker.get_notice().id.as_str(), "commands-disabled");
    assert_eq!(loaded().keymap().commands.len(), 1);
    picker.invoke_dismiss_picker();
    allow_commands(true);
    e.invoke_open(MenuKind::Quick);
    assert_eq!(e.get_selected_cell(), 0);
    assert_eq!(
        e.get_cells().row_data(0).unwrap().category,
        PickerCategory::Commands,
        "a quick action cell shows the icon of its action's category"
    );
    e.invoke_set_action(0, reference.clone().into(), "Привет".into());
    assert_eq!(e.get_name().as_str(), "Привет");
    e.set_name("Запуск".into());
    e.invoke_set_name();
    wait_until("menu autosave", || !e.get_has_unsaved_changes());
    e.invoke_set_action(1, "text:Здравствуйте".into(), "".into());
    e.invoke_move_cell(0, 1, 2);
    e.invoke_add_page("Second".into());
    e.invoke_move_cell(0, 2, 4);
    assert_eq!(
        quick_action(loaded().keymap(), 1, "KeyT"),
        "text:Здравствуйте"
    );
    assert!(quick_action(loaded().keymap(), 0, "KeyE").is_empty());
    e.invoke_reorder_page(1, 0);
    assert_eq!(e.get_selected_page(), 0);
    e.invoke_select_page(1);
    e.invoke_move_cell(0, 4, 2);
    e.invoke_reorder_page(1, 0);
    let keymap = loaded().keymap().clone();
    assert_eq!(quick_action(&keymap, 0, "KeyE"), "text:Здравствуйте");
    assert_eq!(
        keymap.quick_action_pages[0].cells["KeyE"].name,
        "text:Здравствуйте"
    );
    let menus = slint_shell::popup_model::ConfiguredMenus { keymap };
    assert_eq!(menus.quick_labels(0)[0], "Запуск");
    assert_eq!(menus.quick_cell(0, 0).as_deref(), Some(reference.as_str()));
    e.invoke_set_action(0, "macro:missing".into(), "".into());
    assert_ne!(e.get_status().id.as_str(), "");
    assert_eq!(
        quick_action(loaded().keymap(), 0, "KeyQ"),
        reference.as_str()
    );
    e.invoke_open(MenuKind::Quick);
    assert_eq!(e.get_cells().row_count(), 15);
    assert_eq!(e.get_value().as_str(), "macro:missing");
    assert!(e.get_has_unsaved_changes());
    assert!(!e.invoke_flush_pending());
    e.invoke_refresh();
    paths.save_config(r#"{"version":1}"#)?;
    e.set_name("Updated".into());
    e.invoke_set_name();
    wait_until("menu autosave", || !e.get_has_unsaved_changes());
    // Manual config changes do not prevent edits in the running application.
    assert_eq!(e.get_status().id.as_str(), "");
    assert_eq!(e.get_name().as_str(), "Updated");
    allow_commands(true);

    document.edit(slint_shell::document::View::Shell, |config| {
        config.save_command(tecloid_core::config::model::Command {
            id: reference.trim_start_matches("cmd:").into(),
            name: "Плеер".into(),
            posix_script: "playerctl play-pause".into(),
            powershell_script: "Write-Output 'play-pause'".into(),
            working_directory: None,
        })
    })?;
    e.invoke_open(MenuKind::Quick);
    e.invoke_set_action(0, reference.clone().into(), "Плеер".into());
    e.invoke_set_action(6, "Ctrl+KeyC".into(), "Ctrl+KeyC".into());
    assert_eq!(
        quick_action(document.read().keymap(), 0, "KeyS"),
        "Ctrl+KeyC"
    );
    // A pending menu draft merges edits from another page before saving.
    e.invoke_open(MenuKind::Emoji);
    e.set_page_name("Pending emoji".into());
    e.invoke_rename_page();
    document.edit(slint_shell::document::View::Layers, |config| {
        config.create_layer("Pending layer", "")
    })?;
    assert!(e.invoke_flush_pending());
    assert_eq!(
        document.read().keymap().emoji_pages[0].name,
        "Pending emoji"
    );
    assert!(
        document
            .read()
            .keymap()
            .layers
            .iter()
            .any(|layer| layer.name == "Pending layer")
    );
    let library = ui.global::<slint_shell::ui::KeymapLibrary>();
    library.invoke_save_as("Menu draft regression".into());
    e.set_value("Saved immediately".into());
    e.invoke_set_cell();
    library.invoke_save_current();
    let saved = document.read().load_keymap("user:Menu draft regression")?;
    assert_eq!(saved.emoji_pages[0].cells["KeyQ"], "Saved immediately");
    // Conflicts keep the draft and prevent a misleading successful library save.
    e.set_page_name("Conflicting draft".into());
    e.invoke_rename_page();
    document.edit(slint_shell::document::View::Shell, |config| {
        config.update_keymap(|keymap| keymap.emoji_pages[0].name = "Other writer".into())
    })?;
    assert!(!e.invoke_flush_pending());
    assert_eq!(e.get_page_name(), "Conflicting draft");
    library.invoke_save_current();
    assert_eq!(
        document
            .read()
            .load_keymap("user:Menu draft regression")?
            .emoji_pages[0]
            .name,
        saved.emoji_pages[0].name
    );
    e.invoke_refresh();
    assert!(!e.get_has_unsaved_changes());
    e.invoke_open(match std::env::var("TECLOID_MENUS_PAGE").as_deref() {
        Ok("1") => MenuKind::Quick,
        _ => MenuKind::Emoji,
    });
    // Preview flushes the edited keymap immediately; validation blocks opening.
    if e.get_kind() == MenuKind::Emoji {
        e.set_value("Preview 🙂".into());
        e.invoke_set_cell();
        assert!(e.invoke_show_page());
        assert!(!e.get_has_unsaved_changes());
        assert_eq!(loaded().keymap().emoji_pages[0].cells["KeyQ"], "Preview 🙂");
        e.set_value(
            "🙂"
                .repeat(tecloid_core::config::limits::MAX_TEXT_BYTES / 4 + 1)
                .into(),
        );
        e.invoke_set_cell();
        assert!(!e.invoke_show_page());
        e.invoke_refresh();
    }
    if std::env::var_os("TECLOID_MENUS_PREVIEW").is_some() {
        assert!(e.invoke_show_page());
        e.set_preview_visible(true);
    }
    slint::select_bundled_translation("ru")?;
    ui.window().set_size(slint::LogicalSize::new(1120.0, 760.0));
    ui.show()?;
    if std::env::var_os("TECLOID_MENUS_DND").is_some() {
        use slint::platform::{PointerEventButton, WindowEvent};
        e.invoke_open(MenuKind::Emoji);
        e.set_value("сделай всё, что ты рекомендовал".into());
        e.invoke_set_cell();
        e.invoke_flush_pending();
        e.invoke_add_page("Target".into());
        e.invoke_select_page(0);
        let timer = slint::Timer::default();
        let weak = ui.as_weak();
        let document = document.clone();
        let stage = std::cell::Cell::new(0);
        timer.start(slint::TimerMode::Repeated, Duration::from_millis(650), move || {
            let ui = weak.upgrade().unwrap();
            let e = ui.global::<MenuEditor>();
            let at = slint::LogicalPosition::new;
            let press = |x, y| ui.window().dispatch_event(WindowEvent::PointerPressed { position: at(x, y), button: PointerEventButton::Left });
            let move_to = |x, y| ui.window().dispatch_event(WindowEvent::PointerMoved { position: at(x, y) });
            let release = |x, y| ui.window().dispatch_event(WindowEvent::PointerReleased { position: at(x, y), button: PointerEventButton::Left });
            use i_slint_core::accessibility::AccessibleStringProperty::{Id, ItemIndex, Label};
            let tab = |index| control_center(&ui, Id, &format!("tecloid-menu-tab-{index}"));
            let cell = |index| control_center(&ui, ItemIndex, &format!("{index}"));
            match stage.get() {
                0 => {
                    let (x, y) = tab(0); press(x, y);
                    let (x, y) = tab(1); move_to(x, y);
                    assert_eq!(ui.global::<DragDrop>().get_target(), 1);
                    release(x, y);
                }
                1 => {
                    assert_eq!(document.read().keymap().emoji_pages[0].name, "Target");
                    e.invoke_reorder_page(1, 0);
                    e.invoke_select_page(0);
                }
                2 => { let (x, y) = cell(0); press(x, y); let (x, y) = tab(1); move_to(x, y); }
                3 => {
                    assert_eq!(e.get_selected_page(), 1); let (x, y) = cell(1); move_to(x, y);
                    if let Ok(path) = std::env::var("TECLOID_MENUS_DND_SNAPSHOT") {
                        support::write_snapshot(&ui, std::path::Path::new(&path));
                    }
                    release(x, y);
                }
                4 => {
                    assert_eq!(document.read().keymap().emoji_pages[1].cells["KeyW"], "сделай всё, что ты рекомендовал");
                    assert!(!document.read().keymap().emoji_pages[0].cells.contains_key("KeyQ"));
                    e.invoke_select_page(0);
                    e.invoke_select_cell(4);
                }
                5 => {
                    let (x, y) = control_center(&ui, Label, "😀"); press(x, y);
                    let (x, y) = cell(3); move_to(x, y); release(x, y);
                    e.invoke_flush_pending();
                }
                6 => {
                    assert_eq!(document.read().keymap().emoji_pages[0].cells["KeyR"], "😀");
                    e.invoke_open(MenuKind::Quick);
                    e.invoke_set_action(0, "text:drag".into(), "Drag".into());
                    e.invoke_add_page("Target".into());
                    e.invoke_select_page(0);
                    e.set_page_name("Source".into()); e.invoke_rename_page(); e.invoke_flush_pending();
                }
                7 => { let (x, y) = cell(0); press(x, y); let (x, y) = tab(1); move_to(x, y); }
                8 => { assert_eq!(e.get_selected_page(), 1); let (x, y) = cell(1); move_to(x, y); release(x, y); }
                9 => {
                    assert_eq!(quick_action(document.read().keymap(), 1, "KeyW"), "text:drag");
                    assert!(quick_action(document.read().keymap(), 0, "KeyQ").is_empty());
                    println!("Menus pointer DnD passed: page reorder, hover switching, emoji palette and cross-page emoji/quick moves");
                    slint::quit_event_loop().unwrap();
                }
                _ => unreachable!(),
            }
            stage.set(stage.get() + 1);
        });
        slint::run_event_loop()?;
        return Ok(());
    }
    let timer = slint::Timer::default();
    let weak = ui.as_weak();
    let appearances = [
        ("light", false, false),
        ("dark", true, false),
        ("high-contrast", false, true),
    ];
    let kinds = [MenuKind::Quick, MenuKind::Emoji];
    let navigation = std::cell::RefCell::new(
        appearances
            .into_iter()
            .flat_map(move |appearance| kinds.map(|kind| (appearance, kind))),
    );
    let check_navigation = std::env::var_os("TECLOID_MENUS_NAV").is_some();
    timer.start(slint::TimerMode::Repeated,Duration::from_millis(700),move || {
        let ui = weak.upgrade().unwrap();
        if check_navigation {
            assert!(!ui.global::<slint_shell::ui::KeyboardFocus>().get_active(), "menu dialog still owns focus");
        }
        if check_navigation && let Some(((appearance, dark, high_contrast), kind)) = navigation.borrow_mut().next() {
            use i_slint_core::accessibility::AccessibleStringProperty::Label;
            use slint::platform::{PointerEventButton, WindowEvent};

            let click = |x, y| {
                let position = slint::LogicalPosition::new(x, y);
                ui.window().dispatch_event(WindowEvent::PointerMoved { position });
                ui.window().dispatch_event(WindowEvent::PointerPressed { position, button: PointerEventButton::Left });
                ui.window().dispatch_event(WindowEvent::PointerReleased { position, button: PointerEventButton::Left });
            };

            let theme = ui.global::<Theme>();
            theme.set_dark(dark);
            theme.set_high_contrast(high_contrast);
            theme.invoke_apply();
            ui.invoke_navigate(Page::Menus, kind);
            let editor = ui.global::<MenuEditor>();
            assert_eq!(editor.get_kind(), kind);
            assert_eq!(ui.get_page(), Page::Menus);
            if editor.get_pages().row_count() == 1 {
                editor.invoke_add_page("Backdrop test".into());
            }
            let pages = editor.get_pages().row_count();
            let (x, y) = control_center(&ui, Label, "Удалить страницу");
            let toolbar_pixel = || {
                let snapshot = ui.window().take_snapshot().unwrap();
                snapshot.as_slice()[5 * snapshot.width() as usize + 5].r
            };
            let before = toolbar_pixel();
            click(x, y);
            assert!(toolbar_pixel() < before, "the scrim must cover the toolbar");
            support::snapshot(&ui, &format!("menu-delete-{kind:?}-{appearance}"));
            click(5.0, 5.0);
            assert_eq!(toolbar_pixel(), before);
            assert_eq!(editor.get_pages().row_count(), pages);
            assert_eq!(ui.get_page(), Page::Menus);
            // Let the event loop restore focus before opening another dialog.
            return;
        }
        if std::env::var_os("TECLOID_MENUS_SCROLL").is_some() {
            ui.window().dispatch_event(slint::platform::WindowEvent::PointerScrolled {
                position: slint::LogicalPosition::new(30.0, 400.0), delta_x: 0.0, delta_y: -600.0,
            });
        }
        if let Ok(path) = std::env::var("TECLOID_MENUS_SNAPSHOT") {
            support::write_snapshot(&ui, std::path::Path::new(&path));
        }
        ui.global::<MenuEditor>().set_preview_visible(false);
        check_cell_shortcuts(&ui);
        if std::env::var_os("TECLOID_EDITOR_SNAPSHOTS").is_some() {
            snapshot_emoji_library(&ui);
        }
        println!("Menus smoke passed: pages, cells, drag moves, command picker, auto-save, validation, conflicts and cell shortcuts");
        slint::quit_event_loop().unwrap();
    });
    slint::run_event_loop()?;
    Ok(())
}
