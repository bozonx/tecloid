//! Native file open/save dialogs for keymap import and export.

use std::path::PathBuf;
use tecloid_core::storage::KEYMAP_EXTENSION;

/// Open a native file picker for importing a keymap file.
pub fn pick_import_keymap(title: &str) -> Option<PathBuf> {
    rfd::FileDialog::new()
        .set_title(title)
        .add_filter("Tecloid Keymap", &[KEYMAP_EXTENSION])
        .pick_file()
}

/// Open a native save dialog for exporting a keymap file.
pub fn pick_export_keymap(title: &str, default_name: &str) -> Option<PathBuf> {
    let suffix = format!(".{KEYMAP_EXTENSION}");
    let file_name = if default_name.ends_with(&suffix) {
        default_name.to_owned()
    } else {
        format!("{default_name}{suffix}")
    };
    rfd::FileDialog::new()
        .set_title(title)
        .set_file_name(&file_name)
        .add_filter("Tecloid Keymap", &[KEYMAP_EXTENSION])
        .save_file()
}
