//! Rule checks run before the mapper starts.

use super::actions::{self, Action};
use super::model::{KeyRule, ResolvedAppConfig};
use std::collections::{BTreeMap, HashSet};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RuleIssueCode {
    MissingTrigger,
    InvalidTrigger,
    /// A generic modifier name (`Ctrl`) where a key code (`ControlLeft`) is needed.
    ModifierNameTrigger,
    DuplicateTrigger,
    ShadowedTrigger,
    UnknownLayer,
    InvalidTapAction,
    InvalidHoldAction,
    InvalidDoubleTapAction,
    InvalidLayerKey,
    InvalidLayerAction,
    InvalidMacro,
    InvalidMacroStep,
    MacroCycle,
    InvalidMenuAction,
    InvalidTiming,
    InvalidCondition,
    InvalidRuleConfiguration,
}

impl RuleIssueCode {
    /// Drafts and trigger conflicts do not block the mapper.
    pub fn is_error(self) -> bool {
        !matches!(
            self,
            Self::MissingTrigger | Self::DuplicateTrigger | Self::ShadowedTrigger
        )
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuleIssue {
    pub code: RuleIssueCode,
    pub rule_id: String,
    pub trigger: Option<String>,
}

impl std::fmt::Display for RuleIssue {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let trigger = self.trigger.as_deref().unwrap_or("");
        match self.code {
            RuleIssueCode::InvalidLayerKey => write!(f, "Unknown layer key at {trigger}."),
            RuleIssueCode::InvalidLayerAction => write!(f, "Invalid layer action at {trigger}."),
            RuleIssueCode::InvalidMacroStep => write!(f, "Invalid macro step at {trigger}."),
            RuleIssueCode::MacroCycle => write!(f, "Macro call cycle at {trigger}."),
            RuleIssueCode::InvalidMacro => write!(f, "Invalid macro at {trigger}."),
            RuleIssueCode::InvalidMenuAction => write!(f, "Invalid menu action at {trigger}."),
            RuleIssueCode::InvalidTiming => write!(f, "Invalid timing at {trigger}."),
            RuleIssueCode::InvalidCondition => write!(f, "Invalid window condition at {trigger}."),
            RuleIssueCode::InvalidRuleConfiguration => {
                write!(f, "Unsupported rule combination at {trigger}.")
            }
            RuleIssueCode::MissingTrigger => {
                write!(
                    f,
                    "Rule without a trigger is saved as a draft and will be ignored."
                )
            }
            RuleIssueCode::InvalidTrigger => {
                write!(f, "Trigger \"{trigger}\" cannot be used for a rule.")
            }
            RuleIssueCode::ModifierNameTrigger => write!(
                f,
                "Trigger \"{trigger}\" needs key codes such as ControlLeft; \"+\" joins the keys of a chord and does not add a modifier."
            ),
            RuleIssueCode::DuplicateTrigger => {
                write!(
                    f,
                    "Rules for trigger \"{trigger}\" may overlap; the first matching rule wins."
                )
            }
            RuleIssueCode::ShadowedTrigger => {
                write!(
                    f,
                    "Rule for trigger \"{trigger}\" is covered by an earlier rule and will not run."
                )
            }
            RuleIssueCode::UnknownLayer => {
                write!(
                    f,
                    "Rule \"{trigger}\" points to a layer that no longer exists."
                )
            }
            RuleIssueCode::InvalidTapAction => {
                write!(f, "Rule \"{trigger}\" has an invalid tap action.")
            }
            RuleIssueCode::InvalidHoldAction => {
                write!(f, "Rule \"{trigger}\" has an invalid hold action.")
            }
            RuleIssueCode::InvalidDoubleTapAction => {
                write!(f, "Rule \"{trigger}\" has an invalid double-tap action.")
            }
        }
    }
}

/// Combinations cannot distinguish a double tap. Used by editors before saving.
pub fn chord_double_tap_issue(rule: &KeyRule) -> Option<RuleIssue> {
    (rule.key.contains('+') && !rule.double_tap_action.is_empty()).then(|| RuleIssue {
        code: RuleIssueCode::InvalidRuleConfiguration,
        rule_id: rule.id.clone(),
        trigger: Some(rule.key.clone()),
    })
}

pub fn analyze_rules(config: &ResolvedAppConfig) -> Vec<RuleIssue> {
    let layer_ids: HashSet<&str> = config
        .layers
        .iter()
        .map(|layer| layer.id.as_str())
        .collect();
    let mut expanded_rules: Vec<(&KeyRule, Vec<Vec<&str>>)> = Vec::new();
    let mut issues = Vec::new();
    let issue = |code, rule: &KeyRule, trigger: Option<&str>| RuleIssue {
        code,
        rule_id: rule.id.clone(),
        trigger: trigger.map(str::to_owned),
    };
    for rule in config.rules.iter().filter(|rule| rule.is_enabled()) {
        if !rule.has_trigger() {
            issues.push(issue(RuleIssueCode::MissingTrigger, rule, None));
            continue;
        }
        let trigger = rule.key.trim();
        if !super::key_catalog::valid_trigger(trigger) {
            let code = if super::key_catalog::uses_modifier_name(trigger) {
                RuleIssueCode::ModifierNameTrigger
            } else {
                RuleIssueCode::InvalidTrigger
            };
            issues.push(issue(code, rule, Some(trigger)));
        }
        if let Some(mut variants) = super::key_catalog::expand_trigger(trigger) {
            for keys in &mut variants {
                keys.sort_unstable();
            }
            expanded_rules.push((rule, variants));
        }
        if !rule.layer_id.is_empty() && !layer_ids.contains(rule.layer_id.as_str()) {
            issues.push(issue(RuleIssueCode::UnknownLayer, rule, Some(trigger)));
        }
        if actions::validate(&Action::parse(rule.tap_action.as_deref()), config).is_some() {
            issues.push(issue(RuleIssueCode::InvalidTapAction, rule, Some(trigger)));
        }
        let hold = Action::parse(rule.hold_action.as_deref());
        if !matches!(hold, Action::Native | Action::Swallow | Action::Keys(_))
            || actions::validate(&hold, config).is_some()
        {
            issues.push(issue(RuleIssueCode::InvalidHoldAction, rule, Some(trigger)));
        }
        if actions::validate(&Action::parse(Some(&rule.long_hold_action)), config).is_some() {
            issues.push(issue(RuleIssueCode::InvalidHoldAction, rule, Some(trigger)));
        }
        if actions::validate(&Action::parse(Some(&rule.double_tap_action)), config).is_some() {
            issues.push(issue(
                RuleIssueCode::InvalidDoubleTapAction,
                rule,
                Some(trigger),
            ));
        }
    }
    let invalid_pattern = |pattern: &String| super::app_match::AppMatcher::parse(pattern).is_none();
    for (index, rule) in config
        .rules
        .iter()
        .enumerate()
        .filter(|(_, rule)| rule.is_enabled() && rule.has_trigger())
    {
        for (field, value, range) in [
            (
                "hold.timeoutMs",
                rule.hold_timeout_ms,
                super::timing::TAP_HOLD,
            ),
            (
                "doubleTap.timeoutMs",
                rule.double_tap_timeout_ms,
                super::timing::TAP_HOLD,
            ),
            (
                "longHold.timeoutMs",
                rule.long_hold_timeout_ms,
                super::timing::LONG_HOLD,
            ),
        ] {
            if value.is_some_and(|value| !range.contains(value)) {
                issues.push(issue(
                    RuleIssueCode::InvalidTiming,
                    rule,
                    Some(&format!("rules[{index}].{field}")),
                ));
            }
        }
        if list(&rule.condition_window_patterns)
            .iter()
            .chain(list(&rule.condition_excluded_window_patterns))
            .any(invalid_pattern)
        {
            issues.push(issue(
                RuleIssueCode::InvalidCondition,
                rule,
                Some(&format!("rules[{index}].when")),
            ));
        }
        if let Some(problem) = chord_double_tap_issue(rule) {
            issues.push(problem);
        }
    }
    // Match the engine's priority order: specific physical triggers take
    // priority over side-neutral alternatives, keeping user order within each tier.
    let mut prioritized: Vec<(usize, &KeyRule, &[Vec<&str>])> = expanded_rules
        .iter()
        .enumerate()
        .map(|(order, (rule, variants))| (order, *rule, variants.as_slice()))
        .collect();
    prioritized
        .sort_by_key(|(_, rule, _)| super::key_catalog::trigger_generic_modifier_count(&rule.key));

    let mut by_physical: BTreeMap<&[&str], Vec<(usize, &KeyRule)>> = BTreeMap::new();
    for &(order, rule, variants) in &prioritized {
        for keys in variants {
            by_physical
                .entry(keys.as_slice())
                .or_default()
                .push((order, rule));
        }
    }

    for (order, (rule, variants)) in expanded_rules.iter().enumerate() {
        let mut all_covered = !variants.is_empty();
        let mut any_overlap = false;
        for keys in variants {
            let Some(group) = by_physical.get(keys.as_slice()) else {
                all_covered = false;
                continue;
            };
            let Some(pos) = group
                .iter()
                .position(|&(item_order, _)| item_order == order)
            else {
                all_covered = false;
                continue;
            };
            let earlier = &group[..pos];
            if earlier.iter().any(|(_, prev)| conditions_cover(prev, rule)) {
                any_overlap = true;
            } else {
                all_covered = false;
                if earlier
                    .iter()
                    .any(|(_, prev)| conditions_overlap(prev, rule))
                {
                    any_overlap = true;
                }
            }
        }
        let code = if all_covered {
            RuleIssueCode::ShadowedTrigger
        } else if any_overlap {
            RuleIssueCode::DuplicateTrigger
        } else {
            continue;
        };
        issues.push(issue(code, rule, Some(rule.key.trim())));
    }

    issues
}

/// Check the complete active configuration, including actions outside rules.
/// `trigger` carries the document path for issues outside a rule.
pub fn analyze(config: &ResolvedAppConfig) -> Vec<RuleIssue> {
    let invalid_pattern = |pattern: &String| super::app_match::AppMatcher::parse(pattern).is_none();
    let mut issues = analyze_rules(config);
    let mut add = |code, path: String| {
        issues.push(RuleIssue {
            code,
            rule_id: String::new(),
            trigger: Some(path),
        })
    };
    if super::timing::validate_settings(&config.settings).is_err() {
        add(RuleIssueCode::InvalidTiming, "settings.timing".into());
    }
    for (layer, map) in &config.layer_keymaps {
        for (key, action) in &map.keys {
            let path = format!("layers[{layer}].keys[{key}]");
            if !super::key_catalog::valid_key(key) {
                add(RuleIssueCode::InvalidLayerKey, path.clone());
            }
            if actions::validate(&Action::parse(action.as_deref()), config).is_some() {
                add(RuleIssueCode::InvalidLayerAction, path);
            }
        }
        for key in &map.extra_key_order {
            if !super::key_catalog::valid_key(key) {
                add(
                    RuleIssueCode::InvalidLayerKey,
                    format!("layers[{layer}].extraKeyOrder[{key}]"),
                );
            }
        }
    }
    let macro_analysis = super::macros::analyze(config);
    for (macro_index, item) in config.macros.iter().enumerate() {
        for (index, error) in macro_analysis.step_errors[macro_index].iter().enumerate() {
            if error.is_some() {
                add(
                    RuleIssueCode::InvalidMacroStep,
                    format!("macros[{}].steps[{index}]", item.id),
                );
            }
        }
        match macro_analysis.errors[macro_index].as_ref() {
            Some(crate::config_document::ConfigError::Macro(super::macros::MacroIssue::Cycle)) => {
                add(RuleIssueCode::MacroCycle, format!("macros[{}]", item.id))
            }
            Some(crate::config_document::ConfigError::Macro(
                super::macros::MacroIssue::InvalidId
                | super::macros::MacroIssue::DuplicateId
                | super::macros::MacroIssue::ExpansionLimit,
            )) => add(
                RuleIssueCode::InvalidMacro,
                format!("macros[{}].id", item.id),
            ),
            Some(crate::config_document::ConfigError::Macro(
                super::macros::MacroIssue::DelayRange,
            )) => add(RuleIssueCode::InvalidTiming, format!("macros[{}]", item.id)),
            _ => {}
        }
    }
    for page in &config.quick_action_pages {
        for (key, cell) in &page.cells {
            if !super::model::LEFT_HAND_HOTKEYS.contains(&key.as_str())
                || actions::validate(&Action::parse(Some(&cell.action)), config).is_some()
            {
                add(
                    RuleIssueCode::InvalidMenuAction,
                    format!("quickMenuPages[{}].cells[{key}]", page.id),
                );
            }
        }
    }
    for (index, rule) in config
        .settings
        .auto_rules
        .iter()
        .enumerate()
        .filter(|(_, rule)| rule.enabled)
    {
        if rule.conditions.window_patterns.iter().any(invalid_pattern) {
            add(
                RuleIssueCode::InvalidCondition,
                format!("settings.keymaps.auto.rules[{index}].when.windows"),
            );
        }
        if rule
            .conditions
            .excluded_window_patterns
            .iter()
            .any(invalid_pattern)
        {
            add(
                RuleIssueCode::InvalidCondition,
                format!("settings.keymaps.auto.rules[{index}].when.excludeWindows"),
            );
        }
    }
    issues
}

fn list(value: &Option<Vec<String>>) -> &[String] {
    value.as_deref().unwrap_or_default()
}

fn game(rule: &KeyRule) -> Option<&str> {
    rule.condition_game_mode
        .as_deref()
        .filter(|mode| matches!(*mode, "on" | "off"))
}

// App ids, process names and titles can match different patterns on the same
// window. Only proven whitelist/blacklist exclusion makes them disjoint.
fn apps_exclude(whitelist: &[String], blacklist: &[String]) -> bool {
    !whitelist.is_empty()
        && whitelist.iter().all(|pattern| {
            blacklist
                .iter()
                .any(|excluded| super::app_match::covers(excluded, pattern))
        })
}

fn layout_matches(a: &str, b: &str) -> bool {
    a.trim().eq_ignore_ascii_case(b.trim())
}

fn conditions_overlap(a: &KeyRule, b: &KeyRule) -> bool {
    if game(a).is_some() && game(b).is_some() && game(a) != game(b) {
        return false;
    }
    let (a_keymaps, b_keymaps) = (
        list(&a.condition_keyboard_layouts),
        list(&b.condition_keyboard_layouts),
    );
    if !a_keymaps.is_empty()
        && !b_keymaps.is_empty()
        && !a_keymaps.iter().any(|a_layout| {
            b_keymaps
                .iter()
                .any(|b_layout| layout_matches(a_layout, b_layout))
        })
    {
        return false;
    }
    !apps_exclude(
        list(&a.condition_window_patterns),
        list(&b.condition_excluded_window_patterns),
    ) && !apps_exclude(
        list(&b.condition_window_patterns),
        list(&a.condition_excluded_window_patterns),
    )
}

fn conditions_cover(earlier: &KeyRule, later: &KeyRule) -> bool {
    let keymaps = list(&earlier.condition_keyboard_layouts);
    let later_keymaps = list(&later.condition_keyboard_layouts);
    let window_patterns = list(&earlier.condition_window_patterns);
    let later_apps = list(&later.condition_window_patterns);
    let excluded = list(&earlier.condition_excluded_window_patterns);
    let later_excluded = list(&later.condition_excluded_window_patterns);
    conditions_overlap(earlier, later)
        && (game(earlier).is_none() || game(earlier) == game(later))
        && (keymaps.is_empty()
            || (!later_keymaps.is_empty()
                && later_keymaps.iter().all(|later_layout| {
                    keymaps
                        .iter()
                        .any(|earlier_layout| layout_matches(earlier_layout, later_layout))
                })))
        && (window_patterns.is_empty()
            || (!later_apps.is_empty()
                && later_apps.iter().all(|pattern| {
                    window_patterns
                        .iter()
                        .any(|outer| super::app_match::covers(outer, pattern))
                })))
        && excluded.iter().all(|pattern| {
            later_excluded
                .iter()
                .any(|outer| super::app_match::covers(outer, pattern))
        })
}

/// Drop disabled rules and drafts without a trigger.
pub fn retain_runtime_rules(config: &mut ResolvedAppConfig) {
    config
        .rules
        .retain(|rule| rule.is_enabled() && rule.has_trigger());
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::model::{AppSettings, KeymapPreset, Layer};

    fn config(rules: Vec<KeyRule>) -> ResolvedAppConfig {
        let preset = KeymapPreset {
            layers: vec![Layer {
                id: "nav".into(),
                name: "Nav".into(),
                description: None,
            }],
            rules,
            ..KeymapPreset::initial()
        };
        ResolvedAppConfig::from_parts(AppSettings::default(), preset, None)
    }

    fn rule(id: &str, key: &str) -> KeyRule {
        KeyRule::new(id.into(), key)
    }

    #[test]
    fn rule_cards_receive_all_blocking_rule_issues_with_stable_ids() {
        let mut bad = rule("bad", "KeyA+KeyB");
        bad.hold_timeout_ms = Some(0);
        bad.double_tap_timeout_ms = Some(0);
        bad.long_hold_timeout_ms = Some(0);
        bad.double_tap_action = "KeyC".into();
        bad.condition_window_patterns = Some(vec!["title:".into()]);
        let config = config(vec![bad.clone()]);
        let issues = analyze_rules(&config);
        assert_eq!(issues.len(), 5);
        assert!(
            issues
                .iter()
                .all(|issue| issue.rule_id == "bad" && issue.code.is_error())
        );
        assert_eq!(analyze(&config), issues);
        bad.enabled = Some(false);
        assert!(analyze_rules(&self::config(vec![bad])).is_empty());
    }

    #[test]
    fn incomplete_rule_drafts_do_not_block_runtime() {
        let mut draft = rule("draft", "");
        draft.condition_window_patterns = Some(vec!["title:".into()]);
        let issues = analyze(&config(vec![draft]));
        assert_eq!(issues.len(), 1);
        assert_eq!(issues[0].code, RuleIssueCode::MissingTrigger);
        assert!(!issues[0].code.is_error());
    }

    #[test]
    fn invalid_conditions_and_ignored_rule_combinations_are_visible() {
        let keymap = super::super::keymap_file::parse(
            r#"{"version":1,"rules":[
            {"key":"KeyA","when":{"windows":["title:"]}},
            {"key":["KeyC","KeyD"],"doubleTap":{"action":"KeyE"}}
        ]}"#,
        )
        .unwrap()
        .unwrap();
        let issues = analyze(&ResolvedAppConfig::from_parts(
            AppSettings::default(),
            keymap,
            None,
        ));
        assert_eq!(
            issues
                .iter()
                .filter(|issue| issue.code == RuleIssueCode::InvalidCondition)
                .count(),
            1
        );
        assert_eq!(
            issues
                .iter()
                .filter(|issue| issue.code == RuleIssueCode::InvalidRuleConfiguration)
                .count(),
            1
        );
    }

    #[test]
    fn complete_diagnostics_cover_non_rule_actions_and_cycles() {
        let keymap = super::super::keymap_file::parse(
            r#"{"version":1,
            "layers":[{"id":"nav","keys":{"NoSuchKey":"KeyA","KeyA":"macro:missing"}}],
            "macros":[{"id":"a","steps":["macro:b"]},{"id":"b","steps":["macro:a"]}],
            "quickMenuPages":[{"cells":{"KeyQ":"cmd:missing"}}]}"#,
        )
        .unwrap()
        .unwrap();
        let config = ResolvedAppConfig::from_parts(AppSettings::default(), keymap, None);
        let issues = analyze(&config);
        for code in [
            RuleIssueCode::InvalidLayerKey,
            RuleIssueCode::InvalidLayerAction,
            RuleIssueCode::MacroCycle,
            RuleIssueCode::InvalidMenuAction,
        ] {
            assert!(issues.iter().any(|issue| issue.code == code), "{issues:?}");
        }
        assert!(
            issues
                .iter()
                .all(|issue| issue.code.is_error() && issue.trigger.is_some())
        );
    }

    #[test]
    fn unknown_macro_keys_pauses_and_references_are_diagnosed() {
        for step in [
            "NotAKey",
            "macro:missing",
            "cmd:missing",
            "pause:0",
            "pause:10001",
            "pause:18446744073709551615",
        ] {
            let text =
                serde_json::json!({"version":1,"macros":[{"id":"m","steps":[step]}]}).to_string();
            let keymap = super::super::keymap_file::parse(&text).unwrap().unwrap();
            let config = ResolvedAppConfig::from_parts(AppSettings::default(), keymap, None);
            assert!(
                analyze(&config)
                    .iter()
                    .any(|issue| issue.code == RuleIssueCode::InvalidMacroStep),
                "{step}"
            );
        }
        for step in ["pause:1", "pause:10000"] {
            let text =
                serde_json::json!({"version":1,"macros":[{"id":"m","steps":[step]}]}).to_string();
            let keymap = super::super::keymap_file::parse(&text).unwrap().unwrap();
            assert!(
                analyze(&ResolvedAppConfig::from_parts(
                    AppSettings::default(),
                    keymap,
                    None
                ))
                .is_empty()
            );
        }
    }

    #[test]
    fn reports_blocking_and_draft_issues() {
        let mut disabled = rule("d", "KeyA");
        disabled.enabled = Some(false);
        let mut layer = rule("l", "KeyB");
        layer.layer_id = "missing".into();
        let mut hold = rule("h", "KeyC");
        hold.hold_action = Some("builtin:copyLineText".into());
        let issues = analyze_rules(&config(vec![
            rule("a", "KeyA"),
            rule("b", "KeyA"),
            disabled,
            rule("draft", " "),
            layer,
            hold,
            rule("m", "MouseLeft"),
        ]));
        let codes: Vec<_> = issues
            .iter()
            .map(|i| (i.rule_id.as_str(), i.code))
            .collect();
        assert!(codes.contains(&("draft", RuleIssueCode::MissingTrigger)));
        assert!(!codes.iter().any(|(id, _)| *id == "a"));
        assert!(codes.contains(&("b", RuleIssueCode::ShadowedTrigger)));
        assert!(codes.contains(&("l", RuleIssueCode::UnknownLayer)));
        assert!(codes.contains(&("h", RuleIssueCode::InvalidHoldAction)));
        assert!(codes.contains(&("m", RuleIssueCode::InvalidTrigger)));
        assert!(!codes.iter().any(|(id, _)| *id == "d"));
        assert!(!RuleIssueCode::MissingTrigger.is_error());
    }

    #[test]
    fn conflicts_are_warnings_and_equivalent_chords_are_compared() {
        let issues = analyze_rules(&config(vec![
            rule("a", "ControlLeft+ShiftLeft"),
            rule("b", "ShiftLeft+ControlLeft"),
        ]));
        assert_eq!(issues.len(), 1);
        assert_eq!(issues[0].rule_id, "b");
        assert_eq!(issues[0].code, RuleIssueCode::ShadowedTrigger);
        assert!(!issues[0].code.is_error());
        assert!(!RuleIssueCode::DuplicateTrigger.is_error());
        assert!(RuleIssueCode::InvalidTrigger.is_error());
        assert!(RuleIssueCode::ModifierNameTrigger.is_error());
    }

    #[test]
    fn generic_modifiers_are_valid_triggers() {
        let issues = analyze_rules(&config(vec![
            rule("a", "Ctrl+KeyA"),
            rule("b", "ControlLeft+KeyB"),
            rule("c", "NoSuchKey"),
        ]));
        let codes: Vec<_> = issues
            .iter()
            .map(|i| (i.rule_id.as_str(), i.code))
            .collect();
        assert_eq!(codes, [("c", RuleIssueCode::InvalidTrigger)]);
    }

    #[test]
    fn generic_modifier_overlaps_and_shadowing_match_engine_priority() {
        // Specific physical trigger overrides the matching side of a generic modifier
        // regardless of list order, while the other side still fires.
        let issues = analyze_rules(&config(vec![
            rule("generic", "Ctrl+KeyA"),
            rule("left", "ControlLeft+KeyA"),
        ]));
        let codes: Vec<_> = issues
            .iter()
            .map(|i| (i.rule_id.as_str(), i.code))
            .collect();
        assert_eq!(codes, [("generic", RuleIssueCode::DuplicateTrigger)]);

        // When both sides are covered by specific rules, the generic rule is shadowed.
        let issues = analyze_rules(&config(vec![
            rule("left", "ControlLeft"),
            rule("right", "ControlRight"),
            rule("generic", "Ctrl"),
        ]));
        let codes: Vec<_> = issues
            .iter()
            .map(|i| (i.rule_id.as_str(), i.code))
            .collect();
        assert_eq!(codes, [("generic", RuleIssueCode::ShadowedTrigger)]);

        // Disjoint conditions on specific and generic rules do not conflict.
        let mut left = rule("left", "ControlLeft+KeyA");
        left.condition_keyboard_layouts = Some(vec!["ru".into()]);
        let mut generic = rule("generic", "Ctrl+KeyA");
        generic.condition_keyboard_layouts = Some(vec!["en".into()]);
        assert!(analyze_rules(&config(vec![left, generic])).is_empty());
    }

    #[test]
    fn keyboard_layout_conditions_compare_case_insensitively() {
        let mut a = rule("a", "KeyQ");
        let mut b = rule("b", "KeyQ");
        a.condition_keyboard_layouts = Some(vec!["ru".into()]);
        b.condition_keyboard_layouts = Some(vec!["RU".into()]);
        let issues = analyze_rules(&config(vec![a, b]));
        assert_eq!(issues.len(), 1);
        assert_eq!(issues[0].rule_id, "b");
        assert_eq!(issues[0].code, RuleIssueCode::ShadowedTrigger);
    }

    #[test]
    fn disjoint_game_keymap_and_app_exclusions_allow_repeated_triggers() {
        let mut a = rule("a", "KeyQ");
        let mut b = rule("b", "KeyQ");
        a.condition_game_mode = Some("on".into());
        b.condition_game_mode = Some("off".into());
        assert!(analyze_rules(&config(vec![a.clone(), b.clone()])).is_empty());
        a.condition_game_mode = None;
        b.condition_game_mode = Some("ignore".into());
        a.condition_keyboard_layouts = Some(vec!["en".into()]);
        b.condition_keyboard_layouts = Some(vec!["ru".into()]);
        assert!(analyze_rules(&config(vec![a.clone(), b.clone()])).is_empty());
        a.condition_keyboard_layouts = None;
        b.condition_keyboard_layouts = Some(vec![]);
        a.condition_window_patterns = Some(vec!["Firefox".into()]);
        b.condition_excluded_window_patterns = Some(vec!["fire*".into()]);
        assert!(analyze_rules(&config(vec![a.clone(), b.clone()])).is_empty());
        assert!(analyze_rules(&config(vec![b, a])).is_empty());
    }

    #[test]
    fn conditional_rule_before_fallback_overlaps_but_reverse_shadows() {
        let mut conditional = rule("app", "KeyQ");
        conditional.condition_window_patterns = Some(vec!["firefox".into()]);
        let fallback = rule("fallback", "KeyQ");
        let issues = analyze_rules(&config(vec![conditional.clone(), fallback.clone()]));
        assert_eq!(issues[0].code, RuleIssueCode::DuplicateTrigger);
        assert_eq!(issues[0].rule_id, "fallback");
        let issues = analyze_rules(&config(vec![fallback, conditional]));
        assert_eq!(issues[0].code, RuleIssueCode::ShadowedTrigger);
        assert_eq!(issues[0].rule_id, "app");
    }

    #[test]
    fn partial_keymap_overlap_and_title_patterns_are_not_declared_disjoint() {
        let mut a = rule("a", "KeyQ");
        let mut b = rule("b", "KeyQ");
        a.condition_keyboard_layouts = Some(vec!["en".into(), "ru".into()]);
        b.condition_keyboard_layouts = Some(vec!["ru".into(), "de".into()]);
        a.condition_window_patterns = Some(vec!["firefox".into()]);
        b.condition_window_patterns = Some(vec!["title:YouTube".into()]);
        let issues = analyze_rules(&config(vec![a, b]));
        assert_eq!(issues[0].code, RuleIssueCode::DuplicateTrigger);
    }

    #[test]
    fn runtime_rules_skip_disabled_and_drafts() {
        let mut disabled = rule("d", "KeyA");
        disabled.enabled = Some(false);
        let mut config = config(vec![disabled, rule("draft", ""), rule("ok", "KeyB")]);
        retain_runtime_rules(&mut config);
        assert_eq!(config.rules.len(), 1);
        assert_eq!(config.rules[0].id, "ok");
    }
}
