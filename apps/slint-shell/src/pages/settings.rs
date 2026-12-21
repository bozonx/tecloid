//! Settings page: general options, appearance, timings and window matchers.

use super::{choice, choice_index, condition_list, strings};
use crate::{
    document::{Document, View},
    i18n::Msg,
    ui::{
        AppState, AppearanceChoice, CommandAssignmentRow, CommandKeymapRow, CommandPlace,
        CommandPlaceRow, DeviceChoice, DeviceChoices, DeviceGroup, DeviceMatch, GameAppEntry,
        SettingsEditor, SettingsField, SettingsWindow,
    },
};
use slint::{ComponentHandle, Model, ModelRc, VecModel};
use std::{
    cell::RefCell,
    rc::Rc,
    sync::{Arc, Mutex},
};
use tecloid_core::config::menus::PlaceKind;
use tecloid_core::config::model::{
    AccessibilityChoice, AppSettings, Appearance, DeviceRole, GameModeProcessMatcher,
    LocalePreference, PasteShortcut, TapDecision, TextMode,
};
use tecloid_core::config::timing;
use tecloid_core::mapper::devices;
use tecloid_core::platform::InputAccessIssue;

mod input_selection;
mod loading;

/// Order of the tap decision choices in the settings page.
const TAP_DECISIONS: [TapDecision; 2] = [
    TapDecision::PermissiveHold,
    TapDecision::HoldOnOtherKeyPress,
];

/// Order of the terminal paste shortcut choices; `None` follows the main
/// one, which already covers `Auto`.
const TERMINAL_PASTE_SHORTCUTS: [Option<PasteShortcut>; 5] = [
    None,
    Some(PasteShortcut::ShiftInsert),
    Some(PasteShortcut::CtrlV),
    Some(PasteShortcut::CtrlShiftV),
    Some(PasteShortcut::PasteKey),
];

fn appearance_choice(appearance: Appearance) -> AppearanceChoice {
    match appearance {
        Appearance::System => AppearanceChoice::System,
        Appearance::Light => AppearanceChoice::Light,
        Appearance::Dark => AppearanceChoice::Dark,
        Appearance::EInk => AppearanceChoice::EInk,
    }
}

fn appearance(choice: AppearanceChoice) -> Appearance {
    match choice {
        AppearanceChoice::System => Appearance::System,
        AppearanceChoice::Light => Appearance::Light,
        AppearanceChoice::Dark => Appearance::Dark,
        AppearanceChoice::EInk => Appearance::EInk,
    }
}

/// A validation failure and the field that the user can correct.
#[derive(Clone, Debug, PartialEq)]
struct Validation {
    field: SettingsField,
    message: Msg,
}

macro_rules! problem_field {
    () => {
        SettingsField::None
    };
    ($field:ident) => {
        SettingsField::$field
    };
}

/// Declare the form and its loading, merging and validation from one table.
macro_rules! form {
    ($($field:ident $(=> $problem:ident)?: $ty:ty = $get:ident / $set:ident,
        load |$s:ident| $load:expr,
        store |$t:ident, $v:ident| $store:expr;)*) => {
        /// The form as the user sees it. Numbers stay text until saved.
        #[derive(Clone, Debug, PartialEq)]
        struct Form {
            $($field: $ty,)*
            matchers: Vec<GameModeProcessMatcher>,
        }

        impl Form {
            fn from_settings(settings: &AppSettings) -> Self {
                Self {
                    $($field: {
                        let $s = settings;
                        $load
                    },)*
                    matchers: settings.game_mode.process_matchers.clone(),
                }
            }

            fn read(ui: &SettingsWindow, matchers: &[GameModeProcessMatcher]) -> Self {
                let e = ui.global::<SettingsEditor>();
                Self {
                    $($field: e.$get().into(),)*
                    matchers: matchers.to_vec(),
                }
            }

            fn show(&self, ui: &SettingsWindow) {
                let e = ui.global::<SettingsEditor>();
                $(e.$set(self.$field.clone().into());)*
                show_matchers(&e, &self.matchers);
            }

            /// Keep locally edited fields while accepting changes to the other fields.
            fn rebase(&self, base: &Form, loaded: &Form) -> Self {
                Self {
                    $($field: if self.$field == base.$field {
                        loaded.$field.clone()
                    } else {
                        self.$field.clone()
                    },)*
                    matchers: if self.matchers == base.matchers {
                        loaded.matchers.clone()
                    } else {
                        self.matchers.clone()
                    },
                }
            }

            /// Apply independent valid fields; leave invalid fields in the draft.
            /// Return the first validation problem after checking every field.
            fn apply(&self, base: &Form, settings: &mut AppSettings) -> Result<(), Validation> {
                let mut error = None;
                $(if self.$field != base.$field {
                    let mut store_field = || -> Result<(), Msg> {
                        let ($t, $v) = (&mut *settings, &self.$field);
                        $store;
                        Ok(())
                    };
                    if let Err(problem) = store_field() {
                        error.get_or_insert(Validation { field: problem_field!($($problem)?), message: problem });
                    }
                })*
                if self.matchers != base.matchers {
                    settings.game_mode.process_matchers = self.matchers.clone();
                }
                error.map_or(Ok(()), Err)
            }
        }
    };
}

/// Milliseconds typed in the form, within `range`.
fn ms(text: &str, range: tecloid_core::config::timing::MillisecondsRange) -> Result<u64, Msg> {
    parse_ms(text).and_then(|value| {
        range
            .contains(value)
            .then_some(value)
            .ok_or(Msg::SettingsTimingInvalid)
    })
}

