//! Headless end-to-end mapper tests: a synthetic uinput keyboard feeds the real
//! evdev → engine → uinput path and the mapper's virtual keyboard is read back.
//!
//! They need `/dev/uinput` and readable `/dev/input/event*`, so they are ignored
//! by default. Stop any running mapper for this account before running
//! `cargo test -p tecloid-core --test mapper_e2e -- --ignored`.
//! Both devices are grabbed, so no test keystroke reaches the desktop session.
#![cfg(target_os = "linux")]

use evdev::{
    AttributeSet, Device, EventType, InputEvent, KeyCode, KeyEvent, uinput::VirtualDevice,
};
use serde_json::json;
use std::{
    sync::{Mutex, MutexGuard},
    thread,
    time::{Duration, Instant, SystemTime},
};
use tecloid_core::mapper::runtime;

const MAPPER_DEVICE_NAME: &str = "Tecloid Virtual Keyboard";

/// The mapper runtime is process-global: scenarios run one at a time.
static SERIAL: Mutex<()> = Mutex::new(());

fn serial() -> MutexGuard<'static, ()> {
    SERIAL.lock().unwrap_or_else(|e| e.into_inner())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Key {
    code: KeyCode,
    down: bool,
    time: SystemTime,
}

fn down(code: KeyCode) -> (KeyCode, bool) {
    (code, true)
}

fn up(code: KeyCode) -> (KeyCode, bool) {
    (code, false)
}

fn wait_until<T>(what: &str, timeout: Duration, mut probe: impl FnMut() -> Option<T>) -> T {
    let deadline = Instant::now() + timeout;
    loop {
        if let Some(value) = probe() {
            return value;
        }
        assert!(Instant::now() < deadline, "timed out waiting for {what}");
        thread::sleep(Duration::from_millis(10));
    }
}

fn drain_pointer(device: &mut Device, collected: &mut Vec<InputEvent>) {
    match device.fetch_events() {
        Ok(events) => collected.extend(events.filter(|event| {
            matches!(
                event.event_type(),
                EventType::KEY | EventType::RELATIVE | EventType::ABSOLUTE
            )
        })),
        Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {}
        Err(error) => panic!("read virtual pointer: {error}"),
    }
}

fn read_pointer(device: &mut Device, count: usize) -> Vec<InputEvent> {
    let mut events = Vec::new();
    wait_until("virtual pointer events", Duration::from_secs(2), || {
        drain_pointer(device, &mut events);
        (events.len() >= count).then_some(())
    });
    events
}

/// A synthetic physical keyboard the mapper grabs.
struct Keyboard {
    device: VirtualDevice,
    path: String,
}

impl Keyboard {
    fn new() -> Self {
        Self::named("Tecloid e2e physical keyboard")
    }

    fn named(name: &str) -> Self {
        Self::with_keys(name, 1..=127)
    }

    fn with_keys(name: &str, codes: impl IntoIterator<Item = u16>) -> Self {
        let mut keys = AttributeSet::<KeyCode>::new();
        for code in codes {
            keys.insert(KeyCode::new(code));
        }
        let mut device = VirtualDevice::builder()
            .expect("open /dev/uinput")
            .name(name)
            .with_keys(&keys)
            .unwrap()
            .build()
            .unwrap();
        let path = wait_until("synthetic keyboard node", Duration::from_secs(2), || {
            device
                .enumerate_dev_nodes_blocking()
                .ok()?
                .filter_map(Result::ok)
                .find(|path| Device::open(path).is_ok())
        });
        Self {
            device,
            path: path.to_string_lossy().into_owned(),
        }
    }

    fn send(&mut self, code: KeyCode, down: bool) {
        self.device
            .emit(&[*KeyEvent::new(code, i32::from(down))])
            .unwrap();
        // Separate reports give the engine distinct timestamps.
        thread::sleep(Duration::from_millis(5));
    }

    fn tap(&mut self, code: KeyCode) {
        self.send(code, true);
        self.send(code, false);
    }
}

/// The running mapper and a grabbed reader of its virtual keyboard.
struct Mapper {
    output: Option<Device>,
}

impl Mapper {
    fn start(keyboard: &Keyboard, config: serde_json::Value) -> Self {
        Self::start_with_mouse(keyboard, None, config)
    }

    fn start_with_mouse(
        keyboard: &Keyboard,
        mouse: Option<&str>,
        config: serde_json::Value,
    ) -> Self {
        Self::start_selected(
            std::slice::from_ref(&keyboard.path),
            &mouse.map(str::to_owned).into_iter().collect::<Vec<_>>(),
            config,
        )
    }

    fn start_selected(keyboards: &[String], mice: &[String], config: serde_json::Value) -> Self {
        Self::attach_after(|| {
            runtime::start_selected(keyboards, mice, serde_json::from_value(config).unwrap())
        })
    }

    // The single-device API has a separate reconnect loop and replaces its output.
    fn start_legacy(keyboard: &Keyboard) -> Self {
        Self::attach_after(|| runtime::start(&keyboard.path, None, Default::default()))
    }

    fn attach_after(start: impl FnOnce() -> Result<(), String>) -> Self {
        // A running desktop instance has a virtual keyboard with the same
        // name; only the node that appears now belongs to this mapper.
        let existing: Vec<_> = mapper_devices().map(|(path, _)| path).collect();
        start().expect("start mapper");
        // Created before any wait: a failed wait still stops the mapper, so
        // the next scenario does not fail on a mapper left running.
        let mut mapper = Self { output: None };
        mapper.attach(&existing);
        mapper
    }

    /// Grab the mapper virtual keyboard that is not in `existing`.
    fn attach(&mut self, existing: &[std::path::PathBuf]) {
        let mut output = wait_until("mapper virtual keyboard", Duration::from_secs(5), || {
            mapper_devices()
                .find(|(path, _)| !existing.contains(path))
                .map(|(_, device)| device)
        });
        output.grab().expect("grab mapper virtual keyboard");
        output.set_nonblocking(true).unwrap();
        self.output = Some(output);
    }

