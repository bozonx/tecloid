//! Showing, hiding and driving the popups in the settings process.
//!
//! With a Spell worker every popup command is forwarded to it; otherwise the
//! popups are ordinary winit windows owned here.

use super::{APP, App, with_app};
use crate::{
    command::{Popup, ShellCommand, Source, Window, WorkerCommand},
    popup_model::{
        self, ConfiguredMenus, FOCUS_RETURN_TIMEOUT, KeyOutcome, PendingAction, PopupSession,
    },
};
use slint::ComponentHandle;
use slint::winit_030::{EventResult, WinitWindowAccessor, winit::event::WindowEvent};
use std::{
    cell::{Cell, RefCell},
    collections::HashMap,
    rc::Rc,
    time::Instant,
};

/// Popup requests, cached menus and the revision sent to the worker.
#[derive(Default)]
pub(super) struct PopupController {
    /// Bumped on every show; deferred work checks it to skip stale requests.
    generations: RefCell<HashMap<Window, u64>>,
    /// Requested page and the chosen action waiting for the focus to leave.
    session: RefCell<PopupSession>,
    #[cfg(target_os = "linux")]
    local_target: RefCell<Option<(Popup, tecloid_core::mapper::linux::PopupTextTarget)>>,
    #[cfg(target_os = "linux")]
    worker_target: RefCell<Option<(String, tecloid_core::mapper::linux::PopupTextTarget)>>,
    /// Menus of the active keymap for the winit popups.
    configured: RefCell<Option<Rc<ConfiguredMenus>>>,
    /// Menus the winit popups show now; their page ids locate the last
    /// used page in newer menus.
    applied: RefCell<Option<Rc<ConfiguredMenus>>>,
    /// Bumped whenever the menus may have changed.
    generation: Cell<u64>,
    /// Keymap and generation last sent to the Spell worker.
    sent: RefCell<Option<(Option<String>, u64)>>,
}

impl PopupController {
    pub(super) fn generation(&self, window: Window) -> u64 {
        self.generations
            .borrow()
            .get(&window)
            .copied()
            .unwrap_or_default()
    }

    pub(super) fn next_generation(&self, window: Window) -> u64 {
        let mut generations = self.generations.borrow_mut();
        let generation = generations.entry(window).or_default();
        *generation += 1;
        *generation
    }

    fn menus(&self, document: Option<&crate::document::Document>) -> Rc<ConfiguredMenus> {
        if let Some(menus) = self.configured.borrow().as_ref() {
            return menus.clone();
        }
        let keymap = document
            .and_then(|document| {
                document
                    .popup_keymap(tecloid_core::mapper::runtime::status().running)
                    .map(|(_, keymap)| keymap)
                    .map_err(|error| log::warn!("popup menus: {error}"))
                    .ok()
            })
            .unwrap_or_default();
        let menus = Rc::new(ConfiguredMenus { keymap });
        *self.configured.borrow_mut() = Some(menus.clone());
        menus
    }

    pub(super) fn invalidate(&self) {
        self.configured.borrow_mut().take();
        self.generation.set(self.generation.get() + 1);
    }

    pub(super) fn reset_worker(&self) {
        self.sent.borrow_mut().take();
        #[cfg(target_os = "linux")]
        self.worker_target.borrow_mut().take();
    }

    #[cfg(target_os = "linux")]
    pub(super) fn capture_worker_target(&self, id: u64) -> String {
        let token = id.to_string();
        *self.worker_target.borrow_mut() = Some((
            token.clone(),
            tecloid_core::mapper::linux::PopupTextTarget::capture(),
        ));
        token
    }

    #[cfg(target_os = "linux")]
    pub(super) fn take_worker_target(
        &self,
        token: Option<&str>,
    ) -> Option<tecloid_core::mapper::linux::PopupTextTarget> {
        self.worker_target
            .borrow_mut()
            .take_if(|(expected, _)| Some(expected.as_str()) == token)
            .map(|(_, target)| target)
    }