form! {
    in_development: bool = get_in_development / set_in_development,
        load |s| s.in_development, store |t, v| t.in_development = *v;
    launch_on_startup: bool = get_launch_on_startup / set_launch_on_startup,
        load |s| s.launch_on_startup, store |t, v| t.launch_on_startup = *v;
    start_mapper_on_launch: bool = get_start_mapper_on_launch / set_start_mapper_on_launch,
        load |s| s.start_mapper_on_launch, store |t, v| t.start_mapper_on_launch = *v;
    appearance: AppearanceChoice = get_appearance / set_appearance,
        load |s| appearance_choice(s.appearance), store |t, v| t.appearance = appearance(*v);
    high_contrast: i32 = get_high_contrast_index / set_high_contrast_index,
        load |s| choice_index(&AccessibilityChoice::ALL, &s.high_contrast),
        store |t, v| t.high_contrast = choice(&AccessibilityChoice::ALL, *v);
    reduce_motion: i32 = get_reduce_motion_index / set_reduce_motion_index,
        load |s| choice_index(&AccessibilityChoice::ALL, &s.reduce_motion),
        store |t, v| t.reduce_motion = choice(&AccessibilityChoice::ALL, *v);
    copy_osd: bool = get_copy_osd / set_copy_osd,
        load |s| s.copy_osd, store |t, v| t.copy_osd = *v;
    keymap_osd: bool = get_keymap_osd / set_keymap_osd,
        load |s| s.keymap_osd, store |t, v| t.keymap_osd = *v;
    layer_hint: bool = get_layer_hint / set_layer_hint,
        load |s| s.layer_hint, store |t, v| t.layer_hint = *v;
    locale: i32 = get_locale_index / set_locale_index,
        load |s| choice_index(&LocalePreference::ALL, &s.locale), store |t, v| t.locale = choice(&LocalePreference::ALL, *v);
    tap_decision: i32 = get_tap_decision_index / set_tap_decision_index,
        load |s| choice_index(&TAP_DECISIONS, &s.tap_decision),
        store |t, v| t.tap_decision = choice(&TAP_DECISIONS, *v);
    hold => Hold: String = get_hold_timeout / set_hold_timeout,
        load |s| s.default_hold_timeout_ms.to_string(),
        store |t, v| t.default_hold_timeout_ms = ms(v, timing::TAP_HOLD)?;
    long_hold => LongHold: String = get_long_hold_timeout / set_long_hold_timeout,
        load |s| s.default_long_hold_timeout_ms.to_string(),
        store |t, v| t.default_long_hold_timeout_ms = super::rules::parse_long_hold(v)?;
    double_tap => DoubleTap: String = get_double_tap_timeout / set_double_tap_timeout,
        load |s| s.default_double_tap_timeout_ms.to_string(),
        store |t, v| t.default_double_tap_timeout_ms = ms(v, timing::TAP_HOLD)?;
    trigger_chord => TriggerChord: String = get_trigger_chord_timeout / set_trigger_chord_timeout,
        load |s| s.trigger_chord_timeout_ms.to_string(),
        store |t, v| t.trigger_chord_timeout_ms = ms(v, timing::TRIGGER_CHORD)?;
    macro_pause => MacroPause: String = get_macro_pause / set_macro_pause,
        load |s| s.default_macro_step_pause_ms.to_string(),
        store |t, v| t.default_macro_step_pause_ms = ms(v, timing::MACRO_DELAY)?;
    modifier_delay => ModifierDelay: String = get_modifier_delay / set_modifier_delay,
        load |s| s.default_macro_modifier_delay_ms.to_string(),
        store |t, v| t.default_macro_modifier_delay_ms = ms(v, timing::MACRO_DELAY)?;
    macro_timeout => MacroTimeout: String = get_macro_timeout / set_macro_timeout,
        load |s| s.macro_timeout_ms.to_string(),
        store |t, v| t.macro_timeout_ms = ms(v, timing::MACRO_TIMEOUT)?;
    use_gamemoded: bool = get_use_gamemoded / set_use_gamemoded,
        load |s| s.game_mode.use_gamemoded, store |t, v| t.game_mode.use_gamemoded = *v;
    use_fullscreen: bool = get_use_fullscreen / set_use_fullscreen,
        load |s| s.game_mode.use_fullscreen, store |t, v| t.game_mode.use_fullscreen = *v;
    use_steam: bool = get_use_steam / set_use_steam,
        load |s| s.game_mode.use_steam, store |t, v| t.game_mode.use_steam = *v;
    use_lutris: bool = get_use_lutris / set_use_lutris,
        load |s| s.game_mode.use_lutris, store |t, v| t.game_mode.use_lutris = *v;
    use_heroic: bool = get_use_heroic / set_use_heroic,
        load |s| s.game_mode.use_heroic, store |t, v| t.game_mode.use_heroic = *v;
    use_umu: bool = get_use_umu / set_use_umu,
        load |s| s.game_mode.use_umu, store |t, v| t.game_mode.use_umu = *v;
    use_gamescope: bool = get_use_gamescope / set_use_gamescope,
        load |s| s.game_mode.use_gamescope, store |t, v| t.game_mode.use_gamescope = *v;
    use_app_category: bool = get_use_app_category / set_use_app_category,
        load |s| s.game_mode.use_app_category, store |t, v| t.game_mode.use_app_category = *v;
    use_game_bar: bool = get_use_game_bar / set_use_game_bar,
        load |s| s.game_mode.use_game_bar, store |t, v| t.game_mode.use_game_bar = *v;
    game_foreground_only: bool = get_game_foreground_only / set_game_foreground_only,
        load |s| s.game_mode.foreground_only, store |t, v| t.game_mode.foreground_only = *v;
    text_mode: i32 = get_text_mode_index / set_text_mode_index,
        load |s| choice_index(&TextMode::ALL, &s.linux_wayland_text_mode),
        store |t, v| t.linux_wayland_text_mode = choice(&TextMode::ALL, *v);
    paste_shortcut: i32 = get_paste_shortcut_index / set_paste_shortcut_index,
        load |s| choice_index(&PasteShortcut::ALL, &s.linux_paste_shortcut),
        store |t, v| t.linux_paste_shortcut = choice(&PasteShortcut::ALL, *v);
    terminal_paste_shortcut: i32 = get_terminal_paste_shortcut_index / set_terminal_paste_shortcut_index,
        load |s| choice_index(&TERMINAL_PASTE_SHORTCUTS, &s.linux_terminal_paste_shortcut),
        store |t, v| t.linux_terminal_paste_shortcut = choice(&TERMINAL_PASTE_SHORTCUTS, *v);
    ydotool: String = get_ydotool_path / set_ydotool_path,
        load |s| s.linux_ydotool_path.clone(), store |t, v| t.linux_ydotool_path = v.trim().into();
    xdotool: String = get_xdotool_path / set_xdotool_path,
        load |s| s.linux_xdotool_path.clone(), store |t, v| t.linux_xdotool_path = v.trim().into();
    keyboard: String = get_keyboard_device_path / set_keyboard_device_path,
        load |s| form_device(&s.input_device_paths, DeviceRole::Keyboard).unwrap_or_default(),
        store |t, v| set_form_device(&mut t.input_device_paths, v, DeviceRole::Keyboard);
    mouse: String = get_mouse_device_path / set_mouse_device_path,
        load |s| form_device(&s.input_mouse_device_paths, DeviceRole::Mouse).unwrap_or_default(),
        store |t, v| set_form_device(&mut t.input_mouse_device_paths, v, DeviceRole::Mouse);
}

