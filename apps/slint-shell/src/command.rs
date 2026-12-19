//! Typed shell commands and their IPC wire format.
//!
//! The wire format stays plain text (`show emoji`, `preferences dark ru`, …)
//! for the activation client, the Spell worker and the test harness.

use crate::i18n::Language;
use std::{fmt, sync::Arc, time::Instant};

/// Thread-safe entry point that forwards a command to the UI thread.
pub type Dispatch =
    Arc<dyn Fn(Command, Source, Instant, Option<String>) -> Result<(), String> + Send + Sync>;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Popup {
    Emoji,
    Quick,
}

impl Popup {
    pub const ALL: [Popup; 2] = [Popup::Emoji, Popup::Quick];

    pub fn name(self) -> &'static str {
        match self {
            Self::Emoji => "emoji",
            Self::Quick => "quick",
        }
    }

    pub fn other(self) -> Self {
        match self {
            Self::Emoji => Self::Quick,
            Self::Quick => Self::Emoji,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Window {
    Settings,
    Popup(Popup),
}

impl Window {
    pub const EMOJI: Window = Window::Popup(Popup::Emoji);
    pub const QUICK: Window = Window::Popup(Popup::Quick);
    pub const ALL: [Window; 3] = [Window::Settings, Window::EMOJI, Window::QUICK];

    /// Stable name used on the wire and as the metrics window label.
    pub fn name(self) -> &'static str {
        match self {
            Self::Settings => "settings",
            Self::Popup(popup) => popup.name(),
        }
    }

    pub fn popup(self) -> Option<Popup> {
        match self {
            Self::Settings => None,
            Self::Popup(popup) => Some(popup),
        }
    }
}

/// What triggered a command; recorded in metrics and used for focus rules.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    Button,
    Tray,
    Ipc,
    Mapper,
    Diagnostic,
    SpellChoice,
}

impl Source {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Button => "button",
            Self::Tray => "tray",
            Self::Ipc => "ipc",
            Self::Mapper => "mapper",
            Self::Diagnostic => "diagnostic",
            Self::SpellChoice => "spell-choice",
        }
    }

    /// Sources forwarded over IPC; anything unknown counts as external IPC.
    pub fn from_wire(value: Option<&str>) -> Self {
        match value {
            Some("button") => Self::Button,
            Some("tray") => Self::Tray,
            Some("mapper") => Self::Mapper,
            Some("spell-choice") => Self::SpellChoice,
            _ => Self::Ipc,
        }
    }
}

/// Theme of every window; `System` follows the desktop color scheme.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ThemeMode {
    #[default]
    System,
    Light,
    Dark,
    EInk,
}

impl ThemeMode {
    pub fn name(self) -> &'static str {
        match self {
            Self::System => "system",
            Self::Light => "light",
            Self::Dark => "dark",
            Self::EInk => "eink",
        }
    }
}

/// Game-mode control from the tray or a key binding.
pub use tecloid_core::config::app_action::GameModeRequest as GameMode;

/// Resolved appearance shared with the Spell worker.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Preferences {
    pub theme: ThemeMode,
    pub language: Language,
    pub high_contrast: bool,
    pub reduce_motion: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Command {
    Show(Window),
    ShowPage(Popup, u32),
    PopupKeymap(Option<String>),
    PopupContents(String),
    /// Show the keys of the held layer in the Spell worker; `None` hides them.
    LayerHint(Option<crate::layer_hint_model::LayerHint>),
    Hide,
    ToggleSettings,
    ToggleMapper,
    GameMode(GameMode),
    Quit,
    Ping,
    Preferences(Preferences),
    /// Run an action (`text:…`, `Ctrl+KeyC`, `macro:id`, …) in the focused
    /// window; the Spell worker sends this after a popup selection.
    Execute(String),
}

/// Commands accepted by the settings shell.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ShellCommand {
    Show(Window),
    ShowPage(Popup, u32),
    Hide,
    ToggleSettings,
    ToggleMapper,
    GameMode(GameMode),
    Quit,
    Ping,
    Preferences(Preferences),
    Execute(String),
}

impl TryFrom<Command> for ShellCommand {
    type Error = String;
    fn try_from(command: Command) -> Result<Self, Self::Error> {
        Ok(match command {
            Command::Show(window) => Self::Show(window),
            Command::ShowPage(popup, page) => Self::ShowPage(popup, page),
            Command::Hide => Self::Hide,
            Command::ToggleSettings => Self::ToggleSettings,
            Command::ToggleMapper => Self::ToggleMapper,
            Command::GameMode(mode) => Self::GameMode(mode),
            Command::Quit => Self::Quit,
            Command::Ping => Self::Ping,
            Command::Preferences(preferences) => Self::Preferences(preferences),
            Command::Execute(action) => Self::Execute(action),
            _ => return Err("command is not supported by ShellCommand".into()),
        })
    }
}

