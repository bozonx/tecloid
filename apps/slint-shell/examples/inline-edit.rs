mod support;
use slint::platform::{Key, WindowEvent};
use slint::{ComponentHandle, SharedString};
use std::{cell::Cell, rc::Rc, time::Duration};
use support::snapshot;

slint::slint! {
    #[edition = "1.19"]
    import { InlineEditors as EditorState, InlineTextField, InlineTextArea, ConfirmDialog, InfoTip, NumericInput } from "../ui/controls.slint";
    export { InlineEditors } from "../ui/controls.slint";
    export component ControlsWindow inherits Window {
        width: 520px; height: 320px;
        in-out property <string> value: "Original";
        in-out property <string> description: "Description";
        in-out property <bool> confirming;
        in-out property <bool> confirmed;
        public function edit() { field.begin(); }
        public function edit-description() { description-field.begin(); }
        public function set-window-active(active: bool) { EditorState.window-active = active; }
        public function pointer-pressed(x: length, y: length) { EditorState.pointer-pressed(x, y); }
        in-out property <bool> touched;
        out property <bool> editing: field.editing;
        out property <bool> editing-description: description-field.editing;
        out property <string> description-draft: description-field.draft;
        in-out property <bool> description-save-ok: true;
        in-out property <string> description-owner: "A";
        out property <int> number: numeric.text.to-float();
        // Stands in for the settings window's root FocusScope that takes focus on empty clicks.
        FocusScope { }
        VerticalLayout { padding: 20px; spacing: 12px; alignment: start;
            field := InlineTextField { text: root.value; saved(value) => { root.value = value; return true; } }
            description-field := InlineTextArea {
                preserve-draft-on-refresh: true;
                draft-owner: root.description-owner;
                text: root.description;
                saved(value) => {
                    if !root.description-save-ok { return false; }
                    root.description = value;
                    return true;
                }
            }
            InfoTip { text: "First line\nSecond line\nA longer explanation that should wrap onto several lines without extending beyond the tooltip."; }
        }
        // Stands in for a card's touch area: it takes the press without moving focus.
        TouchArea { x: 20px; y: 220px; width: 200px; height: 30px; clicked => { root.touched = true; } }
        numeric := NumericInput { x: 300px; y: 260px; step: 10; text: "100"; }
        if root.confirming: ConfirmDialog {
            title: "Delete?"; body: "Confirm deletion."; confirm-text: "Delete";
            confirm => { root.confirmed = true; root.confirming = false; }
            cancel => { root.confirming = false; }
        }
    }
}

fn key(ui: &ControlsWindow, text: impl Into<SharedString>) {
    let text = text.into();
    ui.window()
        .dispatch_event(WindowEvent::KeyPressed { text: text.clone() });
    ui.window()
        .dispatch_event(WindowEvent::KeyReleased { text });
}

fn shortcut(ui: &ControlsWindow, text: &str) {
    ui.window().dispatch_event(WindowEvent::KeyPressed {
        text: Key::Control.into(),
    });
    key(ui, text);
    ui.window().dispatch_event(WindowEvent::KeyReleased {
        text: Key::Control.into(),
    });
}

fn redo(ui: &ControlsWindow) {
    if cfg!(target_os = "windows") {
        shortcut(ui, "y");
    } else {
        ui.window().dispatch_event(WindowEvent::KeyPressed {
            text: Key::Control.into(),
        });
        ui.window().dispatch_event(WindowEvent::KeyPressed {
            text: Key::Shift.into(),
        });
        key(ui, "Z");
        ui.window().dispatch_event(WindowEvent::KeyReleased {
            text: Key::Shift.into(),
        });
        ui.window().dispatch_event(WindowEvent::KeyReleased {
            text: Key::Control.into(),
        });
    }
}

fn click(ui: &ControlsWindow, x: f32, y: f32) {
    let position = slint::LogicalPosition::new(x, y);
    let button = slint::platform::PointerEventButton::Left;
    // The settings window reports presses to the inline editors from its winit events.
    ui.invoke_pointer_pressed(x, y);
    ui.window()
        .dispatch_event(WindowEvent::PointerMoved { position });
    ui.window()
        .dispatch_event(WindowEvent::PointerPressed { position, button });
    ui.window()
        .dispatch_event(WindowEvent::PointerReleased { position, button });
}