fn parse_ms(value: &str) -> Result<u64, Msg> {
    value.trim().parse().map_err(|_| Msg::SettingsTimingInvalid)
}

fn form_device(paths: &[String], role: DeviceRole) -> Option<String> {
    paths
        .iter()
        .find(|id| {
            !cfg!(target_os = "windows") || tecloid_core::config::model::local_device_id(id, role)
        })
        .cloned()
}

fn set_form_device(paths: &mut Vec<String>, value: &str, role: DeviceRole) {
    paths.retain(|id| {
        cfg!(target_os = "windows") && !tecloid_core::config::model::local_device_id(id, role)
    });
    paths.extend(path(value));
}

fn path(value: &str) -> Option<String> {
    let value = value.trim();
    (!value.is_empty()).then(|| value.to_owned())
}

/// Show the games and the exclusions, and all names for the duplicate check.
fn show_matchers(e: &SettingsEditor, items: &[GameModeProcessMatcher]) {
    e.set_game_processes(entries(items, false));
    e.set_excluded_processes(entries(items, true));
    let names: Vec<String> = items.iter().map(|item| item.name.clone()).collect();
    e.set_process_value(condition_list(&names).into());
}

/// The matchers of one list, with their indices among all of them.
fn entries(items: &[GameModeProcessMatcher], blacklist: bool) -> ModelRc<GameAppEntry> {
    ModelRc::new(VecModel::from(
        items
            .iter()
            .enumerate()
            .filter(|(_, item)| item.is_blacklist == blacklist)
            .map(|(index, item)| GameAppEntry {
                pattern: item.name.clone().into(),
                window_only: item.only_active_window,
                index: i32::try_from(index).unwrap_or(i32::MAX),
            })
            .collect::<Vec<_>>(),
    ))
}

/// Add (`index` -1) or change a matcher; a name another matcher has is
/// not added twice.
fn save_matcher(
    items: &mut Vec<GameModeProcessMatcher>,
    index: i32,
    name: &str,
    window_only: bool,
    blacklist: bool,
) -> bool {
    let name = name.trim();
    let index = usize::try_from(index).ok();
    let duplicate = items
        .iter()
        .enumerate()
        .any(|(at, item)| Some(at) != index && same_name(&item.name, name));
    if name.is_empty() || duplicate {
        return false;
    }
    let Some(index) = index else {
        items.push(GameModeProcessMatcher {
            id: tecloid_core::config::ids::generate("process-"),
            name: name.to_owned(),
            only_active_window: window_only,
            is_blacklist: blacklist,
        });
        return true;
    };
    let Some(item) = items.get_mut(index) else {
        return false;
    };
    item.name = name.to_owned();
    item.only_active_window = window_only;
    item.is_blacklist = blacklist;
    true
}

/// Names compare ignoring case like matching does, also beyond ASCII.
fn same_name(a: &str, b: &str) -> bool {
    a.to_lowercase() == b.to_lowercase()
}

/// The form as last loaded from the document, and the draft process list.
#[derive(Default)]
struct State {
    base: Option<Form>,
    matchers: Vec<GameModeProcessMatcher>,
    autosave: super::autosave::Autosave,
    commands: Arc<Mutex<loading::LoadState>>,
    problem: Option<Validation>,
}

impl super::autosave::Draft for State {
    fn autosave(&self) -> &super::autosave::Autosave {
        &self.autosave
    }

    fn save(&mut self, ui: &SettingsWindow, document: &Document) {
        self.autosave.cancel();
        let message = save(ui, document, self);
        let shown = crate::notifications::report(ui, &message);
        // A mapper that missed the change is a one-off toast, not a lasting page status.
        let lasting = !matches!(message, Msg::SavedMapperNotUpdated(_));
        ui.global::<SettingsEditor>()
            .set_message(if lasting { shown } else { Msg::None.to_ui() });
    }
}

/// Rules and automatic keymap rules that depend on game mode.
fn game_usage(ui: &SettingsWindow, document: &Document) {
    let config = document.read();
    let rules = config
        .keymap()
        .rules
        .iter()
        .filter(|rule| rule.is_enabled() && rule.condition_game_mode.is_some())
        .count();
    let auto = config
        .settings()
        .auto_rules
        .iter()
        .filter(|rule| rule.enabled && rule.conditions.game_mode.is_some())
        .count();
    let e = ui.global::<SettingsEditor>();
    e.set_game_rule_count(rules as i32);
    e.set_game_auto_rule_count(auto as i32);
}

