//! Slint shell of Tecloid.
//!
//! One binary runs the settings process (`app`), the Spell
//! popup worker (`--spell-worker`, Linux + feature `spell`) and an activation client
//! that opens a popup in the running instance over IPC.
//! On Windows it also hosts the private input guard, before UI or config startup.

// Runtime paths return errors instead of panicking; tests may unwrap (clippy.toml).
#![warn(clippy::unwrap_used)]

// The generated Slint code unwraps internally.
#[allow(clippy::unwrap_used)]
pub mod ui {
    slint::include_modules!();

    pub use crate::theme::apply_theme;
}

mod app;
pub mod command;
pub mod document;
pub mod env;
mod game_mode;
mod i18n;
mod ipc;
pub mod keyboard;
mod layer_hint_model;
mod layer_key_model;
mod metrics;
mod notifications;
pub mod pages;
mod platform;
pub mod popup_model;
#[cfg(all(feature = "spell", target_os = "linux"))]
mod spell;
#[cfg(all(feature = "probes", target_os = "linux"))]
pub mod test_keyboard;
pub mod text_editing;
mod theme;

pub use document::Document;
pub use game_mode::bind as bind_game_mode;
pub use i18n::select_ui_language;
pub use pages::bind_document;

use std::time::Instant;

const HELP: &str = concat!(
    "Tecloid ",
    env!("CARGO_PKG_VERSION"),
    "\n\nWithout arguments starts the application and opens the settings window, or shows\n\
     the settings window of the instance that is already running. With --background,\n\
     starts in the tray (or does nothing if already running). The show commands\n\
     open a popup in the running instance.\n\n"
);

/// Entry point shared by all roles; `args` excludes the program name.
pub fn run(args: Vec<String>) -> Result<(), Box<dyn std::error::Error>> {
    #[cfg(target_os = "windows")]
    if tecloid_core::mapper::windows::dispatch_input_guard()? {
        return Ok(());
    }
    let start = Instant::now();
    match args.as_slice() {
        [flag] if flag == "--version" || flag == "-V" => {
            println!("tecloid {}", env!("CARGO_PKG_VERSION"));
            return Ok(());
        }
        [flag] if flag == "--help" || flag == "-h" => {
            println!("{HELP}{}", command::USAGE);
            return Ok(());
        }
        _ => {}
    }
    env_logger::Builder::from_env(
        env_logger::Env::default()
            .default_filter_or("info,zbus=warn,tracing=warn,spell_framework=warn"),
    )
    .init();
    #[cfg(all(feature = "spell", target_os = "linux"))]
    if args == ["--spell-worker"] {
        return spell::run(start);
    }
    if args == [tecloid_core::autostart::BACKGROUND_ARG] {
        return app::run(start, true);
    }
    if !args.is_empty() {
        let command = command::Command::parse_args(&args)?;
        return ipc::client(&command);
    }
    app::run(start, false)
}

#[cfg(test)]
#[path = "../vendor/i-slint-core/text_history.rs"]
mod text_history_tests;

#[cfg(test)]
mod animation_tests {
    #[test]
    fn disabling_animations_finishes_an_active_transition() {
        use i_slint_core::{Property, animations, items::PropertyAnimation};

        animations::set_animations_enabled(true);
        let value = Box::pin(Property::new(0.0_f32));
        value.as_ref().set_animated_value(
            1.0,
            PropertyAnimation {
                duration: 10_000,
                ..Default::default()
            },
        );
        assert!(value.as_ref().get() < 1.0);
        animations::set_animations_enabled(false);
        assert_eq!(value.as_ref().get(), 1.0);
        assert_eq!(animations::animation_tick(), 0);
        animations::set_animations_enabled(true);
    }
}

#[cfg(test)]
#[path = "../build-support/i18n.rs"]
mod i18n_checks;
