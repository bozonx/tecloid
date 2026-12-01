//! Modal keyboard traversal and restoration of each dialog's initiator.

use crate::ui::{KeyboardFocus, NavigationKind, NavigationMove, SettingsWindow, Theme};
use i_slint_core::{
    accessibility::{AccessibleStringProperty, nearest_accessible_item},
    input::FocusReason,
    item_tree::{ItemRc, ItemWeak, ParentItemTraversalMode},
    items::{AccessibleRole, FocusScope, TextInput},
    window::WindowAdapter,
    window::{PopupWindowLocation, WindowInner, WindowKind},
};
use slint::ComponentHandle;
use slint::winit_030::winit::{
    event::{ElementState, TouchPhase, WindowEvent},
    keyboard::{Key, NamedKey},
};
use std::{cell::RefCell, rc::Rc, time::Duration};

thread_local! {
    /// Last pointer position in logical window coordinates.
    static POINTER: std::cell::Cell<(f32, f32)> = const { std::cell::Cell::new((0., 0.)) };
    /// Control under the last click: keyboard navigation resumes from it, as in
    /// browsers and Qt, instead of from the top of the window.
    static ANCHOR: RefCell<ItemWeak> = RefCell::new(ItemWeak::default());
    /// A clicked grid cell stays focused so its editing shortcuts work in pointer mode.
    static POINTER_GRID_CELL: RefCell<ItemWeak> = RefCell::new(ItemWeak::default());
}

/// Deepest enabled focus target under `position` in the settings window. None while
/// a popup is open: its items live in another tree and the hit would land behind it.
fn focus_target_at(ui: &SettingsWindow, (x, y): (f32, f32)) -> Option<ItemRc> {
    let window = WindowInner::from_pub(ui.window());
    if window
        .active_popups()
        .iter()
        .any(|popup| !matches!(popup.window_kind, WindowKind::ToolTip))
    {
        return None;
    }
    window.ensure_tree_instantiated();
    let root = ItemRc::new_root(window.component());
    // Pre-order: a later match is nested in or stacked above an earlier one.
    descendants(&root).into_iter().rev().find(|item| {
        item.is_visible()
            && item
                .downcast::<FocusScope>()
                .is_some_and(|scope| scope.as_pin_ref().enabled())
            && {
                let geometry = item.geometry();
                let origin = item.map_to_window(geometry.origin);
                x >= origin.x
                    && y >= origin.y
                    && x < origin.x + geometry.size.width
                    && y < origin.y + geometry.size.height
            }
    })
}

/// The clicked control, if it can still take keyboard focus.
fn take_anchor(ui: &SettingsWindow) -> Option<ItemRc> {
    let item = ANCHOR.with(|anchor| std::mem::take(&mut *anchor.borrow_mut()).upgrade())?;
    let window = WindowInner::from_pub(ui.window());
    let root = ItemRc::new_root(window.component());
    (item.is_visible_or_clipped_by_flickable()
        && attached_to(&root, &item)
        && item
            .downcast::<FocusScope>()
            .is_some_and(|scope| scope.as_pin_ref().enabled()))
    .then_some(item)
}