fn wheel(ui: &ControlsWindow, x: f32, y: f32, delta_y: f32) {
    let position = slint::LogicalPosition::new(x, y);
    ui.window()
        .dispatch_event(WindowEvent::PointerMoved { position });
    ui.window().dispatch_event(WindowEvent::PointerScrolled {
        position,
        delta_x: 0.0,
        delta_y,
    });
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let ui = ControlsWindow::new()?;
    ui.global::<InlineEditors>()
        .on_synchronize(i_slint_core::properties::ChangeTracker::run_change_handlers);
    ui.show()?;
    let timer = slint::Timer::default();
    let step = Rc::new(Cell::new(0));
    timer.start(slint::TimerMode::Repeated, Duration::from_millis(100), move || {
        // A timer can run before the next frame processes the previous step's bindings.
        i_slint_core::window::WindowInner::from_pub(ui.window()).ensure_tree_instantiated();
        match step.get() {
            0 => { snapshot(&ui, "inline-view"); ui.invoke_edit(); },
            1 => { snapshot(&ui, "inline-edit"); key(&ui, Key::End); key(&ui, "Draft"); shortcut(&ui, "z"); key(&ui, Key::Return); assert_eq!(ui.get_value(), "Original"); }
            2 => ui.invoke_edit(),
            3 => { key(&ui, "Saved"); shortcut(&ui, "z"); redo(&ui); key(&ui, Key::Return); assert_eq!(ui.get_value(), "Saved"); }
            4 => ui.invoke_edit(),
            5 => { key(&ui, "Discarded"); key(&ui, Key::Escape); assert_eq!(ui.get_value(), "Saved"); }
            6 => ui.invoke_edit_description(),
            7 => { shortcut(&ui, "a"); key(&ui, "Line one"); key(&ui, Key::Return); key(&ui, "Line two"); shortcut(&ui, "z"); shortcut(&ui, "z"); redo(&ui); redo(&ui); shortcut(&ui, "z"); key(&ui, "Replacement"); redo(&ui); shortcut(&ui, "\n"); assert_eq!(ui.get_description(), "Line one\nReplacement"); }
            8 => ui.set_confirming(true),
            9 => { snapshot(&ui, "confirm"); key(&ui, Key::Return); assert!(!ui.get_confirmed()); assert!(!ui.get_confirming()); }
            10 => ui.window().dispatch_event(WindowEvent::PointerMoved {
                position: slint::LogicalPosition::new(29.0, 120.0),
            }),
            11 => ui.set_confirming(true),
            12 => { key(&ui, Key::Tab); key(&ui, Key::Return); assert!(ui.get_confirmed()); println!("Inline editing passed: native undo/redo, save, cancel, multiline, safe confirmation focus"); }
            13..=17 => {},
            18 => { snapshot(&ui, "info-tip"); ui.invoke_edit(); },
            19 => { key(&ui, "Blurred"); click(&ui, 120.0, 300.0); }
            20 => { assert_eq!(ui.get_value(), "Blurred"); assert!(!ui.get_editing()); ui.invoke_edit(); }
            21 => { key(&ui, "Cancelled"); click(&ui, 486.0, 36.0); }
            22 => { assert_eq!(ui.get_value(), "Blurred"); assert!(!ui.get_editing()); ui.invoke_edit(); }
            23 => { key(&ui, "Touched"); click(&ui, 120.0, 235.0); }
            24 => { assert!(ui.get_touched()); assert_eq!(ui.get_value(), "Touched"); assert!(!ui.get_editing()); ui.invoke_edit(); }
            25 => { key(&ui, "Switched"); ui.invoke_set_window_active(false); ui.window().dispatch_event(WindowEvent::WindowActiveChanged(false)); }
            26 => { assert!(ui.get_editing()); ui.window().dispatch_event(WindowEvent::WindowActiveChanged(true)); ui.invoke_set_window_active(true); }
            27 => { assert!(ui.get_editing()); key(&ui, Key::Escape); assert_eq!(ui.get_value(), "Touched"); }
            28 => { wheel(&ui, 320.0, 276.0, 60.0); assert_eq!(ui.get_number(), 100); click(&ui, 320.0, 276.0); }
            29 => { wheel(&ui, 320.0, 276.0, 60.0); assert_eq!(ui.get_number(), 110); wheel(&ui, 320.0, 276.0, -60.0); wheel(&ui, 320.0, 276.0, -60.0); assert_eq!(ui.get_number(), 90); }
            30 => { ui.invoke_edit_description(); ui.set_description_save_ok(false); }
            31 => {
                shortcut(&ui, "a"); key(&ui, "Unapplied description"); shortcut(&ui, "\n");
                assert!(ui.get_editing_description());
                ui.set_description("External description".into());
            }
            32 => {
                assert!(ui.get_editing_description());
                assert_eq!(ui.get_description_draft(), "Unapplied description");
                ui.set_description_save_ok(true); shortcut(&ui, "\n");
            }
            33 => {
                assert!(!ui.get_editing_description());
                assert_eq!(ui.get_description(), "Unapplied description");
                ui.invoke_edit_description();
            }
            34 => {
                shortcut(&ui, "a"); key(&ui, "Draft for A");
                ui.set_description_owner("B".into());
                ui.set_description("Description of B".into());
            }
            35 => {
                assert!(!ui.get_editing_description());
                assert_eq!(ui.get_description(), "Description of B");
                println!("Focus loss and refresh passed: blur saves, press outside saves, cancel button, window switch, focused wheel steps, failed description save retains its draft after an external refresh, drafts never follow another keymap");
                slint::quit_event_loop().unwrap();
            }
            _ => unreachable!(),
        }
        step.set(step.get() + 1);
    });
    slint::run_event_loop()?;
    Ok(())
}
