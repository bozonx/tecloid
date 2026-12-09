//! Rules page: triggers that activate layers or run actions.

use super::{game_condition, game_condition_value, parse_list};
use crate::{
    document::{Document, Saved, View},
    i18n::Msg,
    ui::{
        ActionPicker, HoldBehavior as UiHoldBehavior, HoldDetection, PickerTarget, PickerTitle,
        RuleDialog, RuleLayerChoice, RuleRow, RulesEditor, SettingsWindow,
    },
};
use slint::{ComponentHandle, Model, ModelRc, VecModel};
use std::rc::Rc;
use tecloid_core::config::{
    diagnostics, ids,
    model::{HoldBehavior, KeyRule, KeymapPreset, Layer, TapDecision},
    rule_edit::{RuleOptions, RuleOptionsError},
};

/// How long a newly created rule stays highlighted.
const CREATED_HIGHLIGHT: std::time::Duration = std::time::Duration::from_millis(1400);

fn join(value: &Option<Vec<String>>) -> String {
    value
        .as_ref()
        .map(|items| super::condition_list(items))
        .unwrap_or_default()
}

/// Up to [`CHIP_ITEMS`] entries for a rule-card chip, then `+N` for the rest.
fn chip_text(value: &Option<Vec<String>>) -> String {
    let items = value.as_deref().unwrap_or_default();
    let mut text = items
        .iter()
        .take(CHIP_ITEMS)
        .map(String::as_str)
        .collect::<Vec<_>>()
        .join(", ");
    if items.len() > CHIP_ITEMS {
        text.push_str(&format!(" +{}", items.len() - CHIP_ITEMS));
    }
    text
}

const CHIP_ITEMS: usize = 3;

fn optional_list(value: &str) -> Option<Vec<String>> {
    let items = parse_list(value);
    (!items.is_empty()).then_some(items)
}

fn timeout_text(value: Option<u64>) -> String {
    value.map(|v| v.to_string()).unwrap_or_default()
}

/// Empty inherits the setting; otherwise use the shared tap/hold range.
fn parse_timeout(value: &str) -> Result<Option<u64>, Msg> {
    let value = value.trim();
    if value.is_empty() {
        return Ok(None);
    }
    value
        .parse::<u64>()
        .ok()
        .filter(|value| tecloid_core::config::timing::TAP_HOLD.contains(*value))
        .map(Some)
        .ok_or(Msg::TimeoutInvalid)
}

/// Long-hold duration in milliseconds, as entered in a rule or in Settings.
pub(super) fn parse_long_hold(value: &str) -> Result<u64, Msg> {
    value
        .trim()
        .parse()
        .ok()
        .filter(|ms| tecloid_core::config::timing::LONG_HOLD.contains(*ms))
        .ok_or(Msg::LongHoldInvalid)
}

fn optional_long_hold(value: &str) -> Result<Option<u64>, Msg> {
    if value.trim().is_empty() {
        Ok(None)
    } else {
        parse_long_hold(value).map(Some)
    }
}

/// Empty uses twice the hold threshold; 0 turns the late tap off.
fn parse_retro_tap(value: &str) -> Result<Option<u64>, Msg> {
    let value = value.trim();
    if value.is_empty() {
        return Ok(None);
    }
    value
        .parse::<u64>()
        .ok()
        .filter(|value| tecloid_core::config::timing::RETRO_TAP.contains(*value))
        .map(Some)
        .ok_or(Msg::RetroTapInvalid)
}

/// Editable text stays separate from the saved rule until all fields validate.
struct AdvancedDraft {
    hold_timeout: String,
    double_timeout: String,
    long_hold_timeout: String,
    retro_tap: String,
    hold: Option<String>,
    detection: HoldDetection,
}