/// Observe pointer events before Slint dispatches them. Move focus after dispatch
/// so the click can open a popup, begin editing, or complete a drag first.
pub(super) fn track_input_mode(ui: &SettingsWindow, event: &WindowEvent) -> bool {
    let theme = ui.global::<Theme>();
    let focus = ui.global::<KeyboardFocus>();
    match event {
        WindowEvent::CursorMoved { position, .. } => {
            let scale = f64::from(ui.window().scale_factor());
            POINTER.set(((position.x / scale) as f32, (position.y / scale) as f32));
        }
        WindowEvent::MouseInput {
            state: ElementState::Pressed,
            ..
        } => {
            POINTER_GRID_CELL.with(|cell| *cell.borrow_mut() = ItemWeak::default());
            let anchor = focus_target_at(ui, POINTER.get())
                .map(|item| item.downgrade())
                .unwrap_or_default();
            ANCHOR.with(|current| *current.borrow_mut() = anchor);
        }
        WindowEvent::Touch(touch) if touch.phase == TouchPhase::Started => {
            POINTER_GRID_CELL.with(|cell| *cell.borrow_mut() = ItemWeak::default());
        }
        _ => {}
    }
    if let Some(keyboard) = navigation_input_mode(event) {
        if keyboard
            && focus.get_pointer_mode()
            && let WindowEvent::KeyboardInput { event, .. } = event
        {
            let window = focus_window(WindowInner::from_pub(ui.window()).window_adapter());
            let window = WindowInner::from_pub(window.window());
            let editing =
                window.focus_item.borrow().upgrade().is_some_and(|item| {
                    item.is_visible() && item.downcast::<TextInput>().is_some()
                });
            // Typing in a clicked field stays in pointer mode: Space and Enter are text.
            if editing && activation_key(&event.logical_key) {
                return false;
            }
            if !editing {
                if let Some(anchor) = take_anchor(ui) {
                    WindowInner::from_pub(ui.window()).set_focus_item(
                        &anchor,
                        true,
                        FocusReason::Programmatic,
                    );
                } else {
                    focus.invoke_reset_pointer_focus();
                }
            }
            focus.set_pointer_mode(false);
            theme.set_keyboard_navigation(true);
            // The first Enter/Space only reveals the focus: the last clicked button
            // must not fire again. Tab and arrows move on from the revealed control.
            return activation_key(&event.logical_key);
        }
        focus.set_pointer_mode(!keyboard);
        theme.set_keyboard_navigation(keyboard);
    }
    let pointer_finished = matches!(
        event,
        WindowEvent::MouseInput {
            state: ElementState::Released,
            ..
        }
    ) || matches!(event, WindowEvent::Touch(touch) if touch.phase == TouchPhase::Ended);
    let may_close_popup = matches!(event, WindowEvent::KeyboardInput { event, .. }
        if event.state == ElementState::Pressed && event.logical_key == Key::Named(NamedKey::Escape));
    if focus.get_pointer_mode() && (pointer_finished || may_close_popup) {
        let weak = ui.as_weak();
        WindowInner::from_pub(ui.window())
            .context()
            .single_shot(Duration::ZERO, move || {
                if let Some(ui) = weak.upgrade()
                    && ui.global::<KeyboardFocus>().get_pointer_mode()
                {
                    WindowInner::from_pub(ui.window()).ensure_tree_instantiated();
                    ui.global::<KeyboardFocus>().invoke_reset_pointer_focus();
                }
            });
    }
    false
}

fn activation_key(key: &Key) -> bool {
    matches!(key, Key::Named(NamedKey::Enter | NamedKey::Space))
        || matches!(key, Key::Character(text) if text == " ")
}

fn navigation_key(key: &Key) -> bool {
    matches!(
        key,
        Key::Named(
            NamedKey::Tab
                | NamedKey::ArrowUp
                | NamedKey::ArrowDown
                | NamedKey::ArrowLeft
                | NamedKey::ArrowRight
                | NamedKey::Home
                | NamedKey::End
                | NamedKey::PageUp
                | NamedKey::PageDown
                | NamedKey::Enter
                | NamedKey::Space
                | NamedKey::F1
        )
    ) || matches!(key, Key::Character(text) if text == " ")
}

pub(crate) fn navigation_input_mode(event: &WindowEvent) -> Option<bool> {
    match event {
        WindowEvent::KeyboardInput { event, .. }
            if event.state == ElementState::Pressed && navigation_key(&event.logical_key) =>
        {
            Some(true)
        }
        WindowEvent::MouseInput {
            state: ElementState::Pressed,
            ..
        } => Some(false),
        // Scrolling only reveals content: it keeps the keyboard position.
        WindowEvent::Touch(touch) if touch.phase == TouchPhase::Started => Some(false),
        _ => None,
    }
}

struct Dialog {
    token: i32,
    boundary: ItemWeak,
    initiator: ItemWeak,
    neighbors: [ItemWeak; 2],
}

#[derive(Default)]
struct State {
    next_token: i32,
    pending: ItemWeak,
    neighbors: [ItemWeak; 2],
    dialogs: Vec<Dialog>,
    timer: slint::Timer,
}

