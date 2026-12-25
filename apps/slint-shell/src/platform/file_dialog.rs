//! Native file open/save dialogs for keymap import and export.

use std::path::PathBuf;

/// Open a native file picker for importing a keymap JSON file.
pub fn pick_import_keymap(title: &str) -> Option<PathBuf> {
    rfd::FileDialog::new()
        .set_title(title)
        .add_filter("JSON", &["json"])
        .pick_file()
}

/// Open a native save dialog for exporting a keymap JSON file.
pub fn pick_export_keymap(title: &str, default_name: &str) -> Option<PathBuf> {
    let file_name = if default_name.ends_with(".json") {
        default_name.to_owned()
    } else {
        format!("{default_name}.json")
    };
    rfd::FileDialog::new()
        .set_title(title)
        .set_file_name(&file_name)
        .add_filter("JSON", &["json"])
        .save_file()
}
