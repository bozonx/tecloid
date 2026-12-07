//! Working copy context, dirty indicators and explicit saves.

use super::*;

pub(super) fn refresh_context(ui: &SettingsWindow, document: &Document) {
    let config = document.read();
    let library = ui.global::<KeymapLibrary>();
    let name = current_name(&config);
    library.set_current_label(name.clone().unwrap_or_default().into());
    let current = config.keymap();
    let flags = match &name {
        Some(name) => document.with_saved_keymap(name, |saved| {
            DirtyFlags::compare(
                saved.map(|saved| (&saved.keymap, saved.text.as_str())),
                current,
            )
        }),
        None => {
            let initial = KeymapPreset::initial();
            DirtyFlags::compare(Some((&initial, &keymap_file::serialize(&initial))), current)
        }
    };
    drop(config);
    library.set_dirty(flags.any);
    library.set_rules_dirty(flags.rules);
    library.set_layers_dirty(flags.layers);
    library.set_macros_dirty(flags.macros);
    library.set_quick_dirty(flags.quick);
    library.set_emoji_dirty(flags.emoji);
    library.set_commands_dirty(flags.commands);
}

/// Which parts of the working copy differ from its saved library file.
#[derive(Debug, Default, PartialEq, Eq)]
pub(super) struct DirtyFlags {
    pub any: bool,
    pub rules: bool,
    pub layers: bool,
    pub macros: bool,
    pub quick: bool,
    pub emoji: bool,
    pub commands: bool,
}

impl DirtyFlags {
    /// Compare the working copy with the saved keymap and its serialized
    /// text. Both sides go through the same parser, so formatting
    /// differences in the file do not count as changes.
    pub(super) fn compare(saved: Option<(&KeymapPreset, &str)>, current: &KeymapPreset) -> Self {
        let Some((saved, saved_text)) = saved else {
            // No saved file: everything counts as unsaved.
            return Self {
                any: true,
                rules: true,
                layers: true,
                macros: true,
                quick: true,
                emoji: true,
                commands: true,
            };
        };
        // Fast path for the common clean state: no serialization at all.
        if saved == current {
            return Self::default();
        }
        let text = keymap_file::serialize(current);
        let normalized = keymap_file::parse(&text).ok().flatten();
        let current = normalized.as_ref().unwrap_or(current);
        let any = match &normalized {
            Some(normalized) => keymap_file::serialize(normalized) != saved_text,
            None => text != saved_text,
        };
        let base = crate::keyboard::BASE
            .iter()
            .any(|key| saved.base_tap_action(key) != current.base_tap_action(key));
        Self {
            any,
            rules: saved.rules != current.rules,
            layers: base
                || saved.layers != current.layers
                || saved.layer_keymaps != current.layer_keymaps,
            macros: saved.macros != current.macros,
            quick: saved.quick_action_pages != current.quick_action_pages,
            emoji: saved.emoji_pages != current.emoji_pages,
            commands: saved.commands != current.commands,
        }
    }
}

/// Name of the keymap the mapper uses now and the automatic rule that
/// chose it.
pub fn refresh_active(ui: &SettingsWindow, document: &Document) {
    let (label, matched, message) = active_context(
        document,
        &AutoSwitchContext::current(),
        tecloid_core::mapper::runtime::status().running,
    );
    let library = ui.global::<KeymapLibrary>();
    library.set_active_error(message.to_ui());
    library.set_active_label(label.into());
    library.set_auto_matched(matched);
    let game = tecloid_core::gamemode::status();
    library.set_game_detection(
        game.detection_enabled || game.control != tecloid_core::gamemode::GameModeControl::Auto,
    );
}