impl AdvancedDraft {
    fn apply(&self, rule: &mut KeyRule) -> Result<(), Msg> {
        let hold = parse_timeout(&self.hold_timeout)?;
        let double = parse_timeout(&self.double_timeout)?;
        let long_hold = optional_long_hold(&self.long_hold_timeout)?;
        let retro_tap = parse_retro_tap(&self.retro_tap)?;
        RuleOptions {
            hold_timeout_ms: hold,
            double_tap_timeout_ms: double,
            long_hold_timeout_ms: long_hold,
            retro_tap_ms: retro_tap,
            hold_action: self.hold.clone(),
            tap_decision: match self.detection {
                HoldDetection::Release => Some(TapDecision::PermissiveHold),
                HoldDetection::Press => Some(TapDecision::HoldOnOtherKeyPress),
                HoldDetection::Inherit => None,
            },
        }
        .apply(rule)
        .map_err(|error| match error {
            RuleOptionsError::Timeout => Msg::TimeoutInvalid,
            RuleOptionsError::LongHold => Msg::LongHoldInvalid,
            RuleOptionsError::RetroTap => Msg::RetroTapInvalid,
            RuleOptionsError::HeldKey => Msg::ActionRequired,
        })?;
        Ok(())
    }
}

fn hold_mode(rule: &KeyRule) -> UiHoldBehavior {
    match rule.hold_behavior() {
        HoldBehavior::None => UiHoldBehavior::None,
        HoldBehavior::Layer => UiHoldBehavior::Layer,
        HoldBehavior::Action => UiHoldBehavior::Action,
    }
}

fn hold_behavior(mode: UiHoldBehavior) -> HoldBehavior {
    match mode {
        UiHoldBehavior::None => HoldBehavior::None,
        UiHoldBehavior::Layer => HoldBehavior::Layer,
        UiHoldBehavior::Action => HoldBehavior::Action,
    }
}

fn hold_detection(rule: &KeyRule) -> HoldDetection {
    match rule.tap_decision {
        None => HoldDetection::Inherit,
        Some(TapDecision::PermissiveHold) => HoldDetection::Release,
        Some(TapDecision::HoldOnOtherKeyPress) => HoldDetection::Press,
    }
}

fn layer_name(keymap: &KeymapPreset, id: &str) -> String {
    keymap
        .layers
        .iter()
        .find(|layer| layer.id == id)
        .map_or_else(|| id.to_owned(), |layer| layer.name.clone())
}

fn has_conditions(rule: &KeyRule) -> bool {
    rule.condition_game_mode.is_some()
        || rule.condition_keyboard_layouts.is_some()
        || rule.condition_window_patterns.is_some()
        || rule.condition_excluded_window_patterns.is_some()
}

/// Selected rule index, or `None` when nothing valid is selected.
fn selected(ui: &SettingsWindow, document: &Document) -> Option<usize> {
    super::index(
        ui.global::<RulesEditor>().get_selected(),
        document.read().keymap().rules.len(),
    )
}

/// The document revision is opaque to Slint; keep the full u64 as text.
fn remember_edit(ui: &SettingsWindow, document: &Document) {
    let editor = ui.global::<RulesEditor>();
    editor.set_edit_revision(document.revision().to_string().into());
    editor.set_edit_selected(editor.get_selected());
    editor.set_adding(false);
}

fn check_edit(ui: &SettingsWindow, document: &Document) -> Result<(), Msg> {
    let editor = ui.global::<RulesEditor>();
    if editor.get_edit_revision() != document.revision().to_string()
        || editor.get_edit_selected() != editor.get_selected()
    {
        return Err(Msg::from(
            &tecloid_core::config_document::ConfigError::EditConflict,
        ));
    }
    Ok(())
}

fn editable(ui: &SettingsWindow, document: &Document) -> Option<usize> {
    let result = check_edit(ui, document).and_then(|()| {
        selected(ui, document)
            .ok_or_else(|| Msg::from(&tecloid_core::config_document::ConfigError::EditConflict))
    });
    match result {
        Ok(index) => Some(index),
        Err(error) => {
            ui.global::<RulesEditor>()
                .set_status(crate::notifications::report(ui, &error));
            None
        }
    }
}