    /// Key events until the output is quiet for `quiet` or `limit` elapses.
    fn read(&mut self, quiet: Duration, limit: Duration) -> Vec<Key> {
        let deadline = Instant::now() + limit;
        let mut last = Instant::now();
        let mut keys = Vec::new();
        let output = self.output.as_mut().expect("output reader was taken");
        while Instant::now() < deadline && last.elapsed() < quiet {
            match output.fetch_events() {
                Ok(events) => {
                    for event in events.filter(is_key_change) {
                        keys.push(Key {
                            code: KeyCode::new(event.code()),
                            down: event.value() == 1,
                            time: event.timestamp(),
                        });
                        last = Instant::now();
                    }
                }
                Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {}
                // The mapper destroyed its device: nothing more can arrive.
                Err(_) => break,
            }
            thread::sleep(Duration::from_millis(2));
        }
        keys
    }

    /// Wait for delayed output while keeping its timestamps for pointer comparisons.
    fn wait_key_events(&mut self, count: usize) -> Vec<Key> {
        let deadline = Instant::now() + Duration::from_secs(5);
        let quiet = Duration::from_millis(150);
        let mut keys = Vec::new();
        while keys.len() < count && Instant::now() < deadline {
            keys.extend(self.read(quiet, deadline.saturating_duration_since(Instant::now())));
        }
        keys
    }

    fn wait_keys(&mut self, count: usize) -> Vec<(KeyCode, bool)> {
        self.wait_key_events(count)
            .into_iter()
            .map(|key| (key.code, key.down))
            .collect()
    }

    fn keys(&mut self) -> Vec<(KeyCode, bool)> {
        self.read(Duration::from_millis(150), Duration::from_secs(3))
            .into_iter()
            .map(|key| (key.code, key.down))
            .collect()
    }
}

impl Drop for Mapper {
    fn drop(&mut self) {
        let _ = runtime::stop();
    }
}

fn mapper_devices() -> impl Iterator<Item = (std::path::PathBuf, Device)> {
    evdev::enumerate().filter(|(_, device)| device.name() == Some(MAPPER_DEVICE_NAME))
}

fn is_key_change(event: &InputEvent) -> bool {
    event.event_type() == EventType::KEY && event.value() != 2
}

/// Start the reader before triggering teardown and bound its lifetime even if
/// a regression leaves the virtual device connected.
fn read_until_disconnected(mut output: Device) -> thread::JoinHandle<Vec<(KeyCode, bool)>> {
    use std::os::fd::AsRawFd;
    let (ready_tx, ready_rx) = std::sync::mpsc::sync_channel(0);
    output.set_nonblocking(true).unwrap();
    let reader = thread::spawn(move || {
        let deadline = Instant::now() + Duration::from_secs(3);
        let mut keys = Vec::new();
        ready_tx.send(()).unwrap();
        loop {
            let remaining = deadline.saturating_duration_since(Instant::now());
            assert!(
                !remaining.is_zero(),
                "timed out waiting for output device disconnect"
            );
            let mut fd = libc::pollfd {
                fd: output.as_raw_fd(),
                events: libc::POLLIN,
                revents: 0,
            };
            // SAFETY: fd points to one valid pollfd and output owns its descriptor.
            let result = unsafe { libc::poll(&mut fd, 1, remaining.as_millis() as i32) };
            if result < 0 {
                let error = std::io::Error::last_os_error();
                if error.kind() == std::io::ErrorKind::Interrupted {
                    continue;
                }
                panic!("poll output device: {error}");
            }
            match output.fetch_events() {
                Ok(events) => keys.extend(
                    events
                        .filter(is_key_change)
                        .map(|event| (KeyCode::new(event.code()), event.value() == 1)),
                ),
                Err(error) if error.raw_os_error() == Some(libc::ENODEV) => return keys,
                Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {}
                Err(error) => panic!("read output device: {error}"),
            }
        }
    });
    ready_rx
        .recv_timeout(Duration::from_secs(3))
        .expect("output reader ready");
    reader
}

#[test]
#[ignore = "requires /dev/uinput and readable /dev/input"]
fn mapper_e2e_passthrough_keeps_unmapped_keys() {
    let _serial = serial();
    let mut keyboard = Keyboard::new();
    let mut mapper = Mapper::start(&keyboard, json!({}));
    keyboard.tap(KeyCode::KEY_A);
    keyboard.tap(KeyCode::KEY_SPACE);
    keyboard.tap(KeyCode::KEY_S);
    assert_eq!(
        mapper.keys(),
        [
            down(KeyCode::KEY_A),
            up(KeyCode::KEY_A),
            down(KeyCode::KEY_SPACE),
            up(KeyCode::KEY_SPACE),
            down(KeyCode::KEY_S),
            up(KeyCode::KEY_S)
        ]
    );
}

#[test]
#[ignore = "requires /dev/uinput and readable /dev/input"]
fn mapper_e2e_passthrough_keeps_extended_keys() {
    let _serial = serial();
    // Codes above the fixed blocks of the virtual keyboard, as on keyboards
    // with macro or LCD keys.
    // KEY_MACRO1, KEY_KBD_LCD_MENU1 (evdev has no constants for them).
    let (macro1, lcd_menu1) = (KeyCode::new(0x290), KeyCode::new(0x2b8));
    let extended = [macro1, lcd_menu1];
    let mut keyboard = Keyboard::with_keys(
        "Tecloid e2e extended keyboard",
        (1..=127).chain(extended.iter().map(|key| key.code())),
    );
    let mut mapper = Mapper::start(&keyboard, json!({}));
    for key in extended {
        keyboard.tap(key);
    }
    assert_eq!(
        mapper.keys(),
        [down(macro1), up(macro1), down(lcd_menu1), up(lcd_menu1)]
    );
}

#[test]
#[ignore = "requires /dev/uinput and readable /dev/input"]
fn mapper_e2e_emits_a_chord() {
    let _serial = serial();
    let mut keyboard = Keyboard::new();
    let mut mapper = Mapper::start(
        &keyboard,
        json!({"rules": [{"key": "KeyA", "tapAction": "Ctrl+KeyC"}]}),
    );
    keyboard.tap(KeyCode::KEY_A);
    assert_eq!(
        mapper.keys(),
        [
            down(KeyCode::KEY_LEFTCTRL),
            down(KeyCode::KEY_C),
            up(KeyCode::KEY_C),
            up(KeyCode::KEY_LEFTCTRL)
        ]
    );
}

