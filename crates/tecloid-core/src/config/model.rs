//! Editable application model used by the shell and mapper.
//!
//! [`ResolvedAppConfig`] combines settings with a keymap for diagnostics and
//! typed mapper projection; the persisted formats (`config.json` settings and
//! JSON keymaps) are handled by [`super::settings`] and [`super::keymap_file`].

use super::timing;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

/// How the mapper resolves tap vs hold when another key is pressed while a
/// tap/hold rule key is still held and undecided.
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[derive(Debug, Deserialize, Serialize, Clone, Copy, PartialEq, Eq, Default)]
#[serde(rename_all = "camelCase")]
pub enum TapDecision {
    /// QMK-style permissive hold: buffer the interrupting key and only
    /// commit the hold on a nested release or timeout.
    #[default]
    PermissiveHold,
    /// Behaviour: any other key press commits the hold immediately.
    HoldOnOtherKeyPress,
}

/// Keys that address cells of the Quick and Emoji menus, row by row.
pub const LEFT_HAND_HOTKEYS: [&str; 15] = [
    "KeyQ", "KeyW", "KeyE", "KeyR", "KeyT", "KeyA", "KeyS", "KeyD", "KeyF", "KeyG", "KeyZ", "KeyX",
    "KeyC", "KeyV", "KeyB",
];

/// Prefix of ids of keymaps stored in the user library.
pub const USER_KEYMAP_PREFIX: &str = "user:";

/// Id of the library keymap `name`.
pub fn user_keymap_id(name: &str) -> String {
    format!("{USER_KEYMAP_PREFIX}{name}")
}

/// Library name of a keymap id, or `None` for ids outside the library.
pub fn user_keymap_name(id: &str) -> Option<&str> {
    id.strip_prefix(USER_KEYMAP_PREFIX)
}

/// Device id of "every keyboard of this session" on Windows, which has no
/// per-device interception.
pub const WINDOWS_KEYBOARD_DEVICE: &str = "windows:keyboard";
/// Device id of "every mouse of this session" on Windows (buttons only).
pub const WINDOWS_MOUSE_DEVICE: &str = "windows:mouse";

/// Role a stored device id is chosen for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeviceRole {
    Keyboard,
    Mouse,
}

/// Whether this build can use the stored device `id` in `role`: on Linux an
/// absolute path or a parsed `evdev:` id, or on Windows the session-wide id of
/// that role. Other valid ids (another system's devices, unknown schemes) load
/// and name no device.
pub fn local_device_id(id: &str, role: DeviceRole) -> bool {
    if cfg!(target_os = "windows") {
        id == match role {
            DeviceRole::Keyboard => WINDOWS_KEYBOARD_DEVICE,
            DeviceRole::Mouse => WINDOWS_MOUSE_DEVICE,
        }
    } else {
        (id.len() > 1 && id.starts_with('/')) || crate::mapper::devices::is_evdev_id(id)
    }
}