/// Show the rules; with `fields` also load the selected rule into the
/// editable fields (never while the user types into them).
fn refresh(ui: &SettingsWindow, document: &Document, fields: bool) {
    let config = document.read();
    let keymap = config.keymap();
    let editor = ui.global::<RulesEditor>();
    editor.set_default_long_hold_timeout(
        config
            .settings()
            .default_long_hold_timeout_ms
            .to_string()
            .into(),
    );
    editor.set_default_hold_timeout(config.settings().default_hold_timeout_ms.to_string().into());
    editor.set_default_hold_detection(
        if config.settings().tap_decision == TapDecision::HoldOnOtherKeyPress {
            HoldDetection::Press
        } else {
            HoldDetection::Release
        },
    );
    editor.set_default_double_timeout(
        config
            .settings()
            .default_double_tap_timeout_ms
            .to_string()
            .into(),
    );
    let issues = diagnostics::analyze_rules(&config.config().for_runtime());
    let rows = keymap
        .rules
        .iter()
        .map(|rule| RuleRow {
            diagnostic: issues
                .iter()
                .filter(|issue| issue.rule_id == rule.id)
                .max_by_key(|issue| issue.code.is_error())
                .map(|issue| Msg::Rule(issue.clone()).to_ui())
                .unwrap_or_default(),
            key: crate::keyboard::evdev_label(&rule.key)
                .unwrap_or_else(|| rule.key.clone())
                .into(),
            tap: crate::keyboard::evdev_label(rule.tap_action.as_deref().unwrap_or_default())
                .unwrap_or_else(|| super::one_line(rule.tap_action.as_deref().unwrap_or_default()))
                .into(),
            hold: crate::keyboard::evdev_label(rule.hold_action.as_deref().unwrap_or_default())
                .unwrap_or_else(|| rule.hold_action.clone().unwrap_or_default())
                .into(),
            long_hold: crate::keyboard::evdev_label(&rule.long_hold_action)
                .unwrap_or_else(|| super::one_line(&rule.long_hold_action))
                .into(),
            long_hold_timeout: timeout_text(rule.long_hold_timeout_ms).into(),
            hold_mode: hold_mode(rule),
            is_chord: rule.key.contains('+'),
            double_tap: crate::keyboard::evdev_label(&rule.double_tap_action)
                .unwrap_or_else(|| super::one_line(&rule.double_tap_action))
                .into(),
            layer: layer_name(keymap, &rule.layer_id).into(),
            has_conditions: has_conditions(rule),
            game: game_condition(rule.condition_game_mode.as_deref()),
            languages: join(&rule.condition_keyboard_layouts).into(),
            applications: chip_text(&rule.condition_window_patterns).into(),
            excluded: chip_text(&rule.condition_excluded_window_patterns).into(),
            hold_timeout: if hold_mode(rule) == UiHoldBehavior::Action {
                String::new()
            } else {
                timeout_text(rule.hold_timeout_ms)
            }
            .into(),
            hold_detection: hold_detection(rule),
            double_timeout: timeout_text(if rule.key.contains('+') {
                None
            } else {
                rule.double_tap_timeout_ms
            })
            .into(),
            retro_tap: timeout_text(rule.retro_tap_ms).into(),
            enabled: rule.is_enabled(),
            swallow_tap: rule.tap_action.is_none(),
            swallow_hold: rule.hold_action.is_none(),
            advanced: rule.tap_decision.is_some(),
            key_category: super::picker::category_for_value(&rule.key),
            tap_category: super::picker::category_for_value(
                rule.tap_action.as_deref().unwrap_or_default(),
            ),
            hold_category: super::picker::category_for_value(
                rule.hold_action.as_deref().unwrap_or_default(),
            ),
            double_category: super::picker::category_for_value(&rule.double_tap_action),
            long_hold_category: super::picker::category_for_value(&rule.long_hold_action),
        })
        .collect::<Vec<_>>();
    let model = editor.get_rows();
    if let Some(model) = model.as_any().downcast_ref::<VecModel<RuleRow>>()
        && model.row_count() == rows.len()
    {
        for (index, row) in rows.into_iter().enumerate() {
            model.set_row_data(index, row);
        }
    } else {
        editor.set_rows(ModelRc::new(VecModel::from(rows)));
    }
    let index = super::index(editor.get_selected(), keymap.rules.len());
    editor.set_selected(index.map_or(-1, |index| index as i32));
    if fields {
        remember_edit(ui, document);
    }
    let (true, Some(rule)) = (fields, index.and_then(|index| keymap.rules.get(index))) else {
        return;
    };
    editor.set_enabled(rule.is_enabled());
    editor.set_original_enabled(rule.is_enabled());
    editor.set_key(rule.key.clone().into());
    editor.set_layer(rule.layer_id.clone().into());
    editor.set_tap(rule.tap_action.clone().unwrap_or_default().into());
    editor.set_swallow_tap(rule.tap_action.is_none());
    editor.set_hold(rule.hold_action.clone().unwrap_or_default().into());
    editor.set_long_hold(rule.long_hold_action.clone().into());
    editor.set_hold_mode(hold_mode(rule));
    let long_timeout = timeout_text(rule.long_hold_timeout_ms);
    editor.set_long_hold_timeout(long_timeout.clone().into());
    editor.set_original_long_hold_timeout(long_timeout.into());
    editor.set_swallow_hold(rule.hold_action.is_none());
    editor.set_is_chord(rule.key.contains('+'));
    editor.set_double_tap(rule.double_tap_action.clone().into());
    editor.set_game_mode(game_condition(rule.condition_game_mode.as_deref()));
    editor.set_keyboard_layouts(join(&rule.condition_keyboard_layouts).into());
    editor.set_apps_include(join(&rule.condition_window_patterns).into());
    editor.set_apps_exclude(join(&rule.condition_excluded_window_patterns).into());
    editor.set_original_hold(rule.hold_action.clone().unwrap_or_default().into());
    editor.set_original_swallow_hold(rule.hold_action.is_none());
    let decision = hold_detection(rule);
    editor.set_hold_detection(decision);
    editor.set_original_hold_detection(decision);
    editor.set_hold_timeout(timeout_text(rule.hold_timeout_ms).into());
    editor.set_double_timeout(timeout_text(rule.double_tap_timeout_ms).into());
    editor.set_original_hold_timeout(timeout_text(rule.hold_timeout_ms).into());
    editor.set_original_double_timeout(timeout_text(rule.double_tap_timeout_ms).into());
    editor.set_retro_tap(timeout_text(rule.retro_tap_ms).into());
    editor.set_original_retro_tap(timeout_text(rule.retro_tap_ms).into());
}

