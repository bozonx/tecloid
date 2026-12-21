//! Settings process: owns the settings window, the winit popups (or the
//! Spell worker that replaces them), tray, IPC and the mapper.
//!
//! All state lives in one [`App`] on the Slint UI thread. Background
//! threads reach it only through `slint::invoke_from_event_loop` +
//! [`with_app`]; nothing here is shared across threads.

mod layer_hint;
mod mapper;
mod popups;
mod window_fit;
#[cfg(target_os = "windows")]
mod windows_overlay;
mod worker;

use crate::{
    command::{Dispatch, Preferences, ShellCommand, Source, ThemeMode, Window, WorkerCommand},
    document::{Document, View},
    i18n::{Language, Msg},
    ipc, metrics, pages,
    platform::{backend, focus, tray},
    ui::{AppState, EmojiPopup, LayerHintPopup, QuickPopup, SettingsWindow, Theme},
};
use slint::ComponentHandle;
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
    sync::Arc,
    time::{Duration, Instant},
};
use tecloid_core::{config::model::Appearance, storage::StoragePaths};

/// How often a running Spell worker is checked for crashes.
const WORKER_POLL: Duration = Duration::from_secs(1);

type SystemThemeTracker =
    std::pin::Pin<Box<i_slint_core::properties::PropertyTracker<false, fn()>>>;

#[derive(Clone, Copy)]
enum WindowAttributes {
    Settings,
    Popup,
    #[cfg(any(target_os = "linux", target_os = "windows"))]
    Overlay,
}

pub(crate) struct App {
    settings: SettingsWindow,
    emoji: EmojiPopup,
    quick: QuickPopup,
    window_hint: Option<LayerHintPopup>,
    #[cfg(target_os = "windows")]
    osd: windows_overlay::Osd,
    document: RefCell<Option<Rc<Document>>>,
    /// Settings-window input state shared with the pages.
    input: Rc<pages::WindowInput>,
    metrics: RefCell<metrics::Metrics>,
    focus: RefCell<focus::Activation>,
    tray: RefCell<Option<tray::Handle>>,
    #[cfg(not(target_os = "linux"))]
    return_input: RefCell<crate::platform::return_input::ReturnInput>,
    popups: popups::PopupController,
    supervisor: RefCell<worker::Supervisor>,
    preferences: Cell<Preferences>,
    system_theme: SystemThemeTracker,
    worker_watch: slint::Timer,
    mapper: mapper::MapperController,
    layer_hint: layer_hint::LayerHint,
    shutting_down: Cell<bool>,
}

thread_local! { static APP: RefCell<Option<Rc<App>>> = const { RefCell::new(None) }; }

fn with_app(f: impl FnOnce(&Rc<App>)) {
    let app = APP.with(|slot| slot.borrow().clone());
    if let Some(app) = app {
        f(&app);
    }
}

/// Run `f` on the UI thread with the application, from any thread.
fn post(f: impl FnOnce(&Rc<App>) + Send + 'static) {
    if let Err(error) = slint::invoke_from_event_loop(move || with_app(f)) {
        log::error!("UI dispatch: {error}");
    }
}

/// Whether `action` is a `sys:` action macOS cannot run.
fn unsupported_on_macos(action: &str) -> bool {
    use tecloid_core::config::actions::{self, Action};
    matches!(Action::parse(Some(action)), Action::System(id) if actions::unsupported_on_macos(&id))
}

impl App {
    /// Restore or activate visible settings. Only an active window toggles off.
    fn reveal_tray_settings(&self, _token: Option<&str>) -> bool {
        use slint::winit_030::WinitWindowAccessor as _;

        self.settings
            .window()
            .with_winit_window(|native| {
                #[cfg(target_os = "windows")]
                {
                    focus::reveal_tray_settings(native).unwrap_or_else(|error| {
                        log::warn!("tray settings reveal: {error}");
                        true
                    })
                }
                #[cfg(not(target_os = "windows"))]
                {
                    #[cfg(target_os = "linux")]
                    match focus::reveal_tray_settings(native) {
                        Ok(true) => return true,
                        Ok(false) => {}
                        Err(error) => log::warn!("tray settings reveal: {error}"),
                    }
                    let minimized = native.is_minimized() == Some(true);
                    if native.has_focus() && !minimized {
                        return false;
                    }
                    if minimized {
                        native.set_minimized(false);
                    }
                    if let Err(error) = self.focus.borrow_mut().activate(native, _token, false) {
                        log::warn!("tray settings activation: {error}");
                    }
                    true
                }
            })
            .unwrap_or(true)
    }