/// Whether `id` is a stored device id (`settings.devices`): an absolute
/// path (`/dev/input/by-id/…`), or `<scheme>:<value>` with a scheme of two
/// or more lowercase letters for devices that are not files. A scheme this
/// build does not know is kept and simply names no device here.
pub fn valid_device_id(id: &str) -> bool {
    if let Some(path) = id.strip_prefix('/') {
        return !path.is_empty();
    }
    id.split_once(':').is_some_and(|(scheme, value)| {
        scheme.len() >= 2
            && scheme.bytes().all(|byte| byte.is_ascii_lowercase())
            && !value.is_empty()
    })
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Layer {
    pub id: String,
    pub name: String,
    pub description: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum HoldBehavior {
    None,
    Layer,
    Action,
}

/// A rule bound to a physical key. `tap_action` / `hold_action` use the
/// three-state convention: `Some("")` is native passthrough, `None` swallows
/// the key and any other value is an action.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeyRule {
    pub id: String,
    pub enabled: Option<bool>,
    pub condition_game_mode: Option<String>,
    pub condition_keyboard_layouts: Option<Vec<String>>,
    pub condition_window_patterns: Option<Vec<String>>,
    pub condition_excluded_window_patterns: Option<Vec<String>>,
    pub key: String,
    pub layer_id: String,
    pub tap_action: Option<String>,
    pub hold_behavior: Option<HoldBehavior>,
    pub long_hold_action: String,
    pub long_hold_timeout_ms: Option<u64>,
    pub hold_action: Option<String>,
    pub double_tap_action: String,
    pub hold_timeout_ms: Option<u64>,
    /// Late tap for a layer hold: released within twice the hold timeout with
    /// no other input meanwhile, the trigger still runs its tap.
    pub retro_tap: bool,
    pub tap_decision: Option<TapDecision>,
    pub double_tap_timeout_ms: Option<u64>,
}

impl KeyRule {
    pub fn hold_behavior(&self) -> HoldBehavior {
        self.hold_behavior.unwrap_or({
            if !self.long_hold_action.is_empty() {
                HoldBehavior::Action
            } else if !self.layer_id.is_empty() {
                HoldBehavior::Layer
            } else {
                HoldBehavior::None
            }
        })
    }

    pub fn new(id: String, key: &str) -> Self {
        Self {
            id,
            enabled: None,
            condition_game_mode: None,
            condition_keyboard_layouts: None,
            condition_window_patterns: None,
            condition_excluded_window_patterns: None,
            key: key.into(),
            layer_id: String::new(),
            tap_action: Some(String::new()),
            hold_behavior: None,
            long_hold_action: String::new(),
            long_hold_timeout_ms: None,
            hold_action: Some(String::new()),
            double_tap_action: String::new(),
            hold_timeout_ms: None,
            retro_tap: false,
            tap_decision: None,
            double_tap_timeout_ms: None,
        }
    }

    pub fn is_enabled(&self) -> bool {
        self.enabled != Some(false)
    }

    pub fn has_trigger(&self) -> bool {
        !self.key.trim().is_empty()
    }

    /// True when late tap applies: single-key trigger holding a layer, without
    /// a key held alongside the layer and without a swallowed tap.
    pub fn supports_retro_tap(&self) -> bool {
        self.hold_behavior() == HoldBehavior::Layer
            && !self.key.contains('+')
            && self.tap_action.is_some()
            && self
                .hold_action
                .as_deref()
                .is_none_or(|action| action.trim().is_empty())
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LayerKeymap {
    /// Saved display order of additional keys.
    pub extra_key_order: Vec<String>,
    /// Key code → action; `None` swallows the key inside the layer. A
    /// missing entry is transparent.
    pub keys: BTreeMap<String, Option<String>>,
    /// Keys whose keystroke modifiers stay pressed until the layer is
    /// released (an Alt+Tab key keeps Alt down for the window switcher).
    pub hold_modifiers: BTreeSet<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MacroStep {
    pub id: String,
    pub action: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Macro {
    pub id: String,
    pub name: String,
    pub steps: Vec<MacroStep>,
    pub step_pause_ms: Option<u64>,
    pub modifier_delay_ms: Option<u64>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Command {
    pub id: String,
    pub name: String,
    /// POSIX `sh` script, run on Linux and macOS.
    pub posix_script: String,
    /// PowerShell script, run on Windows.
    pub powershell_script: String,
    pub working_directory: Option<String>,
}

impl Command {
    /// The script this operating system runs.
    pub fn script(&self) -> &str {
        if cfg!(target_os = "windows") {
            &self.powershell_script
        } else {
            &self.posix_script
        }
    }

    /// Name shown for the command: its name, or the script when unnamed.
    pub fn display_name(&self) -> &str {
        display_name(&self.name, self.script())
    }

    /// Replace the script this operating system runs.
    pub fn set_script(&mut self, script: String) {
        if cfg!(target_os = "windows") {
            self.powershell_script = script;
        } else {
            self.posix_script = script;
        }
    }
}

/// `name`, or `fallback` when the name is empty.
pub fn display_name<'a>(name: &'a str, fallback: &'a str) -> &'a str {
    if name.is_empty() { fallback } else { name }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct QuickAction {
    /// Caption in the menu; the action is shown when it is empty.
    pub name: String,
    pub action: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QuickActionPage {
    pub id: String,
    /// Optional caption; an empty page is shown by its number.
    pub name: String,
    /// Hotkey from [`LEFT_HAND_HOTKEYS`] → action; empty cells are absent.
    pub cells: BTreeMap<String, QuickAction>,
}

impl QuickActionPage {
    pub fn new(id: String, name: String) -> Self {
        Self {
            id,
            name,
            cells: BTreeMap::new(),
        }
    }

    pub fn default_page() -> Self {
        Self::new("page-default".into(), String::new())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EmojiPage {
    pub id: String,
    /// Optional caption; an empty page is shown by its number.
    pub name: String,
    /// Hotkey from [`LEFT_HAND_HOTKEYS`] → inserted text.
    pub cells: BTreeMap<String, String>,
}

impl EmojiPage {
    pub fn default_page() -> Self {
        Self {
            id: "emoji-default".into(),
            name: String::new(),
            cells: BTreeMap::new(),
        }
    }
}

/// Portable author information, independent of the local library filename.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct KeymapMetadata {
    pub name: Option<String>,
    pub author: Option<String>,
    pub version: Option<String>,
}

/// The portable keyboard configuration stored in keymap JSON files.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct KeymapPreset {
    pub schema: Option<String>,
    pub meta: Option<KeymapMetadata>,
    pub description: Option<String>,
    pub layers: Vec<Layer>,
    pub rules: Vec<KeyRule>,
    pub layer_keymaps: BTreeMap<String, LayerKeymap>,
    pub macros: Vec<Macro>,
    pub commands: Vec<Command>,
    pub quick_action_pages: Vec<QuickActionPage>,
    pub emoji_pages: Vec<EmojiPage>,
}

impl KeymapPreset {
    pub fn base_tap_action(&self, key: &str) -> Option<&str> {
        self.rules
            .iter()
            .find(|rule| rule.key == key && rule.layer_id.is_empty() && rule.is_enabled())
            .and_then(|rule| rule.tap_action.as_deref())
    }

    /// Preset of a new installation, as `createDefaultConfig()` builds it.
    pub fn initial() -> Self {
        Self {
            quick_action_pages: vec![QuickActionPage::default_page()],
            emoji_pages: vec![EmojiPage::default_page()],
            ..Self::default()
        }
    }

    pub fn get_or_create_layer_keymap(&mut self, layer_id: &str) -> &mut LayerKeymap {
        self.layer_keymaps.entry(layer_id.into()).or_default()
    }

    /// Number of commands some action of the preset refers to; commands
    /// left behind by reassigned actions are not counted.
    pub fn used_command_count(&self) -> usize {
        let refs = self.command_refs();
        self.commands
            .iter()
            .filter(|command| refs.contains(&command.id))
            .count()
    }

    /// Drops commands no action refers to any more: each action owns its
    /// command, so a reassigned action leaves its old command behind.
    pub fn remove_unused_commands(&mut self) {
        let refs = self.command_refs();
        self.commands.retain(|command| refs.contains(&command.id));
    }

    /// Ids of every `cmd:` action anywhere in the preset.
    fn command_refs(&self) -> Vec<String> {
        let mut refs = Vec::new();
        self.for_each_action(|_, raw| {
            if let super::actions::Action::Command(id) = super::actions::Action::parse(Some(raw)) {
                refs.push(id);
            }
        });
        refs
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct KeymapConditionSet {
    pub game_mode: Option<GameModeCondition>,
    pub keyboard_layouts: Vec<String>,
    /// Window patterns, see [`super::app_match`].
    pub window_patterns: Vec<String>,
    /// Window patterns that block the match.
    pub excluded_window_patterns: Vec<String>,
}

/// Required game-mode state of a condition.
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum GameModeCondition {
    On,
    Off,
}

impl GameModeCondition {
    /// Parse the stored form (`"on"` / `"off"`); anything else is none.
    pub fn parse(value: Option<&str>) -> Option<Self> {
        match value {
            Some("on") => Some(Self::On),
            Some("off") => Some(Self::Off),
            _ => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::On => "on",
            Self::Off => "off",
        }
    }

    /// Whether the effective game-mode state satisfies the condition.
    pub fn matches(self, active: bool) -> bool {
        active == (self == Self::On)
    }
}

impl KeymapConditionSet {
    /// The same conditions with list items trimmed, blank and duplicate
    /// items dropped, keyboard layout codes lowercased and the `title:`
    /// prefix in its one spelling, so the set
    /// behaves the same before and after a save/load round trip.
    pub fn normalized(mut self) -> Self {
        fn clean(items: &mut Vec<String>, lowercase: bool) {
            let mut out: Vec<String> = Vec::with_capacity(items.len());
            for item in items.drain(..) {
                let item = item.trim();
                let item = if lowercase {
                    item.to_lowercase()
                } else if let Some(title) = super::app_match::title_text(item) {
                    // `Title:` and `title: x` name the same pattern.
                    super::app_match::title_pattern(title)
                } else {
                    item.to_owned()
                };
                if !item.is_empty() && !out.contains(&item) {
                    out.push(item);
                }
            }
            *items = out;
        }
        clean(&mut self.keyboard_layouts, true);
        clean(&mut self.window_patterns, false);
        clean(&mut self.excluded_window_patterns, false);
        self
    }

    pub fn is_empty(&self) -> bool {
        self.game_mode.is_none()
            && self.keyboard_layouts.is_empty()
            && self.window_patterns.is_empty()
            && self.excluded_window_patterns.is_empty()
    }
}

/// One automatic-mode rule: when `conditions` match, `keymap_id` is used.
/// Rules are checked in order and the first match wins.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AutoRule {
    pub id: String,
    /// `None` turns the mapper off (native passthrough).
    pub keymap_id: Option<String>,
    /// A disabled rule is kept but never matches.
    pub enabled: bool,
    /// Empty conditions always match.
    pub conditions: KeymapConditionSet,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GameModeProcessMatcher {
    pub id: String,
    pub name: String,
    pub only_active_window: bool,
    pub is_blacklist: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GameModeSettings {
    pub use_gamemoded: bool,
    pub use_fullscreen: bool,
    /// Known-game sources, see [`crate::gamemode::GameSource`]. Each
    /// platform uses only the ones it supports.
    pub use_steam: bool,
    pub use_lutris: bool,
    pub use_heroic: bool,
    pub use_umu: bool,
    pub use_gamescope: bool,
    pub use_app_category: bool,
    pub use_game_bar: bool,
    /// Games from the sources above count only while their window is
    /// active; sources that cannot name the game's processes always count.
    pub foreground_only: bool,
    pub process_matchers: Vec<GameModeProcessMatcher>,
    /// Persisted Auto/On/Off choice, restored at startup.
    pub control: GameModeControl,
}

impl GameModeSettings {
    /// Defaults of a new installation on `os` (`std::env::consts::OS`):
    /// each system enables the detectors it has.
    pub fn defaults_for(os: &str) -> Self {
        let linux = os == "linux";
        Self {
            use_gamemoded: linux,
            use_fullscreen: false,
            use_steam: linux || os == "windows",
            use_lutris: linux,
            use_heroic: linux,
            use_umu: linux,
            use_gamescope: linux,
            use_app_category: os == "macos",
            use_game_bar: false,
            foreground_only: true,
            process_matchers: Vec::new(),
            control: GameModeControl::Auto,
        }
    }
}

/// Who decides whether game mode is active: detection or the user.
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum GameModeControl {
    #[default]
    Auto,
    On,
    Off,
}

/// Theme preference; `System` follows the desktop.
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Appearance {
    #[default]
    System,
    Light,
    Dark,
    EInk,
}

impl Appearance {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::System => "system",
            Self::Light => "light",
            Self::Dark => "dark",
            Self::EInk => "eInk",
        }
    }
}

/// An accessibility preference (high contrast, reduced motion); `System`
/// follows the desktop setting.
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum AccessibilityChoice {
    #[default]
    System,
    On,
    Off,
}

impl AccessibilityChoice {
    pub const ALL: [Self; 3] = [Self::System, Self::On, Self::Off];

    /// Whether the option is in effect when the desktop reports `system`.
    pub fn resolve(self, system: bool) -> bool {
        match self {
            Self::System => system,
            Self::On => true,
            Self::Off => false,
        }
    }
}

/// UI language preference; `Auto` follows the OS language.
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum LocalePreference {
    #[default]
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "en")]
    English,
    #[serde(rename = "ru")]
    Russian,
    #[serde(rename = "de")]
    German,
    #[serde(rename = "fr")]
    French,
    #[serde(rename = "es")]
    Spanish,
    #[serde(rename = "it")]
    Italian,
    #[serde(rename = "pt")]
    Portuguese,
    #[serde(rename = "pl")]
    Polish,
    #[serde(rename = "tr")]
    Turkish,
    #[serde(rename = "uk")]
    Ukrainian,
    #[serde(rename = "cs")]
    Czech,
    #[serde(rename = "hu")]
    Hungarian,
    #[serde(rename = "ro")]
    Romanian,
    #[serde(rename = "el")]
    Greek,
    #[serde(rename = "hr")]
    Croatian,
    #[serde(rename = "ka")]
    Georgian,
    #[serde(rename = "kk")]
    Kazakh,
    #[serde(rename = "zh-Hans")]
    ChineseSimplified,
    #[serde(rename = "zh-Hant")]
    ChineseTraditional,
    #[serde(rename = "ja")]
    Japanese,
    #[serde(rename = "ko")]
    Korean,
}

impl LocalePreference {
    /// Every choice, in the order the settings page lists them.
    pub const ALL: [Self; 22] = [
        Self::Auto,
        Self::English,
        Self::Russian,
        Self::German,
        Self::French,
        Self::Spanish,
        Self::Italian,
        Self::Portuguese,
        Self::Polish,
        Self::Turkish,
        Self::Ukrainian,
        Self::Czech,
        Self::Hungarian,
        Self::Romanian,
        Self::Greek,
        Self::Croatian,
        Self::Georgian,
        Self::Kazakh,
        Self::ChineseSimplified,
        Self::ChineseTraditional,
        Self::Japanese,
        Self::Korean,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Auto => "auto",
            Self::English => "en",
            Self::Russian => "ru",
            Self::German => "de",
            Self::French => "fr",
            Self::Spanish => "es",
            Self::Italian => "it",
            Self::Portuguese => "pt",
            Self::Polish => "pl",
            Self::Turkish => "tr",
            Self::Ukrainian => "uk",
            Self::Czech => "cs",
            Self::Hungarian => "hu",
            Self::Romanian => "ro",
            Self::Greek => "el",
            Self::Croatian => "hr",
            Self::Georgian => "ka",
            Self::Kazakh => "kk",
            Self::ChineseSimplified => "zh-Hans",
            Self::ChineseTraditional => "zh-Hant",
            Self::Japanese => "ja",
            Self::Korean => "ko",
        }
    }
}

/// How `text:` actions reach the focused application on Linux.
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum TextMode {
    /// libei; pastes through the clipboard when the keymap lacks a character.
    #[default]
    LibeiWithClipboardFallback,
    /// libei only.
    LibeiOnly,
    /// RemoteDesktop portal `NotifyKeyboardKeycode`.
    #[serde(rename = "portalKeycode")]
    Keycode,
    /// MIME-preserving clipboard ownership and the paste shortcut.
    #[serde(rename = "clipboardPaste")]
    Clipboard,
    Ydotool,
    Xdotool,
    GnomeCommitText,
    /// Direct UTF-8 text through the RemoteDesktop portal EIS connection.
    LibeiText,
}

impl TextMode {
    /// Every mode, indexed by the settings page for labels and saved selections.
    pub const ALL: [Self; 8] = [
        Self::LibeiWithClipboardFallback,
        Self::LibeiOnly,
        Self::Keycode,
        Self::Clipboard,
        Self::Ydotool,
        Self::Xdotool,
        Self::GnomeCommitText,
        Self::LibeiText,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            Self::LibeiWithClipboardFallback => "libeiWithClipboardFallback",
            Self::LibeiOnly => "libeiOnly",
            Self::Keycode => "portalKeycode",
            Self::Clipboard => "clipboardPaste",
            Self::Ydotool => "ydotool",
            Self::Xdotool => "xdotool",
            Self::GnomeCommitText => "gnomeCommitText",
            Self::LibeiText => "libeiText",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|mode| mode.as_str() == value)
    }
}

/// How Tecloid pastes clipboard text into the focused application, and
/// the keys `sys:paste` sends. Values other than `Auto` are sent as chosen
/// in every window; `sys:copy` and `sys:cut` do not depend on it.
///
/// Stored as a key chord in action syntax (`Shift+Insert`) or `auto`, so the
/// file format does not limit which shortcuts a later version may offer; this
/// version accepts the values listed in [`Self::ALL`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum PasteShortcut {
    /// Ctrl+V, and Ctrl+Shift+V in terminals.
    #[default]
    Auto,
    /// Common in GUI apps and terminals; some terminals paste the primary
    /// selection.
    ShiftInsert,
    CtrlV,
    /// Terminal paste.
    CtrlShiftV,
    /// The dedicated Paste key (`KEY_PASTE`). Not every application
    /// handles it.
    PasteKey,
}

/// A paste shortcut with `Auto` resolved for one destination.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClipboardKeys {
    ShiftInsert,
    CtrlV,
    CtrlShiftV,
    PasteKey,
}

impl PasteShortcut {
    /// Every value, in the order the settings page lists them.
    pub const ALL: [Self; 5] = [
        Self::Auto,
        Self::ShiftInsert,
        Self::CtrlV,
        Self::CtrlShiftV,
        Self::PasteKey,
    ];

    const AUTO: &str = "auto";

    /// Canonical spelling: `auto`, or a chord with modifiers first.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Auto => Self::AUTO,
            Self::ShiftInsert => "Shift+Insert",
            Self::CtrlV => "Ctrl+KeyV",
            Self::CtrlShiftV => "Ctrl+Shift+KeyV",
            Self::PasteKey => "Paste",
        }
    }

    /// The value `value` names: `auto`, or a chord in any modifier order or
    /// spelling (`Shift+Ctrl+KeyV`, `ControlLeft+ShiftLeft+KeyV`).
    pub fn parse(value: &str) -> Option<Self> {
        if value == Self::AUTO {
            return Some(Self::Auto);
        }
        let keys = |chord: &str| {
            super::key_catalog::chord_keys(chord).map(|mut keys| {
                keys.sort_unstable();
                keys.into_iter().map(str::to_owned).collect::<Vec<_>>()
            })
        };
        let wanted = keys(value)?;
        Self::ALL
            .into_iter()
            .filter(|shortcut| *shortcut != Self::Auto)
            .find(|shortcut| keys(shortcut.as_str()).as_ref() == Some(&wanted))
    }

    /// The shortcuts to send to a terminal (`terminal`) or another window.
    pub fn keys(self, terminal: bool) -> ClipboardKeys {
        match self {
            Self::Auto if terminal => ClipboardKeys::CtrlShiftV,
            Self::Auto | Self::CtrlV => ClipboardKeys::CtrlV,
            Self::ShiftInsert => ClipboardKeys::ShiftInsert,
            Self::CtrlShiftV => ClipboardKeys::CtrlShiftV,
            Self::PasteKey => ClipboardKeys::PasteKey,
        }
    }
}

/// Lists the canonical spellings; the reader also accepts other modifier
/// orders and spellings of the same chord.
#[cfg(test)]
impl schemars::JsonSchema for PasteShortcut {
    fn schema_name() -> std::borrow::Cow<'static, str> {
        "PasteShortcut".into()
    }

    fn json_schema(_: &mut schemars::SchemaGenerator) -> schemars::Schema {
        schemars::json_schema!({ "type": "string", "enum": Self::ALL.map(Self::as_str) })
    }
}