/// Commands accepted by the popup worker.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WorkerCommand {
    Show(Popup),
    ShowPage(Popup, u32),
    PopupKeymap(Option<String>),
    PopupContents(String),
    LayerHint(Option<crate::layer_hint_model::LayerHint>),
    Hide,
    Quit,
    Ping,
    Preferences(Preferences),
}

impl TryFrom<Command> for WorkerCommand {
    type Error = String;
    fn try_from(command: Command) -> Result<Self, Self::Error> {
        Ok(match command {
            Command::Show(Window::Popup(popup)) => Self::Show(popup),
            Command::ShowPage(popup, page) => Self::ShowPage(popup, page),
            Command::PopupKeymap(keymap) => Self::PopupKeymap(keymap),
            Command::PopupContents(contents) => Self::PopupContents(contents),
            Command::LayerHint(hint) => Self::LayerHint(hint),
            Command::Hide => Self::Hide,
            Command::Quit => Self::Quit,
            Command::Ping => Self::Ping,
            Command::Preferences(preferences) => Self::Preferences(preferences),
            _ => return Err("command is not supported by WorkerCommand".into()),
        })
    }
}

impl From<WorkerCommand> for Command {
    fn from(command: WorkerCommand) -> Self {
        match command {
            WorkerCommand::Show(popup) => Self::Show(Window::Popup(popup)),
            WorkerCommand::ShowPage(popup, page) => Self::ShowPage(popup, page),
            WorkerCommand::PopupKeymap(keymap) => Self::PopupKeymap(keymap),
            WorkerCommand::PopupContents(contents) => Self::PopupContents(contents),
            WorkerCommand::LayerHint(hint) => Self::LayerHint(hint),
            WorkerCommand::Hide => Self::Hide,
            WorkerCommand::Quit => Self::Quit,
            WorkerCommand::Ping => Self::Ping,
            WorkerCommand::Preferences(preferences) => Self::Preferences(preferences),
        }
    }
}

/// The process accepting a wire command. Internal worker commands are not
/// accepted by the public settings endpoint.
#[derive(Clone, Copy, Debug)]
pub enum Endpoint {
    Settings,
    PopupWorker,
}

impl Endpoint {
    pub fn validate(self, command: &Command) -> Result<(), String> {
        let supported = match self {
            Self::Settings => match command {
                Command::PopupKeymap(_) | Command::PopupContents(_) | Command::LayerHint(_) => {
                    false
                }
                Command::Show(_)
                | Command::ShowPage(_, _)
                | Command::Hide
                | Command::ToggleSettings
                | Command::ToggleMapper
                | Command::GameMode(_)
                | Command::Quit
                | Command::Ping
                | Command::Preferences(_)
                | Command::Execute(_) => true,
            },
            Self::PopupWorker => matches!(
                command,
                Command::Show(Window::Popup(_))
                    | Command::ShowPage(_, _)
                    | Command::PopupKeymap(_)
                    | Command::PopupContents(_)
                    | Command::LayerHint(_)
                    | Command::Hide
                    | Command::Quit
                    | Command::Ping
                    | Command::Preferences(_)
            ),
        };
        if supported {
            Ok(())
        } else {
            Err(format!("command is not supported by {self:?}"))
        }
    }
}

pub const USAGE: &str =
    "usage: tecloid [--version | --help | --background | show emoji [page] | show quick [page]]";

impl Command {
    pub fn from_app_action(
        action: tecloid_core::config::app_action::AppAction,
    ) -> Option<ShellCommand> {
        use tecloid_core::config::app_action::{AppAction, Menu};
        Some(match action {
            AppAction::ShowMenu { menu, page } => {
                let popup = match menu {
                    Menu::Quick => Popup::Quick,
                    Menu::Emoji => Popup::Emoji,
                };
                match page {
                    Some(page) => ShellCommand::ShowPage(popup, page.get()),
                    None => ShellCommand::Show(Window::Popup(popup)),
                }
            }
            AppAction::ShowAppWindow => ShellCommand::Show(Window::Settings),
            AppAction::GameMode(mode) => ShellCommand::GameMode(mode),
            AppAction::ActivateKeymap(_) => return None,
        })
    }

    /// Parse public popup commands. The IPC parser also serves internal callers.
    pub fn parse_args(args: &[String]) -> Result<Self, String> {
        match args {
            [show, popup] | [show, popup, _] if show == "show" => {
                let popup = match popup.as_str() {
                    "emoji" => Popup::Emoji,
                    "quick" => Popup::Quick,
                    _ => return Err(USAGE.into()),
                };
                match args.get(2) {
                    Some(page) => Ok(Self::ShowPage(popup, parse_page(page).map_err(|_| USAGE)?)),
                    None => Ok(Self::Show(Window::Popup(popup))),
                }
            }
            _ => Err(USAGE.into()),
        }
    }