    fn needs_worker_update(&self, id: &Option<String>) -> bool {
        self.sent.borrow().as_ref() != Some(&(id.clone(), self.generation.get()))
    }

    fn worker_updated(&self, id: Option<String>) {
        *self.sent.borrow_mut() = Some((id, self.generation.get()));
    }

    fn apply(
        &self,
        menus: Rc<ConfiguredMenus>,
        emoji: &crate::ui::EmojiPopup,
        quick: &crate::ui::QuickPopup,
    ) {
        let previous = self.applied.replace(Some(menus.clone()));
        menus.apply(previous.as_deref(), emoji, quick);
    }
}

impl App {
    pub(super) fn hide(&self, window: Window) {
        if let Err(error) = self.window(window).hide() {
            log::error!("hide {}: {error}", window.name());
        }
        self.metrics.borrow_mut().end(window.name());
    }

    /// Hide on the next event-loop turn unless the window was shown again.
    pub(super) fn defer_hide(&self, window: Window) {
        let generation = self.popups.generation(window);
        super::post(move |app| {
            if app.popups.generation(window) == generation {
                app.hide(window);
            }
        });
    }

    /// Menus of the active keymap, loaded once per change.
    pub(super) fn menus(&self) -> Rc<ConfiguredMenus> {
        self.popups.menus(self.document().as_deref())
    }

    /// Forget cached menus after the configuration or context changed.
    pub(super) fn invalidate_menus(&self) {
        self.popups.invalidate();
    }

    /// Tell the worker which keymap's menus to show, when that changed.
    pub(super) fn sync_worker_menus(
        &self,
        source: Source,
        start: Instant,
    ) -> Result<(), crate::i18n::Msg> {
        let id = self.document().as_ref().and_then(|document| {
            document
                .popup_keymap(tecloid_core::mapper::runtime::status().running)
                .map(|(id, _)| id)
                .ok()
                .flatten()
        });
        if !self.popups.needs_worker_update(&id) {
            return Ok(());
        }
        let contents = tecloid_core::config::keymap_file::serialize(&self.menus().keymap);
        self.send_worker(&WorkerCommand::PopupContents(contents), source, start, None)?;
        self.popups.worker_updated(id);
        Ok(())
    }

    fn notify_missing_popup_page(&self, popup: Popup, page: u32) {
        let msg = match popup {
            Popup::Emoji => crate::i18n::Msg::EmojiPageMissing(page),
            Popup::Quick => crate::i18n::Msg::QuickPageMissing(page),
        };
        crate::notifications::send(&self.settings, msg);
        let text =
            crate::i18n::missing_popup_page_osd(self.preferences.get().language, popup, page);
        if let Err(error) = tecloid_core::platform::osd::enqueue(text) {
            log::warn!("[osd] {error}");
        }
    }

