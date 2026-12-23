//! Which keymap runs now and the mapper configuration built from it.

use super::{ConfigDocument, ConfigError};
use crate::config::app_match;
use crate::config::auto_switch::{self, AutoSwitchContext};
use crate::config::diagnostics::{self, RuleIssue};
use crate::config::model::{AppSettings, KeymapMode, KeymapPreset, ResolvedAppConfig};

/// Mapper input computed from the document for the current system state.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuntimeConfig {
    /// Typed input for the mapper lifecycle API.
    pub mapper: crate::mapper::config::MapperConfig,
    /// Menu contents captured with the mapper configuration.
    pub keymap: KeymapPreset,
    /// Keymap the rules come from; `None` means native passthrough.
    pub keymap_id: Option<String>,
    /// Whether the rules or the auto-mode choice look at window titles,
    /// see [`crate::active_window::set_titles_needed`].
    pub uses_titles: bool,
}

impl RuntimeConfig {
    /// Combine `settings` with the keymap chosen to run, refusing blocking
    /// rule problems and dropping disabled or draft rules.
    fn build(
        settings: &AppSettings,
        mut keymap: KeymapPreset,
        keymap_id: Option<String>,
    ) -> Result<Self, ConfigError> {
        let mut config =
            ResolvedAppConfig::from_parts(settings.clone(), keymap.clone(), keymap_id.as_deref())
                .for_runtime();
        keymap
            .quick_action_pages
            .clone_from(&config.quick_action_pages);
        let blocking: Vec<RuleIssue> = diagnostics::analyze(&config)
            .into_iter()
            .filter(|issue| issue.code.is_error())
            .collect();
        if !blocking.is_empty() {
            return Err(ConfigError::Rules(blocking));
        }
        diagnostics::retain_runtime_rules(&mut config);
        let rule_patterns = config.rules.iter().flat_map(|rule| {
            [
                &rule.condition_window_patterns,
                &rule.condition_excluded_window_patterns,
            ]
            .into_iter()
            .flatten()
            .flatten()
        });
        let auto_patterns = auto_switch::window_patterns(settings);
        let uses_titles = app_match::uses_title(rule_patterns.chain(auto_patterns));
        let mapper =
            crate::mapper::config::MapperConfig::try_from(&config).map_err(ConfigError::Invalid)?;
        #[cfg(any(target_os = "linux", target_os = "windows"))]
        crate::mapper::validation::validate_config(&mapper).map_err(ConfigError::Invalid)?;
        Ok(Self {
            mapper,
            keymap,
            keymap_id,
            uses_titles,
        })
    }
}

impl ConfigDocument {
    /// Keymap whose rules should run now: the manual choice, or in auto
    /// mode the first matching rule's keymap or the default.
    pub fn active_keymap_id(&self, ctx: &AutoSwitchContext) -> Result<Option<String>, ConfigError> {
        Ok(self.keymap_choice(ctx)?.keymap_id)
    }

    /// Selected keymap and matching rule from one evaluation of the context.
    pub fn keymap_choice(
        &self,
        ctx: &AutoSwitchContext,
    ) -> Result<auto_switch::AutoChoice, ConfigError> {
        match if self.settings.in_development {
            self.settings.keymap_mode
        } else {
            KeymapMode::Manual
        } {
            KeymapMode::Manual => Ok(auto_switch::AutoChoice {
                keymap_id: self.settings.manual_keymap_id.clone(),
                matched_rule_index: None,
            }),
            KeymapMode::Auto => self.auto_choice(ctx),
        }
    }

    /// Which automatic rule applies under `ctx`, whatever the current mode.
    pub fn auto_choice(
        &self,
        ctx: &AutoSwitchContext,
    ) -> Result<auto_switch::AutoChoice, ConfigError> {
        Ok(auto_switch::choose(
            &self.keymap_ids()?,
            &self.settings,
            ctx,
        ))
    }

    /// Mapper configuration for the current system state: picks the active keymap,
    /// refuses blocking rule problems and drops disabled or draft rules.
    pub fn runtime_config(&self, ctx: &AutoSwitchContext) -> Result<RuntimeConfig, ConfigError> {
        let keymap_id = self.active_keymap_id(ctx)?;
        self.runtime_config_for_keymap(keymap_id)
    }

    /// Build an already selected keymap without evaluating the context again.
    pub fn runtime_config_for_keymap(
        &self,
        keymap_id: Option<String>,
    ) -> Result<RuntimeConfig, ConfigError> {
        let keymap = self.keymap_for_activation(keymap_id.as_deref())?;
        RuntimeConfig::build(&self.settings, keymap, keymap_id)
    }

    pub fn active_keymap(&self, ctx: &AutoSwitchContext) -> Result<KeymapPreset, ConfigError> {
        self.keymap_for_activation(self.active_keymap_id(ctx)?.as_deref())
    }