    pub fn parse(value: &str) -> Result<Self, String> {
        if let Some(contents) = value.strip_prefix("popup-contents ") {
            return serde_json::from_str(contents)
                .map(Self::PopupContents)
                .map_err(|_| invalid_command());
        }
        if let Some(keymap) = value.strip_prefix("popup-keymap ") {
            return serde_json::from_str(keymap)
                .map(Self::PopupKeymap)
                .map_err(|_| invalid_command());
        }
        if let Some(hint) = value.strip_prefix("layer-hint ") {
            return serde_json::from_str(hint)
                .map(Self::LayerHint)
                .map_err(|_| invalid_command());
        }
        if let Some(action) = value.strip_prefix("execute ") {
            return Ok(Self::Execute(action.into()));
        }
        let words: Vec<&str> = value.split_whitespace().collect();
        let command = match words.as_slice() {
            ["show", popup @ ("emoji" | "quick"), page] => {
                let page = parse_page(page)?;
                Self::ShowPage(
                    if *popup == "emoji" {
                        Popup::Emoji
                    } else {
                        Popup::Quick
                    },
                    page,
                )
            }
            ["show", "emoji"] => Self::Show(Window::EMOJI),
            ["show", "quick"] => Self::Show(Window::QUICK),
            ["show", "settings"] => Self::Show(Window::Settings),
            ["hide"] => Self::Hide,
            ["toggle-settings"] => Self::ToggleSettings,
            ["toggle-mapper"] => Self::ToggleMapper,
            ["game", mode] => Self::GameMode(match *mode {
                "auto" => GameMode::Auto,
                "on" => GameMode::On,
                "off" => GameMode::Off,
                "toggle" => GameMode::Toggle,
                _ => return Err(invalid_command()),
            }),
            ["quit"] => Self::Quit,
            ["ping"] => Self::Ping,
            ["preferences", theme, language, flags @ ..] => {
                if flags
                    .iter()
                    .any(|flag| !matches!(*flag, "high-contrast" | "reduce-motion"))
                {
                    return Err(invalid_command());
                }
                Self::Preferences(Preferences {
                    theme: match *theme {
                        "system" => ThemeMode::System,
                        "light" => ThemeMode::Light,
                        "dark" => ThemeMode::Dark,
                        "eink" => ThemeMode::EInk,
                        _ => return Err(invalid_command()),
                    },
                    language: Language::from_code(language).ok_or_else(invalid_command)?,
                    high_contrast: flags.contains(&"high-contrast"),
                    reduce_motion: flags.contains(&"reduce-motion"),
                })
            }
            _ => return Err(invalid_command()),
        };
        Ok(command)
    }
}

fn invalid_command() -> String {
    "invalid command".into()
}

fn parse_page(page: &str) -> Result<u32, String> {
    page.parse::<u32>()
        .ok()
        .filter(|page| *page >= 1)
        .ok_or_else(invalid_command)
}