    /// Shrink the settings window when it is larger than its screen.
    fn fit_settings(&self) {
        let min = slint::LogicalSize::new(
            self.settings.get_min_window_width(),
            self.settings.get_min_window_height(),
        );
        window_fit::fit_to_screen(self.settings.window(), min);
    }

    fn document(&self) -> Option<Rc<Document>> {
        self.document.borrow().clone()
    }

    fn install_document(self: &Rc<Self>, document: Rc<Document>) {
        *self.document.borrow_mut() = Some(document.clone());
        if let Err(error) = document.sync_autostart() {
            self.set_error(Msg::from(&error));
        }
        pages::bind_document_with_input(&self.settings, &document, &self.input);
        let weak = Rc::downgrade(self);
        document.subscribe(View::Shell, move |_| {
            if let Some(app) = weak.upgrade() {
                app.document_changed();
            }
        });
        self.document_changed();
        self.context_changed();
    }

    fn window(&self, window: Window) -> &slint::Window {
        match window {
            Window::Settings => self.settings.window(),
            Window::EMOJI => self.emoji.window(),
            Window::QUICK => self.quick.window(),
        }
    }

    /// Report a one-off failure as a toast.
    fn set_error(&self, message: Msg) {
        self.settings
            .global::<crate::ui::NotificationCenter>()
            .invoke_backend(message.to_ui());
    }

    fn command(
        &self,
        command: ShellCommand,
        source: Source,
        start: Instant,
        token: Option<String>,
    ) {
        match command {
            ShellCommand::Show(window) => self.show(window, source, start, token, None),
            ShellCommand::ShowPage(popup, page) => {
                self.show(Window::Popup(popup), source, start, token, Some(page))
            }
            ShellCommand::Hide => {
                self.supervisor.borrow_mut().pending_show.take();
                if self.supervisor.borrow().enabled {
                    let _ = self.send_worker(&WorkerCommand::Hide, source, start, token);
                }
                self.hide(Window::EMOJI);
                self.hide(Window::QUICK);
            }
            ShellCommand::ToggleSettings => {
                if self.settings.window().is_visible() {
                    if source == Source::Tray && self.reveal_tray_settings(token.as_deref()) {
                        return;
                    }
                    self.hide(Window::Settings);
                } else {
                    self.show(Window::Settings, source, start, token, None);
                }
            }
            ShellCommand::ToggleMapper => self.toggle_mapper(),
            ShellCommand::GameMode(mode) => {
                match crate::game_mode::apply(mode, self.document().as_deref()) {
                    Ok(status) => {
                        self.game_mode_changed(&status);
                        // A key binding has no visible control.
                        if !matches!(source, Source::Button | Source::Tray) {
                            self.announce_game_mode(status.active);
                        }
                    }
                    Err(error) => {
                        // The tray marks a choice before it is applied.
                        self.game_mode_changed(&tecloid_core::gamemode::status());
                        self.set_error(error);
                    }
                }
            }
            ShellCommand::Preferences(preferences) => self.set_preferences(preferences),
            ShellCommand::Ping => {}
            ShellCommand::Execute(action) => {
                #[cfg(target_os = "linux")]
                if source == Source::SpellChoice
                    && let Some(text) = crate::popup_model::typed_text(&action)
                {
                    self.submit_popup_text(
                        self.popups.take_worker_target(token.as_deref()),
                        &text,
                        start,
                    );
                    return;
                }
                if cfg!(target_os = "macos") && unsupported_on_macos(&action) {
                    self.set_error(Msg::ActionUnsupportedMacos);
                } else if !tecloid_core::mapper::runtime::status().running {
                    self.set_error(Msg::MapperRequired);
                } else {
                    if let Err(error) = tecloid_core::mapper::runtime::execute_action(action) {
                        self.set_error(Msg::ActionFailed(error));
                    }
                }
            }
            ShellCommand::Quit => {
                if self.shutdown() {
                    let _ = slint::quit_event_loop();
                } else {
                    self.show(Window::Settings, Source::Button, start, None, None);
                }
            }
        }
    }

