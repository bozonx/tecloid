//! Render the current held-layer hint and keep its backend in sync.

use super::App;
use crate::{
    command::{Source, WorkerCommand},
    layer_hint_model::LayerHint as Hint,
};
use std::{
    cell::RefCell,
    time::{Duration, Instant},
};
use tecloid_core::mapper::{layer_hint::LayerHintState, layer_state};

const RETRY_DELAY: Duration = Duration::from_millis(100);

#[derive(Default)]
pub(super) struct LayerHint {
    enabled: std::cell::Cell<bool>,
    state: RefCell<LayerHintState>,
    /// Last desired state accepted by the backend’s ordered sender.
    sent: RefCell<Option<Option<Hint>>>,
    #[cfg(target_os = "linux")]
    gnome_sent: RefCell<Option<String>>,
    timer: slint::Timer,
}

pub(super) fn uses_gnome_hint() -> bool {
    #[cfg(target_os = "linux")]
    return tecloid_core::platform::gnome::uses_shell_hints();
    #[cfg(not(target_os = "linux"))]
    false
}

impl LayerHint {
    /// A failed enqueue leaves the previous state intact, so the next attempt
    /// submits the latest desired state rather than replaying a stale command.
    fn submit(
        &self,
        hint: Option<Hint>,
        send: impl FnOnce(WorkerCommand) -> Result<(), crate::i18n::Msg>,
    ) -> Result<(), crate::i18n::Msg> {
        if self.sent.borrow().as_ref() == Some(&hint) {
            return Ok(());
        }
        send(WorkerCommand::LayerHint(hint.clone()))?;
        *self.sent.borrow_mut() = Some(hint);
        Ok(())
    }
}

impl App {
    /// Reconcile settings, current hold and content without extending a pending delay.
    pub(super) fn sync_layer_hint_setting(&self) {
        let enabled = self.document().is_some_and(|document| {
            let config = document.read();
            config.settings().in_development && config.settings().layer_hint
        });
        let worker_enabled = enabled && !uses_gnome_hint() && self.window_hint.is_none();
        let changed = self.supervisor.borrow().hint != worker_enabled;
        self.supervisor.borrow_mut().hint = worker_enabled;
        self.layer_hint.enabled.set(enabled);
        if changed && worker_enabled {
            self.start_worker(true);
        }
        self.sync_held_layer();
        if !enabled {
            self.supervisor.borrow_mut().stop_unwanted();
        }
    }

    /// Events are wakeups only: stale queued events cannot revive an old hold.
    pub(super) fn sync_held_layer(&self) {
        let now = Instant::now();
        let held = layer_state::current();
        let enabled = self.layer_hint.enabled.get();
        let new_hold =
            held.layer.is_some() && self.layer_hint.state.borrow().hold_id() != held.hold_id;
        self.layer_hint
            .state
            .borrow_mut()
            .observe(held, enabled, now);
        if enabled && new_hold && !uses_gnome_hint() && self.window_hint.is_none() {
            self.start_worker(true);
        }
        self.update_layer_hint();
    }