impl Serialize for PasteShortcut {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for PasteShortcut {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let chord = String::deserialize(deserializer)?;
        Self::parse(&chord).ok_or_else(|| {
            serde::de::Error::custom(format!(
                "unsupported paste shortcut \"{chord}\", expected one of: {}",
                Self::ALL.map(Self::as_str).join(", ")
            ))
        })
    }
}

#[cfg_attr(test, derive(schemars::JsonSchema))]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum KeymapMode {
    #[default]
    Manual,
    Auto,
}

/// Global settings persisted in `config.json`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppSettings {
    pub schema: Option<String>,
    /// Expose features that are still in development.
    pub in_development: bool,
    pub launch_on_startup: bool,
    /// Start the mapper when the app launches, whether by autostart or
    /// manually.
    pub start_mapper_on_launch: bool,
    pub appearance: Appearance,
    pub high_contrast: AccessibilityChoice,
    pub reduce_motion: AccessibilityChoice,
    /// Show an on-screen display when the active keymap changes.
    pub keymap_osd: bool,
    /// Announce copy commands emitted by Tecloid.
    pub copy_osd: bool,
    /// While a layer is held, show its keys in an overlay above all windows.
    pub layer_hint: bool,
    pub locale: LocalePreference,
    pub default_hold_timeout_ms: u64,
    pub default_long_hold_timeout_ms: u64,
    pub tap_decision: TapDecision,
    pub default_double_tap_timeout_ms: u64,
    /// Window in which all keys of a multi-key rule must be pressed.
    pub trigger_chord_timeout_ms: u64,
    pub default_macro_step_pause_ms: u64,
    pub default_macro_modifier_delay_ms: u64,
    /// A macro run still going after this time is aborted.
    pub macro_timeout_ms: u64,
    pub input_device_paths: Vec<String>,
    pub input_mouse_device_paths: Vec<String>,
    /// Custom folder for user keymap files; `None` uses the default data folder.
    pub keymaps_dir: Option<String>,
    /// Keymap open for editing in this process; never persisted to config.json.
    pub editing_keymap_id: Option<String>,
    pub keymap_mode: KeymapMode,
    pub manual_keymap_id: Option<String>,
    pub keymap_order: Vec<String>,
    pub auto_rules: Vec<AutoRule>,
    /// Keymap used in automatic mode when no rule matches; `None` is off.
    pub auto_default_keymap_id: Option<String>,
    /// Library keymaps whose commands may run; every other keymap's
    /// `cmd:` actions stay off.
    pub commands_keymap_ids: Vec<String>,
    pub game_mode: GameModeSettings,
    pub linux_wayland_text_mode: TextMode,
    /// Shortcut the clipboard text modes send to paste.
    pub linux_paste_shortcut: PasteShortcut,
    /// Paste shortcut for terminal windows; `None` uses `linux_paste_shortcut`.
    pub linux_terminal_paste_shortcut: Option<PasteShortcut>,
    pub linux_ydotool_path: String,
    pub linux_xdotool_path: String,
}