fn restore(ui: &SettingsWindow, state: &mut State, detached: &[i32]) {
    let previous_count = state.dialogs.len();
    let mut target = None;
    let mut neighbors = None;
    while state.dialogs.last().is_some_and(|dialog| {
        detached.contains(&dialog.token)
            || dialog
                .boundary
                .upgrade()
                .is_none_or(|item| !item.is_visible())
    }) {
        if let Some(dialog) = state.dialogs.pop() {
            target = Some(dialog.initiator);
            neighbors = Some(dialog.neighbors);
        }
    }
    ui.global::<KeyboardFocus>()
        .set_active(!state.dialogs.is_empty());
    let window = WindowInner::from_pub(ui.window());
    window.set_modal_focus_boundaries(
        state
            .dialogs
            .iter()
            .map(|dialog| dialog.boundary.clone())
            .collect(),
    );
    if previous_count != state.dialogs.len() {
        log::debug!(
            "modal restore: {} -> {} dialogs; initiator eligible={}",
            previous_count,
            state.dialogs.len(),
            target
                .as_ref()
                .and_then(ItemWeak::upgrade)
                .is_some_and(|item| item.is_visible_or_clipped_by_flickable())
        );
    }
    if previous_count != state.dialogs.len() && ui.global::<KeyboardFocus>().get_pointer_mode() {
        reset_pointer_focus(ui, state);
        return;
    }
    let root = ItemRc::new_root(window.component());
    if let Some(item) = target
        .and_then(|item| item.upgrade())
        .filter(|item| item.is_visible_or_clipped_by_flickable() && attached_to(&root, item))
    {
        window.set_focus_item(&item, true, FocusReason::Programmatic);
    } else if let Some(neighbors) = neighbors {
        let boundary = state
            .dialogs
            .last()
            .and_then(|dialog| dialog.boundary.upgrade());
        for item in neighbors
            .into_iter()
            .filter_map(|item| item.upgrade())
            .filter(|item| item.is_visible_or_clipped_by_flickable() && attached_to(&root, item))
        {
            let mut parent = Some(item.clone());
            while let Some(current) = parent {
                if boundary
                    .as_ref()
                    .is_none_or(|boundary| *boundary == current)
                {
                    window.set_focus_item(&item, true, FocusReason::TabNavigation);
                    return;
                }
                parent = current.parent_item(ParentItemTraversalMode::FindAllParents);
            }
        }
        if let Some(boundary) = boundary {
            window.focus_within(&boundary, false);
        } else {
            window.focus_next_item();
        }
    }
}

fn reset_pointer_focus(ui: &SettingsWindow, state: &State) {
    let window = WindowInner::from_pub(ui.window());
    if window
        .active_popups()
        .iter()
        .any(|popup| !matches!(popup.window_kind, WindowKind::ToolTip))
        || window.focus_item.borrow().upgrade().is_some_and(|item| {
            item.is_visible()
                && (item.downcast::<TextInput>().is_some()
                    || POINTER_GRID_CELL
                        .with(|cell| cell.borrow().upgrade().as_ref() == Some(&item)))
        })
    {
        return;
    }
    if let Some(boundary) = state
        .dialogs
        .last()
        .and_then(|dialog| dialog.boundary.upgrade())
    {
        window.set_focus_item(&boundary, true, FocusReason::Programmatic);
    } else {
        ui.invoke_focus_shortcuts();
    }
}

/// Use the native popup's focus tree when a dropdown lives in its own window.
fn focus_window(adapter: Rc<dyn WindowAdapter>) -> Rc<dyn WindowAdapter> {
    let window = WindowInner::from_pub(adapter.window());
    let popup = window
        .active_popups()
        .last()
        .and_then(|popup| match &popup.location {
            PopupWindowLocation::TopLevel(adapter) => Some(adapter.clone()),
            PopupWindowLocation::ChildWindow(_) => None,
        });
    popup.unwrap_or(adapter)
}