    fn update_layer_hint(&self) {
        #[cfg(target_os = "windows")]
        if self.window(crate::command::Window::EMOJI).is_visible()
            || self.window(crate::command::Window::QUICK).is_visible()
        {
            // A winit overlay can activate when shown again on Win32.
            self.layer_hint.state.borrow_mut().dismiss();
        }
        self.layer_hint.timer.stop();
        let now = Instant::now();
        let target = self
            .layer_hint
            .state
            .borrow()
            .target(now)
            .map(str::to_owned);
        let hint = target.and_then(|id| {
            let hold_id = self.layer_hint.state.borrow().hold_id();
            if !layer_state::current().allows_hint(&id, hold_id) {
                return None;
            }
            let document = self.document()?;
            // A failed context switch keeps the old mapper running. Never describe
            // the newly selected keymap as though it had been applied.
            let config = document.read();
            let selected = config
                .active_keymap_id(&tecloid_core::config::auto_switch::AutoSwitchContext::current())
                .map_err(|error| log::warn!("layer hint keymap: {error}"))
                .ok()?;
            if document.applied_keymap_id()? != selected {
                return None;
            }
            let keymap = self.menus();
            let hint = crate::layer_key_model::hint(&self.settings, &config, &keymap.keymap, &id)?;
            // Caption construction can race with release, usage or re-press.
            layer_state::current()
                .allows_hint(&id, hold_id)
                .then_some(hint)
        });
        #[cfg(any(target_os = "linux", target_os = "windows"))]
        if let Some(popup) = &self.window_hint {
            #[cfg(target_os = "linux")]
            let result = show_x11_hint(popup, hint.as_ref());
            #[cfg(target_os = "windows")]
            let result = super::windows_overlay::show_layer_hint(popup, hint.as_ref());
            if let Err(error) = &result {
                log::warn!("layer hint: {error}");
            }
            self.schedule_layer_hint(now, result.is_err());
            return;
        }
        #[cfg(target_os = "linux")]
        if uses_gnome_hint() {
            let mut sent = self.layer_hint.gnome_sent.borrow_mut();
            let retry = if hint.is_some() || sent.is_some() {
                let payload = self.gnome_layer_payload(hint.as_ref());
                if sent.as_ref() == Some(&payload) {
                    false
                } else {
                    match tecloid_core::platform::gnome::enqueue_layer_hint(payload.clone()) {
                        Ok(()) => {
                            *sent = Some(payload);
                            false
                        }
                        Err(error) => {
                            log::warn!("layer hint: {error}");
                            true
                        }
                    }
                }
            } else {
                false
            };
            self.schedule_layer_hint(now, retry);
            return;
        }
        let running = self.supervisor.borrow().running();
        let retry = running
            && self
                .layer_hint
                .submit(hint, |command| {
                    self.send_worker(&command, Source::Mapper, now, None)
                })
                .map_err(|error| log::warn!("layer hint: {error:?}"))
                .is_err();
        self.schedule_layer_hint(now, retry);
    }

    #[cfg(target_os = "linux")]
    fn gnome_layer_payload(&self, hint: Option<&Hint>) -> String {
        use slint::ComponentHandle;

        let Some(hint) = hint else {
            return "null".into();
        };
        let theme = self.settings.global::<crate::ui::Theme>();
        let rgb = |color: slint::Color| {
            format!(
                "#{:02x}{:02x}{:02x}",
                color.red(),
                color.green(),
                color.blue()
            )
        };
        serde_json::json!({
            "name": hint.name,
            "left": hint.left,
            "right": hint.right,
            "palette": {
                "surface": rgb(theme.get_surface()),
                "card": rgb(theme.get_card()),
                "text": rgb(theme.get_text()),
                "accent": rgb(theme.get_accent()),
                "border": rgb(theme.get_border()),
                "divider": rgb(theme.get_divider()),
            },
        })
        .to_string()
    }

    pub(super) fn refresh_gnome_layer_hint(&self) {
        if uses_gnome_hint() && self.layer_hint.enabled.get() {
            self.sync_held_layer();
        }
    }

    fn schedule_layer_hint(&self, now: Instant, retry: bool) {
        let remaining = self.layer_hint.state.borrow().remaining(now);
        let delay = match (remaining, retry) {
            (Some(delay), true) => Some(delay.min(RETRY_DELAY)),
            (delay, false) => delay,
            (None, true) => Some(RETRY_DELAY),
        };
        if let Some(delay) = delay {
            self.layer_hint
                .timer
                .start(slint::TimerMode::SingleShot, delay, || {
                    super::with_app(|app| app.sync_held_layer())
                });
        }
    }

    /// A new worker starts hidden and must receive the latest desired state.
    pub(super) fn resend_layer_hint(&self) {
        if !uses_gnome_hint() {
            self.layer_hint.sent.borrow_mut().take();
        }
        self.sync_held_layer();
    }

    pub(super) fn hide_layer_hint(&self) {
        self.layer_hint.state.borrow_mut().dismiss();
        self.update_layer_hint();
    }
}