/// Merge saved settings into untouched fields, preserving local drafts.
fn refresh(ui: &SettingsWindow, document: &Document, state: &mut State, force: bool) {
    game_usage(ui, document);
    refresh_commands(ui, document, state);
    let loaded = Form::from_settings(document.read().settings());
    let form = match &state.base {
        Some(base) if !force => Form::read(ui, &state.matchers).rebase(base, &loaded),
        _ => loaded.clone(),
    };
    form.show(ui);
    input_selection::refresh_summary(ui, document);
    state.matchers = form.matchers.clone();
    state.base = Some(loaded);
}

fn show_command_assignments(
    ui: &SettingsWindow,
    assignments: Result<
        Vec<tecloid_core::config::menus::CommandAssignment>,
        tecloid_core::config_document::ConfigError,
    >,
) {
    match assignments {
        Ok(rows) => {
            let mut previous = None;
            let rows: Vec<_> = rows
                .into_iter()
                .map(|row| {
                    let first = previous.as_ref() != Some(&row.keymap_id);
                    previous = Some(row.keymap_id.clone());
                    CommandAssignmentRow {
                        keymap_name: row
                            .keymap_id
                            .as_deref()
                            .and_then(tecloid_core::config::model::user_keymap_name)
                            .unwrap_or_default()
                            .into(),
                        first,
                        script: row.command.script().into(),
                        name: row.command.name.into(),
                        places: ModelRc::new(VecModel::from(
                            row.places
                                .into_iter()
                                .map(|place| CommandPlaceRow {
                                    kind: match place.kind {
                                        PlaceKind::RuleTap => CommandPlace::RuleTap,
                                        PlaceKind::RuleHold => CommandPlace::RuleHold,
                                        PlaceKind::RuleLongHold => CommandPlace::RuleLongHold,
                                        PlaceKind::RuleDoubleTap => CommandPlace::RuleDoubleTap,
                                        PlaceKind::LayerKey => CommandPlace::LayerKey,
                                        PlaceKind::Macro => CommandPlace::Macro,
                                        PlaceKind::QuickAction => CommandPlace::QuickAction,
                                    },
                                    layer: place.layer.into(),
                                    name: place.name.into(),
                                    enabled: place.enabled,
                                })
                                .collect::<Vec<_>>(),
                        )),
                    }
                })
                .collect();
            ui.global::<SettingsEditor>()
                .set_command_assignments(ModelRc::new(VecModel::from(rows)))
        }
        Err(error) => ui
            .global::<SettingsEditor>()
            .set_commands_error(crate::notifications::report(ui, &Msg::from(&error))),
    }
}

/// One row per library keymap with its command permission. Every keymap is
/// listed, so commands can be allowed before any is assigned.
fn show_command_keymaps(ui: &SettingsWindow, document: &Document) {
    let config = document.read();
    let ids = config.ordered_keymap_ids().unwrap_or_default();
    let rows: Vec<_> = ids
        .iter()
        .map(|id| CommandKeymapRow {
            name: tecloid_core::config::model::user_keymap_name(id)
                .unwrap_or(id)
                .into(),
            allowed: config.settings().commands_allowed(id),
            id: id.as_str().into(),
        })
        .collect();
    drop(config);
    ui.global::<SettingsEditor>()
        .set_command_keymaps(ModelRc::new(VecModel::from(rows)));
}

fn refresh_commands(ui: &SettingsWindow, document: &Document, state: &mut State) {
    let e = ui.global::<SettingsEditor>();
    let invalidated = state
        .commands
        .lock()
        .unwrap_or_else(|error| error.into_inner())
        .invalidate(document.command_revision());
    if invalidated {
        e.set_commands_loaded(false);
        e.set_command_assignments(ModelRc::default());
    }
    if ui.get_page() != crate::ui::Page::Settings
        || e.get_tab() != crate::ui::SettingsTab::Commands
        || !document.read().settings().in_development
    {
        return;
    }
    show_command_keymaps(ui, document);
    let commands = state.commands.clone();
    let Some(generation) = commands
        .lock()
        .unwrap_or_else(|error| error.into_inner())
        .begin()
    else {
        return;
    };
    let snapshot = document.read().command_assignment_snapshot();
    e.set_commands_loading(true);
    e.set_commands_error(Msg::None.to_ui());
    let weak = ui.as_weak();
    std::thread::spawn(move || {
        let assignments = snapshot.load();
        let _ = slint::invoke_from_event_loop(move || {
            let Some(ui) = weak.upgrade() else { return };
            let e = ui.global::<SettingsEditor>();
            e.set_commands_loading(false);
            let current = commands
                .lock()
                .unwrap_or_else(|error| error.into_inner())
                .complete(generation, assignments.is_ok());
            if !current {
                e.invoke_refresh_commands();
                return;
            }
            e.set_commands_loaded(assignments.is_ok());
            if assignments.is_err() {
                e.set_command_assignments(ModelRc::default());
            }
            show_command_assignments(&ui, assignments);
        });
    });
}

/// Why `device` cannot take the picker's role, as a message; `None` when it
/// can.
fn role_issue(device: &tecloid_core::mapper::devices::InputDevice, mouse: bool) -> Option<Msg> {
    let (issue, other) = if mouse {
        (device.mouse_issue, device.keyboard_issue)
    } else {
        (device.keyboard_issue, device.mouse_issue)
    };
    issue.map(|issue| Msg::DeviceUnsuitable {
        mouse,
        issue,
        other_role: other.is_none(),
    })
}