#[test]
#[ignore = "requires /dev/uinput and readable /dev/input"]
fn mapper_e2e_macro_pause_delays_the_next_step() {
    let _serial = serial();
    let mut keyboard = Keyboard::new();
    let mut mapper = Mapper::start(
        &keyboard,
        json!({
            "rules": [{"key": "KeyM", "tapAction": "macro:hi"}],
            "macros": [{"id": "hi", "steps": [
                {"action": "KeyH"}, {"action": "pause:200"}, {"action": "KeyI"}
            ]}],
        }),
    );
    keyboard.tap(KeyCode::KEY_M);
    let keys = mapper.read(Duration::from_millis(400), Duration::from_secs(3));
    let codes: Vec<_> = keys.iter().map(|key| (key.code, key.down)).collect();
    assert_eq!(
        codes,
        [
            down(KeyCode::KEY_H),
            up(KeyCode::KEY_H),
            down(KeyCode::KEY_I),
            up(KeyCode::KEY_I)
        ]
    );
    let pause = keys[2].time.duration_since(keys[1].time).unwrap();
    assert!(pause >= Duration::from_millis(190), "pause was {pause:?}");
}

#[test]
#[ignore = "requires /dev/uinput and readable /dev/input"]
fn mapper_e2e_stop_releases_held_keys() {
    let _serial = serial();
    let mut keyboard = Keyboard::new();
    let mut mapper = Mapper::start(&keyboard, json!({}));
    keyboard.send(KeyCode::KEY_LEFTSHIFT, true);
    keyboard.send(KeyCode::KEY_A, true);
    assert_eq!(
        mapper.keys(),
        [down(KeyCode::KEY_LEFTSHIFT), down(KeyCode::KEY_A)]
    );
    let reader = read_until_disconnected(mapper.output.take().unwrap());
    runtime::stop().unwrap();
    let mut released = reader.join().unwrap();
    released.sort_by_key(|(code, _)| code.code());
    assert_eq!(released, [up(KeyCode::KEY_A), up(KeyCode::KEY_LEFTSHIFT)]);
}

#[test]
#[ignore = "requires /dev/uinput and readable /dev/input"]
fn mapper_e2e_unplugged_keyboard_waits_until_explicit_stop() {
    let _serial = serial();
    let keyboard = Keyboard::new();
    let _mapper = Mapper::start(&keyboard, json!({}));
    assert!(runtime::status().running);
    assert!(!runtime::status().waiting_for_device);
    drop(keyboard);
    wait_until(
        "waiting for keyboard status",
        Duration::from_secs(2),
        || runtime::status().waiting_for_device.then_some(()),
    );
    assert!(runtime::status().running);
    assert!(runtime::execute_action("KeyA".into()).is_err());
    let before = Instant::now();
    runtime::stop().unwrap();
    assert!(
        before.elapsed() < Duration::from_secs(2),
        "stop interrupts the reconnect wait"
    );
    assert!(!runtime::status().running);
    assert!(!runtime::status().waiting_for_device);
}

#[test]
#[ignore = "requires /dev/uinput and readable /dev/input"]
fn mapper_e2e_unplug_releases_held_keys() {
    let _serial = serial();
    let mut keyboard = Keyboard::new();
    let mut mapper = Mapper::start_legacy(&keyboard);
    keyboard.send(KeyCode::KEY_LEFTCTRL, true);
    assert_eq!(mapper.keys(), [down(KeyCode::KEY_LEFTCTRL)]);
    let reader = read_until_disconnected(mapper.output.take().unwrap());
    drop(keyboard);
    assert_eq!(reader.join().unwrap(), [up(KeyCode::KEY_LEFTCTRL)]);
    assert!(
        runtime::status().running,
        "reconnect keeps the mapper enabled"
    );
}

/// A symlinked keyboard path that is unplugged and replugged.
struct LinkedKeyboard {
    _dir: tempfile::TempDir,
    link: std::path::PathBuf,
}

impl LinkedKeyboard {
    fn new() -> Self {
        let dir = tempfile::tempdir().unwrap();
        let link = dir.path().join("keyboard");
        Self { _dir: dir, link }
    }

    fn plug(&self, name: &str) -> Keyboard {
        let _ = std::fs::remove_file(&self.link);
        let mut keyboard = Keyboard::named(name);
        std::os::unix::fs::symlink(&keyboard.path, &self.link).unwrap();
        keyboard.path = self.link.to_string_lossy().into_owned();
        keyboard
    }
}

#[test]
#[ignore = "requires /dev/uinput and readable /dev/input"]
fn mapper_e2e_replug_ignores_unrelated_device_and_uses_latest_config() {
    let _serial = serial();
    let existing: Vec<_> = mapper_devices().map(|(path, _)| path).collect();
    let linked = LinkedKeyboard::new();
    let keyboard = linked.plug("Tecloid e2e physical keyboard");
    let mut mapper = Mapper::start_legacy(&keyboard);
    mapper.output = None;
    drop(keyboard);
    wait_until("disconnected mapper", Duration::from_secs(2), || {
        runtime::status().waiting_for_device.then_some(())
    });
    assert!(runtime::execute_action("KeyD".into()).is_err());
    for target in ["KeyB", "KeyD", "KeyC"] {
        runtime::update_config(
            serde_json::from_value(json!({"rules": [{"key": "KeyA", "tapAction": target}]}))
                .unwrap(),
        )
        .unwrap();
    }

    let other = linked.plug("Tecloid e2e unrelated keyboard");
    thread::sleep(Duration::from_millis(300));
    assert!(
        mapper_devices().all(|(path, _)| existing.contains(&path)),
        "unrelated device must not be grabbed"
    );
    drop(other);

    let mut replacement = linked.plug("Tecloid e2e physical keyboard");
    mapper.attach(&existing);
    replacement.tap(KeyCode::KEY_A);
    assert_eq!(mapper.keys(), [down(KeyCode::KEY_C), up(KeyCode::KEY_C)]);
    assert!(!runtime::status().waiting_for_device);
}