fn group_boundary(item: &ItemRc, kind: NavigationKind) -> Option<ItemRc> {
    let role = match kind {
        NavigationKind::HorizontalTabs | NavigationKind::VerticalTabs => AccessibleRole::TabList,
        NavigationKind::Radio => AccessibleRole::RadioGroup,
        _ => AccessibleRole::List,
    };
    let mut parent = item.parent_item(ParentItemTraversalMode::StopAtPopups);
    while let Some(item) = parent {
        if item.accessible_role() == role {
            return Some(item);
        }
        parent = item.parent_item(ParentItemTraversalMode::StopAtPopups);
    }
    None
}

fn within(boundary: &ItemRc, item: &ItemRc) -> bool {
    let mut current = Some(item.clone());
    while let Some(item) = current {
        if item == *boundary {
            return true;
        }
        current = item.parent_item(ParentItemTraversalMode::FindAllParents);
    }
    false
}

fn attached_to(root: &ItemRc, item: &ItemRc) -> bool {
    let mut current = item.clone();
    while current != *root {
        let Some(parent) = current.parent_item(ParentItemTraversalMode::FindAllParents) else {
            return false;
        };
        let mut child = parent.first_child();
        let mut found = false;
        while let Some(item) = child {
            if item == current {
                found = true;
                break;
            }
            child = item.next_sibling();
        }
        if !found {
            return false;
        }
        current = parent;
    }
    true
}

fn descendants(root: &ItemRc) -> Vec<ItemRc> {
    let mut result = Vec::new();
    let mut next = root.first_child();
    while let Some(item) = next {
        result.push(item.clone());
        result.extend(descendants(&item));
        next = item.next_sibling();
    }
    result
}

fn group_targets(boundary: &ItemRc, kind: NavigationKind) -> Vec<ItemRc> {
    descendants(boundary)
        .into_iter()
        .filter(|item| {
            item.is_visible_or_clipped_by_flickable()
                && item
                    .downcast::<FocusScope>()
                    .is_some_and(|scope| scope.as_pin_ref().enabled())
                && if matches!(
                    kind,
                    NavigationKind::HorizontalTabs | NavigationKind::VerticalTabs
                ) {
                    nearest_accessible_item(item.clone()).accessible_role() == AccessibleRole::Tab
                } else {
                    matches!(
                        nearest_accessible_item(item.clone()).accessible_role(),
                        AccessibleRole::Button
                            | AccessibleRole::RadioButton
                            | AccessibleRole::ListItem
                    )
                }
        })
        .collect()
}

fn center(item: &ItemRc) -> (f32, f32) {
    let (x, y, _) = center_and_half_height(item);
    (x, y)
}

fn center_and_half_height(item: &ItemRc) -> (f32, f32, f32) {
    let item = nearest_accessible_item(item.clone());
    let geometry = item.geometry();
    let position = item.map_to_window(geometry.origin);
    let size = geometry.size;
    (
        position.x + size.width / 2.,
        position.y + size.height / 2.,
        size.height / 2.,
    )
}

/// `row_tolerance`: how far apart vertical centres of cells in one row may be
/// (half the height of the smaller cell), so cells of different heights still share a row.
fn grid_distance(
    along: f32,
    across: f32,
    movement: NavigationMove,
    row_tolerance: f32,
) -> Option<(f32, f32)> {
    let horizontal = matches!(movement, NavigationMove::Previous | NavigationMove::Next);
    // Left/Right stay in the same row. Up/Down choose the next row and then
    // its closest column, including incomplete rows and the gap between hands.
    let along_min = if horizontal {
        1.
    } else {
        row_tolerance.max(1.)
    };
    (along > along_min && (!horizontal || across < row_tolerance.max(1.)))
        .then_some((along, across))
}

