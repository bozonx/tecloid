//! Draft selection for the Linux device dialog.

use crate::{
    document::{Document, View},
    i18n::Msg,
    ui::{AppState, DeviceDialog, InputNode, InputNodeRow, SettingsEditor, SettingsWindow},
};
use slint::{ComponentHandle, Model, ModelRc, VecModel};
use std::{cell::RefCell, collections::HashSet, rc::Rc};
use tecloid_core::{
    config::model::{DeviceRole, local_device_id},
    mapper::devices::{self, InputDevice},
};

type Selection = Vec<(String, DeviceRole)>;

#[derive(Default)]
struct Draft {
    selection: Selection,
    expanded: HashSet<String>,
    /// Groups already opened because they held a selection when the dialog
    /// opened; a group the user collapses stays collapsed.
    revealed: HashSet<String>,
}

fn saved(document: &Document) -> Selection {
    let config = document.read();
    let settings = config.settings();
    settings
        .input_device_paths
        .iter()
        .cloned()
        .map(|path| (path, DeviceRole::Keyboard))
        .chain(
            settings
                .input_mouse_device_paths
                .iter()
                .cloned()
                .map(|path| (path, DeviceRole::Mouse)),
        )
        .collect()
}

fn model<T: Clone + 'static>(rows: Vec<T>) -> ModelRc<T> {
    ModelRc::new(VecModel::from(rows))
}

fn node(device: &InputDevice) -> InputNode {
    let mouse = device.mouse_issue.is_none();
    let group = device.physical_group.as_ref();
    InputNode {
        path: device.path.as_str().into(),
        label: devices::label(&device.name, &device.path).into(),
        detail: devices::short_path(&device.path).into(),
        group_id: group.map_or("", |group| group.id.as_str()).into(),
        group_label: group.map_or("", |group| group.label.as_str()).into(),
        bulk: group.is_some_and(|group| group.select_together),
        keyboard: device.keyboard_issue.is_none() || device.has_typing_keys,
        mouse,
        touchpad: device.is_touchpad,
        supported: mouse || device.keyboard_issue.is_none(),
        denied: device.access_denied,
        access_hint: device
            .access_hint
            .map_or_else(Default::default, |hint| Msg::DeviceAccess(hint).to_ui()),
        missing: false,
        // Power buttons, lid switches, hotkey nodes: listed but folded away.
        system: !(device.is_keyboard
            || device.is_mouse
            || device.is_touchpad
            || device.hid_keyboard),
    }
}

fn selected(selection: &Selection, path: &str) -> bool {
    selection
        .iter()
        .any(|(saved, _)| devices::same_device(saved, path))
}

fn selected_nodes(available: &[InputNode], selection: &Selection) -> Vec<InputNode> {
    selection
        .iter()
        .filter(|(path, role)| local_device_id(path, *role))
        .map(|(path, role)| {
            available
                .iter()
                .find(|node| devices::same_device(&node.path, path))
                .cloned()
                .unwrap_or_else(|| InputNode {
                    path: path.as_str().into(),
                    label: devices::label("", path).into(),
                    keyboard: *role == DeviceRole::Keyboard,
                    mouse: *role == DeviceRole::Mouse,
                    missing: true,
                    ..Default::default()
                })
        })
        .collect()
}

fn show_summary(dialog: &DeviceDialog, selection: &Selection) {
    dialog.set_summary(model(selected_nodes(
        &dialog.get_nodes().iter().collect::<Vec<_>>(),
        selection,
    )));
}

pub(super) fn refresh_summary(ui: &SettingsWindow, document: &Document) {
    show_summary(&ui.global::<DeviceDialog>(), &saved(document));
}

pub(super) fn publish(ui: &SettingsWindow, devices: &[InputDevice]) {
    if !cfg!(target_os = "linux") {
        return;
    }
    let dialog = ui.global::<DeviceDialog>();
    let mut devices: Vec<_> = devices.iter().collect();
    devices.sort_by_key(|device| {
        let supported = device.mouse_issue.is_none() || device.keyboard_issue.is_none();
        let primary = device.is_keyboard || device.is_mouse || device.is_touchpad;
        (
            !supported,
            device.access_denied,
            device.is_virtual,
            !primary,
        )
    });
    dialog.set_nodes(model(devices.into_iter().map(node).collect()));
    dialog.invoke_rebuild();
}

