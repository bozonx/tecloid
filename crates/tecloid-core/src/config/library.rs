//! Keymap library: creating, copying, renaming and deleting user keymaps.

use std::path::{Path, PathBuf};

use crate::{
    config::{
        auto_switch,
        bundled::BundledKeymap,
        keymap_file,
        model::{KeymapPreset, user_keymap_id},
        names::NameKind,
    },
    config_document::{ConfigDocument, ConfigError},
};

/// One library file as last read: its raw bytes (kept even when it does
/// not parse, so a broken file can still be deleted safely)
/// and the parsed keymap.
#[derive(Debug)]
pub struct LibraryEntry {
    pub bytes: Option<Vec<u8>>,
    pub keymap: Result<KeymapPreset, ConfigError>,
}

/// Read one metadata snapshot per listed keymap, preserving failures per file.
/// Callers may load this snapshot on a worker without sharing a document.
pub fn load_library_entries(
    paths: &crate::storage::StoragePaths,
    names: &[String],
) -> Vec<LibraryEntry> {
    names
        .iter()
        .map(|name| match paths.load_user_keymap_bytes(name) {
            Err(error) => LibraryEntry {
                bytes: None,
                keymap: Err(ConfigError::Io(error)),
            },
            Ok(bytes) => {
                let keymap = std::str::from_utf8(&bytes)
                    .map_err(|error| ConfigError::Parse(format!("keymap UTF-8: {error}")))
                    .and_then(crate::config_document::parse_keymap);
                LibraryEntry {
                    bytes: Some(bytes),
                    keymap,
                }
            }
        })
        .collect()
}

/// Maximum size of an imported keymap file or pasted JSON payload (4 MiB).
pub const MAX_IMPORT_BYTES: usize = 4 * 1024 * 1024;

/// Parse and validate a keymap JSON string for import.
pub fn parse_imported_keymap(json: &str) -> Result<KeymapPreset, ConfigError> {
    if json.len() > MAX_IMPORT_BYTES {
        return Err(ConfigError::Parse(format!(
            "keymap exceeds maximum import size ({MAX_IMPORT_BYTES} bytes)"
        )));
    }
    let preset = crate::config_document::parse_keymap(json)?;
    keymap_file::serialize_checked(&preset).map_err(ConfigError::Invalid)?;
    Ok(preset)
}

/// Read, parse and validate a keymap JSON file from disk for import.
pub fn read_imported_keymap(path: &Path) -> Result<(String, KeymapPreset), ConfigError> {
    let meta = std::fs::metadata(path).map_err(|e| ConfigError::Io(e.to_string()))?;
    if meta.len() > MAX_IMPORT_BYTES as u64 {
        return Err(ConfigError::Parse(format!(
            "keymap file exceeds maximum import size ({MAX_IMPORT_BYTES} bytes)"
        )));
    }
    let text = std::fs::read_to_string(path).map_err(|e| ConfigError::Io(e.to_string()))?;
    let preset = parse_imported_keymap(&text)?;
    Ok((text, preset))
}