/// Status after a saved change: mapper problems first, then rule warnings.
fn report<T>(
    ui: &SettingsWindow,
    document: &Document,
    saved: &Saved<T>,
    ok: Msg,
    previous: &[diagnostics::RuleIssue],
) -> Msg {
    let issue = diagnostics::analyze(&document.read().config().for_runtime())
        .into_iter()
        .max_by_key(|issue| (issue.code.is_error(), !previous.contains(issue)));
    let message = match (&saved.runtime, issue) {
        (Err(_), _) => saved.message(ok),
        (Ok(()), Some(issue)) => Msg::Rule(issue),
        (Ok(()), None) => ok,
    };
    let status = if matches!(&message, Msg::Rule(issue) if previous.contains(issue)) {
        message.to_ui()
    } else {
        crate::notifications::report(ui, &message)
    };
    ui.global::<RulesEditor>().set_status(status);
    message
}

/// Save `edit` of the keymap's rules and refresh the page.
fn change(
    ui: &SettingsWindow,
    document: &Document,
    fields: bool,
    edit: impl FnOnce(&mut KeymapPreset),
) -> Result<(), Msg> {
    let previous = diagnostics::analyze(&document.read().config().for_runtime());
    match document.edit(View::Rules, |config| config.update_keymap(edit)) {
        Ok(saved) => {
            refresh(ui, document, fields);
            report(ui, document, &saved, Msg::None, &previous);
            Ok(())
        }
        Err(error) => {
            refresh(ui, document, false);
            let message = Msg::from(&error);
            ui.global::<RulesEditor>()
                .set_status(crate::notifications::report(ui, &message));
            Err(message)
        }
    }
}

/// Change rule `index`; a rule that vanished meanwhile is left alone.
fn change_rule(
    ui: &SettingsWindow,
    document: &Document,
    index: usize,
    fields: bool,
    edit: impl FnOnce(&mut KeyRule),
) -> Result<(), Msg> {
    change(ui, document, fields, |keymap| {
        if let Some(rule) = keymap.rules.get_mut(index) {
            edit(rule);
        }
    })
}

