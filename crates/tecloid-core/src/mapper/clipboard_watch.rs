//! Lightweight clipboard owner-change observer used to release focus-switching
//! actions held behind Copy/Cut as soon as the focused application finishes
//! writing to the clipboard.
//!
//! Never reads clipboard contents: it only counts selection-owner transitions.
//! When the current session does not expose a selection-change signal (for
//! example, X11 without XFixes or GNOME Wayland without data-control),
//! [`ClipboardWatcher::generation`] returns `None` so [`super::output::OutputHold`]
//! uses its shorter fallback settle window.

#[cfg(target_os = "linux")]
mod platform {
    use std::os::fd::AsFd;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
    use std::thread::{self, JoinHandle};

    use nix::poll::{PollFd, PollFlags, PollTimeout, poll};
    use nix::sys::eventfd::{EfdFlags, EventFd};
    use wayland_client::globals::{GlobalList, GlobalListContents, registry_queue_init};
    use wayland_client::protocol::{wl_registry::WlRegistry, wl_seat::WlSeat};
    use wayland_client::{Connection, Dispatch, Proxy, QueueHandle, event_created_child};
    use wayland_protocols::ext::data_control::v1::client::{
        ext_data_control_device_v1::{self, ExtDataControlDeviceV1},
        ext_data_control_manager_v1::ExtDataControlManagerV1,
        ext_data_control_offer_v1::{self, ExtDataControlOfferV1},
    };
    use wayland_protocols_wlr::data_control::v1::client::{
        zwlr_data_control_device_v1::{self, ZwlrDataControlDeviceV1},
        zwlr_data_control_manager_v1::ZwlrDataControlManagerV1,
        zwlr_data_control_offer_v1::{self, ZwlrDataControlOfferV1},
    };

    enum Manager {
        Ext(ExtDataControlManagerV1),
        Wlr(ZwlrDataControlManagerV1),
    }

    enum Device {
        Ext(ExtDataControlDeviceV1),
        Wlr(ZwlrDataControlDeviceV1),
    }

    impl Manager {
        fn bind(globals: &GlobalList, qh: &QueueHandle<State>) -> Option<Self> {
            globals
                .bind(qh, 1..=1, ())
                .map(Self::Ext)
                .or_else(|_| globals.bind(qh, 1..=2, ()).map(Self::Wlr))
                .ok()
        }

        fn get_data_device(&self, seat: &WlSeat, qh: &QueueHandle<State>) -> Device {
            match self {
                Self::Ext(manager) => Device::Ext(manager.get_data_device(seat, qh, ())),
                Self::Wlr(manager) => Device::Wlr(manager.get_data_device(seat, qh, ())),
            }
        }
    }

    impl Drop for Device {
        fn drop(&mut self) {
            match self {
                Self::Ext(device) => device.destroy(),
                Self::Wlr(device) => device.destroy(),
            }
        }
    }

    struct State {
        generation: Arc<AtomicU64>,
        ready: bool,
        finished: bool,
    }

    impl State {
        fn on_selection(&mut self, has_offer: bool) {
            // Only count non-empty selections after the initial roundtrip so
            // pre-existing clipboard contents or transient clears do not
            // falsely signal a completed copy.
            if self.ready && has_offer {
                self.generation.fetch_add(1, Ordering::Relaxed);
            }
        }
    }

    impl Dispatch<WlRegistry, GlobalListContents> for State {
        fn event(
            _: &mut Self,
            _: &WlRegistry,
            _: <WlRegistry as Proxy>::Event,
            _: &GlobalListContents,
            _: &Connection,
            _: &QueueHandle<Self>,
        ) {
        }
    }

    wayland_client::delegate_noop!(State: ignore WlSeat);
    wayland_client::delegate_noop!(State: ignore ExtDataControlManagerV1);
    wayland_client::delegate_noop!(State: ignore ZwlrDataControlManagerV1);

    macro_rules! dispatch_watch {
        ($device:ty, $device_mod:ident, $offer:ty, $offer_mod:ident) => {
            impl Dispatch<$device, ()> for State {
                fn event(
                    state: &mut Self,
                    _: &$device,
                    event: $device_mod::Event,
                    _: &(),
                    _: &Connection,
                    _: &QueueHandle<Self>,
                ) {
                    match event {
                        $device_mod::Event::Selection { id } => {
                            let has_offer = id.is_some();
                            if let Some(offer) = id {
                                offer.destroy();
                            }
                            state.on_selection(has_offer);
                        }
                        $device_mod::Event::PrimarySelection { id: Some(offer) } => {
                            offer.destroy();
                        }
                        $device_mod::Event::Finished => state.finished = true,
                        _ => {}
                    }
                }
                event_created_child!(State, $device, [$device_mod::EVT_DATA_OFFER_OPCODE => ($offer, ())]);
            }
            impl Dispatch<$offer, ()> for State {
                fn event(
                    _: &mut Self,
                    _: &$offer,
                    _: $offer_mod::Event,
                    _: &(),
                    _: &Connection,
                    _: &QueueHandle<Self>,
                ) {
                }
            }
        };
    }