/// What a new library keymap starts from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LibrarySource<'a> {
    Empty,
    /// A bundled keymap.
    Bundled(&'static BundledKeymap),
    /// An existing library keymap, by name.
    Copy(&'a str),
    /// Imported keymap JSON text.
    Json(&'a str),
}

/// Next step when saving the working copy back to its library entry.
#[derive(Debug, PartialEq, Eq)]
pub enum LibrarySaveTarget {
    NeedsName,
    Conflict,
    Existing(String),
}

fn normalized(text: &str) -> Option<String> {
    keymap_file::parse(text)
        .ok()
        .flatten()
        .map(|keymap| keymap_file::serialize(&keymap))
}

impl ConfigDocument {
    /// Switch libraries without carrying over the identity or trust of a keymap.
    pub fn change_keymaps_dir(&mut self, folder: Option<&Path>) -> Result<(), ConfigError> {
        self.require_external_operation()?;
        let stored = folder
            .map(|folder| {
                if !folder.is_absolute() {
                    return Err(ConfigError::Io(
                        "the keymaps folder must be absolute".into(),
                    ));
                }
                let value = folder.to_str().ok_or_else(|| {
                    ConfigError::Io("the keymaps folder path is not valid UTF-8".into())
                })?;
                Ok(value.to_owned())
            })
            .transpose()?;
        if stored == self.settings().keymaps_dir {
            return Ok(());
        }
        let paths = self
            .paths()
            .clone()
            .with_keymaps_dir(stored.as_ref().map(PathBuf::from));
        let current = self.paths().keymaps_dir();
        let next = paths.keymaps_dir();
        let same_folder = current == next
            || std::fs::canonicalize(&current).ok().is_some_and(|current| {
                std::fs::canonicalize(&next).is_ok_and(|next| next == current)
            });
        if same_folder {
            return self.update_settings(|settings| settings.keymaps_dir = stored);
        }

        let clean = match self.settings().editing_keymap_id.as_deref() {
            Some(id) => self.load_keymap(id).is_ok_and(|saved| {
                keymap_file::serialize(&saved) == keymap_file::serialize(self.keymap())
            }),
            None => *self.keymap() == KeymapPreset::initial(),
        };
        if !clean {
            return Err(ConfigError::UnsavedKeymap);
        }
        paths
            .check_keymaps_dir(stored.is_none())
            .map_err(ConfigError::Io)?;
        let next_ids: Vec<String> = paths
            .list_user_keymaps()
            .map_err(ConfigError::Io)?
            .into_iter()
            .map(|name| user_keymap_id(&name))
            .collect();
        let next_manual = auto_switch::order_keymap_ids(&next_ids, &self.settings().keymap_order)
            .into_iter()
            .next();

        self.transaction(|draft| {
            draft.update_settings(|settings| {
                settings.keymaps_dir = stored;
                settings.editing_keymap_id = None;
                settings.manual_keymap_id = next_manual;
                settings.auto_default_keymap_id = None;
                settings.commands_keymap_ids.clear();
                for rule in &mut settings.auto_rules {
                    if rule.keymap_id.is_some() {
                        rule.enabled = false;
                    }
                }
            })?;
            draft.update_keymap(|keymap| *keymap = KeymapPreset::initial())
        })
    }

    /// Resolve a normal save without letting the shell interpret file conflicts.
    pub fn library_save_target(&self, baseline: Option<(&str, &str)>) -> LibrarySaveTarget {
        let Some(name) = self
            .settings()
            .editing_keymap_id
            .as_deref()
            .and_then(super::model::user_keymap_name)
        else {
            return LibrarySaveTarget::NeedsName;
        };
        if self.can_save_library_keymap(name, baseline) {
            LibrarySaveTarget::Existing(name.to_owned())
        } else {
            LibrarySaveTarget::Conflict
        }
    }

    /// Whether saving the working copy as `name` loses nothing on disk: the
    /// file is what the working copy was opened from, or already holds it.
    fn can_save_library_keymap(&self, name: &str, baseline: Option<(&str, &str)>) -> bool {
        let Ok(disk) = self.paths().load_user_keymap(name) else {
            return false;
        };
        self.library_snapshot_matches(name, baseline, &disk)
    }

    fn library_snapshot_matches(
        &self,
        name: &str,
        baseline: Option<(&str, &str)>,
        disk: &str,
    ) -> bool {
        let Some(disk_keymap) = normalized(disk) else {
            return false;
        };
        let opened = baseline
            .filter(|(baseline, _)| *baseline == name)
            .map(|(_, text)| text);
        if opened
            .is_some_and(|text| text == disk || normalized(text).as_ref() == Some(&disk_keymap))
        {
            return true;
        }
        let mut current = self.keymap().clone();
        current.remove_unused_commands();
        normalized(&keymap_file::serialize(&current)).as_ref() == Some(&disk_keymap)
    }

    /// Normal save rechecks the opened snapshot inside the operation and
    /// checks its bytes again after staging the new file for publication.
    pub fn save_library_keymap(
        &mut self,
        name: &str,
        baseline: Option<(&str, &str)>,
    ) -> Result<String, ConfigError> {
        self.require_external_operation()?;
        let disk = self
            .paths()
            .load_user_keymap(name)
            .map_err(ConfigError::Io)?;
        if !self.library_snapshot_matches(name, baseline, &disk) {
            return Err(ConfigError::EditConflict);
        }
        let mut draft = self.clone();
        draft.update_keymap(KeymapPreset::remove_unused_commands)?;
        let text = keymap_file::serialize_checked(draft.keymap()).map_err(ConfigError::Invalid)?;
        if !draft
            .paths()
            .replace_user_keymap(name, &text, disk.as_bytes())
            .map_err(ConfigError::Io)?
        {
            return Err(ConfigError::EditConflict);
        }
        *self = draft;
        Ok(text)
    }

    /// Save the working copy over an existing library file, returning its contents.
    pub fn overwrite_library_keymap(&mut self, name: &str) -> Result<String, ConfigError> {
        self.require_external_operation()?;
        let mut draft = self.clone();
        draft.update_keymap(KeymapPreset::remove_unused_commands)?;
        let text = keymap_file::serialize_checked(draft.keymap()).map_err(ConfigError::Invalid)?;
        draft
            .paths()
            .save_user_keymap(name, &text, true)
            .map_err(ConfigError::Io)?;
        *self = draft;
        Ok(text)
    }

    /// `base`, or `base (2)`, `base (3)`, … — the first name not taken in the library.
    pub fn unique_library_name(&self, base: &str) -> Result<String, ConfigError> {
        let names = self.paths().list_user_keymaps().map_err(ConfigError::Io)?;
        super::names::unique_keymap_name(base, &names)
            .map_err(|issue| ConfigError::Name(NameKind::Keymap, issue))
    }

    /// Creates `name` in the library; fails if it is already taken.
    pub fn create_library_keymap(
        &self,
        name: &str,
        description: &str,
        source: LibrarySource,
    ) -> Result<String, ConfigError> {
        self.require_external_operation()?;
        let name = &self.checked_keymap_name(name, None)?;
        let description = description.trim();
        let mut preset = match source {
            LibrarySource::Empty => KeymapPreset::default(),
            LibrarySource::Bundled(bundled) => bundled.keymap().map_err(ConfigError::Parse)?,
            LibrarySource::Copy(from) => {
                let text = self
                    .paths()
                    .load_user_keymap(from)
                    .map_err(ConfigError::Io)?;
                if description.is_empty() {
                    // Byte-for-byte copy keeps whatever the source file holds.
                    return self
                        .paths()
                        .save_user_keymap(name, &text, false)
                        .map_err(ConfigError::Io);
                }
                keymap_file::parse(&text)
                    .map_err(ConfigError::Parse)?
                    .unwrap_or_default()
            }
            LibrarySource::Json(text) => {
                let mut preset = parse_imported_keymap(text)?;
                preset.description = (!description.is_empty()).then(|| description.to_owned());
                return self
                    .paths()
                    .save_user_keymap(
                        name,
                        &keymap_file::serialize_checked(&preset).map_err(ConfigError::Invalid)?,
                        false,
                    )
                    .map_err(ConfigError::Io);
            }
        };
        if !description.is_empty() {
            preset.description = Some(description.to_owned());
        }
        self.paths()
            .save_user_keymap(
                name,
                &keymap_file::serialize_checked(&preset).map_err(ConfigError::Invalid)?,
                false,
            )
            .map_err(ConfigError::Io)
    }

    /// Export a library keymap to an arbitrary file path on disk.
    pub fn export_library_keymap(&self, name: &str, dest: &Path) -> Result<(), ConfigError> {
        let text = self
            .paths()
            .load_user_keymap(name)
            .map_err(ConfigError::Io)?;
        std::fs::write(dest, text).map_err(|e| ConfigError::Io(e.to_string()))
    }

    /// Create a library entry and optionally select it; failed activation
    /// removes the new entry before returning the settings error.
    pub fn create_and_select_library_keymap(
        &mut self,
        name: &str,
        description: &str,
        source: LibrarySource,
        select: bool,
    ) -> Result<String, ConfigError> {
        self.require_external_operation()?;
        let created = self.create_library_keymap(name, description, source)?;
        if select
            && let Err(error) = self.update_settings(|settings| {
                settings.manual_keymap_id = Some(user_keymap_id(&created));
            })
        {
            self.paths()
                .delete_user_keymap(&created)
                .map_err(ConfigError::Io)?;
            return Err(error);
        }
        Ok(created)
    }

    /// Validate a keymap name against the current directory before writing.
    pub fn checked_keymap_name(
        &self,
        name: &str,
        except: Option<&str>,
    ) -> Result<String, ConfigError> {
        let names = self.paths().list_user_keymaps().map_err(ConfigError::Io)?;
        super::names::keymap_name(name, except, names.iter().map(String::as_str))
            .map_err(|issue| ConfigError::Name(NameKind::Keymap, issue))
    }

    /// Save an edited working copy under a new name, dropping unreferenced commands.
    pub fn save_working_keymap_as(&mut self, name: &str) -> Result<(String, String), ConfigError> {
        self.require_external_operation()?;
        let mut draft = self.clone();
        draft.update_keymap(KeymapPreset::remove_unused_commands)?;
        let text = keymap_file::serialize_checked(draft.keymap()).map_err(ConfigError::Invalid)?;
        let saved = draft.save_current_keymap_as(name)?;
        *self = draft;
        Ok((saved, text))
    }

    pub fn save_current_keymap_as(&mut self, name: &str) -> Result<String, ConfigError> {
        self.require_external_operation()?;
        let name = &self.checked_keymap_name(name, None)?;
        let saved = self
            .paths()
            .save_user_keymap(
                name,
                &keymap_file::serialize_checked(self.keymap()).map_err(ConfigError::Invalid)?,
                false,
            )
            .map_err(ConfigError::Io)?;
        let result = self.update_settings(|settings| {
            let old = settings.editing_keymap_id.clone();
            let new = user_keymap_id(&saved);
            settings.editing_keymap_id = Some(new);
            if settings.manual_keymap_id == old {
                settings.manual_keymap_id = settings.editing_keymap_id.clone();
            }
        });
        if let Err(error) = result {
            self.paths()
                .delete_user_keymap(&saved)
                .map_err(ConfigError::Io)?;
            return Err(error);
        }
        Ok(saved)
    }

    pub fn ordered_keymap_ids(&self) -> Result<Vec<String>, ConfigError> {
        Ok(auto_switch::order_keymap_ids(
            &self.keymap_ids()?,
            &self.settings().keymap_order,
        ))
    }

    pub fn move_library_keymap(&mut self, id: &str, delta: i32) -> Result<(), ConfigError> {
        let mut ids = self.ordered_keymap_ids()?;
        let index = ids
            .iter()
            .position(|item| item == id)
            .ok_or_else(|| ConfigError::Invalid("Unknown keymap".into()))?;
        let next = (index as i64 + i64::from(delta)).clamp(0, ids.len() as i64 - 1) as usize;
        let moved = ids.remove(index);
        ids.insert(next, moved);
        self.update_settings(|settings| settings.keymap_order = ids)
    }

    /// Rename `name` and set its description. `None` keeps the file
    /// byte-for-byte, so even a file that does not parse can be renamed.
    /// `expected` is the file text the user saw; a different file on disk
    /// is an edit conflict.
    pub fn edit_library_metadata(
        &mut self,
        name: &str,
        new_name: &str,
        description: Option<&str>,
        expected: &str,
    ) -> Result<String, ConfigError> {
        self.require_external_operation()?;
        let new_name = &self.checked_keymap_name(new_name, Some(name))?;
        if self
            .paths()
            .load_user_keymap(name)
            .map_err(ConfigError::Io)?
            != expected
        {
            return Err(ConfigError::EditConflict);
        }
        let (text, new_description) = match description {
            None => (expected.to_owned(), None),
            Some(description) => {
                let mut preset = keymap_file::parse(expected)
                    .map_err(ConfigError::Parse)?
                    .unwrap_or_default();
                preset.description =
                    (!description.trim().is_empty()).then(|| description.trim().to_owned());
                (
                    keymap_file::serialize_checked(&preset).map_err(ConfigError::Invalid)?,
                    Some(preset.description),
                )
            }
        };
        let saved = self
            .paths()
            .rename_user_keymap(name, new_name, &text, false)
            .map_err(ConfigError::Io)?;
        let old = user_keymap_id(name);
        let new = user_keymap_id(&saved);
        let result = self.update_settings(|settings| {
            if settings.editing_keymap_id.as_ref() == Some(&old) {
                settings.editing_keymap_id = Some(new.clone());
            }
            if settings.manual_keymap_id.as_ref() == Some(&old) {
                settings.manual_keymap_id = Some(new.clone());
            }
            for id in settings
                .keymap_order
                .iter_mut()
                .chain(&mut settings.commands_keymap_ids)
            {
                if id == &old {
                    *id = new.clone();
                }
            }
            for target in settings
                .auto_rules
                .iter_mut()
                .map(|rule| &mut rule.keymap_id)
                .chain([&mut settings.auto_default_keymap_id])
            {
                if target.as_ref() == Some(&old) {
                    *target = Some(new.clone());
                }
            }
        });
        if let Err(error) = result {
            self.paths()
                .rename_user_keymap(&saved, name, expected, false)
                .map_err(ConfigError::Io)?;
            return Err(error);
        }
        if let Some(description) = new_description
            && self.settings().editing_keymap_id.as_ref() == Some(&new)
        {
            self.update_keymap(|keymap| keymap.description = description)?;
        }
        Ok(saved)
    }

    pub fn remove_library_keymap(
        &mut self,
        name: &str,
        expected: impl AsRef<[u8]>,
    ) -> Result<crate::storage::DeletedKeymap, ConfigError> {
        let expected = expected.as_ref();
        self.require_external_operation()?;
        if self
            .paths()
            .load_user_keymap_bytes(name)
            .map_err(ConfigError::Io)?
            != expected
        {
            return Err(ConfigError::EditConflict);
        }
        let outcome = self
            .paths()
            .trash_user_keymap(name)
            .map_err(ConfigError::Io)?;
        let id = user_keymap_id(name);
        let was_editing = self.settings().editing_keymap_id.as_ref() == Some(&id);
        // Deleting the single-mode keymap hands activation to the first
        // remaining one; auto mode re-chooses when the mapper is updated.
        // The confirmation names the automatic rules deleted with it.
        let result = self.ordered_keymap_ids().and_then(|remaining| {
            self.update_settings(|settings| {
                settings.keymap_order.retain(|item| item != &id);
                settings.commands_keymap_ids.retain(|item| item != &id);
                settings
                    .auto_rules
                    .retain(|rule| rule.keymap_id.as_ref() != Some(&id));
                if settings.auto_default_keymap_id.as_ref() == Some(&id) {
                    settings.auto_default_keymap_id = None;
                }
                if settings.editing_keymap_id.as_ref() == Some(&id) {
                    settings.editing_keymap_id = None;
                }
                if settings.manual_keymap_id.as_ref() == Some(&id) {
                    settings.manual_keymap_id = remaining.first().cloned();
                }
            })
        });
        if result.is_err() {
            self.paths()
                .save_user_keymap_bytes(name, expected, false)
                .map_err(ConfigError::Io)?;
        }
        if result.is_ok() && was_editing {
            // Closing a deleted keymap must not leave its contents as an unnamed draft.
            self.update_keymap(|keymap| *keymap = KeymapPreset::initial())?;
        }
        result.map(|()| outcome)
    }

    /// Discard the working copy. If its library file is no longer usable,
    /// start a clean, unnamed keymap rather than keeping an unusable identity.
    pub fn discard_working_keymap(&mut self) -> Result<(), ConfigError> {
        self.transaction(|draft| {
            let saved = draft
                .settings()
                .editing_keymap_id
                .as_deref()
                .map(|id| draft.load_keymap(id))
                .transpose()
                .and_then(|keymap| {
                    if let Some(keymap) = &keymap {
                        super::ids::validate_keymap(keymap).map_err(ConfigError::Invalid)?;
                        super::timing::validate_keymap(keymap).map_err(ConfigError::Invalid)?;
                    }
                    Ok(keymap)
                });
            let keymap = match saved {
                Ok(Some(keymap)) => keymap,
                Ok(None) => KeymapPreset::initial(),
                Err(error) => {
                    log::warn!("discarding working copy without a usable library file: {error}");
                    draft.update_settings(|settings| settings.editing_keymap_id = None)?;
                    KeymapPreset::initial()
                }
            };
            draft.update_keymap(|current| *current = keymap)
        })
    }

    pub fn load_library_for_editing(&mut self, name: &str) -> Result<(), ConfigError> {
        let preset: KeymapPreset = self.load_keymap(&user_keymap_id(name))?;
        // Validate before saving the identity, so a failed open changes neither part.
        super::ids::validate_keymap(&preset).map_err(ConfigError::Invalid)?;
        super::timing::validate_keymap(&preset).map_err(ConfigError::Invalid)?;
        self.update_settings(|settings| settings.editing_keymap_id = Some(user_keymap_id(name)))?;
        self.update_keymap(|keymap| *keymap = preset)
    }

    /// Close the keymap open in the editor, returning to a clean unnamed working copy.
    pub fn close_editing_keymap(&mut self) -> Result<(), ConfigError> {
        self.transaction(|draft| {
            draft.update_settings(|settings| settings.editing_keymap_id = None)?;
            draft.update_keymap(|keymap| *keymap = KeymapPreset::initial())
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::names::NameIssue;

    #[test]
    fn switching_keymaps_folder_resets_selection_and_trust() {
        use crate::config::model::{AutoRule, KeymapConditionSet};
        use crate::storage::StoragePaths;

        let dir = tempfile::tempdir().unwrap();
        let paths = StoragePaths::new(dir.path().join("config"), dir.path().join("data"));
        let next = dir.path().join("other");
        let mut doc = ConfigDocument::load(paths.clone()).unwrap();
        doc.save_current_keymap_as("Working").unwrap();
        doc.load_library_for_editing("Working").unwrap();
        let id = user_keymap_id("Working");
        doc.update_settings(|settings| {
            settings.manual_keymap_id = Some(id.clone());
            settings.auto_default_keymap_id = Some(id.clone());
            settings.set_commands_allowed(&id, true);
            settings.auto_rules.push(AutoRule {
                id: "one".into(),
                keymap_id: Some(id.clone()),
                enabled: true,
                conditions: KeymapConditionSet::default(),
            });
        })
        .unwrap();
        let next_paths = paths.clone().with_keymaps_dir(Some(next.clone()));
        let mut replacement = KeymapPreset::initial();
        replacement.emoji_pages[0].name = "New library".into();
        next_paths
            .save_user_keymap("Working", &keymap_file::serialize(&replacement), false)
            .unwrap();

        // Reselecting the current library keeps its trust and working identity.
        doc.change_keymaps_dir(Some(&paths.keymaps_dir())).unwrap();
        assert!(doc.settings().commands_allowed(&id));
        assert_eq!(
            doc.settings().editing_keymap_id.as_deref(),
            Some(id.as_str())
        );

        doc.change_keymaps_dir(Some(&next)).unwrap();
        let settings = doc.settings();
        assert_eq!(doc.paths().keymaps_dir(), next);
        assert!(!settings.commands_allowed(&id));
        assert!(settings.editing_keymap_id.is_none());
        assert_eq!(settings.manual_keymap_id.as_ref(), Some(&id));
        assert!(settings.auto_default_keymap_id.is_none());
        assert!(!settings.auto_rules[0].enabled);
        assert_eq!(settings.auto_rules[0].keymap_id.as_ref(), Some(&id));
        assert_eq!(doc.keymap(), &KeymapPreset::initial());
        assert_eq!(
            doc.load_keymap(&id).unwrap().emoji_pages[0].name,
            "New library"
        );
        assert_eq!(
            doc.runtime_config(&auto_switch::AutoSwitchContext::default())
                .unwrap()
                .keymap_id
                .as_ref(),
            Some(&id)
        );

        let empty = dir.path().join("empty");
        std::fs::create_dir(&empty).unwrap();
        doc.change_keymaps_dir(Some(&empty)).unwrap();
        assert!(doc.settings().manual_keymap_id.is_none());
        assert_eq!(
            doc.runtime_config(&auto_switch::AutoSwitchContext::default())
                .unwrap()
                .keymap_id,
            None
        );

        doc.change_keymaps_dir(Some(&next)).unwrap();
        let reloaded = ConfigDocument::load(paths.clone()).unwrap();
        assert_eq!(reloaded.paths().keymaps_dir(), next);
        assert!(!reloaded.settings().commands_allowed(&id));
        assert_eq!(reloaded.settings().manual_keymap_id.as_ref(), Some(&id));
        doc.change_keymaps_dir(None).unwrap();
        assert_eq!(doc.paths().keymaps_dir(), paths.default_keymaps_dir());
        assert_eq!(doc.keymap_ids().unwrap(), vec![id.clone()]);
        assert_eq!(doc.settings().manual_keymap_id.as_ref(), Some(&id));
    }

    #[test]
    fn switching_keymaps_folder_rejects_bad_paths_and_unsaved_changes() {
        use crate::storage::StoragePaths;

        let dir = tempfile::tempdir().unwrap();
        let paths = StoragePaths::new(dir.path().join("config"), dir.path().join("data"));
        let mut doc = ConfigDocument::load(paths.clone()).unwrap();
        doc.save_current_keymap_as("Working").unwrap();
        doc.load_library_for_editing("Working").unwrap();
        let config = paths.load_config().unwrap();
        let file = paths.config_path();
        let missing = dir.path().join("missing");
        let config_dir = paths.settings_dir();
        for bad in [
            file.as_path(),
            missing.as_path(),
            config_dir.as_path(),
            Path::new("relative"),
        ] {
            assert!(matches!(
                doc.change_keymaps_dir(Some(bad)),
                Err(ConfigError::Io(_))
            ));
        }
        doc.update_keymap(|keymap| keymap.emoji_pages[0].name = "Unsaved".into())
            .unwrap();
        assert_eq!(
            doc.change_keymaps_dir(Some(dir.path())),
            Err(ConfigError::UnsavedKeymap)
        );
        assert_eq!(doc.keymap().emoji_pages[0].name, "Unsaved");
        assert_eq!(doc.paths().keymaps_dir(), paths.default_keymaps_dir());
        assert_eq!(paths.load_config().unwrap(), config);
    }

    #[cfg(unix)]
    #[test]
    fn keymaps_folder_with_trailing_space_survives_reload() {
        use crate::storage::StoragePaths;

        let dir = tempfile::tempdir().unwrap();
        let paths = StoragePaths::new(dir.path().join("config"), dir.path().join("data"));
        let folder = dir.path().join("keymaps ");
        std::fs::create_dir(&folder).unwrap();
        let mut doc = ConfigDocument::load(paths.clone()).unwrap();
        doc.change_keymaps_dir(Some(&folder)).unwrap();
        let reloaded = ConfigDocument::load(paths).unwrap();
        assert_eq!(reloaded.paths().keymaps_dir(), folder);
    }

    #[test]
    fn empty_library_files_are_rejected_without_changing_the_working_copy() {
        let dir = tempfile::tempdir().unwrap();
        let paths = StoragePaths::new(dir.path().join("config"), dir.path().join("data"));
        let mut doc = ConfigDocument::load(paths.clone()).unwrap();
        doc.save_current_keymap_as("Working").unwrap();
        let before = doc.keymap().clone();
        let settings = doc.settings().clone();
        for text in ["", " \n\t"] {
            paths.save_user_keymap("Empty", text, true).unwrap();
            let entries = load_library_entries(&paths, &["Empty".into()]);
            assert!(matches!(&entries[0].keymap, Err(ConfigError::Parse(_))));
            assert!(matches!(
                doc.load_keymap("user:Empty"),
                Err(ConfigError::Parse(_))
            ));
            assert!(doc.load_library_for_editing("Empty").is_err());
            assert_eq!(doc.keymap(), &before);
            assert_eq!(doc.settings(), &settings);
        }
    }

    #[test]
    fn invalid_utf8_can_be_deleted_and_is_restored_byte_for_byte_on_failure() {
        let dir = tempfile::tempdir().unwrap();
        let paths = StoragePaths::new(dir.path().join("config"), dir.path().join("data"));
        let mut doc = ConfigDocument::load(paths.clone()).unwrap();
        doc.save_current_keymap_as("Working").unwrap();
        let bytes = [0xff, 0xfe, 0x00];
        paths
            .save_user_keymap_bytes("Broken", &bytes, false)
            .unwrap();
        let entries = load_library_entries(&paths, &["Broken".into()]);
        assert_eq!(entries[0].bytes.as_deref(), Some(bytes.as_slice()));
        assert!(matches!(&entries[0].keymap, Err(ConfigError::Parse(_))));
        assert_eq!(
            doc.remove_library_keymap("Broken", b"stale"),
            Err(ConfigError::EditConflict)
        );

        std::fs::remove_file(paths.config_path()).unwrap();
        std::fs::create_dir(paths.config_path()).unwrap();
        assert!(doc.remove_library_keymap("Broken", bytes).is_err());
        assert_eq!(paths.load_user_keymap_bytes("Broken").unwrap(), bytes);
        std::fs::remove_dir(paths.config_path()).unwrap();
        doc.remove_library_keymap("Broken", bytes).unwrap();
        assert!(!paths.keymap_path("Broken").unwrap().exists());
    }

    #[test]
    fn normal_save_rechecks_after_the_ui_decision_and_keeps_external_changes() {
        let dir = tempfile::tempdir().unwrap();
        let paths = StoragePaths::new(dir.path().join("config"), dir.path().join("data"));
        let mut doc = ConfigDocument::load(paths.clone()).unwrap();
        doc.save_current_keymap_as("Saved").unwrap();
        let baseline = paths.load_user_keymap("Saved").unwrap();
        doc.update_keymap(|keymap| keymap.description = Some("mine".into()))
            .unwrap();
        let before = doc.keymap().clone();
        assert_eq!(
            doc.library_save_target(Some(("Saved", &baseline))),
            LibrarySaveTarget::Existing("Saved".into())
        );
        let theirs = r#"{"version":1,"meta":{"description":"external"}}"#;
        paths.save_user_keymap("Saved", theirs, true).unwrap();
        assert_eq!(
            doc.save_library_keymap("Saved", Some(("Saved", &baseline))),
            Err(ConfigError::EditConflict)
        );
        assert_eq!(paths.load_user_keymap("Saved").unwrap(), theirs);
        assert_eq!(doc.keymap(), &before);

        paths
            .save_user_keymap("Saved", &format!("\n{baseline}\n"), true)
            .unwrap();
        doc.save_library_keymap("Saved", Some(("Saved", &baseline)))
            .unwrap();
        assert_eq!(
            doc.load_keymap("user:Saved")
                .unwrap()
                .description
                .as_deref(),
            Some("mine")
        );
    }

    #[test]
    fn discard_handles_unnamed_missing_and_broken_library_keymaps() {
        for contents in [None, Some("broken")] {
            let dir = tempfile::tempdir().unwrap();
            let paths = StoragePaths::new(dir.path().join("config"), dir.path().join("data"));
            let mut doc = ConfigDocument::load(paths.clone()).unwrap();
            doc.update_keymap(|keymap| keymap.description = Some("unsaved".into()))
                .unwrap();
            doc.discard_working_keymap().unwrap();
            assert_eq!(doc.keymap(), &KeymapPreset::initial());
            doc.save_current_keymap_as("Saved").unwrap();
            doc.update_keymap(|keymap| keymap.description = Some("unsaved".into()))
                .unwrap();
            match contents {
                None => std::fs::remove_file(paths.keymap_path("Saved").unwrap()).unwrap(),
                Some(text) => std::fs::write(paths.keymap_path("Saved").unwrap(), text).unwrap(),
            }
            doc.discard_working_keymap().unwrap();
            assert_eq!(doc.keymap(), &KeymapPreset::initial());
            assert!(doc.settings().editing_keymap_id.is_none());
            assert!(
                ConfigDocument::load(paths)
                    .unwrap()
                    .settings()
                    .editing_keymap_id
                    .is_none()
            );
        }
    }

    #[test]
    fn failed_discard_preserves_the_working_copy_and_identity() {
        let dir = tempfile::tempdir().unwrap();
        let paths = StoragePaths::new(dir.path().join("config"), dir.path().join("data"));
        let mut doc = ConfigDocument::load(paths.clone()).unwrap();
        doc.save_current_keymap_as("Saved").unwrap();
        doc.update_keymap(|keymap| keymap.description = Some("unsaved".into()))
            .unwrap();
        std::fs::remove_file(paths.keymap_path("Saved").unwrap()).unwrap();
        std::fs::remove_file(paths.config_path()).unwrap();
        std::fs::create_dir(paths.config_path()).unwrap();
        let before = doc.keymap().clone();
        let settings = doc.settings().clone();
        assert!(doc.discard_working_keymap().is_err());
        assert_eq!(doc.keymap(), &before);
        assert_eq!(doc.settings(), &settings);
    }

    #[test]
    fn metadata_snapshot_preserves_invalid_and_missing_files() {
        let dir = tempfile::tempdir().unwrap();
        let paths =
            crate::storage::StoragePaths::new(dir.path().join("config"), dir.path().join("data"));
        paths
            .save_user_keymap(
                "Valid",
                &keymap_file::serialize(&KeymapPreset::initial()),
                false,
            )
            .unwrap();
        std::fs::write(paths.keymap_path("Broken").unwrap(), "not json").unwrap();
        let names = vec!["Valid".into(), "Broken".into(), "Missing".into()];
        let loaded = load_library_entries(&paths, &names);
        assert!(loaded[0].keymap.is_ok());
        assert!(matches!(&loaded[1].keymap, Err(ConfigError::Parse(_))));
        assert_eq!(loaded[1].bytes.as_deref(), Some(b"not json".as_slice()));
        assert!(matches!(&loaded[2].keymap, Err(ConfigError::Io(_))));
        assert!(loaded[2].bytes.is_none());
    }

    #[test]
    fn broken_keymap_can_be_renamed_and_removed() {
        let dir = tempfile::tempdir().unwrap();
        let paths = StoragePaths::new(dir.path().join("config"), dir.path().join("data"));
        std::fs::create_dir_all(paths.keymaps_dir()).unwrap();
        std::fs::write(paths.keymap_path("Broken").unwrap(), "not json").unwrap();
        let mut doc = ConfigDocument::load(paths.clone()).unwrap();

        assert!(matches!(
            doc.edit_library_metadata("Broken", "Fixed", Some("x"), "not json"),
            Err(ConfigError::Parse(_))
        ));
        assert!(matches!(
            doc.edit_library_metadata("Broken", "Fixed", None, "stale"),
            Err(ConfigError::EditConflict)
        ));
        assert_eq!(
            doc.edit_library_metadata("Broken", "Fixed", None, "not json")
                .unwrap(),
            "Fixed"
        );
        assert_eq!(paths.load_user_keymap("Fixed").unwrap(), "not json");
        assert!(paths.load_user_keymap("Broken").is_err());

        doc.remove_library_keymap("Fixed", "not json").unwrap();
        assert!(paths.load_user_keymap("Fixed").is_err());
    }

    #[test]
    fn failed_saves_preserve_commands_and_working_copy() {
        let dir = tempfile::tempdir().unwrap();
        let paths = StoragePaths::new(dir.path().join("config"), dir.path().join("data"));
        paths
            .save_user_keymap(
                "Original",
                r#"{"version":1,"commands":[{"id":"unused","sh":"true"}]}"#,
                false,
            )
            .unwrap();
        paths.save_config(r#"{"version":1}"#).unwrap();
        let mut doc = ConfigDocument::load(paths.clone()).unwrap();
        doc.load_library_for_editing("Original").unwrap();
        let before = doc.keymap().clone();
        let settings = doc.settings().clone();
        let original = paths.load_user_keymap("Original").unwrap();

        assert!(doc.save_working_keymap_as("Original").is_err());
        assert_eq!(doc.keymap(), &before);
        assert!(doc.save_working_keymap_as("invalid/name").is_err());
        assert_eq!(doc.keymap(), &before);

        let blocked = paths.keymap_path("Blocked").unwrap();
        std::fs::create_dir(&blocked).unwrap();
        assert!(doc.overwrite_library_keymap("Blocked").is_err());
        assert_eq!(doc.keymap(), &before);

        std::fs::remove_file(paths.config_path()).unwrap();
        std::fs::create_dir(paths.config_path()).unwrap();
        assert!(doc.save_working_keymap_as("New").is_err());
        assert_eq!(doc.keymap(), &before);
        assert_eq!(doc.settings(), &settings);
        assert!(!paths.keymap_path("New").unwrap().exists());
        assert_eq!(paths.load_user_keymap("Original").unwrap(), original);

        std::fs::remove_dir(paths.config_path()).unwrap();
        doc.save_working_keymap_as("New").unwrap();
        assert!(doc.keymap().commands.is_empty());
        assert!(doc.load_keymap("user:New").unwrap().commands.is_empty());
    }

    #[test]
    fn suggested_names_fit_character_and_byte_limits() {
        let dir = tempfile::tempdir().unwrap();
        let paths = StoragePaths::new(dir.path().join("config"), dir.path().join("data"));
        let doc = ConfigDocument::load(paths.clone()).unwrap();
        for base in ["a".repeat(128), "я".repeat(125), "界".repeat(83)] {
            paths
                .save_user_keymap(&base, r#"{"version":1}"#, false)
                .unwrap();
            for suffix in 2..=12 {
                let name = doc.unique_library_name(&base).unwrap();
                assert!(name.ends_with(&format!(" ({suffix})")));
                assert!(crate::storage::validate_keymap_name(&name).is_ok());
                paths
                    .save_user_keymap(&name, r#"{"version":1}"#, false)
                    .unwrap();
            }
        }
        assert_eq!(
            doc.unique_library_name(" "),
            Err(ConfigError::Name(NameKind::Keymap, NameIssue::Empty))
        );
        assert_eq!(
            doc.unique_library_name("bad/name"),
            Err(ConfigError::Name(NameKind::Keymap, NameIssue::Invalid))
        );
    }

    #[test]
    fn failed_open_preserves_the_working_copy_and_its_identity() {
        let dir = tempfile::tempdir().unwrap();
        let paths = StoragePaths::new(dir.path().join("config"), dir.path().join("data"));
        let mut doc = ConfigDocument::load(paths.clone()).unwrap();
        doc.update_keymap(|keymap| keymap.description = Some("working A".into()))
            .unwrap();
        doc.save_current_keymap_as("A").unwrap();
        paths
            .save_user_keymap("B", r#"{"version":1,"meta":{"description":"B"}}"#, false)
            .unwrap();
        let before = doc.keymap().clone();
        std::fs::remove_file(paths.config_path()).unwrap();
        std::fs::create_dir(paths.config_path()).unwrap();

        assert!(doc.load_library_for_editing("B").is_err());
        assert_eq!(doc.keymap(), &before);
        assert_eq!(doc.settings().editing_keymap_id.as_deref(), Some("user:A"));

        std::fs::remove_dir(paths.config_path()).unwrap();
        doc.load_library_for_editing("B").unwrap();
        assert_eq!(doc.keymap().description.as_deref(), Some("B"));
        assert_eq!(doc.settings().editing_keymap_id.as_deref(), Some("user:B"));
    }

    fn window(app_id: &str) -> crate::runtime_state::ActiveWindow {
        crate::runtime_state::ActiveWindow {
            app_id: app_id.into(),
            ..Default::default()
        }
    }
    use crate::{
        config::{
            auto_switch::AutoSwitchContext,
            bundled::BUNDLED,
            model::{AutoRule, KeymapConditionSet, KeymapMode},
        },
        storage::StoragePaths,
    };

    #[test]
    fn save_target_detects_external_changes_and_accepts_unchanged_baselines() {
        let dir = tempfile::tempdir().unwrap();
        let paths = StoragePaths::new(dir.path().join("config"), dir.path().join("data"));
        let mut doc = ConfigDocument::load(paths).unwrap();
        assert_eq!(doc.library_save_target(None), LibrarySaveTarget::NeedsName);
        doc.save_current_keymap_as("Saved").unwrap();
        let original = doc.paths().load_user_keymap("Saved").unwrap();
        doc.update_keymap(|keymap| keymap.description = Some("working edit".into()))
            .unwrap();
        assert_eq!(
            doc.library_save_target(Some(("Saved", &original))),
            LibrarySaveTarget::Existing("Saved".into())
        );
        let mut external = doc.keymap().clone();
        external.description = Some("external edit".into());
        let external = keymap_file::serialize(&external);
        doc.paths()
            .save_user_keymap("Saved", &external, true)
            .unwrap();
        assert_eq!(
            doc.library_save_target(Some(("Saved", &original))),
            LibrarySaveTarget::Conflict
        );
        assert_eq!(doc.paths().load_user_keymap("Saved").unwrap(), external);
        let saved = doc.overwrite_library_keymap("Saved").unwrap();
        assert_eq!(doc.paths().load_user_keymap("Saved").unwrap(), saved);
        assert_eq!(
            doc.library_save_target(None),
            LibrarySaveTarget::Existing("Saved".into())
        );
    }

    #[test]
    fn portable_metadata_survives_library_operations() {
        let dir = tempfile::tempdir().unwrap();
        let paths = StoragePaths::new(dir.path().join("config"), dir.path().join("data"));
        let text = r#"{"version":1,"$schema":"https://example.com/keymap.json",
            "meta":{"name":"Original","author":"Ivan K","keymapVersion":"1.0"}}"#;
        paths
            .save_user_keymap("Downloaded (2)", text, false)
            .unwrap();
        paths
            .save_config(r#"{"version":1,"$schema":"https://example.com/config.json"}"#)
            .unwrap();
        let mut doc = ConfigDocument::load(paths.clone()).unwrap();
        doc.load_library_for_editing("Downloaded (2)").unwrap();
        doc.save_current_keymap_as("Saved").unwrap();
        doc.create_library_keymap("Copy", "New description", LibrarySource::Copy("Saved"))
            .unwrap();
        let expected = paths.load_user_keymap("Copy").unwrap();
        doc.edit_library_metadata("Copy", "Renamed", Some("Edited description"), &expected)
            .unwrap();
        let original = keymap_file::parse(text).unwrap().unwrap();
        for name in ["Saved", "Renamed"] {
            let saved = doc.load_keymap(&user_keymap_id(name)).unwrap();
            assert_eq!(saved.meta, original.meta);
            assert_eq!(saved.schema, original.schema);
        }
        let config = super::super::settings::parse(&paths.load_config().unwrap()).unwrap();
        assert_eq!(
            config.schema.as_deref(),
            Some("https://example.com/config.json")
        );
    }

    #[test]
    fn renaming_moves_and_deleting_drops_command_permission() {
        let dir = tempfile::tempdir().unwrap();
        let paths = StoragePaths::new(dir.path().join("config"), dir.path().join("data"));
        paths
            .save_user_keymap(
                "Test",
                r#"{"version": 1, "commands": [{"id": "hello", "sh": "printf hello"}]}"#,
                true,
            )
            .unwrap();
        paths
            .save_config(
                r#"{"version":1,"settings":{"keymaps":{"commandsAllowed":["user:Test"]}}}"#,
            )
            .unwrap();
        let mut doc = ConfigDocument::load(paths.clone()).unwrap();
        doc.load_library_for_editing("Test").unwrap();
        assert!(doc.settings().commands_enabled());
        // A copy is a new keymap and is not trusted with the original's commands.
        doc.save_current_keymap_as("Hello").unwrap();
        assert!(!doc.settings().commands_enabled());
        assert!(doc.settings().commands_allowed("user:Test"));
        let text = paths.load_user_keymap("Test").unwrap();
        doc.edit_library_metadata("Test", "Renamed", Some(""), &text)
            .unwrap();
        assert_eq!(doc.settings().commands_keymap_ids, ["user:Renamed"]);
        let text = paths.load_user_keymap("Renamed").unwrap();
        doc.remove_library_keymap("Renamed", &text).unwrap();
        assert!(doc.settings().commands_keymap_ids.is_empty());
    }

    #[test]
    fn create_from_sources_keeps_names_unique() {
        let dir = tempfile::tempdir().unwrap();
        let paths = StoragePaths::new(dir.path().join("config"), dir.path().join("data"));
        let document = ConfigDocument::load(paths.clone()).unwrap();
        assert_eq!(document.unique_library_name(" New ").unwrap(), "New");
        let ivan = document
            .create_library_keymap("Ivan", "", LibrarySource::Bundled(&BUNDLED[0]))
            .unwrap();
        assert!(!document.load_keymap("user:Ivan").unwrap().rules.is_empty());
        assert_eq!(document.unique_library_name("Ivan").unwrap(), "Ivan (2)");
        assert_eq!(document.unique_library_name("ivan").unwrap(), "ivan (2)");
        assert_eq!(
            document.create_library_keymap("IVAN", "", LibrarySource::Empty),
            Err(ConfigError::Name(NameKind::Keymap, NameIssue::Taken))
        );
        assert_eq!(
            document.checked_keymap_name("IVAN", Some("Ivan")),
            Ok("IVAN".into())
        );
        assert!(
            document
                .create_library_keymap(&ivan, "", LibrarySource::Empty)
                .is_err()
        );
        document
            .create_library_keymap("Copy", " mine ", LibrarySource::Copy("Ivan"))
            .unwrap();
        let copy = document.load_keymap("user:Copy").unwrap();
        assert_eq!(copy.description.as_deref(), Some("mine"));
        assert_eq!(
            copy.rules.len(),
            document.load_keymap("user:Ivan").unwrap().rules.len()
        );
        document
            .create_library_keymap("Empty", "", LibrarySource::Empty)
            .unwrap();
        let empty = document.load_keymap("user:Empty").unwrap();
        assert!(empty.rules.is_empty());
        assert!(empty.emoji_pages.iter().all(|page| page.cells.is_empty()));
        assert!(
            empty
                .quick_action_pages
                .iter()
                .all(|page| page.cells.is_empty())
        );
    }

    #[test]
    fn moving_keymap_preserves_other_priorities_in_both_modes() {
        let dir = tempfile::tempdir().unwrap();
        let paths = StoragePaths::new(dir.path().join("config"), dir.path().join("data"));
        let mut document = ConfigDocument::load(paths.clone()).unwrap();
        for name in ["A", "B", "C", "D"] {
            paths
                .save_user_keymap(name, r#"{"version": 1}"#, false)
                .unwrap();
        }
        document.move_library_keymap("user:A", 3).unwrap();
        assert_eq!(
            document.ordered_keymap_ids().unwrap(),
            ["user:B", "user:C", "user:D", "user:A"]
        );
        document
            .update_settings(|settings| settings.keymap_mode = KeymapMode::Auto)
            .unwrap();
        assert_eq!(
            document.ordered_keymap_ids().unwrap(),
            ["user:B", "user:C", "user:D", "user:A"]
        );
        document.move_library_keymap("user:A", -2).unwrap();
        assert_eq!(
            document.ordered_keymap_ids().unwrap(),
            ["user:B", "user:A", "user:C", "user:D"]
        );
        document
            .update_settings(|settings| settings.keymap_mode = KeymapMode::Manual)
            .unwrap();
        assert_eq!(
            document.ordered_keymap_ids().unwrap(),
            ["user:B", "user:A", "user:C", "user:D"]
        );
        let reloaded = ConfigDocument::load(paths).unwrap();
        assert_eq!(
            reloaded.ordered_keymap_ids().unwrap(),
            document.ordered_keymap_ids().unwrap()
        );
    }

    #[test]
    fn editing_rename_delete_preserve_activation_and_references() {
        let dir = tempfile::tempdir().unwrap();
        let paths = StoragePaths::new(dir.path().join("config"), dir.path().join("data"));
        let mut document = ConfigDocument::load(paths.clone()).unwrap();
        for name in ["A", "B"] {
            paths
                .save_user_keymap(
                    name,
                    r#"{"version": 1, "meta": {"description": "original"}}"#,
                    false,
                )
                .unwrap();
        }
        document
            .update_settings(|settings| {
                settings.manual_keymap_id = Some("user:A".into());
                settings.keymap_order = vec!["user:A".into(), "user:B".into()];
                settings.auto_rules = vec![AutoRule {
                    id: "r".into(),
                    enabled: true,
                    keymap_id: Some("user:B".into()),
                    conditions: KeymapConditionSet::default(),
                }];
                settings.auto_default_keymap_id = Some("user:B".into());
            })
            .unwrap();
        document.load_library_for_editing("B").unwrap();
        assert_eq!(
            document
                .active_keymap_id(&AutoSwitchContext::default())
                .unwrap()
                .as_deref(),
            Some("user:A")
        );
        let original = paths.load_user_keymap("B").unwrap();
        document
            .edit_library_metadata("B", "C", Some("Описание"), &original)
            .unwrap();
        assert_eq!(
            document
                .active_keymap(&AutoSwitchContext::default())
                .unwrap()
                .description
                .as_deref(),
            Some("original")
        );
        assert_eq!(
            document.settings().editing_keymap_id.as_deref(),
            Some("user:C")
        );
        assert_eq!(
            document.settings().auto_rules[0].keymap_id.as_deref(),
            Some("user:C")
        );
        assert_eq!(
            document.settings().auto_default_keymap_id.as_deref(),
            Some("user:C")
        );
        assert_eq!(document.keymap().description.as_deref(), Some("Описание"));
        document.move_library_keymap("user:C", -1).unwrap();
        assert_eq!(document.ordered_keymap_ids().unwrap(), ["user:C", "user:A"]);
        assert_eq!(
            document.remove_library_keymap("C", &original),
            Err(ConfigError::EditConflict)
        );
        document
            .remove_library_keymap("C", paths.load_user_keymap("C").unwrap())
            .unwrap();
        let reloaded = ConfigDocument::load(paths).unwrap();
        assert!(reloaded.settings().editing_keymap_id.is_none());
        assert_eq!(
            reloaded.settings().manual_keymap_id.as_deref(),
            Some("user:A")
        );
        assert_eq!(reloaded.settings().keymap_order, ["user:A"]);
        assert!(reloaded.settings().auto_rules.is_empty());
        assert!(reloaded.settings().auto_default_keymap_id.is_none());
    }

    #[test]
    fn deleting_open_keymap_clears_the_working_copy() {
        let dir = tempfile::tempdir().unwrap();
        let paths = StoragePaths::new(dir.path().join("config"), dir.path().join("data"));
        let mut document = ConfigDocument::load(paths.clone()).unwrap();
        document.save_current_keymap_as("A").unwrap();
        document.load_library_for_editing("A").unwrap();
        document.create_layer("Unsaved", "").unwrap();
        document
            .remove_library_keymap("A", paths.load_user_keymap("A").unwrap())
            .unwrap();
        assert!(document.settings().editing_keymap_id.is_none());
        assert_eq!(document.keymap(), &KeymapPreset::initial());
    }

    #[test]
    fn deleting_single_mode_keymap_activates_first_remaining() {
        let dir = tempfile::tempdir().unwrap();
        let paths = StoragePaths::new(dir.path().join("config"), dir.path().join("data"));
        let mut document = ConfigDocument::load(paths.clone()).unwrap();
        for name in ["A", "B", "C"] {
            paths
                .save_user_keymap(name, r#"{"version": 1}"#, false)
                .unwrap();
        }
        document
            .update_settings(|settings| {
                settings.manual_keymap_id = Some("user:B".into());
                settings.keymap_order = vec!["user:C".into(), "user:B".into(), "user:A".into()];
            })
            .unwrap();
        document
            .remove_library_keymap("A", paths.load_user_keymap("A").unwrap())
            .unwrap();
        assert_eq!(
            document.settings().manual_keymap_id.as_deref(),
            Some("user:B")
        );
        document
            .remove_library_keymap("B", paths.load_user_keymap("B").unwrap())
            .unwrap();
        assert_eq!(
            document.settings().manual_keymap_id.as_deref(),
            Some("user:C")
        );
        document
            .remove_library_keymap("C", paths.load_user_keymap("C").unwrap())
            .unwrap();
        assert!(document.settings().manual_keymap_id.is_none());
    }

    #[test]
    fn auto_runtime_changes_with_context_and_falls_back_to_passthrough() {
        let dir = tempfile::tempdir().unwrap();
        let paths = StoragePaths::new(dir.path().join("config"), dir.path().join("data"));
        let mut document = ConfigDocument::load(paths.clone()).unwrap();
        paths
            .save_user_keymap(
                "Editor",
                r#"{"version": 1, "rules": [{"key": "KeyA", "tap": "KeyB"}]}"#,
                false,
            )
            .unwrap();
        document
            .update_settings(|settings| {
                settings.in_development = true;
                settings.keymap_mode = KeymapMode::Auto;
                settings.auto_rules = vec![
                    AutoRule {
                        id: "games".into(),
                        enabled: true,
                        keymap_id: None,
                        conditions: KeymapConditionSet {
                            game_mode: Some(crate::config::model::GameModeCondition::On),
                            ..Default::default()
                        },
                    },
                    AutoRule {
                        id: "editor".into(),
                        enabled: true,
                        keymap_id: Some("user:Editor".into()),
                        conditions: KeymapConditionSet {
                            game_mode: None,
                            keyboard_layouts: vec!["us".into()],
                            window_patterns: vec!["*kate".into()],
                            excluded_window_patterns: vec![],
                        },
                    },
                ];
            })
            .unwrap();
        let mut context = AutoSwitchContext {
            system_layout: Some("us".into()),
            window: Some(window("org.kde.kate")),
            ..Default::default()
        };
        let active = document.runtime_config(&context).unwrap();
        assert_eq!(active.keymap_id.as_deref(), Some("user:Editor"));
        for change in 0..3 {
            match change {
                0 => context.window = Some(window("browser")),
                1 => {
                    context.window = Some(window("org.kde.kate"));
                    context.system_layout = Some("ru".into());
                }
                _ => {
                    context.system_layout = Some("us".into());
                    context.game_mode_active = true;
                }
            }
            let runtime = document.runtime_config(&context).unwrap();
            assert!(runtime.keymap_id.is_none());
            let raw: serde_json::Value = serde_json::to_value(&runtime.mapper).unwrap();
            assert!(raw["rules"].as_array().unwrap().is_empty());
        }
    }

    #[test]
    fn rename_saves_settings_from_the_running_document() {
        let dir = tempfile::tempdir().unwrap();
        let paths = StoragePaths::new(dir.path().join("config"), dir.path().join("data"));
        let mut document = ConfigDocument::load(paths.clone()).unwrap();
        let original = r#"{"version": 1, "meta": {"description": "original"}}"#;
        paths.save_user_keymap("A", original, false).unwrap();
        paths
            .save_config(r#"{"version":1,"settings":{"interface":{"appearance":"light"}}}"#)
            .unwrap();
        document
            .edit_library_metadata("A", "B", Some("changed"), original)
            .unwrap();
        assert!(paths.load_user_keymap("A").is_err());
        assert!(paths.load_user_keymap("B").unwrap().contains("changed"));
        let restarted = ConfigDocument::load(paths).unwrap();
        assert_eq!(
            restarted.settings().appearance,
            document.settings().appearance
        );
    }

    #[test]
    fn close_editing_keymap_clears_identity_and_uses_disk_for_activation() {
        let dir = tempfile::tempdir().unwrap();
        let paths = StoragePaths::new(dir.path().join("config"), dir.path().join("data"));
        let mut document = ConfigDocument::load(paths.clone()).unwrap();
        paths
            .save_user_keymap("A", r#"{"version":1,"meta":{"description":"old"}}"#, false)
            .unwrap();
        document
            .update_settings(|settings| settings.manual_keymap_id = Some("user:A".into()))
            .unwrap();
        document.load_library_for_editing("A").unwrap();
        assert_eq!(
            document.settings().editing_keymap_id.as_deref(),
            Some("user:A")
        );
        paths
            .save_user_keymap("A", r#"{"version":1,"meta":{"description":"disk"}}"#, true)
            .unwrap();
        let context = auto_switch::AutoSwitchContext::default();
        assert_eq!(
            document
                .active_keymap(&context)
                .unwrap()
                .description
                .as_deref(),
            Some("old")
        );
        document.close_editing_keymap().unwrap();
        assert!(document.settings().editing_keymap_id.is_none());
        assert_eq!(document.keymap(), &KeymapPreset::initial());
        assert_eq!(
            document
                .active_keymap(&context)
                .unwrap()
                .description
                .as_deref(),
            Some("disk")
        );
    }

    #[test]
    fn import_json_creates_valid_keymap_and_rejects_invalid() {
        let dir = tempfile::tempdir().unwrap();
        let paths = StoragePaths::new(dir.path().join("config"), dir.path().join("data"));
        let mut document = ConfigDocument::load(paths).unwrap();
        let json = r#"{"version":1,"meta":{"description":"from json"}}"#;
        let created = document
            .create_and_select_library_keymap(
                "Imported",
                "custom desc",
                LibrarySource::Json(json),
                true,
            )
            .unwrap();
        assert_eq!(created, "Imported");
        let loaded = document.paths().load_user_keymap("Imported").unwrap();
        let preset = parse_imported_keymap(&loaded).unwrap();
        assert_eq!(preset.description.as_deref(), Some("custom desc"));

        assert!(
            document
                .create_library_keymap("Bad", "", LibrarySource::Json("not json"))
                .is_err()
        );
        assert!(
            document
                .create_library_keymap("Wrong", "", LibrarySource::Json(r#"{"version":999}"#))
                .is_err()
        );
    }

    #[test]
    fn read_imported_keymap_and_export_roundtrip() {
        let dir = tempfile::tempdir().unwrap();
        let paths = StoragePaths::new(dir.path().join("config"), dir.path().join("data"));
        let document = ConfigDocument::load(paths).unwrap();
        let json = r#"{"version":1,"meta":{"description":"exported"}}"#;
        document
            .create_library_keymap("Source", "exported", LibrarySource::Json(json))
            .unwrap();
        let export_path = dir.path().join("out.json");
        document
            .export_library_keymap("Source", &export_path)
            .unwrap();

        let (read_text, preset) = read_imported_keymap(&export_path).unwrap();
        assert_eq!(preset.description.as_deref(), Some("exported"));
        assert!(read_text.contains("\"exported\""));
    }

    #[test]
    fn import_rejects_oversized_payload() {
        let huge = " ".repeat(MAX_IMPORT_BYTES + 1);
        assert!(parse_imported_keymap(&huge).is_err());
    }
}