/// Presentation state keeps a failed lookup distinct from intentional passthrough.
fn active_context(
    document: &Document,
    context: &AutoSwitchContext,
    running: bool,
) -> (String, i32, Msg) {
    let (id, matched, error) = document.activation_status(context, running);
    let message = error.map_or(Msg::None, |error| {
        log::warn!("determining the active keymap: {error}");
        if running {
            Msg::KeymapSwitchFailed(error)
        } else {
            Msg::KeymapLoadFailed(error)
        }
    });
    let label = id
        .as_deref()
        .and_then(user_keymap_name)
        .unwrap_or_default()
        .to_owned();
    (label, matched.map_or(-1, |index| index as i32), message)
}

/// Remember the library file of the working copy as its saved state.
pub(super) fn reset_context(ui: &SettingsWindow, document: &Document, state: &mut State) {
    let config = document.read();
    state.baseline = current_name(&config).and_then(|name| {
        let text = config.paths().load_user_keymap(&name).ok()?;
        Some((name, text))
    });
    drop(config);
    refresh_context(ui, document);
}

/// Reload the open keymap from disk before starting the mapper when it is
/// the active keymap and has no unsaved edits in the editor.
pub(super) fn reload_if_clean(
    ui: &SettingsWindow,
    document: &Document,
    state: &Shared,
) -> Result<(), Msg> {
    let Some(name) = current_name(&document.read()) else {
        return Ok(());
    };
    let active_id = document
        .read()
        .active_keymap_id(&AutoSwitchContext::current())
        .map_err(config_error)?;
    if active_id.as_deref() != Some(user_keymap_id(&name).as_str()) {
        return Ok(());
    }
    if ui
        .global::<crate::ui::MacroEditor>()
        .get_has_unsaved_changes()
        || ui
            .global::<crate::ui::MenuEditor>()
            .get_has_unsaved_changes()
    {
        return Ok(());
    }
    let baseline_text = {
        let state = state.borrow();
        match &state.baseline {
            Some((opened, text)) if opened == &name => text.clone(),
            _ => return Ok(()),
        }
    };
    let baseline_keymap = match keymap_file::parse(&baseline_text) {
        Ok(Some(keymap)) => keymap,
        _ => return Ok(()),
    };
    let baseline_norm = keymap_file::serialize(&baseline_keymap);
    let edited_in_ui = DirtyFlags::compare(
        Some((&baseline_keymap, baseline_norm.as_str())),
        document.read().keymap(),
    )
    .any;
    if edited_in_ui {
        return Ok(());
    }
    if document
        .read()
        .paths()
        .load_user_keymap(&name)
        .ok()
        .as_deref()
        == Some(baseline_text.as_str())
    {
        return Ok(());
    }
    edit(ui, document, state, |config| {
        config.load_library_for_editing(&name)
    })?;
    reset_context(ui, document, &mut state.borrow_mut());
    ui.global::<KeymapLibrary>().invoke_discard_drafts();
    Ok(())
}

/// Save the working copy back to its library file. When the file was
/// changed elsewhere, ask whether to overwrite, save a copy or reload.
pub(super) fn save_current(
    ui: &SettingsWindow,
    document: &Document,
    state: &Shared,
) -> Result<Msg, Msg> {
    let library = ui.global::<KeymapLibrary>();
    let target = document.read().library_save_target(
        state
            .borrow()
            .baseline
            .as_ref()
            .map(|(name, text)| (name.as_str(), text.as_str())),
    );
    match target {
        LibrarySaveTarget::NeedsName => {
            library.set_save_as_name("".into());
            library.set_save_as_open(true);
            Ok(Msg::None)
        }
        LibrarySaveTarget::Conflict => {
            library.set_dialog(LibraryDialog::Conflict);
            Ok(Msg::None)
        }
        LibrarySaveTarget::Existing(name) => {
            let result = write_current(ui, document, state, name, false);
            if matches!(result, Err(Msg::LibraryChanged)) {
                library.set_dialog(LibraryDialog::Conflict);
                return Ok(Msg::None);
            }
            result
        }
    }
}