/// Move within a composite control in a standalone window, using the same
/// navigation as settings and popups.
pub fn navigate_focus_group(
    window: &slint::Window,
    kind: NavigationKind,
    movement: NavigationMove,
) {
    let adapter = WindowInner::from_pub(window).window_adapter();
    let adapter = focus_window(adapter);
    let window = WindowInner::from_pub(adapter.window());
    window.ensure_tree_instantiated();
    let Some(current) = window.focus_item.borrow().upgrade() else {
        return;
    };
    let Some(boundary) = group_boundary(&current, kind) else {
        return;
    };
    let targets = group_targets(&boundary, kind);
    log::debug!("navigate {kind:?} {movement:?}: {} targets", targets.len());
    let Some(index) = targets.iter().position(|item| *item == current) else {
        return;
    };
    let target = match movement {
        NavigationMove::First => targets.first(),
        NavigationMove::Last => targets.last(),
        _ if kind == NavigationKind::Grid => {
            let (x, y, half) = center_and_half_height(&current);
            targets
                .iter()
                .filter_map(|item| {
                    let (tx, ty, target_half) = center_and_half_height(item);
                    let (along, across) = match movement {
                        NavigationMove::Previous => (x - tx, (y - ty).abs()),
                        NavigationMove::Next => (tx - x, (y - ty).abs()),
                        NavigationMove::Up => (y - ty, (x - tx).abs()),
                        NavigationMove::Down => (ty - y, (x - tx).abs()),
                        _ => return None,
                    };
                    grid_distance(along, across, movement, half.min(target_half))
                        .map(|distance| (item, distance))
                })
                .min_by(|a, b| {
                    a.1.0
                        .total_cmp(&b.1.0)
                        .then_with(|| a.1.1.total_cmp(&b.1.1))
                })
                .map(|(item, _)| item)
        }
        _ => {
            let backwards = matches!(movement, NavigationMove::Previous | NavigationMove::Up);
            let next = if matches!(
                kind,
                NavigationKind::HorizontalTabs
                    | NavigationKind::VerticalTabs
                    | NavigationKind::Menu
                    | NavigationKind::Radio
            ) {
                if backwards {
                    (index + targets.len() - 1) % targets.len()
                } else {
                    (index + 1) % targets.len()
                }
            } else if backwards {
                index.saturating_sub(1)
            } else {
                (index + 1).min(targets.len() - 1)
            };
            targets.get(next)
        }
    };
    log::debug!(
        "navigate: current center={:?}, target center={:?}",
        center(&current),
        target.map(center)
    );
    if let Some(target) = target {
        window.set_focus_item(target, true, FocusReason::Programmatic);
    }
}