    /// Theme and language resolved from the saved settings.
    fn configured_preferences(&self) -> Preferences {
        let Some(document) = self.document() else {
            return Preferences {
                theme: if self.system_dark() {
                    ThemeMode::Dark
                } else {
                    ThemeMode::Light
                },
                language: Language::resolve(Default::default()),
                ..Preferences::default()
            };
        };
        let config = document.read();
        let settings = config.settings();
        let system = tecloid_core::platform::accessibility::current();
        let dark = match settings.appearance {
            Appearance::Light | Appearance::EInk => false,
            Appearance::Dark => true,
            Appearance::System => self.system_dark(),
        };
        Preferences {
            theme: if settings.in_development && settings.appearance == Appearance::EInk {
                ThemeMode::EInk
            } else if dark {
                ThemeMode::Dark
            } else {
                ThemeMode::Light
            },
            language: Language::resolve(settings.locale),
            high_contrast: settings.high_contrast.resolve(system.high_contrast),
            reduce_motion: settings.reduce_motion.resolve(system.reduce_motion),
        }
    }

    /// Whether the desktop colour scheme is dark. Slint's portal value wins;
    /// when it is unknown ("no preference" or no portal) the core fallback
    /// decides, and a scheme nobody states is light.
    fn system_dark(&self) -> bool {
        use i_slint_core::items::ColorScheme;
        let scheme = self.system_theme.as_ref().evaluate_as_dependency_root(|| {
            i_slint_core::window::WindowInner::from_pub(self.settings.window())
                .context()
                .color_scheme(None)
        });
        match scheme {
            ColorScheme::Dark => true,
            ColorScheme::Light => false,
            _ => tecloid_core::platform::accessibility::current()
                .dark
                .unwrap_or(false),
        }
    }

    /// Apply the saved theme and language if they changed.
    fn apply_preferences(&self) {
        let preferences = self.configured_preferences();
        if preferences != self.preferences.get() {
            self.set_preferences(preferences);
        }
    }

    fn set_preferences(&self, preferences: Preferences) {
        let changed_language = preferences.language != self.preferences.get().language;
        self.preferences.set(preferences);
        preferences.language.select_bundled();
        let themes = [
            self.settings.global::<Theme>(),
            self.emoji.global::<Theme>(),
            self.quick.global::<Theme>(),
        ]
        .into_iter()
        .chain(self.window_hint.as_ref().map(|hint| hint.global::<Theme>()));
        #[cfg(target_os = "windows")]
        let themes = themes.chain(std::iter::once(self.osd.theme()));
        for theme in themes {
            theme.set_dark(preferences.theme == ThemeMode::Dark);
            theme.set_eink(preferences.theme == ThemeMode::EInk);
            theme.set_high_contrast(preferences.high_contrast);
            theme.set_reduce_motion(preferences.reduce_motion);
            crate::ui::apply_theme(&theme);
        }
        if let Some(tray) = self.tray.borrow().as_ref() {
            tray.set_language(preferences.language);
        }
        if self.supervisor.borrow().running() {
            let _ = self.send_worker(
                &WorkerCommand::Preferences(preferences),
                Source::Ipc,
                Instant::now(),
                None,
            );
        }
        self.refresh_gnome_layer_hint();
        // Action names on the pages are translated in Rust.
        if changed_language && let Some(document) = self.document() {
            document.refresh_all();
        }
    }

    /// Shell parts that depend on the document.
    fn document_changed(&self) {
        self.refresh_mapper_status();
        let Some(document) = self.document() else {
            return;
        };
        {
            let config = document.read();
            let state = self.settings.global::<AppState>();
            state.set_keyboard_selected(config.input_device().is_some());
            state.set_mapper_input_selected(config.has_mapper_input());
        }
        let in_development = document.read().settings().in_development;
        self.settings
            .global::<AppState>()
            .set_in_development(in_development);
        if let Some(tray) = self.tray.borrow().as_ref() {
            tray.set_in_development(in_development);
        }
        self.invalidate_menus();
        self.apply_preferences();
        self.announce_keymap();
        self.sync_layer_hint_setting();
    }