/// Set the property a dialog (or the picker) edits.
fn set_property(rule: &mut KeyRule, property: RuleDialog, value: &str) -> Result<(), Msg> {
    match property {
        RuleDialog::Key | RuleDialog::DoubleTap => {
            let mut candidate = rule.clone();
            if property == RuleDialog::Key {
                candidate.key = value.into();
            } else {
                candidate.double_tap_action = value.into();
            }
            if let Some(issue) = diagnostics::chord_double_tap_issue(&candidate) {
                return Err(Msg::Rule(issue));
            }
            *rule = candidate;
        }
        RuleDialog::Layer => {
            if !value.is_empty() {
                set_hold_behavior(rule, HoldBehavior::Layer);
            }
            rule.layer_id = value.into();
        }
        RuleDialog::Tap => rule.tap_action = Some(value.into()),
        RuleDialog::Hold => {
            if !value.is_empty() {
                set_hold_behavior(rule, HoldBehavior::None);
            }
            rule.hold_action = Some(value.into());
        }
        RuleDialog::LongHold => {
            if !value.is_empty() {
                set_hold_behavior(rule, HoldBehavior::Action);
            }
            rule.long_hold_action = value.into();
        }
        RuleDialog::HoldTimeout => rule.hold_timeout_ms = parse_timeout(value)?,
        RuleDialog::DoubleTimeout => rule.double_tap_timeout_ms = parse_timeout(value)?,
        RuleDialog::None | RuleDialog::Conditions | RuleDialog::Advanced | RuleDialog::Remove => {}
    }
    Ok(())
}

/// Switch what holding the trigger does, dropping options of the other modes.
fn set_hold_behavior(rule: &mut KeyRule, behavior: HoldBehavior) {
    rule.set_hold_behavior(behavior);
}

/// Apply `value` to the property `RulesEditor.field` of the selected rule.
pub(super) fn choose(
    ui: &SettingsWindow,
    document: &Document,
    value: &str,
    command: Option<tecloid_core::config::model::Command>,
) -> Result<(), Msg> {
    let editor = ui.global::<RulesEditor>();
    let property = editor.get_field();
    check_edit(ui, document)?;
    if property == RuleDialog::Key && !tecloid_core::config::key_catalog::valid_trigger(value) {
        return Err(Msg::KeyCodeRequired);
    }
    if property == RuleDialog::Key && editor.get_adding() && editor.get_selected() == -1 {
        change(ui, document, true, |keymap| {
            let id = unique_rule_id(&keymap.rules);
            keymap.rules.insert(0, KeyRule::new(id, value));
        })?;
        editor.set_selected(0);
        editor.set_created(0);
        let weak = ui.as_weak();
        slint::Timer::single_shot(CREATED_HIGHLIGHT, move || {
            if let Some(ui) = weak.upgrade() {
                ui.global::<RulesEditor>().set_created(-1);
            }
        });
        refresh(ui, document, true);
        editor.set_field(RuleDialog::None);
        return Ok(());
    }
    if property == RuleDialog::Hold
        && !value.is_empty()
        && !tecloid_core::config::actions::valid_held_key(value)
    {
        return Err(Msg::ActionRequired);
    }
    // The advanced dialog keeps its held key as a draft until "Apply".
    if editor.get_dialog() == RuleDialog::Advanced && property == RuleDialog::Hold {
        if value.is_empty() {
            return Err(Msg::ActionRequired);
        }
        editor.set_hold(value.into());
        editor.set_swallow_hold(false);
        editor.set_field(RuleDialog::None);
        return Ok(());
    }
    let index = selected(ui, document)
        .ok_or_else(|| Msg::from(&tecloid_core::config_document::ConfigError::EditConflict))?;
    // Validate before saving so a bad value leaves the rule untouched.
    let mut candidate = document.read().keymap().rules[index].clone();
    set_property(&mut candidate, property, value)?;
    let previous = diagnostics::analyze(&document.read().config().for_runtime());
    let saved = document
        .edit(View::Rules, |config| {
            config.edit_keymap_with_commands(command, |config| {
                config.update_keymap(|keymap| {
                    let rule = &mut keymap.rules[index];
                    *rule = candidate;
                    if ui.global::<ActionPicker>().get_behavior()
                        == crate::ui::PickerBehavior::Swallow
                    {
                        match property {
                            RuleDialog::Tap => rule.tap_action = None,
                            RuleDialog::Hold => rule.hold_action = None,
                            _ => {}
                        }
                    }
                })
            })
        })
        .map_err(|error| Msg::from(&error))?;
    refresh(ui, document, true);
    report(ui, document, &saved, Msg::None, &previous);
    editor.set_dialog(RuleDialog::None);
    editor.set_field(RuleDialog::None);
    Ok(())
}