#[cfg(target_os = "linux")]
fn show_x11_hint(popup: &crate::ui::LayerHintPopup, hint: Option<&Hint>) -> Result<(), String> {
    use slint::{ComponentHandle, LogicalSize, PhysicalPosition, winit_030::WinitWindowAccessor};
    use tecloid_core::platform::x11;

    let Some(hint) = hint else {
        popup.set_presented(false);
        if popup.window().is_visible() {
            popup.hide().map_err(|error| error.to_string())?;
        }
        return Ok(());
    };
    popup.set_name(hint.name.as_str().into());
    popup.set_left_cells(hint.left_cells());
    popup.set_right_cells(hint.right_cells());
    if !popup.window().is_visible() {
        popup.show().map_err(|error| error.to_string())?;
    }
    if !popup.get_presented() {
        let pointer = x11::Display::open()
            .and_then(|display| display.pointer_position())
            .ok();
        let positioned = popup.window().with_winit_window(|native| {
            native
                .set_cursor_hittest(false)
                .map_err(|error| error.to_string())?;
            let monitor = pointer
                .and_then(|(x, y)| {
                    native.available_monitors().find(|monitor| {
                        let origin = monitor.position();
                        let size = monitor.size();
                        (0..i64::from(size.width)).contains(&(i64::from(x) - i64::from(origin.x)))
                            && (0..i64::from(size.height))
                                .contains(&(i64::from(y) - i64::from(origin.y)))
                    })
                })
                .or_else(|| native.primary_monitor())
                .ok_or_else(|| "no monitor for the layer hint".to_owned())?;
            let screen = monitor.size();
            let origin = monitor.position();
            let scale = popup.window().scale_factor();
            let size = LogicalSize::new(1290., 480.).to_physical(scale);
            let margin = (24. * scale).round() as u32;
            let width = size.width.min(screen.width);
            let height = size.height.min(screen.height.saturating_sub(margin));
            popup
                .window()
                .set_size(slint::PhysicalSize::new(width, height));
            popup.window().set_position(PhysicalPosition::new(
                origin.x + ((screen.width - width) / 2) as i32,
                origin.y + screen.height.saturating_sub(height + margin) as i32,
            ));
            Ok::<_, String>(())
        });
        positioned.ok_or_else(|| "layer hint window is not ready".to_owned())??;
        popup.set_presented(true);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hint(name: &str) -> Option<Hint> {
        Some(Hint {
            name: name.into(),
            left: vec![],
            right: vec![],
        })
    }

    #[test]
    fn failed_enqueue_retries_latest_content_and_release_instead_of_stale_show() {
        let delivery = LayerHint::default();
        assert!(
            delivery
                .submit(hint("Old"), |_| Err(crate::i18n::Msg::WorkerRestarting))
                .is_err()
        );
        let mut commands = vec![];
        delivery
            .submit(None, |command| {
                commands.push(command);
                Ok(())
            })
            .unwrap();
        assert!(matches!(
            commands.as_slice(),
            [WorkerCommand::LayerHint(None)]
        ));
        delivery.submit(hint("Old"), |_| Ok(())).unwrap();
        assert!(
            delivery
                .submit(hint("New"), |_| Err(crate::i18n::Msg::WorkerRestarting))
                .is_err()
        );
        delivery
            .submit(hint("Newest"), |command| {
                commands.push(command);
                Ok(())
            })
            .unwrap();
        assert!(
            matches!(commands.last(), Some(WorkerCommand::LayerHint(Some(hint))) if hint.name == "Newest")
        );
        delivery
            .submit(hint("Newest"), |_| panic!("unchanged content"))
            .unwrap();
    }

    #[test]
    fn failed_hide_is_retried_and_new_worker_receives_the_current_state() {
        let delivery = LayerHint::default();
        delivery.submit(hint("Nav"), |_| Ok(())).unwrap();
        assert!(
            delivery
                .submit(None, |_| Err(crate::i18n::Msg::WorkerRestarting))
                .is_err()
        );
        delivery.submit(None, |_| Ok(())).unwrap();
        delivery.sent.borrow_mut().take();
        let mut sent = false;
        delivery
            .submit(None, |command| {
                assert!(matches!(command, WorkerCommand::LayerHint(None)));
                sent = true;
                Ok(())
            })
            .unwrap();
        assert!(sent);
    }
}
