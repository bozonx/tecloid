//! Real keyboard regressions for modal traversal, activation and focus restoration.
mod support;
use i_slint_core::{
    accessibility::{AccessibleStringProperty, nearest_accessible_item},
    input::FocusReason,
    item_tree::{ItemRc, ParentItemTraversalMode},
    window::WindowInner,
};
use slint::{ComponentHandle, Model, platform::Key};
use slint_shell::{Document, bind_document, ui::*};
use std::{cell::Cell, rc::Rc, time::Duration};
use support::snapshot;
use tecloid_core::storage::StoragePaths;

fn key(ui: &SettingsWindow, key: impl Into<slint::SharedString>) {
    let text = key.into();
    ui.window()
        .dispatch_event(slint::platform::WindowEvent::KeyPressed { text: text.clone() });
    ui.window()
        .dispatch_event(slint::platform::WindowEvent::KeyReleased { text });
}

fn focused(ui: &SettingsWindow) -> ItemRc {
    WindowInner::from_pub(ui.window())
        .focus_item
        .borrow()
        .upgrade()
        .expect("keyboard focus")
}

fn label(ui: &SettingsWindow) -> String {
    WindowInner::from_pub(ui.window())
        .focus_item
        .borrow()
        .upgrade()
        .map(nearest_accessible_item)
        .and_then(|item| item.accessible_string_property(AccessibleStringProperty::Label))
        .unwrap_or_default()
        .to_string()
}

fn tab_to(ui: &SettingsWindow, expected: &str) {
    for _ in 0..400 {
        if label(ui) == expected {
            return;
        }
        key(ui, Key::Tab);
    }
    panic!("Tab did not reach {expected:?}; stopped on {:?}", label(ui));
}