/// What the picker may assign to the rule property being edited.
pub(super) fn picker_request(ui: &SettingsWindow, key_only: bool) -> super::picker::PickerRequest {
    let editor = ui.global::<RulesEditor>();
    let field = editor.get_field();
    // The advanced dialog chooses "trigger itself" / "nothing" for the
    // held key; the picker only picks the key.
    let held_key = field == RuleDialog::Hold;
    let hold_layer =
        held_key && editor.get_dialog() == RuleDialog::Advanced && !editor.get_layer().is_empty();
    super::picker::PickerRequest {
        title: match field {
            RuleDialog::DoubleTap => PickerTitle::DoubleTap,
            RuleDialog::Tap => PickerTitle::Tap,
            RuleDialog::Hold => PickerTitle::Hold,
            RuleDialog::LongHold => PickerTitle::LongHold,
            _ => PickerTitle::Auto,
        },
        mode: match field {
            RuleDialog::Key if key_only => super::picker::PickerMode::Trigger,
            RuleDialog::Tap => super::picker::PickerMode::RuleTap,
            RuleDialog::Hold => super::picker::PickerMode::RuleHold,
            _ => super::picker::PickerMode::Action,
        },
        swallowed: match field {
            RuleDialog::Tap => editor.get_swallow_tap(),
            RuleDialog::Hold => editor.get_swallow_hold(),
            _ => false,
        },
        allow_default: matches!(field, RuleDialog::Tap | RuleDialog::DoubleTap),
        allow_swallow: field == RuleDialog::Tap,
        default_behavior: if matches!(field, RuleDialog::DoubleTap | RuleDialog::LongHold) {
            crate::ui::DefaultAssignmentBehavior::NoAction
        } else if hold_layer {
            crate::ui::DefaultAssignmentBehavior::LayerOnly
        } else {
            crate::ui::DefaultAssignmentBehavior::Passthrough
        },
        hold_layer,
        ..Default::default()
    }
}

fn layer_choices<'a>(layers: impl Iterator<Item = &'a Layer>) -> ModelRc<RuleLayerChoice> {
    ModelRc::new(VecModel::from(
        layers
            .map(|layer| RuleLayerChoice {
                id: layer.id.clone().into(),
                label: layer.name.clone().into(),
            })
            .collect::<Vec<_>>(),
    ))
}

fn unique_rule_id(rules: &[KeyRule]) -> String {
    (1..)
        .map(|n| format!("slint-rule-{n}"))
        .find(|id| rules.iter().all(|rule| rule.id != *id))
        .unwrap_or_else(|| ids::generate("rule-"))
}