/// Picker rows for `devices`. Only devices the mapper accepts in this role
/// are listed; the others stay as `Excluded` rows, so a typed path can say
/// why it does not fit. A `saved` path that is not connected or does not
/// fit is kept as its own row, so the choice is not lost.
fn device_choices(
    devices: &[tecloid_core::mapper::devices::InputDevice],
    mouse: bool,
    saved: &str,
) -> Vec<DeviceChoice> {
    let mut choices = Vec::new();
    let saved = saved.trim();
    let row = |device: &tecloid_core::mapper::devices::InputDevice, group| DeviceChoice {
        label: devices::label(&device.name, &device.path).into(),
        detail: devices::short_path(&device.path).into(),
        path: device.path.clone().into(),
        group,
        issue: role_issue(device, mouse).unwrap_or(Msg::None).to_ui(),
        denied: device.access_denied,
        ..Default::default()
    };
    // The saved path may be another link to a listed device: that device is
    // the saved one, not a missing one.
    let saved_device = (!saved.is_empty())
        .then(|| {
            devices
                .iter()
                .position(|device| device.path == saved)
                .or_else(|| {
                    devices
                        .iter()
                        .position(|device| devices::same_device(&device.path, saved))
                })
        })
        .flatten();
    match saved_device.map(|index| &devices[index]) {
        _ if saved.is_empty() => {}
        None => choices.push(DeviceChoice {
            label: devices::label("", saved).into(),
            detail: devices::short_path(saved).into(),
            path: saved.into(),
            group: DeviceGroup::Missing,
            ..Default::default()
        }),
        Some(device) if role_issue(device, mouse).is_some() => {
            choices.push(row(device, DeviceGroup::Unsuitable));
        }
        Some(_) => {}
    }
    // Virtual devices (ydotoold, other remappers) also pass the keyboard
    // heuristic, but are never the keyboard the user types on.
    let group_of = |device: &tecloid_core::mapper::devices::InputDevice| {
        if role_issue(device, mouse).is_some() {
            DeviceGroup::Excluded
        } else if device.is_virtual {
            DeviceGroup::VirtualDevice
        } else if if mouse {
            device.is_mouse
        } else {
            device.is_keyboard
        } {
            DeviceGroup::Suggested
        } else {
            DeviceGroup::Other
        }
    };
    for group in [
        DeviceGroup::Suggested,
        DeviceGroup::Other,
        DeviceGroup::VirtualDevice,
        DeviceGroup::Excluded,
    ] {
        for (index, device) in devices
            .iter()
            .enumerate()
            .filter(|(_, device)| group_of(device) == group)
        {
            if group == DeviceGroup::Excluded && saved_device == Some(index) {
                continue;
            }
            choices.push(row(device, group));
        }
    }
    // The suggested tab hides paths, so rows sharing a name keep theirs.
    let shown = |choice: &DeviceChoice| {
        matches!(
            choice.group,
            DeviceGroup::Missing | DeviceGroup::Unsuitable | DeviceGroup::Suggested
        )
    };
    let labels: Vec<_> = choices
        .iter()
        .filter(|choice| shown(choice))
        .map(|choice| choice.label.clone())
        .collect();
    for choice in choices.iter_mut().filter(|choice| shown(choice)) {
        choice.ambiguous = labels
            .iter()
            .filter(|label| **label == choice.label)
            .count()
            > 1;
    }
    choices
}

/// Rows matching `query`: the suggested devices and a saved one that is
/// missing or does not fit, or every listed device when `all`.
fn filtered_devices(
    choices: ModelRc<DeviceChoice>,
    query: &str,
    all: bool,
) -> ModelRc<DeviceChoice> {
    let query = query.trim().to_lowercase();
    ModelRc::new(VecModel::from(
        choices
            .iter()
            .filter(|choice| {
                choice.group != DeviceGroup::Excluded
                    && (all
                        || matches!(
                            choice.group,
                            DeviceGroup::Missing | DeviceGroup::Unsuitable | DeviceGroup::Suggested
                        ))
                    && (choice.label.to_lowercase().contains(&query)
                        || choice.path.to_lowercase().contains(&query))
            })
            .collect::<Vec<_>>(),
    ))
}

/// Row for the device a typed `path` opens: the same path, or another
/// link to the same device.
fn find_device(choices: ModelRc<DeviceChoice>, path: &str) -> DeviceMatch {
    let path = path.trim();
    let position = |matches: &dyn Fn(&str) -> bool| {
        choices
            .iter()
            .position(|choice| matches(&choice.path))
            .map(|index| index as i32)
    };
    if path.is_empty() {
        return DeviceMatch {
            index: -1,
            exact: false,
        };
    }
    if let Some(index) = position(&|choice| choice == path) {
        return DeviceMatch { index, exact: true };
    }
    let index = position(&|choice| tecloid_core::mapper::devices::same_device(choice, path));
    DeviceMatch {
        index: index.unwrap_or(-1),
        exact: false,
    }
}

/// Why the connected device `path` opens cannot take the picker's role.
/// A missing device can still be chosen: it is checked once connected.
fn unsuitable_choice(choices: ModelRc<DeviceChoice>, path: &str) -> Option<crate::ui::Message> {
    let found = find_device(choices.clone(), path);
    let choice = choices.row_data(usize::try_from(found.index).ok()?)?;
    (!choice.issue.id.is_empty()).then_some(choice.issue)
}

/// Whether rows of `group` sit under a heading.
fn has_heading(group: DeviceGroup) -> bool {
    group == DeviceGroup::VirtualDevice
}

/// Offset of row `index`, given the row and group heading heights in pixels.
fn device_offset(choices: ModelRc<DeviceChoice>, index: i32, row: i32, heading: i32) -> i32 {
    let mut group = DeviceGroup::Missing;
    choices
        .iter()
        .take(index.max(0) as usize)
        .map(|choice| {
            let starts_group = has_heading(choice.group) && choice.group != group;
            group = choice.group;
            row + if starts_group { heading } else { 0 }
        })
        .sum()
}

pub(crate) fn refresh_devices(ui: &SettingsWindow) {
    discover_devices(ui, tecloid_core::mapper::runtime::discover_input_devices);
}