fn check_modal(ui: &SettingsWindow) {
    WindowInner::from_pub(ui.window()).ensure_tree_instantiated();
    let mut parent = Some(focused(ui));
    let boundary = loop {
        let item = parent.expect("dialog has a named focus boundary");
        if item.accessible_role() == i_slint_core::items::AccessibleRole::Groupbox {
            break item;
        }
        parent = item.parent_item(ParentItemTraversalMode::FindAllParents);
    };
    // A removed dynamic control may leave no focused item before the next key.
    let current = focused(ui);
    WindowInner::from_pub(ui.window()).set_focus_item(&current, false, FocusReason::Programmatic);
    // Traversal must not reach global navigation or controls of the settings page.
    for backwards in [false, true] {
        if backwards {
            ui.window()
                .dispatch_event(slint::platform::WindowEvent::KeyPressed {
                    text: Key::Shift.into(),
                });
        }
        for _ in 0..180 {
            let previous = label(ui);
            key(ui, Key::Tab);
            let name = label(ui);
            let mut current = WindowInner::from_pub(ui.window())
                .focus_item
                .borrow()
                .upgrade();
            assert!(
                current.is_some(),
                "modal lost focus after {previous:?} (backwards={backwards})"
            );
            let mut inside = false;
            while let Some(item) = current {
                if item == boundary {
                    inside = true;
                    break;
                }
                current = item.parent_item(ParentItemTraversalMode::FindAllParents);
            }
            assert!(inside, "modal focus escaped its subtree to {name}");
            assert!(
                ![
                    "Keymaps",
                    "Settings",
                    "Start",
                    "Stop",
                    "Keyboard device",
                    "Mouse device"
                ]
                .contains(&name.as_str()),
                "modal leaked to {name}"
            );
        }
        if backwards {
            ui.window()
                .dispatch_event(slint::platform::WindowEvent::KeyReleased {
                    text: Key::Shift.into(),
                });
        }
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    support::log_navigation();
    let dir = tempfile::tempdir()?;
    let paths = StoragePaths::new(dir.path().join("settings"), dir.path().join("data"));
    // Seed the library before loading its catalogue. The entries exceed the menu viewport.
    let keymap_text = tecloid_core::config::keymap_file::serialize(
        &tecloid_core::config::model::KeymapPreset::initial(),
    );
    for index in 0..40 {
        paths.save_user_keymap(&format!("Menu regression {index:02}"), &keymap_text, false)?;
    }
    let document = Document::load(paths)?;
    let ui = SettingsWindow::new()?;
    bind_document(&ui, &document);
    ui.global::<AppState>()
        .set_is_linux(cfg!(target_os = "linux"));
    ui.global::<AppState>().set_mapper_supported(true);
    ui.global::<AppState>().set_in_development(true);
    ui.global::<SettingsEditor>().set_in_development(true);
    ui.global::<KeymapLibrary>().invoke_set_automatic(false);
    ui.global::<KeymapLibrary>().invoke_create(
        "Keyboard regression".into(),
        "".into(),
        KeymapSource::Bundled,
        0,
    );
    // Keep live device discovery from replacing the keyboard fixtures.
    ui.global::<SettingsEditor>().on_refresh_devices(|| {});
    let game_choice = Rc::new(Cell::new(None));
    let choice = game_choice.clone();
    ui.global::<AppState>()
        .on_set_game_control(move |control| choice.set(Some(control)));
    let help_opened = Rc::new(Cell::new(0_u32));
    let help_counter = help_opened.clone();
    ui.global::<AppState>()
        .on_open_help(move || help_counter.set(help_counter.get() + 1));
    ui.show()?;
    ui.window().set_size(slint::LogicalSize::new(1120., 760.));
    let weak = ui.as_weak();
    let step = Cell::new(0);
    let initiator = Rc::new(std::cell::RefCell::new(None));
    let timer = slint::Timer::default();
    timer.start(slint::TimerMode::Repeated, Duration::from_millis(180), move || {
        let ui = weak.unwrap();
        let stage = step.get();
        println!("keyboard stage {stage}: {:?}", label(&ui));
        step.set(stage + 1);
        match stage {
            0 => { ui.invoke_navigate(Page::Settings, MenuKind::Emoji); ui.global::<SettingsEditor>().set_tab(SettingsTab::Mapper); }
            1 => {
                tab_to(&ui, "Settings");
                *initiator.borrow_mut() = Some(focused(&ui).downgrade());
                let dialog = ui.global::<DeviceDialog>();
                dialog.set_nodes(slint::ModelRc::new(slint::VecModel::from(vec![InputNode {
                    label: "Regression keyboard".into(), path: "/dev/input/regression-not-real".into(), keyboard: true, supported: true, ..Default::default()
                }, InputNode {
                    label: "Second regression keyboard".into(), path: "/dev/input/regression-second-not-real".into(), keyboard: true, supported: true, ..Default::default()
                }])));
                dialog.invoke_begin();
            }
            2 => {
                assert_eq!(label(&ui), "Search devices");
                check_modal(&ui);
                assert!(ui.global::<DeviceDialog>().get_open());
                assert!(ui.global::<SettingsEditor>().get_keyboard_device_path().is_empty());
                tab_to(&ui, "Regression keyboard");
                key(&ui, Key::Space);
                assert!(ui.global::<DeviceDialog>().get_rows().iter().any(|row| row.node.label == "Regression keyboard" && row.selected));
                tab_to(&ui, "Second regression keyboard");
                key(&ui, Key::Space);
                assert_eq!(ui.global::<DeviceDialog>().get_rows().iter().filter(|row| row.selected).count(), 2);
                assert!(ui.global::<SettingsEditor>().get_keyboard_device_path().is_empty());
                let mut close = Vec::new();
                for _ in 0..80 {
                    key(&ui, Key::Tab);
                    if matches!(label(&ui).as_str(), "Close" | "Cancel") && !close.contains(&focused(&ui)) {
                        close.push(focused(&ui));
                    }
                }
                assert_eq!(close.len(), 2);
                let header = close.iter().min_by(|a, b| {
                    let y = |item: &ItemRc| {
                        let item = nearest_accessible_item(item.clone());
                        item.map_to_window(item.geometry().center()).y
                    };
                    y(a).total_cmp(&y(b))
                }).unwrap();
                for _ in 0..80 {
                    if focused(&ui) == *header { break; }
                    key(&ui, Key::Tab);
                }
                assert_eq!(focused(&ui), *header);
                key(&ui, Key::Escape);
                assert!(!ui.global::<DeviceDialog>().get_open());
            }
            3 => {
                assert!(!ui.global::<KeyboardFocus>().get_active());
                assert_eq!(focused(&ui), initiator.borrow().as_ref().unwrap().upgrade().unwrap());
                ui.invoke_navigate(Page::Layers, MenuKind::Emoji);
            }
            4 => {
                tab_to(&ui, "QWERTY");
                key(&ui, Key::RightArrow);
                assert_eq!(ui.global::<LayersEditor>().get_label_mode(), LabelMode::Code);
                snapshot(&ui, "keyboard-button-group");
                key(&ui, Key::Return);
                assert_eq!(ui.global::<LayersEditor>().get_label_mode(), LabelMode::Code);
                ui.global::<LayersEditor>().invoke_open_dialog(LayerDialog::Create);
            }
            5 => { check_modal(&ui); key(&ui, Key::Escape); }
            6 => { ui.invoke_navigate(Page::Rules, MenuKind::Emoji); ui.global::<RulesEditor>().invoke_open_dialog(0, RuleDialog::Conditions); }
            7 => {
                check_modal(&ui);
                tab_to(&ui, "Close");
                *initiator.borrow_mut() = Some(focused(&ui).downgrade());
                ui.global::<AppEntryDialog>().invoke_open("firefox".into(), false, 0);
            }
            8 => { check_modal(&ui); snapshot(&ui, "keyboard-nested-dialog"); key(&ui, Key::Escape); }
            9 => {
                assert!(ui.global::<KeyboardFocus>().get_active());
                assert_eq!(focused(&ui), initiator.borrow().as_ref().unwrap().upgrade().unwrap());
                key(&ui, Key::Escape);
            }
            10 => {
                assert!(!ui.global::<KeyboardFocus>().get_active());
                ui.invoke_navigate(Page::Settings, MenuKind::Emoji);
                ui.global::<SettingsEditor>().set_tab(SettingsTab::KeyBehavior);
            }
            11 => {
                // The first info button on this page explains a timing parameter.
                for _ in 0..400 {
                    let name = label(&ui);
                    if name.len() > 100 { break; }
                    key(&ui, Key::Tab);
                }
                assert!(label(&ui).len() > 100, "InfoTip is reachable by Tab");
                *initiator.borrow_mut() = Some(focused(&ui).downgrade());
                key(&ui, Key::Return);
                assert!(!WindowInner::from_pub(ui.window()).active_popups().is_empty(), "InfoTip opens on Enter");
                snapshot(&ui, "keyboard-info-tip");
            }
            12 => { key(&ui, Key::Escape); }
            13 => {
                assert!(WindowInner::from_pub(ui.window()).active_popups().is_empty());
                assert_eq!(focused(&ui), initiator.borrow().as_ref().unwrap().upgrade().unwrap());
                key(&ui, Key::F1);
                assert_eq!(help_opened.get(), 1, "F1 requests contextual documentation");
                assert!(WindowInner::from_pub(ui.window()).active_popups().is_empty());
            }
            14 => {}
            15 => {
                assert!(WindowInner::from_pub(ui.window()).active_popups().is_empty());
                tab_to(&ui, "Game mode: Auto. ");
                key(&ui, Key::Return);
            }
            16 => {
                key(&ui, Key::DownArrow);
                assert!(label(&ui).starts_with("On"), "menu arrows move accessible focus");
                key(&ui, Key::Return);
                assert_eq!(game_choice.get(), Some(GameModeControl::On), "menu Enter activates the Tab-focused row");
                ui.global::<ActionPicker>().invoke_open(PickerTarget::LayerAction, 0, "".into(), false);
                ui.global::<ActionPicker>().invoke_select_behavior(PickerBehavior::Action);
                ui.global::<ActionPicker>().invoke_select_category(PickerCategory::Modifiers);
            }
            17 => {
                tab_to(&ui, "Modifiers");
                for _ in 0..30 {
                    if label(&ui) == "Text" { break; }
                    key(&ui, Key::DownArrow);
                }
                assert_eq!(label(&ui), "Text");
                key(&ui, Key::Return);
                assert_eq!(ui.global::<ActionPicker>().get_category(), PickerCategory::Text);
                key(&ui, Key::Escape);
                assert!(!ui.global::<ActionPicker>().get_opened(), "Escape closes the picker after selecting a category");
            }
            18 => {
                ui.invoke_navigate(Page::Menus, MenuKind::Emoji);
                let menu = ui.global::<MenuEditor>();
                menu.invoke_select_cell(0);
                menu.set_value("α".into());
                menu.invoke_set_cell();
            }
            19 => {
                let menu = ui.global::<MenuEditor>();
                let source = menu.get_cells().row_data(0).unwrap();
                let target = menu.get_cells().row_data(1).unwrap();
                tab_to(&ui, &format!("{} {}", source.key, source.value));
                key(&ui, Key::Return);
                assert_eq!(menu.get_selected_cell(), 0);
                ui.window().dispatch_event(slint::platform::WindowEvent::KeyPressed { text: Key::Control.into() });
                key(&ui, "x");
                ui.window().dispatch_event(slint::platform::WindowEvent::KeyReleased { text: Key::Control.into() });
                assert_eq!(menu.get_keyboard_source_cell(), 0, "Ctrl+X marks the focused source");
                key(&ui, Key::RightArrow);
                assert_eq!(label(&ui), format!("{} {}", target.key, target.value));
                ui.window().dispatch_event(slint::platform::WindowEvent::KeyPressed { text: Key::Control.into() });
                key(&ui, "v");
                ui.window().dispatch_event(slint::platform::WindowEvent::KeyReleased { text: Key::Control.into() });
                assert_eq!(menu.get_keyboard_source_cell(), -1, "Ctrl+V consumes the marked source");
                assert_eq!(menu.get_cells().row_data(1).unwrap().value, source.value);
                assert!(menu.get_cells().row_data(0).unwrap().value.is_empty(), "cut clears the source cell");
                snapshot(&ui, "keyboard-menu-transfer");
                menu.invoke_add_page("Keyboard second".into());
            }
            20 => {
                let menu = ui.global::<MenuEditor>();
                let first = menu.get_pages().row_data(0).unwrap();
                let tab = if first.is_empty() { "1".to_string() } else { format!("1 · {first}") };
                let last = menu.get_pages().row_data(menu.get_selected_page() as usize).unwrap();
                let selected_tab = format!("{} · {}", menu.get_selected_page() + 1, last);
                tab_to(&ui, &selected_tab);
                key(&ui, Key::Home);
                assert_eq!(label(&ui), tab);
                ui.window().dispatch_event(slint::platform::WindowEvent::KeyPressed { text: Key::Alt.into() });
                key(&ui, Key::RightArrow);
                ui.window().dispatch_event(slint::platform::WindowEvent::KeyReleased { text: Key::Alt.into() });
                assert_eq!(menu.get_pages().row_data(1).unwrap(), first);
            }
            21 => {
                let first = ui.global::<MenuEditor>().get_pages().row_data(1).unwrap();
                let expected = if first.is_empty() { "2".to_string() } else { format!("2 · {first}") };
                assert_eq!(label(&ui), expected, "keyboard reorder follows the moved page");
                let name = ui.global::<KeymapLibrary>().get_active_label();
                let label = if name.is_empty() { "No active keymap".to_string() } else { format!("Active: {name}") };
                tab_to(&ui, &label);
                *initiator.borrow_mut() = Some(focused(&ui).downgrade());
                key(&ui, Key::Return);
                assert!(!WindowInner::from_pub(ui.window()).active_popups().is_empty());
            }
            22 => {
                snapshot(&ui, "active-menu");
                key(&ui, Key::End);
                assert_eq!(label(&ui), "Menu regression 39");
                let item = focused(&ui);
                let origin = item.map_to_window(item.geometry().origin);
                let size = ui.window().size().to_logical(ui.window().scale_factor());
                assert!(origin.y >= 0. && origin.y + item.geometry().height() <= size.height,
                    "last menu entry must scroll into view");
                let mut ancestor = item.parent_item(ParentItemTraversalMode::StopAtPopups);
                let mut checked_viewport = false;
                while let Some(parent) = ancestor {
                    if parent.downcast::<i_slint_core::items::Flickable>().is_some() {
                        let viewport = parent.map_to_window(parent.geometry().origin);
                        assert!(parent.geometry().height() <= 320., "menu viewport must be bounded");
                        assert!(origin.y >= viewport.y - 0.5
                            && origin.y + item.geometry().height() <= viewport.y + parent.geometry().height() + 0.5,
                            "last entry must be visible inside the scrolled menu");
                        checked_viewport = true;
                        break;
                    }
                    ancestor = parent.parent_item(ParentItemTraversalMode::StopAtPopups);
                }
                assert!(checked_viewport, "keymap menu must scroll");
                snapshot(&ui, "active-menu-end");
                key(&ui, Key::Return);
                assert_eq!(ui.global::<KeymapLibrary>().get_active_label(), "Menu regression 39");
            }
            23 => {
                assert_eq!(focused(&ui), initiator.borrow().as_ref().unwrap().upgrade().unwrap());
                ui.invoke_navigate(Page::Layers, MenuKind::Emoji);
            }
            24 => {
                tab_to(&ui, "Keymaps");
                tab_to(&ui, "Close keymap");
                ui.global::<LayersEditor>().set_keyboard_source(0);
                key(&ui, Key::Escape);
                assert_eq!(ui.global::<LayersEditor>().get_keyboard_source(), -1);
                tab_to(&ui, "Layers");
                key(&ui, Key::LeftArrow);
                assert!(label(&ui).starts_with("Rules"));
                assert_eq!(ui.get_page(), Page::Layers, "tabs use manual activation");
                key(&ui, Key::Return);
                assert_eq!(ui.get_page(), Page::Rules);
                key(&ui, Key::Tab);
                assert_eq!(label(&ui), "Close keymap", "Tab exits the entire tab list");
                ui.window().dispatch_event(slint::platform::WindowEvent::KeyPressed { text: Key::Shift.into() });
                key(&ui, Key::Tab);
                ui.window().dispatch_event(slint::platform::WindowEvent::KeyReleased { text: Key::Shift.into() });
                assert!(label(&ui).starts_with("Rules"));
                key(&ui, Key::RightArrow);
                key(&ui, Key::Return);
                assert_eq!(ui.get_page(), Page::Layers);
                let ctrl_key = |k: Key| {
                    ui.window().dispatch_event(slint::platform::WindowEvent::KeyPressed { text: Key::Control.into() });
                    key(&ui, k);
                    ui.window().dispatch_event(slint::platform::WindowEvent::KeyReleased { text: Key::Control.into() });
                };
                let ctrl_shift_tab = || {
                    ui.window().dispatch_event(slint::platform::WindowEvent::KeyPressed { text: Key::Control.into() });
                    ui.window().dispatch_event(slint::platform::WindowEvent::KeyPressed { text: Key::Shift.into() });
                    key(&ui, Key::Tab);
                    ui.window().dispatch_event(slint::platform::WindowEvent::KeyReleased { text: Key::Shift.into() });
                    ui.window().dispatch_event(slint::platform::WindowEvent::KeyReleased { text: Key::Control.into() });
                };
                ctrl_key(Key::PageDown);
                assert_eq!(ui.get_page(), Page::Menus);
                assert_eq!(ui.global::<MenuEditor>().get_kind(), MenuKind::Emoji, "Ctrl+PageDown switches to Emoji");
                ctrl_key(Key::Tab);
                assert_eq!(ui.get_page(), Page::Menus);
                assert_eq!(ui.global::<MenuEditor>().get_kind(), MenuKind::Quick, "Ctrl+Tab switches to Quick actions");
                ctrl_shift_tab();
                assert_eq!(ui.get_page(), Page::Menus);
                assert_eq!(ui.global::<MenuEditor>().get_kind(), MenuKind::Emoji, "Ctrl+Shift+Tab switches back to Emoji");
                ctrl_key(Key::PageUp);
                assert_eq!(ui.get_page(), Page::Layers, "Ctrl+PageUp switches back to Layers");
                ctrl_key(Key::PageUp);
                assert_eq!(ui.get_page(), Page::Rules, "Ctrl+PageUp switches to Rules");
                ctrl_key(Key::PageUp);
                assert!(
                    ui.get_page() == Page::Macros
                        || (ui.get_page() == Page::Menus && ui.global::<MenuEditor>().get_kind() == MenuKind::Quick),
                    "Ctrl+PageUp wraps around from Rules to the last editor tab"
                );
                ctrl_key(Key::PageDown);
                assert_eq!(ui.get_page(), Page::Rules, "Ctrl+PageDown wraps around to Rules");
                ui.invoke_navigate(Page::Settings, MenuKind::Emoji);
                ctrl_key(Key::PageDown);
                assert_eq!(ui.get_page(), Page::Settings, "editor tab shortcuts do not switch away from Settings");
            }
            25 => {
                tab_to(&ui, "Timing");
                key(&ui, Key::End); assert_eq!(label(&ui), "About");
                key(&ui, Key::Home); assert_eq!(label(&ui), "Main");
                key(&ui, Key::DownArrow); assert_eq!(label(&ui), "Mapper");
                key(&ui, Key::UpArrow); assert_eq!(label(&ui), "Main");
                key(&ui, Key::Return);
                assert_eq!(ui.global::<SettingsEditor>().get_tab(), SettingsTab::General);
            }
            26 => { tab_to(&ui, "Language"); key(&ui, Key::Return); }
            27 => {
                let before = ui.global::<SettingsEditor>().get_locale_index();
                key(&ui, Key::Home); key(&ui, Key::DownArrow);
                assert_eq!(label(&ui), "English");
                assert_eq!(ui.global::<SettingsEditor>().get_locale_index(), before, "provisional combo navigation does not save");
                key(&ui, Key::Escape);
                assert_eq!(label(&ui), "Language");
                assert_eq!(ui.global::<SettingsEditor>().get_locale_index(), before);
                for backwards in [false, true] {
                    tab_to(&ui, "Language");
                    key(&ui, Key::Return);
                    key(&ui, Key::Home);
                    key(&ui, Key::DownArrow);
                    assert_eq!(label(&ui), "English");
                    key(&ui, if backwards { Key::Backtab } else { Key::Tab });
                    assert!(WindowInner::from_pub(ui.window()).active_popups().is_empty());
                    assert_eq!(ui.global::<SettingsEditor>().get_locale_index(), before);
                }
                let picker = ui.global::<ActionPicker>();
                picker.invoke_open(PickerTarget::LayerAction, 0, "KeyA".into(), false);
                picker.invoke_select_behavior(PickerBehavior::Action);
                picker.invoke_select_category(PickerCategory::Letters);
                picker.set_query("keyboard-query".into()); picker.invoke_refresh();
            }
            28 => {
                tab_to(&ui, "Search keys and actions");
                key(&ui, Key::Escape);
                assert!(ui.global::<ActionPicker>().get_opened());
                assert!(ui.global::<ActionPicker>().get_query().is_empty());
                key(&ui, Key::Escape);
                assert!(!ui.global::<ActionPicker>().get_opened());
            }
            29 => {
                let picker = ui.global::<ActionPicker>();
                picker.invoke_open(PickerTarget::LayerAction, 0, "KeyA".into(), false);
                picker.invoke_select_behavior(PickerBehavior::Action);
                picker.invoke_select_category(PickerCategory::Letters);
            }
            30 => {
                let picker = ui.global::<ActionPicker>();
                let first = picker.get_items().row_data(0).unwrap();
                let second = picker.get_items().row_data(1).unwrap();
                tab_to(&ui, &first.label);
                let before = focused(&ui);
                key(&ui, Key::RightArrow);
                assert_ne!(focused(&ui), before);
                assert_eq!(label(&ui), second.label.as_str());
                key(&ui, Key::Return);
                assert_eq!(picker.get_value(), second.value);
                assert!(!picker.get_opened(), "Enter applies the focused item");
                println!("PASS: tab-list arrows/Home/End/exit; device edges; ComboBox cancel; Search Escape; picker real focus+Enter; 1440 Tab/Shift+Tab events; device/menu Enter; segmented arrows; modal restoration; InfoTip/F1; scrolling; action categories; menu cell transfer and page reorder; active keymap selector");
                slint::quit_event_loop().unwrap();
            }
            _ => {}, // The quit request may be delivered after one more timer tick.
        }
    });
    slint::run_event_loop()?;
    Ok(())
}