    /// Start the mapper if configured to, and show the settings window unless
    /// launched in the background with a tray and finished setup.
    fn launched(&self, tray: bool, background: bool) {
        let (start_mapper, setup_done) = self.document().map_or((false, false), |document| {
            let config = document.read();
            let settings = config.settings();
            let device = config.has_mapper_input();
            let keymaps = config.ordered_keymap_ids().is_ok_and(|ids| !ids.is_empty());
            (device && settings.start_mapper_on_launch, device && keymaps)
        });
        if start_mapper {
            self.start_mapper_on_launch();
        }
        if !background || !tray || !setup_done {
            self.show(Window::Settings, Source::Button, Instant::now(), None, None);
        }
    }

    fn shutdown(&self) -> bool {
        if self.shutting_down.get() {
            return true;
        }
        if self.document().is_some() && !self.settings.invoke_prepare_quit() {
            log::warn!("shutdown deferred: unsaved changes require a decision");
            return false;
        }
        self.finish_shutdown();
        true
    }

    fn finish_shutdown(&self) {
        if self.shutting_down.replace(true) {
            return;
        }
        if layer_hint::uses_gnome_hint() || self.window_hint.is_some() {
            self.hide_layer_hint();
        }
        self.supervisor.borrow_mut().shutdown();
    }
}

/// Callbacks of the settings window that drive the shell rather than a page.
fn bind_shell(app: &Rc<App>) {
    crate::game_mode::bind(&app.settings);
    app.settings
        .global::<crate::ui::KeymapLibrary>()
        .on_quit(|| {
            with_app(|app| {
                app.finish_shutdown();
                let _ = slint::quit_event_loop();
            });
        });
    app.settings
        .global::<AppState>()
        .on_set_game_control(|control| {
            let command = ShellCommand::GameMode(crate::game_mode::from_ui(control));
            with_app(|app| app.command(command, Source::Button, Instant::now(), None));
        });
    app.settings
        .global::<AppState>()
        .on_toggle_mapper(|| with_app(|app| app.toggle_mapper()));
    app.settings
        .global::<AppState>()
        .on_devices_changed(|| with_app(|app| app.devices_changed()));
    app.settings
        .global::<AppState>()
        .on_open_keyboard_settings(|| {
            with_app(|app| {
                app.settings
                    .global::<crate::ui::SettingsEditor>()
                    .set_tab(crate::ui::SettingsTab::Mapper);
                app.settings
                    .invoke_navigate(crate::ui::Page::Settings, crate::ui::MenuKind::Emoji);
            })
        });
    app.settings.global::<AppState>().on_open_help(|| {
        with_app(|app| {
            let url = crate::docs::url_for_window(&app.settings, app.preferences.get().language);
            if let Err(error) = tecloid_core::platform::open_url(&url) {
                log::warn!("open documentation {url}: {error}");
            }
        })
    });
}

impl App {
    /// Start the tray icon; `false` when the desktop has no tray.
    fn start_tray(&self, dispatch: Dispatch) -> bool {
        match tray::start(dispatch) {
            Ok(tray) => {
                tray.set_language(self.preferences.get().language);
                tray.set_game(&tecloid_core::gamemode::status());
                tray.set_in_development(
                    self.document()
                        .is_some_and(|doc| doc.read().settings().in_development),
                );
                *self.tray.borrow_mut() = Some(tray);
                self.mapper.reset_status();
                self.refresh_mapper_status();
                self.metrics.borrow_mut().ready("tray");
                true
            }
            Err(error) => {
                log::error!("tray unavailable: {error}");
                false
            }
        }
    }
}

fn load_document(settings: &SettingsWindow) -> Option<Rc<Document>> {
    let state = settings.global::<AppState>();
    match StoragePaths::resolve()
        .map_err(tecloid_core::config_document::ConfigError::Io)
        .and_then(Document::load)
    {
        Ok(document) => {
            let rules = document.read().keymap().rules.len();
            state.set_config_status(Msg::ConfigLoaded(rules).to_ui());
            Some(document)
        }
        Err(error) => {
            log::warn!("configuration unavailable: {error}");
            state.set_config_status(crate::notifications::report_changed(
                settings,
                &Msg::ConfigUnavailable(error.to_string()),
                state.get_config_status(),
            ));
            None
        }
    }
}