fn discover_devices(
    ui: &SettingsWindow,
    load: impl FnOnce() -> Result<devices::DeviceDiscovery, String> + Send + 'static,
) {
    let e = ui.global::<SettingsEditor>();
    for (rows, saved, mouse) in [
        (e.get_input_devices(), e.get_keyboard_device_path(), false),
        (e.get_mouse_devices(), e.get_mouse_device_path(), true),
    ] {
        if !saved.is_empty() && find_device(rows.clone(), &saved).index < 0 {
            let mut choices: Vec<_> = rows.iter().collect();
            choices.extend(device_choices(&[], mouse, &saved));
            let choices = ModelRc::new(VecModel::from(choices));
            if mouse {
                e.set_mouse_devices(choices);
            } else {
                e.set_input_devices(choices);
            }
        }
    }
    if e.get_devices_loading() {
        return;
    }
    e.set_devices_loading(true);
    let weak = ui.as_weak();
    std::thread::spawn(move || {
        let result = load();
        let _ = weak.upgrade_in_event_loop(move |ui| {
            publish_devices(&ui, result);
        });
    });
}

fn publish_devices(ui: &SettingsWindow, result: Result<devices::DeviceDiscovery, String>) {
    let e = ui.global::<SettingsEditor>();
    e.set_devices_loading(false);
    let devices = match result {
        Ok(discovery) => {
            // Devices with a specific access hint show it on their own row.
            e.set_device_discovery_error(
                if discovery.unavailable.iter().any(|node| node.denied)
                    || discovery
                        .devices
                        .iter()
                        .any(|node| node.access_denied && node.access_hint.is_none())
                {
                    Msg::InputAccess(InputAccessIssue::InputDenied)
                } else {
                    Msg::None
                }
                .to_ui(),
            );
            discovery.devices
        }
        Err(error) => {
            log::warn!("input device discovery: {error}");
            e.set_device_discovery_error(
                if cfg!(target_os = "linux") {
                    Msg::InputDiscoveryFailed(error)
                } else {
                    Msg::MapperUnsupported
                }
                .to_ui(),
            );
            check_input_access(ui);
            return;
        }
    };
    input_selection::publish(ui, &devices);
    let keyboards = device_choices(&devices, false, &e.get_keyboard_device_path());
    e.set_input_devices(ModelRc::new(VecModel::from(keyboards)));
    let mice = device_choices(&devices, true, &e.get_mouse_device_path());
    e.set_mouse_devices(ModelRc::new(VecModel::from(mice)));
    check_input_access(ui);
}

fn persist(document: &Document, state: &mut State, form: &Form) -> (bool, Msg) {
    state.problem = None;
    let Some(base) = state.base.as_ref() else {
        return (false, Msg::LoadConfigFirst);
    };
    if form == base {
        return (false, Msg::None);
    }
    let mut settings = document.read().settings().clone();
    state.problem = form.apply(base, &mut settings).err();
    let validation = state
        .problem
        .as_ref()
        .map(|problem| problem.message.clone());
    if settings == *document.read().settings() {
        if validation.is_none() {
            state.base = None;
        }
        return (false, validation.unwrap_or(Msg::None));
    }
    let saved = document.edit(View::Settings, |config| {
        config.update_settings(|current| *current = settings)
    });
    let applied = saved.is_ok();
    if applied && validation.is_none() {
        state.base = None;
    }
    (
        applied,
        super::outcome(&saved, validation.unwrap_or(Msg::None)),
    )
}

fn save(ui: &SettingsWindow, document: &Document, state: &mut State) -> Msg {
    let form = Form::read(ui, &state.matchers);
    let before = Form::from_settings(document.read().settings());
    let (_, message) = persist(document, state, &form);
    ui.global::<SettingsEditor>().set_problem_field(
        state
            .problem
            .as_ref()
            .map_or(SettingsField::None, |problem| problem.field),
    );
    refresh(ui, document, state, false);
    let after = Form::from_settings(document.read().settings());
    if before.keyboard != after.keyboard || before.mouse != after.mouse {
        refresh_devices(ui);
        ui.global::<AppState>().invoke_devices_changed();
    }
    message
}

/// Show and return what keeps the mapper from using the input devices.
pub(crate) fn check_input_access(ui: &SettingsWindow) -> Vec<InputAccessIssue> {
    let e = ui.global::<SettingsEditor>();
    if !ui.global::<AppState>().get_mapper_running() {
        e.set_mouse_status(
            Msg::MouseStatus(tecloid_core::mapper::mouse::probe(
                path(&e.get_mouse_device_path()).as_deref(),
            ))
            .to_ui(),
        );
    }
    let keyboard = e.get_keyboard_device_path();
    let keyboard = keyboard.trim();
    // Another system's id names no keyboard here: every device is checked.
    let issues = tecloid_core::platform::input_access_issues(
        tecloid_core::config::model::local_device_id(
            keyboard,
            tecloid_core::config::model::DeviceRole::Keyboard,
        )
        .then_some(keyboard),
    );
    let messages: Vec<_> = issues
        .iter()
        .map(|issue| Msg::InputAccess(*issue).to_ui())
        .collect();
    e.set_input_issues(ModelRc::new(VecModel::from(messages)));
    issues
}

/// Prepare a user-requested start without opening devices; shared by all start controls.
pub(crate) fn prepare_mapper_start(ui: &SettingsWindow) -> bool {
    if ui.global::<SettingsEditor>().invoke_flush_pending() {
        return true;
    }
    ui.invoke_navigate(crate::ui::Page::Settings, crate::ui::MenuKind::Emoji);
    false
}