impl AppSettings {
    /// Whether the commands of the keymap `keymap_id` may run.
    pub fn commands_allowed(&self, keymap_id: &str) -> bool {
        self.commands_keymap_ids.iter().any(|id| id == keymap_id)
    }

    /// Whether the commands of the keymap being edited (the active keymap of
    /// a resolved config) may run. An unsaved keymap has no id and no trust.
    pub fn commands_enabled(&self) -> bool {
        self.editing_keymap_id
            .as_deref()
            .is_some_and(|id| self.commands_allowed(id))
    }

    /// Allow or forbid the commands of `keymap_id`.
    pub fn set_commands_allowed(&mut self, keymap_id: &str, allowed: bool) {
        self.commands_keymap_ids.retain(|id| id != keymap_id);
        if allowed {
            self.commands_keymap_ids.push(keymap_id.to_owned());
        }
    }

    /// Allow or forbid the commands of the keymap being edited, giving an
    /// unsaved one a placeholder id.
    #[cfg(test)]
    pub fn set_commands_enabled(&mut self, enabled: bool) {
        let id = self
            .editing_keymap_id
            .get_or_insert_with(|| "user:Test".to_owned())
            .clone();
        self.set_commands_allowed(&id, enabled);
    }
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            schema: None,
            in_development: false,
            launch_on_startup: false,
            start_mapper_on_launch: false,
            appearance: Appearance::System,
            high_contrast: AccessibilityChoice::System,
            reduce_motion: AccessibilityChoice::System,
            keymap_osd: false,
            copy_osd: false,
            layer_hint: false,
            locale: LocalePreference::Auto,
            default_long_hold_timeout_ms: timing::DEFAULT_LONG_HOLD_MS,
            default_hold_timeout_ms: timing::DEFAULT_HOLD_MS,
            tap_decision: TapDecision::default(),
            default_double_tap_timeout_ms: timing::DEFAULT_DOUBLE_TAP_MS,
            trigger_chord_timeout_ms: timing::DEFAULT_TRIGGER_CHORD_MS,
            default_macro_step_pause_ms: timing::DEFAULT_MACRO_STEP_PAUSE_MS,
            default_macro_modifier_delay_ms: timing::DEFAULT_MACRO_MODIFIER_DELAY_MS,
            macro_timeout_ms: timing::DEFAULT_MACRO_TIMEOUT_MS,
            input_device_paths: Vec::new(),
            input_mouse_device_paths: Vec::new(),
            keymaps_dir: None,
            editing_keymap_id: None,
            keymap_mode: KeymapMode::Manual,
            manual_keymap_id: None,
            keymap_order: Vec::new(),
            auto_rules: Vec::new(),
            auto_default_keymap_id: None,
            commands_keymap_ids: Vec::new(),
            game_mode: GameModeSettings::defaults_for(std::env::consts::OS),
            linux_wayland_text_mode: TextMode::LibeiWithClipboardFallback,
            linux_paste_shortcut: PasteShortcut::Auto,
            linux_terminal_paste_shortcut: None,
            linux_ydotool_path: String::new(),
            linux_xdotool_path: String::new(),
        }
    }
}

