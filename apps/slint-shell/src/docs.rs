//! User documentation URLs for the settings window.

use crate::{
    i18n::Language,
    ui::{ActionPicker, MenuEditor, MenuKind, Page, SettingsEditor, SettingsTab, SettingsWindow},
};
use slint::ComponentHandle;

/// Base URL of the published Tecloid user documentation.
pub const BASE_URL: &str = "https://bozonx.github.io/tecloid";

/// Source repository and issue tracker URLs.
pub const REPO_URL: &str = "https://github.com/bozonx/tecloid";
pub const ISSUES_URL: &str = "https://github.com/bozonx/tecloid/issues";

/// Language path segment on the documentation site; falls back to English
/// when the UI language has no published documentation translation.
pub fn doc_language(language: Language) -> &'static str {
    match language {
        Language::Russian => "ru",
        _ => "en",
    }
}

/// Full documentation URL for `slug` (for example `"keymaps"` or `"lhc"`).
pub fn url(language: Language, slug: &str) -> String {
    let lang = doc_language(language);
    let slug = slug.trim_start_matches('/');
    if slug.is_empty() {
        format!("{BASE_URL}/{lang}/doc/")
    } else {
        format!("{BASE_URL}/{lang}/doc/{slug}")
    }
}

/// Documentation page slug matching the current settings screen or open picker.
pub fn slug_for_state(
    page: Page,
    settings_tab: SettingsTab,
    menu_kind: MenuKind,
    picker_open: bool,
    picker_key_only: bool,
) -> &'static str {
    if picker_open {
        return if picker_key_only {
            "key-codes"
        } else {
            "actions"
        };
    }
    match page {
        Page::Keymaps => "keymaps",
        Page::Settings => match settings_tab {
            SettingsTab::About => "about",
            _ => "settings",
        },
        Page::Rules => "rules",
        Page::Layers | Page::Keyboard => "layers",
        Page::Macros => "actions",
        Page::Menus => match menu_kind {
            MenuKind::Emoji => "emoji",
            MenuKind::Quick => "quick-actions",
        },
    }
}

/// Documentation URL for the screen currently shown in `ui`.
pub fn url_for_window(ui: &SettingsWindow, language: Language) -> String {
    let picker = ui.global::<ActionPicker>();
    let slug = slug_for_state(
        ui.get_page(),
        ui.global::<SettingsEditor>().get_tab(),
        ui.global::<MenuEditor>().get_kind(),
        picker.get_opened(),
        picker.get_key_only(),
    );
    url(language, slug)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_localized_urls_from_base_url() {
        assert_eq!(
            url(Language::English, "lhc"),
            format!("{BASE_URL}/en/doc/lhc")
        );
        assert_eq!(
            url(Language::Russian, "keymaps"),
            format!("{BASE_URL}/ru/doc/keymaps")
        );
        assert_eq!(
            url(Language::German, "settings"),
            format!("{BASE_URL}/en/doc/settings")
        );
        assert_eq!(url(Language::English, ""), format!("{BASE_URL}/en/doc/"));
        assert_eq!(
            url(Language::English, "/lhc"),
            format!("{BASE_URL}/en/doc/lhc")
        );
    }

    #[test]
    fn url_for_window_reflects_active_page_and_picker() {
        struct Headless;
        impl slint::platform::Platform for Headless {
            fn create_window_adapter(
                &self,
            ) -> Result<
                std::rc::Rc<dyn slint::platform::WindowAdapter>,
                slint::platform::PlatformError,
            > {
                use slint::platform::software_renderer::{
                    MinimalSoftwareWindow, RepaintBufferType,
                };
                Ok(MinimalSoftwareWindow::new(RepaintBufferType::ReusedBuffer))
            }
        }

        slint::platform::set_platform(Box::new(Headless)).expect("test platform");
        let ui = SettingsWindow::new().expect("settings window");
        ui.set_page(Page::Keymaps);
        assert_eq!(
            url_for_window(&ui, Language::Russian),
            format!("{BASE_URL}/ru/doc/keymaps")
        );
        ui.set_page(Page::Menus);
        ui.global::<MenuEditor>().set_kind(MenuKind::Quick);
        assert_eq!(
            url_for_window(&ui, Language::English),
            format!("{BASE_URL}/en/doc/quick-actions")
        );
        let picker = ui.global::<ActionPicker>();
        picker.set_opened(true);
        picker.set_key_only(true);
        assert_eq!(
            url_for_window(&ui, Language::English),
            format!("{BASE_URL}/en/doc/key-codes")
        );
    }

    #[test]
    fn maps_every_page_and_picker_to_a_doc_slug() {
        assert_eq!(
            slug_for_state(
                Page::Keymaps,
                SettingsTab::General,
                MenuKind::Emoji,
                false,
                false
            ),
            "keymaps"
        );
        assert_eq!(
            slug_for_state(
                Page::Settings,
                SettingsTab::General,
                MenuKind::Emoji,
                false,
                false
            ),
            "settings"
        );
        assert_eq!(
            slug_for_state(
                Page::Settings,
                SettingsTab::About,
                MenuKind::Emoji,
                false,
                false
            ),
            "about"
        );
        assert_eq!(
            slug_for_state(
                Page::Rules,
                SettingsTab::General,
                MenuKind::Emoji,
                false,
                false
            ),
            "rules"
        );
        assert_eq!(
            slug_for_state(
                Page::Layers,
                SettingsTab::General,
                MenuKind::Emoji,
                false,
                false
            ),
            "layers"
        );
        assert_eq!(
            slug_for_state(
                Page::Keyboard,
                SettingsTab::General,
                MenuKind::Emoji,
                false,
                false
            ),
            "layers"
        );
        assert_eq!(
            slug_for_state(
                Page::Macros,
                SettingsTab::General,
                MenuKind::Emoji,
                false,
                false
            ),
            "actions"
        );
        assert_eq!(
            slug_for_state(
                Page::Menus,
                SettingsTab::General,
                MenuKind::Emoji,
                false,
                false
            ),
            "emoji"
        );
        assert_eq!(
            slug_for_state(
                Page::Menus,
                SettingsTab::General,
                MenuKind::Quick,
                false,
                false
            ),
            "quick-actions"
        );
        assert_eq!(
            slug_for_state(
                Page::Rules,
                SettingsTab::General,
                MenuKind::Emoji,
                true,
                false
            ),
            "actions"
        );
        assert_eq!(
            slug_for_state(
                Page::Rules,
                SettingsTab::General,
                MenuKind::Emoji,
                true,
                true
            ),
            "key-codes"
        );
    }
}