fn rebuild(dialog: &DeviceDialog, draft: &mut Draft) {
    let all_nodes: Vec<_> = dialog.get_nodes().iter().collect();
    let mut nodes = all_nodes.clone();
    nodes.extend(
        selected_nodes(&[], &draft.selection)
            .into_iter()
            .filter(|missing| {
                !dialog
                    .get_nodes()
                    .iter()
                    .any(|node| devices::same_device(&node.path, &missing.path))
            }),
    );
    let query = dialog.get_query().trim().to_lowercase();
    nodes.retain(|node| {
        let matches_tab = match dialog.get_tab() {
            // The kind tabs list real keyboards and mice; the rest stays
            // under "Other devices" in "All devices".
            1 => node.keyboard && !node.system,
            2 => node.mouse && !node.system,
            _ => true,
        };
        matches_tab
            && (query.is_empty()
                || [&node.label, &node.group_label, &node.path]
                    .into_iter()
                    .any(|text| text.to_lowercase().contains(&query)))
    });
    // "All devices" is a tree of physical devices; the Keyboards and Mice
    // tabs list interfaces flat, the physical device named as a hint.
    let flat = dialog.get_tab() != 0;
    let kind = |node: &InputNode| {
        if flat || node.keyboard {
            0
        } else if node.mouse {
            1
        } else {
            2
        }
    };
    let name = |node: &InputNode| {
        if node.group_label.is_empty() {
            node.label.to_lowercase()
        } else {
            node.group_label.to_lowercase()
        }
    };
    nodes.sort_by_cached_key(|node| {
        (
            name(node),
            node.group_id.to_string(),
            node.label.to_lowercase(),
        )
    });
    // (rows, sort key, system)
    let mut items: Vec<(Vec<InputNodeRow>, (i32, String), bool)> = Vec::new();
    let mut shown = HashSet::new();
    for node in &nodes {
        if !shown.insert(node.path.clone()) {
            continue;
        }
        let children: Vec<_> = nodes
            .iter()
            .filter(|child| !node.group_id.is_empty() && child.group_id == node.group_id)
            .collect();
        if !flat && children.len() > 1 {
            let picked = all_nodes
                .iter()
                .filter(|child| {
                    child.group_id == node.group_id && selected(&draft.selection, &child.path)
                })
                .count();
            // Devices discovered after the dialog opened are revealed once too.
            if !draft.revealed.contains(node.group_id.as_str()) {
                draft.revealed.insert(node.group_id.to_string());
                if picked != 0 {
                    draft.expanded.insert(node.group_id.to_string());
                }
            }
            let expanded = !query.is_empty() || draft.expanded.contains(node.group_id.as_str());
            let eligible = all_nodes.iter().filter(|child| {
                child.group_id == node.group_id && child.supported && !child.denied
            });
            let available_count = eligible.clone().count();
            let selected_count = eligible
                .filter(|child| selected(&draft.selection, &child.path))
                .count();
            let system = children.iter().all(|child| child.system);
            let rank = children.iter().map(|child| kind(child)).min().unwrap_or(2);
            let mut rows = vec![InputNodeRow {
                node: InputNode {
                    group_id: node.group_id.clone(),
                    label: node.group_label.clone(),
                    bulk: node.bulk,
                    supported: available_count != 0,
                    ..Default::default()
                },
                header: true,
                expanded,
                selected: available_count != 0 && available_count == selected_count,
                partial: selected_count != 0 && selected_count != available_count,
                count: children.len() as i32,
                picked: picked as i32,
                ..Default::default()
            }];
            for child in children {
                shown.insert(child.path.clone());
                if expanded {
                    rows.push(InputNodeRow {
                        node: child.clone(),
                        nested: true,
                        selected: selected(&draft.selection, &child.path),
                        ..Default::default()
                    });
                }
            }
            items.push((rows, (rank, name(node)), system));
        } else {
            let hint = if flat && !node.group_label.is_empty() && node.group_label != node.label {
                node.group_label.clone()
            } else {
                Default::default()
            };
            items.push((
                vec![InputNodeRow {
                    node: node.clone(),
                    hint,
                    selected: selected(&draft.selection, &node.path),
                    ..Default::default()
                }],
                (kind(node), name(node)),
                node.system,
            ));
        }
    }
    // Stable order: by kind, then name; members of a physical device stay
    // together. Selection never moves rows.
    items.sort_by(|a, b| a.1.cmp(&b.1));
    let (system, other): (Vec<_>, Vec<_>) = items.into_iter().partition(|item| item.2);
    let mut rows: Vec<_> = other.into_iter().flat_map(|item| item.0).collect();
    if !system.is_empty() {
        let expanded = dialog.get_show_system() || !query.is_empty();
        rows.push(InputNodeRow {
            heading: 1,
            count: system.len() as i32,
            expanded,
            ..Default::default()
        });
        if expanded {
            rows.extend(system.into_iter().flat_map(|item| item.0));
        }
    }
    let current = dialog.get_rows();
    if let Some(existing) = current.as_any().downcast_ref::<VecModel<InputNodeRow>>()
        && existing.row_count() == rows.len()
        && existing.iter().zip(&rows).all(|(old, new)| {
            old.header == new.header
                && old.heading == new.heading
                && old.node.path == new.node.path
                && old.node.group_id == new.node.group_id
        })
    {
        for (index, row) in rows.into_iter().enumerate() {
            if existing.row_data(index).as_ref() != Some(&row) {
                existing.set_row_data(index, row);
            }
        }
    } else {
        dialog.set_rows(model(rows));
    }
}