#[test]
#[ignore = "requires /dev/uinput and /dev/input access"]
fn stable_mouse_output_works_without_a_selected_mouse() {
    let _serial = serial();
    let mut keyboard = Keyboard::new();
    let existing: Vec<_> = evdev::enumerate().map(|(path, _)| path).collect();
    let _mapper = Mapper::start(
        &keyboard,
        json!({
            "settings": {"inDevelopment": false},
            "rules": [{"key": "KeyA", "tapAction": "MouseLeft"}]
        }),
    );
    let mut pointer = wait_until("virtual pointer", Duration::from_secs(5), || {
        evdev::enumerate()
            .find(|(path, device)| {
                !existing.contains(path) && device.name() == Some("Tecloid Pointer")
            })
            .map(|(_, device)| device)
    });
    pointer.grab().unwrap();
    pointer.set_nonblocking(true).unwrap();
    keyboard.tap(KeyCode::KEY_A);
    let mut keys = Vec::new();
    wait_until("synthetic click", Duration::from_secs(2), || {
        keys.extend(
            pointer
                .fetch_events()
                .ok()?
                .filter(is_key_change)
                .map(|event| (KeyCode::new(event.code()), event.value() == 1)),
        );
        (keys.len() >= 2).then_some(())
    });
    assert_eq!(keys, [down(KeyCode::BTN_LEFT), up(KeyCode::BTN_LEFT)]);
}

