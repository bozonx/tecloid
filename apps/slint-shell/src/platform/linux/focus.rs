//! Window activation through Wayland tokens and X11 keyboard focus.

use raw_window_handle::{HasDisplayHandle, HasWindowHandle, RawDisplayHandle, RawWindowHandle};
use slint::winit_030::winit;
use wayland_client::{
    Connection, Dispatch, EventQueue, Proxy, QueueHandle,
    globals::{GlobalListContents, registry_queue_init},
    protocol::{wl_registry, wl_surface::WlSurface},
};
use wayland_protocols::xdg::activation::v1::client::xdg_activation_v1::XdgActivationV1;

struct State;

impl Dispatch<wl_registry::WlRegistry, GlobalListContents> for State {
    fn event(
        _: &mut Self,
        _: &wl_registry::WlRegistry,
        _: wl_registry::Event,
        _: &GlobalListContents,
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
    }
}

impl Dispatch<XdgActivationV1, ()> for State {
    fn event(
        _: &mut Self,
        _: &XdgActivationV1,
        _: wayland_protocols::xdg::activation::v1::client::xdg_activation_v1::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
    }
}

pub fn center_popup(window: &winit::window::Window) -> Result<(), String> {
    use tecloid_core::platform::{linux, x11};

    if linux::detect().session_type != linux::SessionType::X11 {
        return Ok(());
    }
    let pointer = x11::Display::open()
        .and_then(|display| display.pointer_position())
        .ok();
    let monitor = pointer
        .and_then(|(x, y)| {
            window.available_monitors().find(|monitor| {
                let origin = monitor.position();
                let size = monitor.size();
                (0..i64::from(size.width)).contains(&(i64::from(x) - i64::from(origin.x)))
                    && (0..i64::from(size.height)).contains(&(i64::from(y) - i64::from(origin.y)))
            })
        })
        .or_else(|| window.primary_monitor())
        .or_else(|| window.current_monitor())
        .ok_or("no monitor for the popup")?;
    let origin = monitor.position();
    let screen = monitor.size();
    let popup = window.outer_size();
    window.set_outer_position(winit::dpi::PhysicalPosition::new(
        origin.x + (screen.width.saturating_sub(popup.width) / 2) as i32,
        origin.y + (screen.height.saturating_sub(popup.height) / 2) as i32,
    ));
    Ok(())
}

pub fn reveal_tray_settings(window: &winit::window::Window) -> Result<bool, String> {
    use tecloid_core::platform::{linux, x11};

    let handle = window.window_handle().map_err(|error| error.to_string())?;
    match handle.as_raw() {
        RawWindowHandle::Wayland(_) => linux::reveal_tray_settings(&window.title()),
        RawWindowHandle::Xlib(handle) => x11::Display::open()?.reveal_on_current_desktop(
            handle
                .window
                .try_into()
                .map_err(|_| "invalid X11 window ID")?,
        ),
        RawWindowHandle::Xcb(handle) => {
            x11::Display::open()?.reveal_on_current_desktop(handle.window.get())
        }
        _ => Ok(false),
    }
}

#[derive(Default)]
pub struct Activation {
    wayland: Option<(Connection, EventQueue<State>, XdgActivationV1)>,
}

impl Activation {
    pub fn activate(
        &mut self,
        window: &winit::window::Window,
        token: Option<&str>,
        popup: bool,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let surface = match window.window_handle()?.as_raw() {
            RawWindowHandle::Wayland(surface) => surface,
            // Muffin rejects requests without a user timestamp. Mapper
            // shortcuts originate in evdev, outside the X11 event stream.
            RawWindowHandle::Xlib(handle) if popup => {
                tecloid_core::platform::x11::Display::open()?
                    .focus_popup(handle.window.try_into()?)?;
                return Ok(());
            }
            RawWindowHandle::Xcb(handle) if popup => {
                tecloid_core::platform::x11::Display::open()?.focus_popup(handle.window.get())?;
                return Ok(());
            }
            _ => {
                window.focus_window();
                return Ok(());
            }
        };
        let Some(token) = token else {
            if matches!(
                tecloid_core::platform::linux::detect().desktop,
                tecloid_core::platform::linux::Desktop::Gnome
            ) {
                tecloid_core::platform::gnome::request_window_activation(window.title())?;
            }
            return Ok(());
        };
        let RawDisplayHandle::Wayland(display) = window.display_handle()?.as_raw() else {
            return Err("Wayland surface without Wayland display".into());
        };
        let wayland = match self.wayland.take() {
            Some(wayland) => wayland,
            None => {
                let backend = unsafe {
                    wayland_backend::client::Backend::from_foreign_display(
                        display.display.as_ptr().cast(),
                    )
                };
                let connection = Connection::from_backend(backend);
                let (globals, queue) = registry_queue_init::<State>(&connection)?;
                let activation =
                    globals.bind::<XdgActivationV1, _, _>(&queue.handle(), 1..=1, ())?;
                (connection, queue, activation)
            }
        };
        let (connection, queue, activation) = self.wayland.insert(wayland);
        queue.dispatch_pending(&mut State)?;
        let id = unsafe {
            wayland_backend::client::ObjectId::from_ptr(
                WlSurface::interface(),
                surface.surface.as_ptr().cast(),
            )?
        };
        let surface = WlSurface::from_id(connection, id)?;
        activation.activate(token.to_owned(), &surface);
        connection.flush()?;
        log::info!("xdg_activation_v1.activate sent");
        Ok(())
    }
}