/// Shared by settings, winit popups and the Spell worker. Weak window references
/// avoid keeping a closed component alive through its global callbacks.
pub(crate) fn bind_navigation(focus: &KeyboardFocus<'_>, window: &slint::Window) {
    let window = WindowInner::from_pub(window).window_adapter();
    let weak = Rc::downgrade(&window);
    focus.on_navigate(move |kind, movement| {
        if let Some(window) = weak.upgrade() {
            navigate_focus_group(window.window(), kind, movement);
        }
    });
    let weak = Rc::downgrade(&window);
    focus.on_leave_group(move |kind, backwards| {
        let Some(window) = weak.upgrade() else {
            return false;
        };
        if kind == NavigationKind::Menu {
            let window = WindowInner::from_pub(window.window());
            if window.active_popups().is_empty() {
                return false;
            }
            window.close_top_popup();
            if backwards {
                window.focus_previous_item();
            } else {
                window.focus_next_item();
            }
            return true;
        }
        let adapter = focus_window(window);
        let window = WindowInner::from_pub(adapter.window());
        let Some(current) = window.focus_item.borrow().upgrade() else {
            return false;
        };
        let Some(boundary) = group_boundary(&current, kind) else {
            return false;
        };
        let targets = group_targets(&boundary, kind);
        if let Some(edge) = if backwards {
            targets.first()
        } else {
            targets.last()
        } {
            window.focus_outside(edge, backwards);
            true
        } else {
            false
        }
    });
    let weak = Rc::downgrade(&window);
    focus.on_ensure_focus(move || {
        let Some(adapter) = weak.upgrade() else {
            return;
        };
        let weak = weak.clone();
        WindowInner::from_pub(adapter.window())
            .context()
            .single_shot(Duration::ZERO, move || {
                let Some(adapter) = weak.upgrade() else {
                    return;
                };
                let window = WindowInner::from_pub(adapter.window());
                window.ensure_tree_instantiated();
                if window
                    .focus_item
                    .borrow()
                    .upgrade()
                    .is_none_or(|item| !item.is_visible())
                {
                    window.focus_next_item();
                }
            });
    });
    let reordered = Rc::new(RefCell::new(None::<String>));
    let pending = reordered.clone();
    let weak = Rc::downgrade(&window);
    focus.on_remember_reorder(move |from, to| {
        let Some(adapter) = weak.upgrade() else {
            return;
        };
        let window = WindowInner::from_pub(adapter.window());
        let Some(current) = window.focus_item.borrow().upgrade() else {
            return;
        };
        let Some(id) = nearest_accessible_item(current)
            .accessible_string_property(AccessibleStringProperty::Id)
        else {
            return;
        };
        let Some((group, index)) = id.rsplit_once('-') else {
            return;
        };
        if index.parse::<i32>().ok() == Some(from) {
            *pending.borrow_mut() = Some(format!("{group}-{to}"));
        }
    });
    let weak = Rc::downgrade(&window);
    focus.on_restore_reorder(move || {
        let Some(target_id) = reordered.borrow_mut().take() else {
            return;
        };
        let Some(adapter) = weak.upgrade() else {
            return;
        };
        let window = WindowInner::from_pub(adapter.window());
        window.ensure_tree_instantiated();
        if window
            .active_popups()
            .iter()
            .any(|popup| !matches!(popup.window_kind, WindowKind::ToolTip))
        {
            return;
        }
        // Resolve the new delegate after the model mutation, while its caller
        // still owns the interaction. An outer model may have replaced all rows.
        let root = ItemRc::new_root(window.component());
        let target = descendants(&root).into_iter().find(|item| {
            item.accessible_string_property(AccessibleStringProperty::Id)
                .as_deref()
                == Some(target_id.as_str())
        });
        log::debug!("reorder target {target_id}: present={}", target.is_some());
        if let Some(target) = target {
            let scope = descendants(&target).into_iter().find(|item| {
                item.is_visible_or_clipped_by_flickable()
                    && item
                        .downcast::<FocusScope>()
                        .is_some_and(|scope| scope.as_pin_ref().enabled())
            });
            log::debug!("reorder focus scope present={}", scope.is_some());
            if let Some(scope) = scope {
                window.set_focus_item(&scope, true, FocusReason::Programmatic);
            }
        }
    });
    let weak = Rc::downgrade(&window);
    focus.on_focus_index(move |index| {
        let Some(adapter) = weak.upgrade().map(focus_window) else {
            return;
        };
        let window = WindowInner::from_pub(adapter.window());
        let Some(current) = window.focus_item.borrow().upgrade() else {
            return;
        };
        let Some(boundary) = group_boundary(&current, NavigationKind::Grid) else {
            return;
        };
        if let Ok(index) = usize::try_from(index)
            && let Some(target) = group_targets(&boundary, NavigationKind::Grid).get(index)
        {
            window.set_focus_item(target, true, FocusReason::Programmatic);
            POINTER_GRID_CELL.with(|cell| *cell.borrow_mut() = target.downgrade());
        }
    });
    let weak = Rc::downgrade(&window);
    focus.on_find_option(move |prefix| {
        let Some(adapter) = weak.upgrade().map(focus_window) else {
            return;
        };
        let window = WindowInner::from_pub(adapter.window());
        let Some(current) = window.focus_item.borrow().upgrade() else {
            return;
        };
        let Some(boundary) = group_boundary(&current, NavigationKind::Menu) else {
            return;
        };
        let prefix = prefix.to_lowercase();
        if let Some(target) = group_targets(&boundary, NavigationKind::Menu)
            .into_iter()
            .find(|item| {
                nearest_accessible_item(item.clone())
                    .accessible_string_property(AccessibleStringProperty::Label)
                    .is_some_and(|label| label.to_lowercase().starts_with(&prefix))
            })
        {
            window.set_focus_item(&target, true, FocusReason::Programmatic);
        }
    });
}