fn apply_keymaps_dir(ui: &SettingsWindow, document: &Document, path: Option<&std::path::Path>) {
    let before = document.read().paths().keymaps_dir();
    if !ui
        .global::<crate::ui::KeymapLibrary>()
        .invoke_flush_drafts()
    {
        crate::notifications::report(ui, &Msg::SaveKeymapFirst);
        return;
    }
    let result = document.edit_library(|config| config.change_keymaps_dir(path));
    let (folder, after) = {
        let config = document.read();
        (
            config.settings().keymaps_dir.clone().unwrap_or_default(),
            config.paths().keymaps_dir(),
        )
    };
    ui.global::<SettingsEditor>().set_keymaps_dir(folder.into());
    if result.is_ok() && before != after {
        let library = ui.global::<crate::ui::KeymapLibrary>();
        library.invoke_reset_context();
        library.invoke_discard_drafts();
        library.set_editor_open(false);
        library.invoke_refresh();
    }
    crate::notifications::report(ui, &super::outcome(&result, Msg::None));
}

pub(super) fn bind(ui: &SettingsWindow, document: &Rc<Document>) {
    input_selection::bind(ui, document);
    let state = Rc::new(RefCell::new(State::default()));
    let e = ui.global::<SettingsEditor>();
    let weak = ui.as_weak();
    e.on_open_directory(|path| {
        if let Err(error) =
            tecloid_core::storage::open_directory(std::path::Path::new(path.as_str()))
        {
            eprintln!("Failed to open directory: {error}");
        }
    });
    e.on_reset_text_permissions(move || {
        #[cfg(target_os = "linux")]
        tecloid_core::text_input::portal::reset_permissions();
        if let Some(ui) = weak.upgrade() {
            crate::notifications::send(&ui, Msg::TextPermissionsReset);
        }
    });
    let choices = ui.global::<DeviceChoices>();
    choices.on_filter(|choices, query, all| filtered_devices(choices, &query, all));
    let row = choices.get_row_height() as i32;
    let heading = choices.get_heading_height() as i32;
    choices.on_offset(move |items, index| device_offset(items, index, row, heading));
    // A saved path may be another link to a listed device.
    choices.on_position(|items, path| find_device(items, &path).index);
    choices.on_find_device(|items, path| find_device(items, &path));
    e.on_visible_text_methods(|methods, in_development, selected| {
        let indices = methods
            .iter()
            .filter(|&index| {
                in_development
                    || index == selected
                    || !matches!(
                        TextMode::ALL.get(index as usize),
                        Some(TextMode::LibeiOnly | TextMode::Keycode | TextMode::Ydotool)
                    )
            })
            .collect::<Vec<_>>();
        ModelRc::new(VecModel::from(indices))
    });
    e.on_filter_text_labels(|methods, labels| {
        strings(
            methods
                .iter()
                .filter_map(|index| labels.row_data(index as usize)),
        )
    });
    e.on_text_method_row(|methods, selected| {
        methods
            .iter()
            .position(|index| index == selected)
            .map_or(-1, |row| row as i32)
    });
    #[cfg(target_os = "linux")]
    {
        let settings = document.read().settings().clone();
        let weak = ui.as_weak();
        std::thread::spawn(move || {
            let methods = tecloid_core::text_input::methods::discover(&settings);
            let _ = weak.upgrade_in_event_loop(move |ui| {
                let e = ui.global::<SettingsEditor>();
                e.set_default_text_mode_index(choice_index(&TextMode::ALL, &methods.recommended));
                let indices = [
                    TextMode::LibeiText,
                    TextMode::GnomeCommitText,
                    TextMode::LibeiWithClipboardFallback,
                    TextMode::Clipboard,
                    TextMode::Xdotool,
                    TextMode::LibeiOnly,
                    TextMode::Keycode,
                    TextMode::Ydotool,
                ]
                .iter()
                .filter(|mode| methods.supported.contains(mode))
                .map(|mode| choice_index(&TextMode::ALL, mode))
                .collect::<Vec<_>>();
                e.set_supported_text_methods(ModelRc::new(VecModel::from(indices)));
                e.set_text_methods_loaded(true);
            });
        });
    }
    e.set_app_version(env!("CARGO_PKG_VERSION").into());
    e.set_text_modes(strings(TextMode::ALL.map(TextMode::as_str)));
    e.set_fullscreen_non_games(
        tecloid_core::gamemode::FULLSCREEN_NON_GAMES
            .join(", ")
            .into(),
    );
    e.set_game_launchers(tecloid_core::gamemode::GAME_LAUNCHERS.join(", ").into());
    let defaults = Form::from_settings(&AppSettings::default());
    e.set_default_hold_timeout(defaults.hold.clone().into());
    e.set_default_long_hold_timeout(defaults.long_hold.clone().into());
    e.set_default_double_tap_timeout(defaults.double_tap.clone().into());
    e.set_default_trigger_chord_timeout(defaults.trigger_chord.clone().into());
    e.set_default_macro_pause(defaults.macro_pause.clone().into());
    e.set_default_modifier_delay(defaults.modifier_delay.clone().into());
    e.set_default_macro_timeout(defaults.macro_timeout.clone().into());
    {
        let config = document.read();
        e.set_keymaps_dir(
            config
                .settings()
                .keymaps_dir
                .as_deref()
                .unwrap_or("")
                .into(),
        );
        e.set_settings_dir(config.paths().settings_dir().display().to_string().into());
        e.set_default_keymaps_dir(
            config
                .paths()
                .default_keymaps_dir()
                .display()
                .to_string()
                .into(),
        );
    }
    let choose_weak = ui.as_weak();
    e.on_choose_keymaps_dir(move || {
        let Some(ui) = choose_weak.upgrade() else {
            return;
        };
        let e = ui.global::<SettingsEditor>();
        if e.get_choosing_keymaps_dir() {
            return;
        }
        let title = ui
            .global::<crate::ui::Locale>()
            .invoke_text(Msg::ChooseKeymapsFolder.to_ui())
            .to_string();
        e.set_choosing_keymaps_dir(true);
        let weak = ui.as_weak();
        std::thread::spawn(move || {
            let picked =
                tecloid_core::platform::file_chooser::pick(&title, true).and_then(|path| {
                    path.map(|path| {
                        path.into_os_string()
                            .into_string()
                            .map_err(|_| "folder path cannot be represented as UTF-8".to_owned())
                    })
                    .transpose()
                });
            let _ = weak.upgrade_in_event_loop(move |ui| {
                let e = ui.global::<SettingsEditor>();
                e.set_choosing_keymaps_dir(false);
                match picked {
                    Ok(Some(path)) => e.invoke_apply_keymaps_dir(path.into()),
                    Ok(None) => {}
                    Err(error) => {
                        log::error!("choose keymaps folder: {error}");
                        crate::notifications::report(&ui, &Msg::ConfigIo);
                    }
                }
            });
        });
    });
    on!(ui, e.on_open_doc, doc = document => |_ui, slug| {
        let language = crate::i18n::Language::resolve(doc.read().settings().locale);
        let url = crate::docs::url(language, &slug);
        if let Err(error) = tecloid_core::platform::open_url(&url) {
            log::warn!("open documentation {url}: {error}");
        }
    });
    e.on_open_repo(|| {
        if let Err(error) = tecloid_core::platform::open_url(crate::docs::REPO_URL) {
            log::warn!("open repository {}: {error}", crate::docs::REPO_URL);
        }
    });
    e.on_open_issues(|| {
        if let Err(error) = tecloid_core::platform::open_url(crate::docs::ISSUES_URL) {
            log::warn!("open issues {}: {error}", crate::docs::ISSUES_URL);
        }
    });
    on!(ui, e.on_apply_keymaps_dir, doc = document => |ui, path| {
        apply_keymaps_dir(&ui, &doc, Some(std::path::Path::new(path.as_str())));
    });
    refresh(ui, document, &mut state.borrow_mut(), true);
    refresh_devices(ui);

    super::autosave::subscribe(
        ui,
        document,
        View::Settings,
        &state,
        |ui, document, state| refresh(ui, document, state, false),
    );

    on!(ui, e.on_save, doc = document, shared = state => |ui| {
        super::autosave::Draft::save(&mut *shared.borrow_mut(), &ui, &doc);
    });

    on!(ui, e.on_flush_pending, doc = document, shared = state => |ui| {
        let mut state = shared.borrow_mut();
        super::autosave::Draft::save(&mut *state, &ui, &doc);
        let clean = state.base.as_ref().is_some_and(|base| Form::read(&ui, &state.matchers) == *base);
        if !clean && state.problem.is_some() {
            ui.global::<SettingsEditor>().set_tab(crate::ui::SettingsTab::KeyBehavior);
        }
        clean
    });

    on!(ui, e.on_discard_pending, doc = document, shared = state => |ui| {
        let mut state = shared.borrow_mut();
        state.autosave.cancel();
        state.problem = None;
        refresh(&ui, &doc, &mut state, true);
        let e = ui.global::<SettingsEditor>();
        e.set_problem_field(SettingsField::None);
        e.set_message(Msg::None.to_ui());
    });

    on!(ui, e.on_schedule_save, doc = document, shared = state => |ui| {
        super::autosave::schedule(&ui, &doc, &shared);
    });

    on!(ui, e.on_refresh_commands, doc = document, shared = state => |ui| {
        refresh_commands(&ui, &doc, &mut shared.borrow_mut());
    });

    on!(ui, e.on_set_commands_allowed, doc = document => |ui, keymap_id, allowed| {
        let _ = super::change(
            &ui,
            &doc,
            View::Settings,
            |config| config.update_settings(|settings| settings.set_commands_allowed(&keymap_id, allowed)),
            || {},
            |_| {},
        );
        // Show what was saved: a failed save puts the checkbox back.
        show_command_keymaps(&ui, &doc);
    });

    on!(ui, e.on_refresh_devices => |ui| {
        refresh_devices(&ui);
    });

    on!(ui, e.on_refresh_visible_devices => |ui| {
        if ui.window().is_visible() {
            ui.global::<SettingsEditor>().invoke_refresh_devices();
        }
    });

    on!(ui, e.on_select_device, doc = document => |ui, value| {
        let e = ui.global::<SettingsEditor>();
        if let Some(issue) = unsuitable_choice(e.get_input_devices(), &value) {
            e.set_message(issue);
            return false;
        }
        e.set_keyboard_device_path(value.trim().into());
        e.invoke_save();
        let saved = form_device(&doc.read().settings().input_device_paths, DeviceRole::Keyboard);
        let applied = saved == path(&value);
        if !applied {
            e.set_keyboard_device_path(saved.unwrap_or_default().into());
        }
        applied
    });

    on!(ui, e.on_select_mouse, doc = document => |ui, value| {
        let e = ui.global::<SettingsEditor>();
        if let Some(issue) = unsuitable_choice(e.get_mouse_devices(), &value) {
            e.set_message(issue);
            return false;
        }
        e.set_mouse_device_path(value.trim().into());
        e.invoke_save();
        let saved = form_device(&doc.read().settings().input_mouse_device_paths, DeviceRole::Mouse);
        let applied = saved == path(&value);
        if !applied {
            e.set_mouse_device_path(saved.unwrap_or_default().into());
        }
        applied
    });

    on!(ui, e.on_save_process, shared = state => |ui, index, name, window_only, blacklist| {
        let e = ui.global::<SettingsEditor>();
        let mut state = shared.borrow_mut();
        if !save_matcher(&mut state.matchers, index, &name, window_only, blacklist) {
            return;
        }
        show_matchers(&e, &state.matchers);
        drop(state);
        e.invoke_save();
    });

    on!(ui, e.on_delete_process, shared = state => |ui, index| {
        let e = ui.global::<SettingsEditor>();
        let mut state = shared.borrow_mut();
        let Some(index) = super::index(index, state.matchers.len())
        else {
            return;
        };
        state.matchers.remove(index);
        show_matchers(&e, &state.matchers);
        drop(state);
        e.invoke_save();
    });
}

#[cfg(test)]
#[path = "settings/tests.rs"]
mod tests;
