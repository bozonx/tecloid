//! Slint shell of Tecloid.
//!
//! One binary runs the settings process (`app`), the Spell
//! popup worker (`--spell-worker`, Linux + feature `spell`).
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
pub mod docs;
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

const USAGE: &str = "usage: tecloid [--minimized | --version | --help]";

const HELP: &str = concat!(
    "Tecloid ",
    env!("CARGO_PKG_VERSION"),
    "\n\nWithout arguments, opens the settings window. With --minimized, starts in the\n\
     tray or leaves the running instance as it is.\n\n"
);

/// Entry point shared by all roles; `args` excludes the program name.
pub fn run(args: Vec<String>) -> Result<(), Box<dyn std::error::Error>> {
    #[cfg(target_os = "windows")]
    if tecloid_core::mapper::windows::dispatch_input_guard()? {
        return Ok(());
    }
    let start = Instant::now();
    match args.as_slice() {
        [flag] if flag == "--version" => {
            println!("tecloid {}", env!("CARGO_PKG_VERSION"));
            return Ok(());
        }
        [flag] if flag == "--help" => {
            println!("{HELP}{USAGE}");
            return Ok(());
        }
        _ => {}
    }
    #[cfg(all(feature = "spell", target_os = "linux"))]
    let spell_worker = args == ["--spell-worker"];
    #[cfg(not(all(feature = "spell", target_os = "linux")))]
    let spell_worker = false;
    let minimized = args == [tecloid_core::autostart::MINIMIZED_ARG];
    if !args.is_empty() && !minimized && !spell_worker {
        return Err(USAGE.into());
    }
    env_logger::Builder::from_env(
        env_logger::Env::default()
            .default_filter_or("info,zbus=warn,tracing=warn,spell_framework=warn"),
    )
    .init();
    #[cfg(all(feature = "spell", target_os = "linux"))]
    if spell_worker {
        return spell::run(start);
    }
    app::run(start, minimized)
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