    pub(super) fn show(
        &self,
        window: Window,
        source: Source,
        start: Instant,
        token: Option<String>,
        page: Option<u32>,
    ) {
        if let Some(popup) = window.popup() {
            if let Some(page) = page
                && !self.menus().has_page(popup, page)
            {
                release_mapper_input();
                self.notify_missing_popup_page(popup, page);
                return;
            }
            // Both are anchored at the bottom centre; the popup wins.
            self.hide_layer_hint();
            if self.supervisor.borrow().enabled {
                let command = page.map_or(WorkerCommand::Show(popup), |page| {
                    WorkerCommand::ShowPage(popup, page)
                });
                self.supervisor
                    .borrow_mut()
                    .request_show(command, source, start, token);
                self.check_worker();
                self.start_worker(true);
                self.flush_worker_show();
                return;
            }
            if self.window(window).is_visible() {
                // The popup already has the focus, so no focus event follows.
                release_mapper_input();
                self.popups
                    .session
                    .borrow_mut()
                    .open(popup, page, true, &self.emoji, &self.quick);
                self.popup_outcome(popup, KeyOutcome::PageChanged);
                return;
            }
            #[cfg(not(target_os = "linux"))]
            {
                // The tray opens interactive UI but never returns input.
                if source == Source::Tray {
                    self.return_input.borrow_mut().discard();
                } else {
                    #[cfg(target_os = "windows")]
                    let settings_window = self
                        .settings
                        .window()
                        .with_winit_window(crate::text_editing::native_window_handle)
                        .flatten();
                    #[cfg(not(target_os = "windows"))]
                    let settings_window = None;
                    self.return_input.borrow_mut().capture(settings_window);
                }
            }
            self.popups.session.borrow_mut().take_pending(popup);
            #[cfg(target_os = "linux")]
            {
                let mut target = self.popups.local_target.borrow_mut();
                let destination = target
                    .take()
                    .filter(|(owner, _)| {
                        *owner == popup.other() && self.window(Window::Popup(*owner)).is_visible()
                    })
                    .map(|(_, destination)| destination)
                    .unwrap_or_else(tecloid_core::mapper::linux::PopupTextTarget::capture);
                *target = Some((popup, destination));
            }
            self.refresh_popup_data();
            self.popups
                .session
                .borrow_mut()
                .open(popup, page, false, &self.emoji, &self.quick);
            if page.is_some() {
                self.filter_quick();
            }
            self.hide(Window::Popup(popup.other()));
        }
        if self.window(window).is_visible() {
            self.hide(window);
        }
        if source != Source::Button {
            self.metrics
                .borrow_mut()
                .begin(window.name(), source.as_str(), start);
        }
        let generation = self.popups.next_generation(window);
        log::info!(
            "show {}, source={}, activation_token={}",
            window.name(),
            source.as_str(),
            token.is_some()
        );
        if let Err(error) = self.window(window).show() {
            log::error!("show {}: {error}", window.name());
            self.metrics.borrow_mut().mark(window.name(), "show_error");
            return;
        }
        self.metrics.borrow_mut().mark(window.name(), "t2_shown");
        match window {
            Window::EMOJI => {
                self.emoji.set_input_error(Default::default());
                self.emoji.invoke_prepare();
            }
            Window::QUICK => {
                self.quick.set_input_error(Default::default());
                self.quick.invoke_prepare();
            }
            Window::Settings => {}
        }
        if let Err(error) = slint::spawn_local(async move {
            let Some(app) = APP.with(|slot| slot.borrow().clone()) else {
                return;
            };
            match app.window(window).winit_window().await {
                Ok(native) => {
                    if !app.window(window).is_visible()
                        || app.popups.generation(window) != generation
                    {
                        return;
                    }
                    #[cfg(target_os = "windows")]
                    if window == Window::Settings
                        && let Some(handle) = crate::text_editing::native_window_handle(&native)
                    {
                        tecloid_core::platform::register_local_text_window(handle);
                    }
                    if window.popup().is_some()
                        && let Err(error) = crate::platform::focus::center_popup(&native)
                    {
                        log::warn!("popup position: {error}");
                    }
                    if let Err(error) = app.focus.borrow_mut().activate(
                        &native,
                        token.as_deref(),
                        window.popup().is_some(),
                    ) {
                        log::warn!("activation: {error}");
                    }
                    if window == Window::Settings {
                        app.fit_settings();
                    }
                }
                Err(error) => log::warn!("native window: {error}"),
            }
        }) {
            log::error!("activation dispatch: {error}");
        }
    }

    fn popup_key(&self, popup: Popup, key: &str) {
        self.metrics.borrow_mut().mark(popup.name(), "t5_first_key");
        let outcome = match popup {
            Popup::Emoji => popup_model::emoji_key(&self.emoji, key),
            Popup::Quick => popup_model::quick_key(&self.quick, key),
        };
        self.popup_outcome(popup, outcome);
    }