/// Write the working copy over its library file.
pub(super) fn overwrite_current(
    ui: &SettingsWindow,
    document: &Document,
    state: &Shared,
) -> Result<Msg, Msg> {
    let name = current_name(&document.read()).ok_or(Msg::LibrarySelect)?;
    ui.global::<KeymapLibrary>().set_dialog(LibraryDialog::None);
    write_current(ui, document, state, name, true)
}

fn write_current(
    ui: &SettingsWindow,
    document: &Document,
    state: &Shared,
    name: String,
    overwrite: bool,
) -> Result<Msg, Msg> {
    let baseline = state.borrow().baseline.clone();
    let text = edit(ui, document, state, |config| {
        if overwrite {
            config.overwrite_library_keymap(&name)
        } else {
            config.save_library_keymap(
                &name,
                baseline
                    .as_ref()
                    .map(|(name, text)| (name.as_str(), text.as_str())),
            )
        }
    })?;
    state
        .borrow()
        .metadata
        .remember(&name, Some(text.as_bytes().to_vec()));
    state.borrow_mut().baseline = Some((name.clone(), text));
    refresh_context(ui, document);
    Ok(Msg::KeymapSaved(name))
}

/// Save the working copy as a new library keymap and continue editing it.
pub(super) fn save_as(
    ui: &SettingsWindow,
    document: &Document,
    state: &Shared,
    name: &str,
) -> Result<Msg, Msg> {
    let (saved, text) = edit(ui, document, state, |config| {
        config.save_working_keymap_as(name)
    })?;
    state
        .borrow()
        .metadata
        .remember(&saved, Some(text.as_bytes().to_vec()));
    state.borrow_mut().baseline = Some((saved.clone(), text));
    ui.global::<KeymapLibrary>().set_save_as_open(false);
    refresh(ui, document, &mut state.borrow_mut())?;
    Ok(Msg::KeymapSaved(saved))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn active_context_reports_library_failure_and_recovers() {
        let dir = tempfile::tempdir().unwrap();
        let paths = tecloid_core::storage::StoragePaths::new(
            dir.path().join("config"),
            dir.path().join("data"),
        );
        let mut config = ConfigDocument::load(paths.clone()).unwrap();
        config
            .update_settings(|settings| {
                settings.in_development = true;
                settings.keymap_mode = KeymapMode::Auto;
            })
            .unwrap();
        let document = Document::new(config);
        let context = AutoSwitchContext::default();
        let (label, matched, message) = active_context(&document, &context, false);
        assert!(label.is_empty() && matched == -1 && message.is_none());
        let keymaps = paths.keymaps_dir();
        let backup = dir.path().join("keymaps-backup");
        std::fs::create_dir_all(&keymaps).unwrap();
        std::fs::rename(&keymaps, &backup).unwrap();
        std::fs::write(&keymaps, "not a directory").unwrap();
        let (label, matched, message) = active_context(&document, &context, false);
        assert!(label.is_empty() && matched == -1);
        assert!(matches!(message, Msg::KeymapLoadFailed(_)));
        std::fs::remove_file(&keymaps).unwrap();
        std::fs::rename(&backup, &keymaps).unwrap();
        assert!(active_context(&document, &context, false).2.is_none());
    }

    fn flags(saved: &KeymapPreset, current: &KeymapPreset) -> DirtyFlags {
        DirtyFlags::compare(Some((saved, &keymap_file::serialize(saved))), current)
    }

    #[test]
    fn dirty_flags_follow_changed_sections() {
        let saved = KeymapPreset::initial();
        assert_eq!(flags(&saved, &saved), DirtyFlags::default());

        let mut described = saved.clone();
        described.description = Some("changed".into());
        let result = flags(&saved, &described);
        assert!(result.any);
        assert!(!result.rules && !result.layers && !result.macros);

        let mut no_rules = saved.clone();
        no_rules.rules.clear();
        if no_rules != saved {
            let result = flags(&saved, &no_rules);
            assert!(result.any && result.rules && !result.emoji);
        }

        let missing = DirtyFlags::compare(None, &saved);
        assert!(missing.any && missing.rules && missing.commands);
    }
}