#[test]
#[ignore = "requires /dev/uinput and /dev/input access"]
fn captured_mouse_orders_modifier_click_and_relays_movement_without_original_side_click() {
    let _serial = serial();
    let mut keyboard = Keyboard::new();
    let mouse16 = KeyCode::new(0x11f);
    let mouse12 = KeyCode::new(0x11b);
    let macro1 = KeyCode::new(0x290);
    let mut keys = AttributeSet::<KeyCode>::new();
    keys.insert(mouse16);
    keys.insert(macro1);
    keys.insert(KeyCode::BTN_LEFT);
    keys.insert(KeyCode::BTN_TOUCH);
    keys.insert(KeyCode::BTN_SIDE);
    keys.insert(KeyCode::BTN_EXTRA);
    let mut axes = AttributeSet::<evdev::RelativeAxisCode>::new();
    axes.insert(evdev::RelativeAxisCode::REL_X);
    axes.insert(evdev::RelativeAxisCode::REL_Y);
    axes.insert(evdev::RelativeAxisCode::REL_WHEEL);
    axes.insert(evdev::RelativeAxisCode::REL_HWHEEL);
    axes.insert(evdev::RelativeAxisCode::REL_WHEEL_HI_RES);
    let mut physical = VirtualDevice::builder()
        .unwrap()
        .name("Tecloid e2e physical mouse")
        .with_keys(&keys)
        .unwrap()
        .with_relative_axes(&axes)
        .unwrap()
        .with_absolute_axis(&evdev::UinputAbsSetup::new(
            evdev::AbsoluteAxisCode::ABS_X,
            evdev::AbsInfo::new(0, 0, 1000, 0, 0, 10),
        ))
        .unwrap()
        .build()
        .unwrap();
    let path = wait_until("physical mouse node", Duration::from_secs(2), || {
        physical
            .enumerate_dev_nodes_blocking()
            .ok()?
            .filter_map(Result::ok)
            .next()
    });
    let existing: Vec<_> = evdev::enumerate().map(|(path, _)| path).collect();
    let mut mapper = Mapper::start_with_mouse(
        &keyboard,
        path.to_str(),
        json!({
            "settings": {"inDevelopment": false},
            "rules":[{"key":"Space","tapAction":"Space","holdAction":"ShiftLeft"},
                     {"key":"CapsLock","layerId":"nav","tapAction":null},
                     {"key":"KeyB","tapAction":"Mouse12"},
                     {"key":"Mouse16","tapAction":"Evdev0x290"},
                     {"key":"Evdev0x290","tapAction":"KeyD"},
                     {"key":"KeyC","tapAction":"Escape","holdAction":"ControlLeft","holdTimeoutMs":1000}],
            "layerKeymaps":{"nav":{"keys":{"MouseBack":"KeyA", "MouseForward":null}}}
        }),
    );
    let mut pointer = wait_until("virtual pointer", Duration::from_secs(5), || {
        evdev::enumerate()
            .find(|(path, device)| {
                // The clone carries the physical mouse's name.
                !existing.contains(path) && device.name() == Some("Tecloid e2e physical mouse")
            })
            .map(|(_, device)| device)
    });
    pointer.grab().unwrap();
    pointer.set_nonblocking(true).unwrap();
    let mut action_pointer = wait_until("virtual action pointer", Duration::from_secs(5), || {
        evdev::enumerate()
            .find(|(path, device)| {
                !existing.contains(path) && device.name() == Some("Tecloid Pointer")
            })
            .map(|(_, device)| device)
    });
    action_pointer.grab().unwrap();
    action_pointer.set_nonblocking(true).unwrap();
    keyboard.send(KeyCode::KEY_SPACE, true);
    physical
        .emit(&[*KeyEvent::new(KeyCode::BTN_LEFT, 1)])
        .unwrap();
    thread::sleep(Duration::from_millis(10));
    physical
        .emit(&[*KeyEvent::new(KeyCode::BTN_LEFT, 0)])
        .unwrap();
    keyboard.send(KeyCode::KEY_SPACE, false);
    physical
        .emit(&[*KeyEvent::new(KeyCode::BTN_TOUCH, 1)])
        .unwrap();
    physical
        .emit(&[*KeyEvent::new(KeyCode::BTN_TOUCH, 0)])
        .unwrap();
    let keyboard_events = mapper.wait_key_events(2);
    let pointer_events = read_pointer(&mut pointer, 4);
    let shift = keyboard_events
        .iter()
        .find(|key| key.code == KeyCode::KEY_LEFTSHIFT && key.down)
        .unwrap();
    let click = pointer_events
        .iter()
        .find(|event| {
            event.event_type() == EventType::KEY
                && event.code() == KeyCode::BTN_LEFT.code()
                && event.value() == 1
        })
        .unwrap();
    assert!(
        shift.time <= click.timestamp(),
        "first click preceded its modifier"
    );
    assert_eq!(
        keyboard_events
            .iter()
            .map(|key| (key.code, key.down))
            .collect::<Vec<_>>(),
        [down(KeyCode::KEY_LEFTSHIFT), up(KeyCode::KEY_LEFTSHIFT)]
    );
    assert_eq!(
        pointer_events
            .iter()
            .map(|event| (event.event_type(), event.code(), event.value()))
            .collect::<Vec<_>>(),
        [
            (EventType::KEY, KeyCode::BTN_LEFT.code(), 1),
            (EventType::KEY, KeyCode::BTN_LEFT.code(), 0),
            (EventType::KEY, KeyCode::BTN_TOUCH.code(), 1),
            (EventType::KEY, KeyCode::BTN_TOUCH.code(), 0),
        ]
    );

    keyboard.send(KeyCode::KEY_C, true);
    physical
        .emit(&[
            InputEvent::new(
                EventType::RELATIVE.0,
                evdev::RelativeAxisCode::REL_WHEEL_HI_RES.0,
                120,
            ),
            InputEvent::new(
                EventType::RELATIVE.0,
                evdev::RelativeAxisCode::REL_WHEEL.0,
                1,
            ),
            InputEvent::new(
                EventType::RELATIVE.0,
                evdev::RelativeAxisCode::REL_HWHEEL.0,
                -1,
            ),
        ])
        .unwrap();
    let wheel = read_pointer(&mut pointer, 3);
    keyboard.send(KeyCode::KEY_C, false);
    let ctrl = mapper.wait_key_events(2);
    assert_eq!(
        ctrl.iter()
            .map(|key| (key.code, key.down))
            .collect::<Vec<_>>(),
        [down(KeyCode::KEY_LEFTCTRL), up(KeyCode::KEY_LEFTCTRL)]
    );
    assert_eq!(
        wheel
            .iter()
            .map(|event| (event.event_type(), event.code(), event.value()))
            .collect::<Vec<_>>(),
        [
            (
                EventType::RELATIVE,
                evdev::RelativeAxisCode::REL_WHEEL_HI_RES.0,
                120
            ),
            (EventType::RELATIVE, evdev::RelativeAxisCode::REL_WHEEL.0, 1),
            (
                EventType::RELATIVE,
                evdev::RelativeAxisCode::REL_HWHEEL.0,
                -1
            ),
        ]
    );
    assert!(ctrl[0].time <= wheel[0].timestamp());
    assert!(wheel[2].timestamp() <= ctrl[1].time);

    keyboard.tap(KeyCode::KEY_B);
    let mut buttons = Vec::new();
    wait_until(
        "synthetic Mouse12 on the action pointer",
        Duration::from_secs(2),
        || {
            for event in action_pointer.fetch_events().ok()?.filter(is_key_change) {
                buttons.push((KeyCode::new(event.code()), event.value() == 1));
            }
            (buttons.len() >= 2).then_some(())
        },
    );
    assert_eq!(buttons, [down(mouse12), up(mouse12)]);

    for (input, output) in [(mouse16, macro1), (macro1, KeyCode::KEY_D)] {
        physical.emit(&[*KeyEvent::new(input, 1)]).unwrap();
        physical.emit(&[*KeyEvent::new(input, 0)]).unwrap();
        let actual = mapper.wait_key_events(2);
        assert_eq!(
            actual
                .iter()
                .map(|event| (event.code, event.down))
                .collect::<Vec<_>>(),
            [down(output), up(output)]
        );
    }

    keyboard.send(KeyCode::KEY_CAPSLOCK, true);
    physical
        .emit(&[*KeyEvent::new(KeyCode::BTN_SIDE, 1)])
        .unwrap();
    thread::sleep(Duration::from_millis(10));
    physical
        .emit(&[*KeyEvent::new(KeyCode::BTN_SIDE, 0)])
        .unwrap();
    physical
        .emit(&[*KeyEvent::new(KeyCode::BTN_EXTRA, 1)])
        .unwrap();
    physical
        .emit(&[*KeyEvent::new(KeyCode::BTN_EXTRA, 0)])
        .unwrap();
    physical
        .emit(&[InputEvent::new(
            EventType::ABSOLUTE.0,
            evdev::AbsoluteAxisCode::ABS_X.0,
            42,
        )])
        .unwrap();
    physical
        .emit(&[
            InputEvent::new(EventType::RELATIVE.0, evdev::RelativeAxisCode::REL_X.0, 7),
            InputEvent::new(EventType::RELATIVE.0, evdev::RelativeAxisCode::REL_Y.0, -3),
            InputEvent::new(
                EventType::RELATIVE.0,
                evdev::RelativeAxisCode::REL_WHEEL.0,
                1,
            ),
        ])
        .unwrap();
    keyboard.send(KeyCode::KEY_CAPSLOCK, false);
    assert_eq!(
        mapper.wait_keys(2),
        [down(KeyCode::KEY_A), up(KeyCode::KEY_A)]
    );
    let pointer_events = read_pointer(&mut pointer, 4);
    assert!(
        !pointer_events
            .iter()
            .any(|event| event.event_type() == EventType::KEY)
    );
    assert!(
        pointer_events
            .iter()
            .any(|event| event.event_type() == EventType::ABSOLUTE
                && event.code() == evdev::AbsoluteAxisCode::ABS_X.0
                && event.value() == 42)
    );
    assert_eq!(
        pointer
            .get_absinfo()
            .unwrap()
            .find(|(axis, _)| *axis == evdev::AbsoluteAxisCode::ABS_X)
            .unwrap()
            .1
            .maximum(),
        1000
    );
    assert_eq!(
        pointer_events
            .iter()
            .filter(|event| event.event_type() == EventType::RELATIVE)
            .map(|event| (event.code(), event.value()))
            .collect::<Vec<_>>(),
        vec![
            (evdev::RelativeAxisCode::REL_X.0, 7),
            (evdev::RelativeAxisCode::REL_Y.0, -3),
            (evdev::RelativeAxisCode::REL_WHEEL.0, 1)
        ]
    );
}