/// Settings plus a keymap, used for editor diagnostics and mapper projection.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResolvedAppConfig {
    pub layers: Vec<Layer>,
    pub rules: Vec<KeyRule>,
    pub layer_keymaps: BTreeMap<String, LayerKeymap>,
    pub macros: Vec<Macro>,
    pub commands: Vec<Command>,
    pub quick_action_pages: Vec<QuickActionPage>,
    pub emoji_pages: Vec<EmojiPage>,
    pub settings: AppSettings,
}

impl ResolvedAppConfig {
    /// Project the enabled features before validating the mapper configuration.
    /// The document keeps the original settings and bindings.
    pub fn for_runtime(mut self) -> Self {
        if self.settings.in_development {
            return self;
        }
        let hidden = |value: &str| super::actions::Action::parse(Some(value)).development_only();
        self.macros.clear();
        self.commands.clear();
        self.settings.auto_rules.clear();
        for rule in &mut self.rules {
            // Removing the conditions alone would make a scoped rule global.
            if [
                &rule.condition_window_patterns,
                &rule.condition_excluded_window_patterns,
            ]
            .into_iter()
            .flatten()
            .any(|patterns| !patterns.is_empty())
            {
                rule.enabled = Some(false);
            }
            rule.condition_window_patterns = None;
            rule.condition_excluded_window_patterns = None;
            if rule
                .condition_game_mode
                .as_deref()
                .is_some_and(|mode| mode != "ignore")
            {
                rule.enabled = Some(false);
                rule.condition_game_mode = None;
            }
            let hidden_hold = rule.hold_behavior() == HoldBehavior::Action;
            let hidden_tap = rule.tap_action.as_deref().is_some_and(hidden);
            let hidden_double_tap = hidden(&rule.double_tap_action);
            let hidden_hold_output = rule.hold_action.as_deref().is_some_and(hidden);
            if hidden_hold {
                rule.hold_behavior = Some(HoldBehavior::None);
            }
            rule.long_hold_action.clear();
            rule.long_hold_timeout_ms = None;
            if hidden_tap {
                rule.tap_action = Some(String::new());
            }
            if hidden_hold_output {
                rule.hold_action = Some(String::new());
            }
            if hidden_double_tap {
                rule.double_tap_action.clear();
            }
            // A now-transparent rule cannot shadow another rule for its trigger.
            if (hidden_tap || hidden_hold || hidden_double_tap || hidden_hold_output)
                && rule.tap_action.as_deref() == Some("")
                && rule.hold_action.as_deref() == Some("")
                && rule.hold_behavior() == HoldBehavior::None
                && rule.double_tap_action.is_empty()
            {
                rule.enabled = Some(false);
            }
        }
        for map in self.layer_keymaps.values_mut() {
            map.keys
                .retain(|_, action| !action.as_deref().is_some_and(hidden));
        }
        super::menus::hide_development_actions(&mut self.quick_action_pages);
        self
    }