fn select(draft: &mut Draft, node: &InputNode) {
    if node.supported && !node.denied && !selected(&draft.selection, &node.path) {
        let role = if node.mouse {
            DeviceRole::Mouse
        } else {
            DeviceRole::Keyboard
        };
        draft.selection.push((node.path.to_string(), role));
    }
}

pub(super) fn bind(ui: &SettingsWindow, document: &Rc<Document>) {
    let draft = Rc::new(RefCell::new(Draft::default()));
    let dialog = ui.global::<DeviceDialog>();

    let weak = ui.as_weak();
    let doc = document.clone();
    let shared = draft.clone();
    dialog.on_begin(move || {
        let Some(ui) = weak.upgrade() else { return };
        let dialog = ui.global::<DeviceDialog>();
        let selection = saved(&doc);
        *shared.borrow_mut() = Draft {
            selection,
            ..Draft::default()
        };
        dialog.set_query("".into());
        dialog.set_show_system(false);
        dialog.set_tab(0);
        rebuild(&dialog, &mut shared.borrow_mut());
        dialog.set_open(true);
        ui.global::<SettingsEditor>().invoke_refresh_devices();
    });

    let weak = ui.as_weak();
    let shared = draft.clone();
    let doc = document.clone();
    dialog.on_rebuild(move || {
        let Some(ui) = weak.upgrade() else { return };
        let dialog = ui.global::<DeviceDialog>();
        if dialog.get_open() {
            rebuild(&dialog, &mut shared.borrow_mut());
        }
        show_summary(&dialog, &saved(&doc));
    });

    let weak = ui.as_weak();
    let shared = draft.clone();
    dialog.on_expand(move |group| {
        let Some(ui) = weak.upgrade() else { return };
        let mut draft = shared.borrow_mut();
        if !draft.expanded.remove(group.as_str()) {
            draft.expanded.insert(group.to_string());
        }
        rebuild(&ui.global::<DeviceDialog>(), &mut draft);
    });

    let weak = ui.as_weak();
    let shared = draft.clone();
    dialog.on_toggle(move |row| {
        let Some(ui) = weak.upgrade() else { return };
        let dialog = ui.global::<DeviceDialog>();
        let mut draft = shared.borrow_mut();
        let affected = if row.header {
            dialog
                .get_nodes()
                .iter()
                .filter(|node| node.group_id == row.node.group_id && node.supported && !node.denied)
                .collect()
        } else {
            vec![row.node]
        };
        if row.selected {
            draft.selection.retain(|(path, _)| {
                !affected
                    .iter()
                    .any(|node| devices::same_device(&node.path, path))
            });
        } else {
            for node in affected {
                select(&mut draft, &node);
            }
        }
        rebuild(&dialog, &mut draft);
    });

    let weak = ui.as_weak();
    let doc = document.clone();
    dialog.on_apply(move || {
        let Some(ui) = weak.upgrade() else {
            return false;
        };
        let before = saved(&doc);
        let next = draft.borrow().selection.clone();
        if before == next {
            return true;
        }
        let (keyboards, mice): (Vec<_>, Vec<_>) = next
            .into_iter()
            .partition(|(_, role)| *role == DeviceRole::Keyboard);
        let result = doc.edit(View::Settings, |config| {
            config.update_settings(|settings| {
                settings.input_device_paths = keyboards.into_iter().map(|(path, _)| path).collect();
                settings.input_mouse_device_paths =
                    mice.into_iter().map(|(path, _)| path).collect();
            })
        });
        let message = crate::pages::outcome(&result, Msg::None);
        ui.global::<SettingsEditor>().set_message(message.to_ui());
        if result.is_ok() {
            super::refresh_devices(&ui);
            ui.global::<AppState>().invoke_devices_changed();
        }
        result.is_ok()
    });
}