pub(super) fn bind(ui: &SettingsWindow, document: &Rc<Document>) {
    refresh(ui, document, true);
    let weak = ui.as_weak();
    document.subscribe(View::Rules, move |document| {
        if let Some(ui) = weak.upgrade() {
            let editor = ui.global::<RulesEditor>();
            let picker_editing =
                editor.get_field() != RuleDialog::None && ui.global::<ActionPicker>().get_opened();
            let editing = editor.get_dialog() != RuleDialog::None || picker_editing;
            refresh(&ui, document, !editing);
            if !editing && editor.get_status().id == "config-edit-conflict" {
                editor.set_status(Msg::None.to_ui());
            } else if editor.get_dialog() != RuleDialog::None && check_edit(&ui, document).is_err()
            {
                editor.set_status(
                    Msg::from(&tecloid_core::config_document::ConfigError::EditConflict).to_ui(),
                );
            }
        }
    });
    let editor = ui.global::<RulesEditor>();

    on!(ui, editor.on_refresh, doc = document => |ui| {
        ui.global::<RulesEditor>().set_status(Msg::None.to_ui());
        refresh(&ui, &doc, true);
    });

    on!(ui, editor.on_select, doc = document => |ui, index| {
        let editor = ui.global::<RulesEditor>();
        editor.set_status(Msg::None.to_ui());
        editor.set_selected(index);
        refresh(&ui, &doc, true);
    });

    on!(ui, editor.on_add, doc = document => |ui| {
        let editor = ui.global::<RulesEditor>();
        editor.set_status(Msg::None.to_ui());
        editor.set_selected(-1);
        remember_edit(&ui, &doc);
        editor.set_adding(true);
        editor.set_field(RuleDialog::Key);
        editor.set_dialog(RuleDialog::None);
        ui.global::<ActionPicker>()
            .invoke_open(PickerTarget::Rule, -1, "".into(), true);
    });

    on!(ui, editor.on_remove, doc = document => |ui| {
        let Some(index) = editable(&ui, &doc) else {
            return;
        };
        let result = change(&ui, &doc, true, |keymap| {
            if index < keymap.rules.len() {
                keymap.rules.remove(index);
            }
        });
        if result.is_ok() {
            let editor = ui.global::<RulesEditor>();
            let remaining = doc.read().keymap().rules.len();
            let next = if remaining == 0 {
                -1
            } else {
                index.min(remaining - 1) as i32
            };
            editor.set_selected(next);
            editor.set_dialog(RuleDialog::None);
            refresh(&ui, &doc, true);
        }
    });

    on!(ui, editor.on_set_enabled, doc = document => |ui, index, enabled| {
        let Some(index) = usize::try_from(index)
            .ok()
            .filter(|&i| i < doc.read().keymap().rules.len())
        else {
            return;
        };
        let _ = change_rule(&ui, &doc, index, true, |rule| {
            rule.enabled = (!enabled).then_some(false);
        });
    });

    on!(ui, editor.on_move, doc = document => |ui, from, to| {
        let len = doc.read().keymap().rules.len();
        let Some((from, to)) = super::move_indices(from, to, len) else {
            return;
        };
        if change(&ui, &doc, true, |keymap| {
            let item = keymap.rules.remove(from);
            keymap.rules.insert(to, item);
        })
        .is_ok()
        {
            ui.global::<RulesEditor>().set_selected(to as i32);
            refresh(&ui, &doc, true);
        }
    });

    let doc = document.clone();
    editor.on_layer_name_error(move |name| super::name_error(doc.read().layer_name(&name)));

    on!(ui, editor.on_create_layer, doc = document => |ui, name| {
        let editor = ui.global::<RulesEditor>();
        let checked = doc.read().layer_name(&name);
        let name = match checked {
            Ok(name) => name,
            Err(error) => {
                editor.set_status(crate::notifications::report(&ui, &Msg::from(&error)));
                return;
            }
        };
        let Some(index) = editable(&ui, &doc) else { return; };
        let id = doc.read().new_layer_id(&name);
        let result = change(&ui, &doc, true, |keymap| {
            keymap.layers.push(Layer {
                id: id.clone(),
                name,
                description: None,
            });
            if let Some(rule) = keymap.rules.get_mut(index) {
                set_hold_behavior(rule, HoldBehavior::Layer);
                rule.layer_id = id.clone();
            }
        });
        if result.is_ok() {
            editor.set_new_layer_name("".into());
            editor.set_dialog(RuleDialog::None);
            editor.set_field(RuleDialog::None);
        }
    });

    on!(ui, editor.on_open_dialog, doc = document => |ui, index, dialog| {
        let editor = ui.global::<RulesEditor>();
        // A key picked for the advanced dialog must not reload its draft.
        let draft = editor.get_dialog() == RuleDialog::Advanced && dialog == RuleDialog::Hold;
        if draft && (editor.get_selected() != index || check_edit(&ui, &doc).is_err()) {
            editor.set_status(crate::notifications::report(&ui, &Msg::from(&tecloid_core::config_document::ConfigError::EditConflict)));
            return;
        }
        editor.set_selected(index);
        if !draft {
            refresh(&ui, &doc, true);
        }
        if selected(&ui, &doc).is_none() {
            return;
        }
        editor.set_status(Msg::None.to_ui());
        editor.set_field(dialog);
        let value = match dialog {
            RuleDialog::Key => editor.get_key(),
            RuleDialog::Tap => editor.get_tap(),
            RuleDialog::Hold => editor.get_hold(),
            RuleDialog::LongHold => editor.get_long_hold(),
            RuleDialog::DoubleTap => editor.get_double_tap(),
            RuleDialog::HoldTimeout => editor.get_hold_timeout(),
            RuleDialog::DoubleTimeout => editor.get_double_timeout(),
            _ => "".into(),
        };
        if matches!(
            dialog,
            RuleDialog::Key
                | RuleDialog::Tap
                | RuleDialog::Hold
                | RuleDialog::LongHold
                | RuleDialog::DoubleTap
        ) {
            ui.global::<ActionPicker>().invoke_open(
                PickerTarget::Rule,
                index,
                value,
                dialog == RuleDialog::Key,
            );
            return;
        }
        if dialog == RuleDialog::Layer {
            let config = doc.read();
            let layer_id = &config.keymap().rules[index as usize].layer_id;
            editor.set_layer_id(layer_id.into());
            editor.set_layer_highlight(
                config
                    .keymap()
                    .layers
                    .iter()
                    .position(|layer| &layer.id == layer_id)
                    .map_or(0, |index| index as i32 + 1),
            );
            editor.set_layer_items(layer_choices(config.keymap().layers.iter()));
            editor.set_new_layer_name("".into());
            editor.set_dialog_value("".into());
        } else {
            editor.set_dialog_value(value);
        }
        editor.set_dialog(dialog);
    });

    on!(ui, editor.on_filter_layers, doc = document => |ui, query| {
        let query = query.to_lowercase();
        let config = doc.read();
        ui.global::<RulesEditor>().set_layer_items(layer_choices(
            config.keymap().layers.iter().filter(|layer| {
                layer.name.to_lowercase().contains(&query)
                    || layer.id.to_lowercase().contains(&query)
            }),
        ));
    });

    on!(ui, editor.on_choose, doc = document => |ui, value| {
        if let Err(error) = choose(&ui, &doc, &value, None) {
            ui.global::<RulesEditor>().set_status(crate::notifications::report(&ui, &error));
        }
    });

    on!(ui, editor.on_apply_conditions, doc = document => |ui| {
        let Some(index) = editable(&ui, &doc) else {
            return;
        };
        let editor = ui.global::<RulesEditor>();
        let game_mode = game_condition_value(editor.get_game_mode());
        let keyboard_layouts = optional_list(&editor.get_keyboard_layouts());
        let include = optional_list(&editor.get_apps_include());
        let exclude = optional_list(&editor.get_apps_exclude());
        let development = doc.read().settings().in_development;
        let result = change_rule(&ui, &doc, index, true, |rule| {
            rule.condition_keyboard_layouts = keyboard_layouts;
            if development {
                rule.condition_game_mode = game_mode;
                rule.condition_window_patterns = include;
                rule.condition_excluded_window_patterns = exclude;
            }
        });
        if result.is_ok() {
            editor.set_dialog(RuleDialog::None);
        }
    });

    on!(ui, editor.on_apply_advanced, doc = document => |ui| {
        let Some(index) = editable(&ui, &doc) else {
            return;
        };
        let editor = ui.global::<RulesEditor>();
        let draft = AdvancedDraft {
            hold_timeout: editor.get_hold_timeout().to_string(),
            double_timeout: editor.get_double_timeout().to_string(),
            long_hold_timeout: editor.get_long_hold_timeout().to_string(),
            retro_tap: editor.get_retro_tap().to_string(),
            hold: (!editor.get_swallow_hold()).then(|| editor.get_hold().to_string()),
            detection: editor.get_hold_detection(),
        };
        let mut candidate = doc.read().keymap().rules[index].clone();
        if let Err(error) = draft.apply(&mut candidate) {
            editor.set_status(crate::notifications::report(&ui, &error));
            return;
        }
        candidate.enabled = (!editor.get_enabled()).then_some(false);
        if change_rule(&ui, &doc, index, true, |rule| *rule = candidate)
        .is_ok()
        {
            editor.set_dialog(RuleDialog::None);
        }
    });

    on!(ui, editor.on_set_hold_mode, doc = document => |ui, mode| {
        if let Some(index) = editable(&ui, &doc) {
            let _ = change_rule(&ui, &doc, index, true, |rule| {
                set_hold_behavior(rule, hold_behavior(mode));
            });
        }
    });

    on!(ui, editor.on_set_swallow_hold, doc = document => |ui| {
        if let Some(index) = editable(&ui, &doc) {
            let _ = change_rule(&ui, &doc, index, true, |rule| {
                set_hold_behavior(rule, HoldBehavior::None);
                rule.hold_action = None;
            });
        }
    });
}

#[cfg(test)]
#[path = "rules/tests.rs"]
mod tests;