fn start_core() -> Result<CoreGuard, String> {
    let paths = StoragePaths::resolve();
    if let Ok(paths) = &paths {
        if let Err(error) = paths.ensure() {
            log::warn!("storage: {error}");
        }
        tecloid_core::mapper::runtime::set_portal_token_dir(paths.data_dir().clone());
    }
    let events = mapper::forward_core_events()?;
    let watchers = tecloid_core::watchers::Watchers::start(paths.ok(), true);
    tecloid_core::platform::accessibility::start_watcher();
    Ok(CoreGuard {
        watchers: Some(watchers),
        events: Some(events),
    })
}

fn stop_core() {
    let running = tecloid_core::mapper::runtime::status().running;
    let result = tecloid_core::mapper::runtime::stop();
    if running && let Err(error) = result {
        log::error!("stop mapper during shutdown: {error}");
    }
}

/// Stops the mapper first, then the watchers it reads from.
struct CoreGuard {
    watchers: Option<tecloid_core::watchers::Watchers>,
    events: Option<tecloid_core::events::Subscription>,
}

impl Drop for CoreGuard {
    fn drop(&mut self) {
        stop_core();
        self.watchers.take();
        self.events.take();
    }
}

pub fn run(start: Instant, background: bool) -> Result<(), Box<dyn std::error::Error>> {
    let server = match ipc::Server::bind() {
        Ok(server) => server,
        // A second launch (e.g. from the application menu) brings the running
        // instance forward instead of failing; a background launch stays quiet.
        Err(error) if error.kind() == std::io::ErrorKind::AddrInUse => {
            if background {
                log::info!("{error}; already running, staying in background");
                return Ok(());
            }
            log::info!("{error}; showing its settings window");
            return ipc::show_existing_settings();
        }
        Err(error) => return Err(error.into()),
    };
    #[cfg(unix)]
    let _settings_lock = ipc::lock_settings(&StoragePaths::resolve()?)?;
    let use_spell = backend::spell_requested()?;
    let layer_shell = use_spell || backend::layer_shell_supported();
    let window_attributes = Rc::new(Cell::new(WindowAttributes::Settings));
    select_backend(window_attributes.clone())?;
    // Core watchers post to the UI via `invoke_from_event_loop`, which fails
    // until a Slint platform exists.
    let _core_guard = start_core()?;
    let mut metrics = metrics::Metrics::from_env(start)?;
    let settings = SettingsWindow::new()?;
    crate::notifications::bind(&settings);
    settings
        .global::<AppState>()
        .set_is_linux(cfg!(target_os = "linux"));
    settings
        .global::<AppState>()
        .set_is_windows(cfg!(target_os = "windows"));
    settings
        .global::<AppState>()
        .set_mapper_supported(tecloid_core::mapper::runtime::SUPPORTED);
    settings
        .global::<AppState>()
        .set_autostart_supported(tecloid_core::autostart::SUPPORTED);
    let document = load_document(&settings);
    metrics.ready("settings");
    window_attributes.set(WindowAttributes::Popup);
    let emoji = EmojiPopup::new()?;
    #[cfg(target_os = "linux")]
    i_slint_core::window::WindowInner::from_pub(emoji.window())
        .set_xdg_app_id(tecloid_core::storage::POPUP_APP_ID.into());
    metrics.ready("emoji");
    let quick = QuickPopup::new()?;
    #[cfg(target_os = "linux")]
    i_slint_core::window::WindowInner::from_pub(quick.window())
        .set_xdg_app_id(tecloid_core::storage::POPUP_APP_ID.into());
    metrics.ready("quick");
    #[cfg(target_os = "linux")]
    let window_hint = if tecloid_core::platform::linux::detect().session_type
        == tecloid_core::platform::linux::SessionType::X11
    {
        window_attributes.set(WindowAttributes::Overlay);
        let hint = LayerHintPopup::new()?;
        hint.set_presented(false);
        // Instantiate the window adapter while the hint attributes are selected.
        hint.window();
        window_attributes.set(WindowAttributes::Popup);
        Some(hint)
    } else {
        None
    };
    #[cfg(target_os = "windows")]
    let (window_hint, osd) = {
        window_attributes.set(WindowAttributes::Overlay);
        let hint = LayerHintPopup::new()?;
        hint.window();
        let osd = windows_overlay::Osd::new()?;
        window_attributes.set(WindowAttributes::Popup);
        (Some(hint), osd)
    };
    let app = Rc::new(App {
        settings,
        emoji,
        quick,
        #[cfg(any(target_os = "linux", target_os = "windows"))]
        window_hint,
        #[cfg(not(any(target_os = "linux", target_os = "windows")))]
        window_hint: None,
        #[cfg(target_os = "windows")]
        osd,
        document: RefCell::new(None),
        input: Rc::default(),
        metrics: RefCell::new(metrics),
        focus: RefCell::default(),
        tray: RefCell::new(None),
        #[cfg(not(target_os = "linux"))]
        return_input: RefCell::default(),
        popups: Default::default(),
        supervisor: RefCell::new(worker::Supervisor::new(use_spell, layer_shell)),
        preferences: Cell::new(Preferences::default()),
        // The portal can publish the system scheme after the first window opens.
        system_theme: Box::pin(
            i_slint_core::properties::PropertyTracker::new_with_dirty_handler(
                (|| post(|app| app.apply_preferences())) as fn(),
            ),
        ),
        worker_watch: slint::Timer::default(),
        mapper: Default::default(),
        layer_hint: Default::default(),
        shutting_down: Cell::new(false),
    });
    APP.with(|slot| *slot.borrow_mut() = Some(app.clone()));
    app.set_preferences(app.configured_preferences());
    if let Some(document) = document {
        app.install_document(document);
    }
    app.refresh_mapper_status();
    bind_shell(&app);
    popups::bind(&app);
    app.settings
        .global::<crate::ui::SettingsEditor>()
        .set_layer_hint_available(
            layer_shell || layer_hint::uses_gnome_hint() || app.window_hint.is_some(),
        );
    if use_spell {
        app.start_worker(false);
    }
    if layer_shell {
        app.worker_watch
            .start(slint::TimerMode::Repeated, WORKER_POLL, || {
                with_app(|app| app.check_worker())
            });
    }
    let dispatch: Dispatch = Arc::new(|command, source, start, token| {
        let command = ShellCommand::try_from(command)?;
        slint::invoke_from_event_loop(move || {
            with_app(|app| app.command(command, source, start, token))
        })
        .map_err(|error| error.to_string())
    });
    server.start(crate::command::Endpoint::Settings, dispatch.clone())?;
    slint::Timer::single_shot(Duration::ZERO, move || {
        with_app(|app| {
            let tray = app.start_tray(dispatch);
            app.launched(tray, background);
        });
    });
    log::info!("ready; backend={:?}", std::env::var("SLINT_BACKEND"));
    let event_loop_result = slint::run_event_loop_until_quit();
    app.finish_shutdown();
    server.stop();
    APP.with(|slot| slot.borrow_mut().take());
    event_loop_result?;
    Ok(())
}