    dispatch_watch!(
        ExtDataControlDeviceV1,
        ext_data_control_device_v1,
        ExtDataControlOfferV1,
        ext_data_control_offer_v1
    );
    dispatch_watch!(
        ZwlrDataControlDeviceV1,
        zwlr_data_control_device_v1,
        ZwlrDataControlOfferV1,
        zwlr_data_control_offer_v1
    );

    pub(crate) struct ClipboardWatcher {
        generation: Arc<AtomicU64>,
        active: Arc<AtomicBool>,
        stop_fd: Option<Arc<EventFd>>,
        thread: Option<JoinHandle<()>>,
    }

    impl ClipboardWatcher {
        pub(crate) fn start() -> Self {
            let generation = Arc::new(AtomicU64::new(0));
            let active = Arc::new(AtomicBool::new(false));
            let Some(conn) = Connection::connect_to_env().ok() else {
                return Self::inactive(generation, active);
            };
            let Ok((globals, mut queue)) = registry_queue_init::<State>(&conn) else {
                return Self::inactive(generation, active);
            };
            let qh = queue.handle();
            let Some(manager) = Manager::bind(&globals, &qh) else {
                return Self::inactive(generation, active);
            };
            let Ok(seat) = globals.bind::<WlSeat, _, _>(&qh, 1..=9, ()) else {
                return Self::inactive(generation, active);
            };
            let Ok(stop_fd) = EventFd::from_value_and_flags(
                0,
                EfdFlags::EFD_NONBLOCK | EfdFlags::EFD_CLOEXEC,
            ) else {
                return Self::inactive(generation, active);
            };

            let device = manager.get_data_device(&seat, &qh);
            let mut state = State {
                generation: Arc::clone(&generation),
                ready: false,
                finished: false,
            };
            if queue.roundtrip(&mut state).is_err() || state.finished {
                return Self::inactive(generation, active);
            }
            state.ready = true;
            active.store(true, Ordering::Relaxed);

            let stop_fd = Arc::new(stop_fd);
            let stop_fd_thread = Arc::clone(&stop_fd);
            let active_thread = Arc::clone(&active);
            let thread = thread::Builder::new()
                .name("tecloid-clip-watch".into())
                .spawn(move || {
                    let _keep_alive = (manager, seat, device);
                    run_loop(conn, queue, &mut state, &stop_fd_thread);
                    active_thread.store(false, Ordering::Relaxed);
                });

            match thread {
                Ok(handle) => Self {
                    generation,
                    active,
                    stop_fd: Some(stop_fd),
                    thread: Some(handle),
                },
                Err(error) => {
                    log::debug!("[clipboard-watch] failed to spawn watcher thread: {error}");
                    active.store(false, Ordering::Relaxed);
                    Self::inactive(generation, active)
                }
            }
        }

        fn inactive(generation: Arc<AtomicU64>, active: Arc<AtomicBool>) -> Self {
            Self {
                generation,
                active,
                stop_fd: None,
                thread: None,
            }
        }

        pub(crate) fn generation(&self) -> Option<u64> {
            self.active
                .load(Ordering::Relaxed)
                .then(|| self.generation.load(Ordering::Relaxed))
        }
    }

    impl Drop for ClipboardWatcher {
        fn drop(&mut self) {
            if let Some(stop_fd) = &self.stop_fd {
                let _ = stop_fd.write(1);
            }
            if let Some(thread) = self.thread.take() {
                let _ = thread.join();
            }
        }
    }

    fn run_loop(
        conn: Connection,
        mut queue: wayland_client::EventQueue<State>,
        state: &mut State,
        stop_fd: &EventFd,
    ) {
        while !state.finished {
            if queue.dispatch_pending(state).is_err() || state.finished {
                break;
            }
            if conn.flush().is_err() {
                break;
            }
            let Some(guard) = queue.prepare_read() else {
                continue;
            };
            let wl_fd = guard.connection_fd();
            let mut fds = [
                PollFd::new(wl_fd.as_fd(), PollFlags::POLLIN),
                PollFd::new(stop_fd.as_fd(), PollFlags::POLLIN),
            ];
            match poll(&mut fds, PollTimeout::NONE) {
                Ok(_) => {
                    if fds[1]
                        .revents()
                        .is_some_and(|r| r.contains(PollFlags::POLLIN))
                    {
                        break;
                    }
                    if fds[0]
                        .revents()
                        .is_some_and(|r| r.intersects(PollFlags::POLLIN | PollFlags::POLLHUP | PollFlags::POLLERR))
                    {
                        if guard.read().is_err() {
                            break;
                        }
                    } else {
                        drop(guard);
                    }
                }
                Err(nix::errno::Errno::EINTR) => drop(guard),
                Err(_) => break,
            }
        }
    }
}

#[cfg(target_os = "windows")]
mod platform {
    use windows::Win32::System::DataExchange::GetClipboardSequenceNumber;

    pub(crate) struct ClipboardWatcher;

    impl ClipboardWatcher {
        pub(crate) fn start() -> Self {
            Self
        }

        pub(crate) fn generation(&self) -> Option<u64> {
            Some(u64::from(unsafe { GetClipboardSequenceNumber() }))
        }
    }
}

pub(crate) use platform::ClipboardWatcher;