pub(super) fn bind(ui: &SettingsWindow) {
    let state = Rc::new(RefCell::new(State {
        timer: WindowInner::from_pub(ui.window()).context().new_timer(),
        ..State::default()
    }));
    let focus = ui.global::<KeyboardFocus>();
    bind_navigation(&focus, ui.window());
    on!(ui, focus.on_reset_pointer_focus, state = state => |ui| {
        reset_pointer_focus(&ui, &state.borrow());
    });
    on!(ui, focus.on_has_focus => |ui| {
        let window = WindowInner::from_pub(ui.window());
        window.ensure_tree_instantiated();
        window.focus_item.borrow().upgrade().is_some_and(|item| item.is_visible_or_clipped_by_flickable())
    });
    on!(ui, focus.on_describe => |ui| {
        let Some(item) = WindowInner::from_pub(ui.window()).focus_item.borrow().upgrade() else {
            return Default::default();
        };
        let item = nearest_accessible_item(item);
        let mut lines = Vec::new();
        for property in [AccessibleStringProperty::Label, AccessibleStringProperty::Value, AccessibleStringProperty::Description] {
            if let Some(value) = item.accessible_string_property(property).filter(|value| !value.is_empty()) {
                let value = value.to_string();
                if !lines.contains(&value) { lines.push(value); }
            }
        }
        lines.join("\n").into()
    });
    on!(ui, focus.on_save, state = state => |ui| {
        let mut state = state.borrow_mut();
        restore(&ui, &mut state, &[]);
        state.pending = WindowInner::from_pub(ui.window()).focus_item.borrow().clone();
        log::debug!("modal save: initiator present={}", state.pending.upgrade().is_some());
        state.neighbors = state.pending.upgrade().map(|item| [item.next_focus_item().downgrade(), item.previous_focus_item().downgrade()]).unwrap_or_default();
    });
    on!(ui, focus.on_enter, state = state => |ui| {
        // A click that opened this dialog must not pull focus back behind it.
        ANCHOR.with(|anchor| *anchor.borrow_mut() = ItemWeak::default());
        let mut focus_state = state.borrow_mut();
        let boundary = WindowInner::from_pub(ui.window()).focus_item.borrow().clone();
        let window = WindowInner::from_pub(ui.window());
        let pending = focus_state.pending.upgrade();
        let inside = boundary.upgrade().zip(pending.clone()).is_some_and(|(boundary, pending)| within(&boundary, &pending));
        let preferred = if inside { pending } else { boundary.upgrade().and_then(|boundary| window.recent_focus(&boundary, true)) };
        let initiator = if inside {
            boundary.upgrade().and_then(|boundary| window.recent_focus(&boundary, false)).map(|item| item.downgrade()).unwrap_or_default()
        } else { focus_state.pending.clone() };
        let neighbors = initiator.upgrade().map(|item| [item.next_focus_item().downgrade(), item.previous_focus_item().downgrade()]).unwrap_or_else(|| focus_state.neighbors.clone());
        focus_state.next_token += 1;
        let token = focus_state.next_token;
        focus_state.dialogs.push(Dialog { token, boundary, initiator, neighbors });
        log::debug!("modal enter: token={token}, recovered external initiator={inside}");
        ui.global::<KeyboardFocus>().set_active(true);
        WindowInner::from_pub(ui.window()).set_modal_focus_boundaries(focus_state.dialogs.iter().map(|dialog| dialog.boundary.clone()).collect());
        drop(focus_state);
        if let Some(preferred) = preferred { window.set_focus_item(&preferred, true, FocusReason::Programmatic); }
        let weak_ui = ui.as_weak();
        let weak_state = Rc::downgrade(&state);
        state.borrow().timer.start(
            slint::TimerMode::Repeated,
            Duration::from_millis(16),
            move || {
                if let (Some(ui), Some(state)) = (weak_ui.upgrade(), weak_state.upgrade()) {
                    let window = WindowInner::from_pub(ui.window());
                    window.ensure_tree_instantiated();
                    let boundaries: Vec<_> = state.borrow().dialogs.iter().map(|dialog| (dialog.token, dialog.boundary.clone())).collect();
                    let root = ItemRc::new_root(window.component());
                    // A removed delegate may stay alive in rendering/accessibility caches.
                    // Inspect membership before borrowing state: instantiation may enter a dialog.
                    let detached: Vec<_> = boundaries.into_iter().filter_map(|(token, boundary)| {
                        boundary.upgrade().filter(|item| !attached_to(&root, item)).map(|_| token)
                    }).collect();
                    let mut state = state.borrow_mut();
                    restore(&ui, &mut state, &detached);
                    if state.dialogs.is_empty() { state.timer.stop(); }
                }
            },
        );
        token
    });
    on!(ui, focus.on_is_top, state = state => |_ui, token| {
        state.borrow().dialogs.last().is_some_and(|dialog| dialog.token == token)
    });
    on!(ui, focus.on_cycle, state = state => |ui, backwards| {
        let mut state = state.borrow_mut();
        restore(&ui, &mut state, &[]);
        if let Some(boundary) = state.dialogs.last().and_then(|dialog| dialog.boundary.upgrade()) {
            WindowInner::from_pub(ui.window()).focus_within(&boundary, backwards);
        }
    });
    on!(ui, focus.on_focus_checked => |ui| {
        let window = WindowInner::from_pub(ui.window());
        window.ensure_tree_instantiated();
        let root = window.active_popups().last().map(|popup| ItemRc::new_root(popup.component.clone()));
        let Some(root) = root else { return };
        let targets = group_targets(&root, NavigationKind::Menu);
        let target = targets.iter().find(|item| {
            nearest_accessible_item((*item).clone()).accessible_string_property(AccessibleStringProperty::Checked).as_deref() == Some("true")
        }).or_else(|| targets.first());
        if let Some(target) = target { window.set_focus_item(target, true, FocusReason::Programmatic); }
    });
    on!(ui, focus.on_step => |ui, backwards| {
        let window = WindowInner::from_pub(ui.window());
        let popup = window.active_popups().last().and_then(|popup| match &popup.location {
            PopupWindowLocation::TopLevel(adapter) => Some(adapter.clone()),
            PopupWindowLocation::ChildWindow(_) => None,
        });
        let window = popup.as_ref().map_or(window, |adapter| WindowInner::from_pub(adapter.window()));
        if backwards { window.focus_previous_item(); } else { window.focus_next_item(); }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn navigation_keys_include_activation_but_not_typing() {
        for key in [
            NamedKey::Tab,
            NamedKey::ArrowUp,
            NamedKey::ArrowDown,
            NamedKey::ArrowLeft,
            NamedKey::ArrowRight,
            NamedKey::Home,
            NamedKey::End,
            NamedKey::PageUp,
            NamedKey::PageDown,
            NamedKey::Enter,
            NamedKey::Space,
            NamedKey::F1,
        ] {
            assert!(navigation_key(&Key::Named(key)));
        }
        assert!(navigation_key(&Key::Character(" ".into())));
        assert!(!navigation_key(&Key::Character("a".into())));
        assert!(!navigation_key(&Key::Named(NamedKey::Control)));
    }

    #[test]
    fn scrolling_keeps_the_input_mode() {
        use slint::winit_030::winit::event::{DeviceId, MouseScrollDelta};
        let device_id = DeviceId::dummy();
        let wheel = WindowEvent::MouseWheel {
            device_id,
            delta: MouseScrollDelta::LineDelta(0., -1.),
            phase: TouchPhase::Moved,
        };
        assert_eq!(navigation_input_mode(&wheel), None);
        let press = WindowEvent::MouseInput {
            device_id,
            state: ElementState::Pressed,
            button: slint::winit_030::winit::event::MouseButton::Left,
        };
        assert_eq!(navigation_input_mode(&press), Some(false));
    }

    #[test]
    fn grid_navigation_does_not_wrap_or_move_diagonally_to_another_row() {
        assert_eq!(grid_distance(-10., 0., NavigationMove::Next, 20.), None);
        assert_eq!(grid_distance(50., 46., NavigationMove::Next, 20.), None);
        assert_eq!(
            grid_distance(300., 0., NavigationMove::Next, 20.),
            Some((300., 0.))
        );
        assert_eq!(
            grid_distance(50., 20., NavigationMove::Down, 20.),
            Some((50., 20.))
        );
        // A taller cell in the same row: centres differ, but it is still the same row.
        assert_eq!(
            grid_distance(60., 10., NavigationMove::Next, 20.),
            Some((60., 10.))
        );
        // Up/Down skip cells of the current row.
        assert_eq!(grid_distance(10., 60., NavigationMove::Down, 20.), None);
    }
}