impl fmt::Display for Command {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Show(window) => write!(f, "show {}", window.name()),
            Self::ShowPage(popup, page) => write!(f, "show {} {page}", popup.name()),
            Self::PopupKeymap(keymap) => write!(
                f,
                "popup-keymap {}",
                serde_json::to_string(keymap).map_err(|_| fmt::Error)?
            ),
            Self::PopupContents(contents) => write!(
                f,
                "popup-contents {}",
                serde_json::to_string(contents).map_err(|_| fmt::Error)?
            ),
            Self::LayerHint(hint) => write!(
                f,
                "layer-hint {}",
                serde_json::to_string(hint).map_err(|_| fmt::Error)?
            ),
            Self::Hide => f.write_str("hide"),
            Self::ToggleSettings => f.write_str("toggle-settings"),
            Self::ToggleMapper => f.write_str("toggle-mapper"),
            Self::GameMode(mode) => write!(f, "game {}", mode.name()),
            Self::Quit => f.write_str("quit"),
            Self::Ping => f.write_str("ping"),
            Self::Preferences(preferences) => {
                write!(
                    f,
                    "preferences {} {}",
                    preferences.theme.name(),
                    preferences.language.code()
                )?;
                if preferences.high_contrast {
                    f.write_str(" high-contrast")?;
                }
                if preferences.reduce_motion {
                    f.write_str(" reduce-motion")?;
                }
                Ok(())
            }
            Self::Execute(action) => write!(f, "execute {action}"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wire_format_round_trips() {
        let commands = [
            Command::Show(Window::EMOJI),
            Command::Show(Window::QUICK),
            Command::Show(Window::Settings),
            Command::PopupKeymap(Some("user:Привет".into())),
            Command::PopupKeymap(None),
            Command::PopupContents(r#"{"rules": [], "description": "Привет"}"#.into()),
            Command::LayerHint(None),
            Command::LayerHint(Some(crate::layer_hint_model::LayerHint {
                name: "Навигация".into(),
                left: vec![
                    None,
                    Some(crate::layer_hint_model::HintKey {
                        label: "Q".into(),
                        kind: crate::layer_hint_model::HintKind::Action,
                        action: "text: 👋".into(),
                        emoji: false,
                    }),
                ],
                right: vec![Some(crate::layer_hint_model::HintKey {
                    label: "H".into(),
                    kind: crate::layer_hint_model::HintKind::Suppress,
                    action: String::new(),
                    emoji: false,
                })],
            })),
            Command::ShowPage(Popup::Quick, 3),
            Command::ShowPage(Popup::Emoji, 5),
            Command::Hide,
            Command::ToggleSettings,
            Command::ToggleMapper,
            Command::GameMode(GameMode::Auto),
            Command::GameMode(GameMode::On),
            Command::GameMode(GameMode::Off),
            Command::GameMode(GameMode::Toggle),
            Command::Quit,
            Command::Ping,
            Command::Preferences(Preferences {
                theme: ThemeMode::Light,
                language: Language::English,
                ..Preferences::default()
            }),
            Command::Preferences(Preferences {
                theme: ThemeMode::EInk,
                language: Language::Russian,
                ..Preferences::default()
            }),
            Command::Preferences(Preferences {
                theme: ThemeMode::Dark,
                language: Language::English,
                high_contrast: true,
                reduce_motion: true,
            }),
            Command::Preferences(Preferences::default()),
            Command::Execute("text:  Привет 👋 ".into()),
            Command::Execute("Ctrl+KeyC".into()),
        ];
        for command in commands {
            assert_eq!(
                Endpoint::Settings.validate(&command).is_ok(),
                ShellCommand::try_from(command.clone()).is_ok()
            );
            assert_eq!(
                Endpoint::PopupWorker.validate(&command).is_ok(),
                WorkerCommand::try_from(command.clone()).is_ok()
            );
            if let Ok(worker) = WorkerCommand::try_from(command.clone()) {
                assert_eq!(Command::from(worker), command);
            }
            assert_eq!(Command::parse(&command.to_string()), Ok(command));
        }
    }

    #[test]
    fn mapper_actions_preserve_pages() {
        use tecloid_core::config::app_action::AppAction;
        for page in [1, 5, 10, 42] {
            let action = AppAction::parse(&format!("showQuickMenu{page}")).unwrap();
            assert_eq!(
                Command::from_app_action(action),
                Some(ShellCommand::ShowPage(Popup::Quick, page))
            );
        }
        assert_eq!(
            Command::from_app_action(AppAction::parse("toggleGameMode").unwrap()),
            Some(ShellCommand::GameMode(GameMode::Toggle))
        );
        assert_eq!(
            Command::from_app_action(AppAction::ShowAppWindow),
            Some(ShellCommand::Show(Window::Settings))
        );
    }

    #[test]
    fn wire_strings_are_validated() {
        assert_eq!(
            Command::parse("preferences light ru"),
            Ok(Command::Preferences(Preferences {
                theme: ThemeMode::Light,
                language: Language::Russian,
                ..Preferences::default()
            }))
        );
        assert!(Command::parse("preferences light ru bold").is_err());
        assert!(Command::parse("show nothing").is_err());
        assert!(Command::parse("game maybe").is_err());
        assert!(Command::parse("preferences dim ru").is_err());
    }

    #[test]
    fn command_line_arguments() {
        let args = |values: &[&str]| values.iter().map(|v| v.to_string()).collect::<Vec<_>>();
        assert_eq!(
            Command::parse_args(&args(&["show", "emoji"])),
            Ok(Command::Show(Window::EMOJI))
        );
        assert_eq!(
            Command::parse_args(&args(&["show", "quick", "2"])),
            Ok(Command::ShowPage(Popup::Quick, 2))
        );
        for rejected in [
            &["show", "settings"][..],
            &["toggle-settings"],
            &["toggle-mapper"],
            &["preferences", "dark", "ru"],
            &["game", "on"],
            &["execute", "text:a  b"],
            &["hide"],
            &["ping"],
            &["quit"],
            &["show emoji"],
            &["show", "emoji", "0"],
            &["show", "emoji", "4294967296"],
            &["show", "quick", "1", "2"],
        ] {
            assert!(
                Command::parse_args(&args(rejected)).is_err(),
                "{rejected:?}"
            );
        }
    }

    #[test]
    fn unknown_sources_are_external_ipc() {
        assert_eq!(Source::from_wire(Some("tray")), Source::Tray);
        assert_eq!(Source::from_wire(Some("script")), Source::Ipc);
        assert_eq!(Source::from_wire(None), Source::Ipc);
    }
}