#[test]
#[ignore = "requires /dev/uinput and /dev/input access"]
fn selected_keyboards_keep_shared_modifiers_when_one_disconnects() {
    let _serial = serial();
    let mut first = Keyboard::named("Tecloid e2e first selected keyboard");
    let mut second = Keyboard::named("Tecloid e2e second selected keyboard");
    let paths = [first.path.clone(), second.path.clone()];
    let existing: Vec<_> = mapper_devices().map(|(path, _)| path).collect();
    runtime::start_selected(&paths, &[], Default::default()).unwrap();
    let mut mapper = Mapper { output: None };
    mapper.attach(&existing);

    first.send(KeyCode::KEY_LEFTCTRL, true);
    second.send(KeyCode::KEY_LEFTCTRL, true);
    assert_eq!(mapper.keys(), [down(KeyCode::KEY_LEFTCTRL)]);
    drop(first);
    assert!(mapper.keys().is_empty());
    assert!(!runtime::status().waiting_for_device);
    second.tap(KeyCode::KEY_A);
    second.send(KeyCode::KEY_LEFTCTRL, false);
    assert_eq!(
        mapper.keys(),
        [
            down(KeyCode::KEY_A),
            up(KeyCode::KEY_A),
            up(KeyCode::KEY_LEFTCTRL)
        ]
    );
}

#[test]
#[ignore = "requires /dev/uinput and /dev/input access"]
fn selected_keyboards_recover_independently_when_all_devices_are_missing() {
    let _serial = serial();
    let first = LinkedKeyboard::new();
    let second = LinkedKeyboard::new();
    let paths = [&first.link, &second.link].map(|path| path.to_string_lossy().into_owned());
    let mut mapper = Mapper::start_selected(&paths, &[], json!({}));
    assert!(runtime::status().waiting_for_device);

    let wait_for_grab = |keyboard: &Keyboard| {
        let mut observer = Device::open(&keyboard.path).unwrap();
        wait_until(
            "selected keyboard grab",
            Duration::from_secs(3),
            || match observer.grab() {
                Ok(()) => {
                    observer.ungrab().unwrap();
                    None
                }
                Err(error) if error.raw_os_error() == Some(libc::EBUSY) => Some(()),
                Err(error) => panic!("check keyboard grab: {error}"),
            },
        );
    };
    let mut first_device = first.plug("Tecloid e2e reconnect first");
    wait_for_grab(&first_device);
    first_device.tap(KeyCode::KEY_A);
    assert_eq!(
        mapper.wait_keys(2),
        [down(KeyCode::KEY_A), up(KeyCode::KEY_A)]
    );
    assert!(!runtime::status().waiting_for_device);

    let mut second_device = second.plug("Tecloid e2e reconnect second");
    wait_for_grab(&second_device);
    second_device.tap(KeyCode::KEY_B);
    assert_eq!(
        mapper.wait_keys(2),
        [down(KeyCode::KEY_B), up(KeyCode::KEY_B)]
    );
    drop(first_device);
    second_device.tap(KeyCode::KEY_C);
    assert_eq!(
        mapper.wait_keys(2),
        [down(KeyCode::KEY_C), up(KeyCode::KEY_C)]
    );
    drop(second_device);
    wait_until(
        "all selected nodes disconnected",
        Duration::from_secs(3),
        || runtime::status().waiting_for_device.then_some(()),
    );

    let unrelated = first.plug("Tecloid e2e unrelated replacement");
    thread::sleep(Duration::from_millis(1200));
    assert!(runtime::status().waiting_for_device);
    drop(unrelated);

    let mut restored = first.plug("Tecloid e2e reconnect first");
    wait_for_grab(&restored);
    restored.tap(KeyCode::KEY_D);
    assert_eq!(
        mapper.wait_keys(2),
        [down(KeyCode::KEY_D), up(KeyCode::KEY_D)]
    );
    assert!(!runtime::status().waiting_for_device);
}

