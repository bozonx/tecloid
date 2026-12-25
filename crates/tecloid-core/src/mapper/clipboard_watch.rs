//! Lightweight clipboard owner-change observer used to release focus-switching
//! and clipboard-reading actions held behind Copy/Cut as soon as the focused
//! application finishes writing to the clipboard.
//!
//! Never reads clipboard contents: it only counts selection-owner transitions.
//! Uses Wayland `ext-data-control-v1` / `zwlr-data-control-v1` when available,
//! the Tecloid GNOME Shell extension (`ClipboardChanged` signal) on GNOME
//! Wayland, X11 `XFixesSelectSelectionInput` on X11 sessions, and
//! `GetClipboardSequenceNumber` on Windows. When the current session does not
//! expose a selection-change signal, [`ClipboardWatcher::generation`] returns
//! `None` so [`super::output::OutputHold`] uses its shorter fallback settle
//! window.

#[cfg(target_os = "linux")]
mod own_write {
    use std::sync::atomic::{AtomicUsize, Ordering};

    static DEPTH: AtomicUsize = AtomicUsize::new(0);

    /// RAII guard held while Tecloid itself writes or restores the clipboard,
    /// so its own selection transitions are not mistaken for a user Copy/Cut.
    pub(crate) struct OwnClipboardWrite;

    impl Drop for OwnClipboardWrite {
        fn drop(&mut self) {
            DEPTH.fetch_sub(1, Ordering::Release);
        }
    }

    pub(crate) fn begin() -> OwnClipboardWrite {
        DEPTH.fetch_add(1, Ordering::Acquire);
        OwnClipboardWrite
    }

    pub(crate) fn active() -> bool {
        DEPTH.load(Ordering::Acquire) > 0
    }
}