    fn popup_outcome(&self, popup: Popup, outcome: KeyOutcome) {
        match outcome {
            KeyOutcome::Dismiss => self.defer_hide(Window::Popup(popup)),
            KeyOutcome::ChooseCell(index) => self.choose(popup, index),
            KeyOutcome::PageChanged => {
                self.filter_quick();
                self.metrics
                    .borrow_mut()
                    .mark(popup.name(), "navigation_handled");
            }
            KeyOutcome::Ignored => {}
        }
    }

    fn choose(&self, popup: Popup, index: i32) {
        let Some(action) = self.menus().action(popup, &self.emoji, &self.quick, index) else {
            return;
        };
        self.choose_action(popup, action);
    }

    fn choose_action(&self, popup: Popup, action: String) {
        #[cfg(not(target_os = "linux"))]
        if let Some(text) = crate::popup_model::typed_text(&action) {
            #[cfg(target_os = "windows")]
            if let Err(error) = self.return_input.borrow().check_target_privileges() {
                log::warn!("[native text] {error}");
                let message = crate::i18n::Msg::TextInputFailed(
                    tecloid_core::events::TextInputFailure::NativeInput(error),
                )
                .to_ui();
                match popup {
                    Popup::Emoji => self.emoji.set_input_error(message),
                    Popup::Quick => self.quick.set_input_error(message),
                }
                return;
            }
            self.defer_hide(Window::Popup(popup));
            self.return_input.borrow_mut().selected(text);
            return;
        }
        self.defer_hide(Window::Popup(popup));
        #[cfg(target_os = "linux")]
        if popup_model::typed_text(&action).is_some()
            && self
                .popups
                .local_target
                .borrow()
                .as_ref()
                .is_some_and(|(owner, target)| *owner == popup && target.can_wait_for_return())
        {
            let chosen = self.popups.session.borrow_mut().choose(popup, action);
            // The compositor has observed the popup. After hiding we can
            // wait for the destination even if winit drops Focused(false).
            super::post(move |app| {
                if app.popups.session.borrow().is_pending_choice(chosen) {
                    app.run_pending_action(popup, false);
                }
            });
            return;
        }
        let chosen = self.popups.session.borrow_mut().choose(popup, action);
        slint::Timer::single_shot(FOCUS_RETURN_TIMEOUT, move || {
            with_app(|app| {
                if app.popups.session.borrow().is_pending_choice(chosen) {
                    app.run_pending_action(popup, false);
                }
            });
        });
    }

    fn run_pending_action(&self, popup: Popup, focus_left: bool) {
        let action = self.popups.session.borrow_mut().take_pending(popup);
        if let Some(PendingAction { action, chosen, .. }) = action {
            #[cfg(target_os = "linux")]
            if let Some(text) = popup_model::typed_text(&action) {
                let target = self
                    .popups
                    .local_target
                    .borrow_mut()
                    .take_if(|(owner, _)| *owner == popup)
                    .map(|(_, target)| target);
                self.submit_popup_text(target, &text, chosen);
                return;
            }
            if focus_left {
                log::info!(
                    "focus left {} {} ms after the choice",
                    popup.name(),
                    chosen.elapsed().as_millis()
                );
            } else {
                self.metrics
                    .borrow_mut()
                    .mark(popup.name(), "focus_return_timeout");
                log::info!(
                    "focus did not leave {}, running the choice anyway",
                    popup.name()
                );
            }
            self.command(
                ShellCommand::Execute(action),
                Source::Button,
                Instant::now(),
                None,
            );
        }
    }

    #[cfg(target_os = "linux")]
    pub(super) fn submit_popup_text(
        &self,
        target: Option<tecloid_core::mapper::linux::PopupTextTarget>,
        text: &str,
        chosen: Instant,
    ) {
        if !tecloid_core::mapper::runtime::status().running {
            self.set_error(crate::i18n::Msg::MapperRequired);
        } else if let Some(target) = target {
            target.submit(text, chosen);
        }
    }