#[cfg(target_os = "linux")]
fn select_backend(
    window_attributes: Rc<Cell<WindowAttributes>>,
) -> Result<(), slint::PlatformError> {
    use slint::winit_030::winit::platform::x11::{WindowAttributesExtX11, WindowType};
    slint::BackendSelector::new()
        .backend_name("winit".into())
        .with_winit_window_attributes_hook(move |attrs| match window_attributes.get() {
            WindowAttributes::Settings => attrs,
            WindowAttributes::Popup => attrs.with_x11_window_type(vec![WindowType::Utility]),
            WindowAttributes::Overlay => attrs.with_override_redirect(true).with_active(false),
        })
        .select()?;
    // Lets the compositor match windows to the installed desktop entry and icon.
    slint::set_xdg_app_id(tecloid_core::storage::APP_ID)
}

#[cfg(target_os = "windows")]
fn select_backend(
    window_attributes: Rc<Cell<WindowAttributes>>,
) -> Result<(), slint::PlatformError> {
    use slint::winit_030::winit::platform::windows::WindowAttributesExtWindows;

    slint::BackendSelector::new()
        .backend_name("winit".into())
        .with_winit_window_attributes_hook(move |attrs| match window_attributes.get() {
            WindowAttributes::Settings | WindowAttributes::Popup => attrs,
            WindowAttributes::Overlay => attrs.with_active(false).with_skip_taskbar(true),
        })
        .select()
}

#[cfg(not(any(target_os = "linux", target_os = "windows")))]
fn select_backend(_: Rc<Cell<WindowAttributes>>) -> Result<(), slint::PlatformError> {
    slint::BackendSelector::new()
        .backend_name("winit".into())
        .select()
}