#[test]
#[ignore = "requires /dev/uinput and /dev/input access"]
fn selected_mice_keep_motion_and_clicks_on_their_own_clones() {
    let _serial = serial();

    let mouse = |name: &str| {
        let keys: AttributeSet<KeyCode> =
            [KeyCode::BTN_LEFT, KeyCode::BTN_RIGHT, KeyCode::BTN_SIDE]
                .into_iter()
                .collect();
        let axes: AttributeSet<evdev::RelativeAxisCode> = [
            evdev::RelativeAxisCode::REL_X,
            evdev::RelativeAxisCode::REL_Y,
        ]
        .into_iter()
        .collect();
        let mut device = VirtualDevice::builder()
            .unwrap()
            .name(name)
            .with_keys(&keys)
            .unwrap()
            .with_relative_axes(&axes)
            .unwrap()
            .build()
            .unwrap();
        let path = wait_until("readable input node", Duration::from_secs(2), || {
            device
                .enumerate_dev_nodes_blocking()
                .ok()?
                .filter_map(Result::ok)
                .find(|path| Device::open(path).is_ok())
        });
        (device, path.to_string_lossy().into_owned())
    };
    let names = ["Tecloid e2e first pointer", "Tecloid e2e second pointer"];
    let (mut first, first_path) = mouse(names[0]);
    let (mut second, second_path) = mouse(names[1]);
    let existing: Vec<_> = evdev::enumerate().map(|(path, _)| path).collect();
    let mut keyboard = Keyboard::new();
    let mut mapper = Mapper::start_selected(
        std::slice::from_ref(&keyboard.path),
        &[first_path, second_path],
        json!({ "rules": [{ "key": "MouseBack", "tapAction": "KeyA" }] }),
    );
    let mut outputs = names.map(|name| {
        let mut output = wait_until("pointer clone", Duration::from_secs(2), || {
            evdev::enumerate()
                .find(|(path, device)| !existing.contains(path) && device.name() == Some(name))
                .map(|(_, device)| device)
        });
        output.grab().unwrap();
        output.set_nonblocking(true).unwrap();
        output
    });

    for (index, (physical, motion)) in [(&mut first, 3), (&mut second, 7)].into_iter().enumerate() {
        physical
            .emit(&[InputEvent::new(
                EventType::RELATIVE.0,
                evdev::RelativeAxisCode::REL_X.0,
                motion,
            )])
            .unwrap();
        physical
            .emit(&[*KeyEvent::new(KeyCode::BTN_LEFT, 1)])
            .unwrap();
        physical
            .emit(&[*KeyEvent::new(KeyCode::BTN_LEFT, 0)])
            .unwrap();
        let events = read_pointer(&mut outputs[index], 3);
        assert_eq!(
            events
                .iter()
                .map(|event| (event.event_type(), event.code(), event.value()))
                .collect::<Vec<_>>(),
            [
                (
                    EventType::RELATIVE,
                    evdev::RelativeAxisCode::REL_X.0,
                    motion
                ),
                (EventType::KEY, KeyCode::BTN_LEFT.code(), 1),
                (EventType::KEY, KeyCode::BTN_LEFT.code(), 0)
            ]
        );
        let mut other = Vec::new();
        drain_pointer(&mut outputs[1 - index], &mut other);
        assert!(
            other.is_empty(),
            "events reached the wrong clone: {other:?}"
        );
    }

    // Both physical presses belong to one rule invocation. Neither clone
    // receives a side-button event.
    let side = KeyCode::BTN_SIDE;
    first.emit(&[*KeyEvent::new(side, 1)]).unwrap();
    second.emit(&[*KeyEvent::new(side, 1)]).unwrap();
    for mouse in [&mut first, &mut second] {
        mouse.emit(&[*KeyEvent::new(side, 0)]).unwrap();
    }
    assert_eq!(mapper.keys(), [down(KeyCode::KEY_A), up(KeyCode::KEY_A)]);
    for output in &mut outputs {
        let mut unexpected = Vec::new();
        drain_pointer(output, &mut unexpected);
        assert!(
            unexpected.is_empty(),
            "mapped button reached a clone: {unexpected:?}"
        );
    }

    keyboard.send(KeyCode::KEY_LEFTCTRL, true);
    let left = KeyCode::BTN_LEFT;
    first.emit(&[*KeyEvent::new(left, 1)]).unwrap();
    assert_eq!(read_pointer(&mut outputs[0], 1)[0].code(), left.code());
    second.emit(&[*KeyEvent::new(left, 1)]).unwrap();
    let down = read_pointer(&mut outputs[1], 1);
    assert_eq!((down[0].code(), down[0].value()), (left.code(), 1));
    let ctrl_down = mapper.wait_key_events(1);
    assert_eq!(ctrl_down.len(), 1);
    assert_eq!(
        (ctrl_down[0].code, ctrl_down[0].down),
        (KeyCode::KEY_LEFTCTRL, true)
    );
    assert!(ctrl_down[0].time <= down[0].timestamp());
    drop(first);
    wait_until(
        "disconnected pointer clone",
        Duration::from_secs(3),
        || match outputs[0].fetch_events() {
            Err(error) if error.raw_os_error() == Some(libc::ENODEV) => Some(()),
            Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => None,
            Err(error) => panic!("read disconnected pointer clone: {error}"),
            Ok(_) => None,
        },
    );

    let mut premature = Vec::new();
    drain_pointer(&mut outputs[1], &mut premature);
    assert!(
        premature.is_empty(),
        "surviving clone changed: {premature:?}"
    );
    second.emit(&[*KeyEvent::new(left, 0)]).unwrap();
    let release = read_pointer(&mut outputs[1], 1);
    assert_eq!((release[0].code(), release[0].value()), (left.code(), 0));
    keyboard.send(KeyCode::KEY_LEFTCTRL, false);
    assert_eq!(mapper.keys(), [up(KeyCode::KEY_LEFTCTRL)]);
}

#[test]
#[ignore = "requires /dev/uinput and /dev/input access"]
fn mapper_e2e_live_reload_releases_held_keys_and_applies_new_mapping() {
    let _serial = serial();
    let mut keyboard = Keyboard::new();
    let mut mapper = Mapper::start(
        &keyboard,
        json!({ "rules": [{ "key": "KeyA", "tapAction": "KeyB", "holdAction": "KeyB" }] }),
    );

    keyboard.send(KeyCode::KEY_A, true);
    assert_eq!(mapper.wait_keys(1), [down(KeyCode::KEY_B)]);

    runtime::update_config(
        serde_json::from_value(json!({ "rules": [{ "key": "KeyA", "tapAction": "KeyC" }] }))
            .unwrap(),
    )
    .expect("live reload config");

    keyboard.send(KeyCode::KEY_A, false);
    let released = mapper.keys();
    assert!(
        released.contains(&up(KeyCode::KEY_B)),
        "held key was not released on live reload: {released:?}"
    );

    keyboard.tap(KeyCode::KEY_A);
    assert_eq!(
        mapper.wait_keys(2),
        [down(KeyCode::KEY_C), up(KeyCode::KEY_C)]
    );
}

#[test]
#[ignore = "requires /dev/uinput and /dev/input access"]
fn mapper_e2e_tap_hold_distinguishes_quick_tap_and_layer_hold() {
    let _serial = serial();
    let mut keyboard = Keyboard::new();
    let mut mapper = Mapper::start(
        &keyboard,
        json!({
            "layerKeymaps": { "nav": { "keys": { "KeyH": "ArrowLeft" } } },
            "rules": [{
                "key": "CapsLock",
                "tapAction": "Escape",
                "layerId": "nav",
                "holdTimeoutMs": 120
            }]
        }),
    );

    // Quick tap emits Escape.
    keyboard.tap(KeyCode::KEY_CAPSLOCK);
    assert_eq!(
        mapper.wait_keys(2),
        [down(KeyCode::KEY_ESC), up(KeyCode::KEY_ESC)]
    );

    // Holding past the timeout activates the layer and remaps KeyH -> ArrowLeft.
    keyboard.send(KeyCode::KEY_CAPSLOCK, true);
    thread::sleep(Duration::from_millis(160));
    keyboard.tap(KeyCode::KEY_H);
    keyboard.send(KeyCode::KEY_CAPSLOCK, false);
    assert_eq!(
        mapper.wait_keys(2),
        [down(KeyCode::KEY_LEFT), up(KeyCode::KEY_LEFT)]
    );
}