#[cfg(target_os = "linux")]
pub(crate) use own_write::begin as own_clipboard_write;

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
            // Only count non-empty selections after the initial roundtrip and
            // outside Tecloid's own temporary clipboard transactions, so
            // pre-existing contents, clears or self-restores do not falsely
            // signal a completed user copy.
            if self.ready && has_offer && !super::own_write::active() {
                self.generation.fetch_add(1, Ordering::Release);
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

    enum StopHandle {
        EventFd(Arc<EventFd>),
        Dbus(zbus::blocking::Connection),
    }

    pub(crate) struct ClipboardWatcher {
        generation: Arc<AtomicU64>,
        active: Arc<AtomicBool>,
        stop: Option<StopHandle>,
        thread: Option<JoinHandle<()>>,
    }

    impl ClipboardWatcher {
        pub(crate) fn start() -> Self {
            if let Some(watcher) = Self::start_wayland() {
                return watcher;
            }
            let session = crate::platform::linux::detect();
            if session.desktop == crate::platform::linux::Desktop::Gnome
                && session.session_type == crate::platform::linux::SessionType::Wayland
                && let Some(watcher) = Self::start_gnome()
            {
                return watcher;
            }
            if session.session_type == crate::platform::linux::SessionType::X11
                && let Some(watcher) = Self::start_x11()
            {
                return watcher;
            }
            Self::inactive(Arc::new(AtomicU64::new(0)), Arc::new(AtomicBool::new(false)))
        }

        fn start_gnome() -> Option<Self> {
            use crate::platform::gnome;
            if !gnome::supports_clipboard_changed() {
                return None;
            }
            let conn = zbus::blocking::Connection::session().ok()?;
            Self::start_dbus_signal(conn, gnome::SERVICE, gnome::PATH, gnome::INTERFACE)
        }

        pub(super) fn start_dbus_signal(
            conn: zbus::blocking::Connection,
            service: &str,
            path: &str,
            interface: &str,
        ) -> Option<Self> {
            let service = service.to_owned();
            let path = path.to_owned();
            let interface = interface.to_owned();
            let generation = Arc::new(AtomicU64::new(0));
            let active = Arc::new(AtomicBool::new(false));
            let gen_thread = Arc::clone(&generation);
            let active_thread = Arc::clone(&active);
            let stop_conn = conn.clone();
            let (ready_tx, ready_rx) = std::sync::mpsc::sync_channel::<bool>(1);
            let thread = thread::Builder::new()
                .name("tecloid-clip-gnome".into())
                .spawn(move || {
                    let proxy = match zbus::blocking::Proxy::new(
                        &conn,
                        service.as_str(),
                        path.as_str(),
                        interface.as_str(),
                    ) {
                        Ok(proxy) => proxy,
                        Err(_) => {
                            let _ = ready_tx.send(false);
                            return;
                        }
                    };
                    let signals = match proxy.receive_signal("ClipboardChanged") {
                        Ok(signals) => signals,
                        Err(_) => {
                            let _ = ready_tx.send(false);
                            return;
                        }
                    };
                    active_thread.store(true, Ordering::Release);
                    let _ = ready_tx.send(true);
                    for _ in signals {
                        if !super::own_write::active() {
                            gen_thread.fetch_add(1, Ordering::Release);
                        }
                    }
                    active_thread.store(false, Ordering::Release);
                });
            let handle = match thread {
                Ok(handle) => handle,
                Err(error) => {
                    log::debug!("[clipboard-watch] failed to spawn gnome watcher thread: {error}");
                    let _ = stop_conn.close();
                    return None;
                }
            };
            if ready_rx.recv().unwrap_or(false) {
                Some(Self {
                    generation,
                    active,
                    stop: Some(StopHandle::Dbus(stop_conn)),
                    thread: Some(handle),
                })
            } else {
                let _ = stop_conn.close();
                let _ = handle.join();
                None
            }
        }

        fn start_wayland() -> Option<Self> {
            let generation = Arc::new(AtomicU64::new(0));
            let active = Arc::new(AtomicBool::new(false));
            let conn = Connection::connect_to_env().ok()?;
            let (globals, mut queue) = registry_queue_init::<State>(&conn).ok()?;
            let qh = queue.handle();
            let manager = Manager::bind(&globals, &qh)?;
            let seat = globals.bind::<WlSeat, _, _>(&qh, 1..=9, ()).ok()?;
            let stop_fd = EventFd::from_value_and_flags(
                0,
                EfdFlags::EFD_NONBLOCK | EfdFlags::EFD_CLOEXEC,
            )
            .ok()?;

            let device = manager.get_data_device(&seat, &qh);
            let mut state = State {
                generation: Arc::clone(&generation),
                ready: false,
                finished: false,
            };
            if queue.roundtrip(&mut state).is_err() || state.finished {
                return None;
            }
            state.ready = true;
            active.store(true, Ordering::Release);

            let stop_fd = Arc::new(stop_fd);
            let stop_fd_thread = Arc::clone(&stop_fd);
            let active_thread = Arc::clone(&active);
            let thread = thread::Builder::new()
                .name("tecloid-clip-watch".into())
                .spawn(move || {
                    let _keep_alive = (manager, seat, device);
                    run_wayland_loop(conn, queue, &mut state, &stop_fd_thread);
                    active_thread.store(false, Ordering::Release);
                });

            match thread {
                Ok(handle) => Some(Self {
                    generation,
                    active,
                    stop: Some(StopHandle::EventFd(stop_fd)),
                    thread: Some(handle),
                }),
                Err(error) => {
                    log::debug!("[clipboard-watch] failed to spawn wayland watcher thread: {error}");
                    active.store(false, Ordering::Release);
                    None
                }
            }
        }

        fn start_x11() -> Option<Self> {
            use x11rb::connection::Connection as _;
            use x11rb::protocol::xfixes::{self, ConnectionExt as _};
            use x11rb::protocol::xproto::ConnectionExt as _;

            let (conn, screen_num) = x11rb::connect(None).ok()?;
            let root = conn.setup().roots.get(screen_num)?.root;
            let version = conn.xfixes_query_version(5, 0).ok()?.reply().ok()?;
            if version.major_version < 1 {
                return None;
            }
            let clipboard_atom = conn
                .intern_atom(false, b"CLIPBOARD")
                .ok()?
                .reply()
                .ok()?
                .atom;
            conn.xfixes_select_selection_input(
                root,
                clipboard_atom,
                xfixes::SelectionEventMask::SET_SELECTION_OWNER,
            )
            .ok()?
            .check()
            .ok()?;
            let stop_fd = EventFd::from_value_and_flags(
                0,
                EfdFlags::EFD_NONBLOCK | EfdFlags::EFD_CLOEXEC,
            )
            .ok()?;

            let generation = Arc::new(AtomicU64::new(0));
            let active = Arc::new(AtomicBool::new(true));
            let stop_fd = Arc::new(stop_fd);
            let stop_fd_thread = Arc::clone(&stop_fd);
            let gen_thread = Arc::clone(&generation);
            let active_thread = Arc::clone(&active);
            let thread = thread::Builder::new()
                .name("tecloid-clip-x11".into())
                .spawn(move || {
                    run_x11_loop(conn, clipboard_atom, &gen_thread, &stop_fd_thread);
                    active_thread.store(false, Ordering::Release);
                });

            match thread {
                Ok(handle) => Some(Self {
                    generation,
                    active,
                    stop: Some(StopHandle::EventFd(stop_fd)),
                    thread: Some(handle),
                }),
                Err(error) => {
                    log::debug!("[clipboard-watch] failed to spawn x11 watcher thread: {error}");
                    active.store(false, Ordering::Release);
                    None
                }
            }
        }

        fn inactive(generation: Arc<AtomicU64>, active: Arc<AtomicBool>) -> Self {
            Self {
                generation,
                active,
                stop: None,
                thread: None,
            }
        }

        pub(crate) fn generation(&self) -> Option<u64> {
            self.active
                .load(Ordering::Acquire)
                .then(|| self.generation.load(Ordering::Acquire))
        }
    }

    impl Drop for ClipboardWatcher {
        fn drop(&mut self) {
            match self.stop.take() {
                Some(StopHandle::EventFd(stop_fd)) => {
                    let _ = stop_fd.write(1);
                }
                Some(StopHandle::Dbus(conn)) => {
                    let _ = conn.close();
                }
                None => {}
            }
            if let Some(thread) = self.thread.take() {
                let _ = thread.join();
            }
        }
    }

    fn run_wayland_loop(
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

    fn run_x11_loop(
        conn: x11rb::rust_connection::RustConnection,
        clipboard_atom: u32,
        generation: &AtomicU64,
        stop_fd: &EventFd,
    ) {
        use x11rb::connection::Connection as _;
        use x11rb::protocol::Event;
        use x11rb::protocol::xfixes::SelectionEvent;

        loop {
            while let Ok(Some(event)) = conn.poll_for_event() {
                if let Event::XfixesSelectionNotify(ev) = event
                    && ev.selection == clipboard_atom
                    && ev.subtype == SelectionEvent::SET_SELECTION_OWNER
                    && ev.owner != 0
                    && !super::own_write::active()
                {
                    generation.fetch_add(1, Ordering::Release);
                }
            }
            let mut fds = [
                PollFd::new(conn.stream().as_fd(), PollFlags::POLLIN),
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
                        .is_some_and(|r| r.intersects(PollFlags::POLLHUP | PollFlags::POLLERR))
                    {
                        break;
                    }
                    if fds[0]
                        .revents()
                        .is_some_and(|r| r.contains(PollFlags::POLLIN))
                    {
                        match conn.wait_for_event() {
                            Ok(Event::XfixesSelectionNotify(ev))
                                if ev.selection == clipboard_atom
                                    && ev.subtype == SelectionEvent::SET_SELECTION_OWNER
                                    && ev.owner != 0
                                    && !super::own_write::active() =>
                            {
                                generation.fetch_add(1, Ordering::Release);
                            }
                            Ok(_) => {}
                            Err(_) => break,
                        }
                    }
                }
                Err(nix::errno::Errno::EINTR) => continue,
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
            let seq = unsafe { GetClipboardSequenceNumber() };
            (seq != 0).then(|| u64::from(seq))
        }
    }
}

pub(crate) use platform::ClipboardWatcher;

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(target_os = "linux")]
    #[test]
    fn own_clipboard_write_nesting_tracks_active_depth() {
        assert!(!own_write::active());
        {
            let _outer = own_clipboard_write();
            assert!(own_write::active());
            {
                let _inner = own_clipboard_write();
                assert!(own_write::active());
            }
            assert!(own_write::active());
        }
        assert!(!own_write::active());
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn dbus_signal_watcher_increments_generation_skips_own_writes_and_stops_on_drop() {
        use std::io::{BufRead, BufReader};
        use std::process::{Command, Stdio};
        use std::time::{Duration, Instant};

        struct Bus(std::process::Child);
        impl Drop for Bus {
            fn drop(&mut self) {
                let _ = self.0.kill();
                let _ = self.0.wait();
            }
        }
        struct MockBridge;
        #[zbus::interface(name = "dev.bozonx.Tecloid.Gnome")]
        impl MockBridge {
            #[zbus(signal)]
            async fn clipboard_changed(emitter: &zbus::object_server::SignalEmitter<'_>) -> zbus::Result<()>;
        }

        let mut daemon = Bus(Command::new("dbus-daemon")
            .args(["--session", "--nofork", "--print-address=1"])
            .stdout(Stdio::piped())
            .spawn()
            .expect("private test bus"));
        let mut address = String::new();
        BufReader::new(daemon.0.stdout.take().unwrap())
            .read_line(&mut address)
            .unwrap();
        let addr = address.trim();

        let service = "dev.bozonx.Tecloid.TestGnome";
        let path = "/dev/bozonx/Tecloid/Gnome";
        let interface = "dev.bozonx.Tecloid.Gnome";
        let server = zbus::blocking::connection::Builder::address(addr)
            .unwrap()
            .name(service)
            .unwrap()
            .serve_at(path, MockBridge)
            .unwrap()
            .build()
            .unwrap();
        let client = zbus::blocking::connection::Builder::address(addr)
            .unwrap()
            .build()
            .unwrap();

        let watcher = ClipboardWatcher::start_dbus_signal(client, service, path, interface)
            .expect("dbus clipboard watcher should start");
        assert_eq!(watcher.generation(), Some(0));

        let emit = || {
            let iface = server
                .object_server()
                .interface::<_, MockBridge>(path)
                .unwrap();
            zbus::block_on(MockBridge::clipboard_changed(iface.signal_emitter())).unwrap();
        };

        // External clipboard change advances generation.
        emit();
        let deadline = Instant::now() + Duration::from_secs(2);
        while watcher.generation() != Some(1) {
            assert!(Instant::now() < deadline, "timed out waiting for ClipboardChanged");
            std::thread::sleep(Duration::from_millis(5));
        }

        // Tecloid's own clipboard write is ignored.
        {
            let _guard = own_clipboard_write();
            emit();
            std::thread::sleep(Duration::from_millis(40));
            assert_eq!(watcher.generation(), Some(1));
        }

        // Next external change advances generation to 2.
        emit();
        let deadline = Instant::now() + Duration::from_secs(2);
        while watcher.generation() != Some(2) {
            assert!(Instant::now() < deadline, "timed out waiting for second ClipboardChanged");
            std::thread::sleep(Duration::from_millis(5));
        }

        // Dropping the watcher closes the connection and joins the thread cleanly.
        drop(watcher);
    }
}