    /// Rules of keymap `id` as they would run. The keymap being edited runs
    /// its working copy, unsaved changes included, so edits apply live. A
    /// `None` id means passthrough, except in manual mode where an unnamed
    /// working copy is the active keymap itself.
    pub fn keymap_for_activation(&self, id: Option<&str>) -> Result<KeymapPreset, ConfigError> {
        if id == self.settings.editing_keymap_id.as_deref()
            && (id.is_some()
                || !self.settings.in_development
                || self.settings.keymap_mode == KeymapMode::Manual)
        {
            return Ok(self.keymap.clone());
        }
        match id {
            Some(id) => self.load_keymap(id),
            None => Ok(KeymapPreset::default()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::model::{AutoRule, KeyRule, KeymapConditionSet, KeymapMode};
    use crate::config_document::ConfigDocument;
    use crate::storage::StoragePaths;
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicU64, Ordering};

    fn temp_doc() -> (ConfigDocument, PathBuf) {
        static COUNTER: AtomicU64 = AtomicU64::new(0);
        let dir = std::env::temp_dir().join(format!(
            "tecloid-activation-test-{}-{}",
            std::process::id(),
            COUNTER.fetch_add(1, Ordering::Relaxed)
        ));
        let paths = StoragePaths::new(dir.join("config"), dir.join("data"));
        let doc = ConfigDocument::load(paths).unwrap();
        (doc, dir)
    }

    #[test]
    fn keymap_for_activation_uses_working_copy_for_edited_keymap_only() {
        let (mut doc, dir) = temp_doc();
        doc.save_current_keymap_as("Saved").unwrap();
        let saved_id = doc.settings.editing_keymap_id.clone().unwrap();
        doc.save_current_keymap_as("Other").unwrap();
        let other_id = doc.settings.editing_keymap_id.clone().unwrap();

        // Editing `other_id`: unsaved edits apply live for `other_id`, not `saved_id`.
        doc.keymap
            .rules
            .push(KeyRule::new("unsaved".into(), "KeyA"));
        let active_other = doc.keymap_for_activation(Some(&other_id)).unwrap();
        assert_eq!(active_other.rules.len(), 1);
        assert_eq!(active_other.rules[0].id, "unsaved");

        let active_saved = doc.keymap_for_activation(Some(&saved_id)).unwrap();
        assert!(active_saved.rules.is_empty());

        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn keymap_for_activation_none_depends_on_auto_mode() {
        let (mut doc, dir) = temp_doc();
        doc.settings.editing_keymap_id = None;
        doc.keymap.rules.push(KeyRule::new("draft".into(), "KeyB"));

        // In manual mode, unnamed working copy is the active keymap.
        doc.settings.in_development = true;
        doc.settings.keymap_mode = KeymapMode::Manual;
        assert_eq!(doc.keymap_for_activation(None).unwrap().rules.len(), 1);

        // In auto mode (with in_development), None means native passthrough.
        doc.settings.keymap_mode = KeymapMode::Auto;
        assert!(doc.keymap_for_activation(None).unwrap().rules.is_empty());

        // When in_development is false, mode is effectively Manual.
        doc.settings.in_development = false;
        assert_eq!(doc.keymap_for_activation(None).unwrap().rules.len(), 1);

        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn runtime_config_computes_uses_titles_from_rules_and_auto_switch() {
        let (mut doc, dir) = temp_doc();
        let ctx = AutoSwitchContext::default();

        // Plain class pattern does not need window titles.
        let mut rule = KeyRule::new("r1".into(), "KeyA");
        rule.tap_action = Some("KeyB".into());
        rule.condition_window_patterns = Some(vec!["firefox".into()]);
        doc.keymap.rules.push(rule);
        assert!(!doc.runtime_config(&ctx).unwrap().uses_titles);

        // Title pattern in auto-switch enables uses_titles when Auto mode is active.
        doc.settings.in_development = true;
        doc.settings.keymap_mode = KeymapMode::Auto;
        doc.settings.auto_rules.push(AutoRule {
            id: "a1".into(),
            enabled: true,
            keymap_id: None,
            conditions: KeymapConditionSet {
                window_patterns: vec!["title:Settings".into()],
                ..KeymapConditionSet::default()
            },
        });
        assert!(doc.runtime_config(&ctx).unwrap().uses_titles);

        // Title pattern in a rule also enables uses_titles.
        doc.settings.auto_rules.clear();
        doc.settings.keymap_mode = KeymapMode::Manual;
        doc.keymap.rules[0].condition_excluded_window_patterns = Some(vec!["title:Private".into()]);
        assert!(doc.runtime_config(&ctx).unwrap().uses_titles);

        let _ = std::fs::remove_dir_all(dir);
    }
}