#[test]
#[ignore = "requires /dev/uinput and /dev/input access"]
fn mapper_e2e_key_repeat_on_remapped_key_releases_cleanly() {
    let _serial = serial();
    let mut keyboard = Keyboard::new();
    let mut mapper = Mapper::start(
        &keyboard,
        json!({ "rules": [{ "key": "KeyA", "tapAction": "KeyB" }] }),
    );

    keyboard.send(KeyCode::KEY_A, true);
    keyboard
        .device
        .emit(&[*KeyEvent::new(KeyCode::KEY_A, 2)])
        .unwrap();
    thread::sleep(Duration::from_millis(10));
    keyboard
        .device
        .emit(&[*KeyEvent::new(KeyCode::KEY_A, 2)])
        .unwrap();
    thread::sleep(Duration::from_millis(10));
    keyboard.send(KeyCode::KEY_A, false);

    let keys = mapper.keys();
    assert_eq!(keys.first(), Some(&down(KeyCode::KEY_B)));
    assert_eq!(keys.last(), Some(&up(KeyCode::KEY_B)));
    assert!(
        keys.iter().all(|(code, _)| *code == KeyCode::KEY_B),
        "unexpected key leaked during repeat: {keys:?}"
    );
}

#[test]
#[ignore = "requires /dev/uinput and /dev/input access"]
fn mapper_e2e_dynamic_layout_context_toggles_conditional_rule() {
    use tecloid_core::runtime_state::{self, KeyboardLayoutSelection};

    struct LayoutGuard;
    impl Drop for LayoutGuard {
        fn drop(&mut self) {
            runtime_state::set_keyboard_layout(None);
        }
    }

    let _serial = serial();
    let _guard = LayoutGuard;
    let mut keyboard = Keyboard::new();
    let mut mapper = Mapper::start(
        &keyboard,
        json!({
            "rules": [{
                "key": "KeyA",
                "tapAction": "KeyB",
                "conditionKeyboardLayouts": ["us"]
            }]
        }),
    );

    runtime_state::set_keyboard_layout(Some(KeyboardLayoutSelection {
        code: "us".into(),
        variant: String::new(),
        index: 0,
    }));
    keyboard.tap(KeyCode::KEY_A);
    assert_eq!(
        mapper.wait_keys(2),
        [down(KeyCode::KEY_B), up(KeyCode::KEY_B)]
    );

    runtime_state::set_keyboard_layout(Some(KeyboardLayoutSelection {
        code: "ru".into(),
        variant: String::new(),
        index: 1,
    }));
    keyboard.tap(KeyCode::KEY_A);
    assert_eq!(
        mapper.wait_keys(2),
        [down(KeyCode::KEY_A), up(KeyCode::KEY_A)]
    );
}

#[test]
#[ignore = "requires /dev/uinput and /dev/input access"]
fn mapper_e2e_app_action_emits_core_event() {
    use std::{num::NonZeroU32, sync::mpsc};
    use tecloid_core::{
        CoreEvent,
        config::app_action::{AppAction, Menu},
        events,
    };

    let _serial = serial();
    let (tx, rx) = mpsc::channel();
    let _subscription = events::bus()
        .subscribe(move |event| {
            if let CoreEvent::AppAction(action) = event {
                let _ = tx.send(*action);
            }
        })
        .expect("subscribe to core events");

    let mut keyboard = Keyboard::new();
    let _mapper = Mapper::start(
        &keyboard,
        json!({ "rules": [{ "key": "KeyA", "tapAction": "app:showQuickMenu1" }] }),
    );

    keyboard.tap(KeyCode::KEY_A);
    let action = rx
        .recv_timeout(Duration::from_secs(2))
        .expect("timed out waiting for AppAction event");
    assert_eq!(
        action,
        AppAction::ShowMenu {
            menu: Menu::Quick,
            page: NonZeroU32::new(1),
        }
    );
}

#[test]
#[ignore = "requires /dev/uinput and /dev/input access"]
fn mapper_e2e_copy_delays_subsequent_paste_and_emits_copy_event() {
    use std::sync::mpsc;
    use tecloid_core::{CoreEvent, events};

    let _serial = serial();
    let (tx, rx) = mpsc::channel();
    let _subscription = events::bus()
        .subscribe(move |event| {
            if matches!(event, CoreEvent::CopyCommandSent) {
                let _ = tx.send(());
            }
        })
        .expect("subscribe to core events");

    let mut keyboard = Keyboard::new();
    let mut mapper = Mapper::start(
        &keyboard,
        json!({
            "settings": { "defaultMacroModifierDelayMs": 0 },
            "rules": [
                { "key": "KeyA", "tapAction": "Ctrl+KeyC" },
                { "key": "KeyB", "tapAction": "Ctrl+KeyV" }
            ]
        }),
    );

    // Send Copy followed immediately by Paste. With no focused app writing to
    // the clipboard, Paste must still wait behind Copy instead of overtaking it.
    keyboard.tap(KeyCode::KEY_A);
    keyboard.tap(KeyCode::KEY_B);

    rx.recv_timeout(Duration::from_secs(2))
        .expect("timed out waiting for CopyCommandSent");

    let mut events = Vec::new();
    let deadline = Instant::now() + Duration::from_secs(2);
    while events.len() < 8 {
        assert!(
            Instant::now() < deadline,
            "timed out waiting for Copy and Paste events: {events:?}"
        );
        match mapper.output.as_mut().unwrap().fetch_events() {
            Ok(iter) => events.extend(iter.filter_map(|ev| {
                (ev.event_type() == EventType::KEY && ev.value() != 2).then_some(Key {
                    code: KeyCode::new(ev.code()),
                    down: ev.value() == 1,
                    time: ev.timestamp(),
                })
            })),
            Err(err) if err.kind() == std::io::ErrorKind::WouldBlock => {
                thread::sleep(Duration::from_millis(5));
            }
            Err(err) => panic!("read virtual keyboard: {err}"),
        }
    }

    let c_up = events
        .iter()
        .find(|k| k.code == KeyCode::KEY_C && !k.down)
        .expect("Copy C release");
    let v_down = events
        .iter()
        .find(|k| k.code == KeyCode::KEY_V && k.down)
        .expect("Paste V press");
    let gap = v_down
        .time
        .duration_since(c_up.time)
        .unwrap_or(Duration::ZERO);
    assert!(
        gap >= Duration::from_millis(80),
        "expected Copy gate to hold Paste behind Copy, got gap {gap:?} (events: {events:?})"
    );
}