    fn refresh_popup_data(&self) {
        let menus = self.menus();
        self.popups.apply(menus, &self.emoji, &self.quick);
        self.filter_quick();
    }

    pub(super) fn filter_quick(&self) {
        self.menus().fill_quick(&self.quick);
    }
}

/// Let the mapper emit the keys typed after a popup hotkey; it holds them
/// until the popup can receive them.
fn release_mapper_input() {
    if let Err(error) = tecloid_core::mapper::runtime::popup_focused() {
        log::warn!("release held input: {error}");
    }
}

fn observe(app: &Rc<App>, window: Window) {
    #[cfg(target_os = "linux")]
    let x11_popup = window.popup().is_some()
        && tecloid_core::platform::linux::detect().session_type
            == tecloid_core::platform::linux::SessionType::X11;
    #[cfg(not(target_os = "linux"))]
    let x11_popup = false;
    let focused = Cell::new(false);
    let weak = Rc::downgrade(app);
    app.window(window).on_close_requested(move || {
        if let Some(app) = weak.upgrade() {
            app.defer_hide(window);
        }
        slint::CloseRequestResponse::KeepWindowShown
    });
    let weak = Rc::downgrade(app);
    i_slint_core::window::WindowInner::from_pub(app.window(window)).on_scene_rendered(move || {
        if let Some(app) = weak.upgrade() {
            app.metrics
                .borrow_mut()
                .mark(window.name(), "t3_first_frame");
        }
    });
    let weak = Rc::downgrade(app);
    let modifiers =
        std::cell::Cell::new(slint::winit_030::winit::keyboard::ModifiersState::empty());
    app.window(window)
        .on_winit_window_event(move |native, event| {
            // winit keeps delivering events to a hidden Wayland window until its
            // surface is recreated; show and hide it once to release it.
            #[cfg(target_os = "linux")]
            if !native.is_visible()
                && native.with_winit_window(|window| {
                    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
                    window
                        .window_handle()
                        .is_ok_and(|handle| matches!(handle.as_raw(), RawWindowHandle::Wayland(_)))
                }) == Some(true)
            {
                super::post(move |app| {
                    let native = app.window(window);
                    if !native.is_visible()
                        && native.has_winit_window()
                        && let Err(error) = native.show().and_then(|()| native.hide())
                    {
                        log::error!("dispose hidden {} window: {error}", window.name());
                    }
                });
                return EventResult::PreventDefault;
            }
            #[cfg(not(target_os = "linux"))]
            let _ = native;
            let Some(app) = weak.upgrade() else {
                return EventResult::Propagate;
            };
            if let Some(popup) = window.popup()
                && let Some(keyboard) = crate::pages::navigation_input_mode(event)
            {
                match popup {
                    Popup::Emoji => app
                        .emoji
                        .global::<crate::ui::Theme>()
                        .set_keyboard_navigation(keyboard),
                    Popup::Quick => app
                        .quick
                        .global::<crate::ui::Theme>()
                        .set_keyboard_navigation(keyboard),
                }
            }
            if app.window(window).is_visible()
                && modifiers.get().control_key()
                && !modifiers.get().alt_key()
                && !modifiers.get().super_key()
                && let WindowEvent::KeyboardInput {
                    event,
                    is_synthetic: false,
                    ..
                } = event
                && event.state == slint::winit_030::winit::event::ElementState::Pressed
                && event.physical_key
                    == slint::winit_030::winit::keyboard::PhysicalKey::Code(
                        slint::winit_030::winit::keyboard::KeyCode::KeyQ,
                    )
            {
                app.defer_hide(window);
                return EventResult::PreventDefault;
            }
            if window == Window::Settings && app.input.observe(&app.settings, event) {
                return EventResult::PreventDefault;
            }
            if let WindowEvent::ModifiersChanged(next) = event {
                modifiers.set(next.state());
            }
            if let Some(popup) = window.popup()
                && app.window(window).is_visible()
                && let WindowEvent::KeyboardInput {
                    event,
                    is_synthetic,
                    ..
                } = event
                && let slint::winit_030::winit::keyboard::PhysicalKey::Code(code) =
                    event.physical_key
                && !modifiers.get().intersects(
                    slint::winit_030::winit::keyboard::ModifiersState::CONTROL
                        | slint::winit_030::winit::keyboard::ModifiersState::ALT
                        | slint::winit_030::winit::keyboard::ModifiersState::SUPER,
                )
                && let Some(shortcut) =
                    popup_model::shortcut(&format!("{code:?}"), modifiers.get().shift_key())
            {
                if event.state == slint::winit_030::winit::event::ElementState::Pressed
                    && !is_synthetic
                    && !event.repeat
                {
                    app.metrics.borrow_mut().mark(popup.name(), "t5_first_key");
                    let outcome =
                        popup_model::apply_shortcut(popup, shortcut, &app.emoji, &app.quick);
                    app.popup_outcome(popup, outcome);
                }
                return EventResult::PreventDefault;
            }
            if crate::text_editing::dispatch_shortcut(native, event, modifiers.get()) {
                return EventResult::PreventDefault;
            }
            match event {
                WindowEvent::Focused(true) => {
                    focused.set(true);
                    app.metrics.borrow_mut().mark(window.name(), "t4_focused");
                    if window.popup().is_some() {
                        release_mapper_input();
                    }
                }
                WindowEvent::Focused(false) => {
                    let had_focus = focused.replace(false);
                    if let Some(popup) = window.popup()
                        && (!(x11_popup || cfg!(target_os = "windows")) || had_focus)
                    {
                        app.defer_hide(window);
                        app.run_pending_action(popup, true);
                    }
                }
                #[cfg(target_os = "linux")]
                WindowEvent::Occluded(false) if x11_popup && !focused.get() => {
                    // A show request can precede the window manager mapping
                    // the window. Retry once winit reports it visible.
                    let generation = app.popups.generation(window);
                    super::post(move |app| {
                        if app.popups.generation(window) == generation
                            && app.window(window).is_visible()
                        {
                            app.window(window).with_winit_window(|native| {
                                if !native.has_focus()
                                    && let Err(error) =
                                        app.focus.borrow_mut().activate(native, None, true)
                                {
                                    log::warn!("activation: {error}");
                                }
                            });
                        }
                    });
                }
                // Slint keeps the logical size, so a larger scale can push the window off screen.
                WindowEvent::ScaleFactorChanged { .. } if window == Window::Settings => {
                    super::post(|app| app.fit_settings())
                }
                _ => {}
            }
            EventResult::Propagate
        });
}

pub(super) fn bind(app: &Rc<App>) {
    popup_model::bind_navigation(&app.emoji, &app.quick);
    for window in Window::ALL {
        observe(app, window);
    }
    app.emoji.on_key(|key| {
        if !popup_model::handles_key(&key) {
            return false;
        }
        with_app(|app| app.popup_key(Popup::Emoji, &key));
        true
    });
    app.emoji
        .on_choose(|index| with_app(|app| app.choose(Popup::Emoji, index)));
    app.emoji
        .on_dismiss(|| with_app(|app| app.defer_hide(Window::EMOJI)));
    app.quick.on_key(|key| {
        if !popup_model::handles_key(&key) {
            return false;
        }
        with_app(|app| app.popup_key(Popup::Quick, &key));
        true
    });
    app.quick
        .on_choose(|index| with_app(|app| app.choose(Popup::Quick, index)));
    app.quick
        .on_dismiss(|| with_app(|app| app.defer_hide(Window::QUICK)));
}