    /// Combine settings with a keymap, assigning its active identity and
    /// ensuring every layer has a keymap.
    pub fn from_parts(
        settings: AppSettings,
        preset: KeymapPreset,
        keymap_id: Option<&str>,
    ) -> Self {
        let mut layer_keymaps = preset.layer_keymaps;
        for layer in &preset.layers {
            layer_keymaps.entry(layer.id.clone()).or_default();
        }
        Self {
            layers: preset.layers,
            rules: preset.rules,
            layer_keymaps,
            macros: preset.macros,
            commands: preset.commands,
            quick_action_pages: preset.quick_action_pages,
            emoji_pages: preset.emoji_pages,
            settings: AppSettings {
                editing_keymap_id: keymap_id.map(str::to_owned),
                ..settings
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn regular_mode_keeps_extra_mouse_buttons() {
        let mut side = KeyRule::new("side".into(), "MouseBack");
        side.tap_action = Some("KeyC".into());
        let mut chord = KeyRule::new("chord".into(), "ShiftLeft+Mouse6");
        chord.tap_action = Some("KeyC".into());
        let keymap = || KeymapPreset {
            rules: vec![side.clone(), chord.clone()],
            ..KeymapPreset::default()
        };
        let mut config = ResolvedAppConfig::from_parts(AppSettings::default(), keymap(), None);
        let layer = config.layer_keymaps.entry("nav".into()).or_default();
        layer
            .keys
            .insert("MouseForward".into(), Some("KeyA".into()));
        layer.keys.insert("MouseMiddle".into(), Some("KeyB".into()));
        let regular = config.clone().for_runtime();
        assert!(regular.rules.iter().all(KeyRule::is_enabled));
        let keys = &regular.layer_keymaps["nav"].keys;
        assert!(keys.contains_key("MouseForward"));
        assert!(keys.contains_key("MouseMiddle"));

        config.settings.in_development = true;
        let development = config.for_runtime();
        assert!(development.rules.iter().all(KeyRule::is_enabled));
        assert!(
            development.layer_keymaps["nav"]
                .keys
                .contains_key("MouseForward")
        );
    }

    #[test]
    fn hidden_tap_does_not_shadow_the_next_rule() {
        let mut hidden = KeyRule::new("hidden".into(), "KeyA");
        hidden.tap_action = Some("macro:saved".into());
        let mut normal = KeyRule::new("normal".into(), "KeyA");
        normal.tap_action = Some("KeyC".into());
        let config = ResolvedAppConfig::from_parts(
            AppSettings::default(),
            KeymapPreset {
                rules: vec![hidden, normal],
                ..KeymapPreset::default()
            },
            None,
        )
        .for_runtime();
        assert!(super::super::diagnostics::analyze_rules(&config).is_empty());
    }

    #[test]
    fn used_commands_skips_orphans() {
        let command = |id: &str| Command {
            id: id.into(),
            name: String::new(),
            posix_script: "ls".into(),
            powershell_script: "ls".into(),
            working_directory: None,
        };
        let mut rule = KeyRule::new("r1".into(), "KeyA");
        rule.tap_action = Some("cmd:used".into());
        let preset = KeymapPreset {
            rules: vec![rule],
            commands: vec![command("used"), command("orphan")],
            ..KeymapPreset::default()
        };
        assert_eq!(preset.used_command_count(), 1);
        let mut preset = preset;
        preset.remove_unused_commands();
        assert_eq!(preset.commands, vec![command("used")]);
    }
}
