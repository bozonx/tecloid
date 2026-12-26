"""Exercise the shipped bridge actions, including workspace boundary wraparound."""

from pathlib import Path
import shutil
import subprocess
import unittest


@unittest.skipUnless(shutil.which("node"), "requires Node.js for the isolated bridge harness")
class GnomeWorkspaceActions(unittest.TestCase):
    def test_window_moves_wrap_and_follow_focus(self):
        extension = Path(__file__).resolve().parents[4] / "crates/tecloid-core/assets/gnome-extension/tecloid@bozonx.dev/extension.js"
        script = r'''
const assert = require('node:assert/strict');
const fs = require('node:fs');
const vm = require('node:vm');
const source = fs.readFileSync(process.argv[1], 'utf8')
    .replace(/^import .*;$/gm, '')
    .replace('export default class Bridge', 'class Bridge');
for (const count of [1, 2, 4]) {
    let index = 0;
    let followed = null;
    const window = {
        get_workspace: () => workspaces[index],
        is_on_all_workspaces: () => false,
        change_workspace: workspace => { index = workspace.index(); },
    };
    const workspaces = Array.from({length: count}, (_, id) => ({
        index: () => id,
        activate_with_focus: (focused, timestamp) => {
            assert.equal(focused, window);
            assert.equal(timestamp, 123);
            followed = id;
        },
    }));
    const context = vm.createContext({
        Extension: class {},
        Main: {modalCount: 0, overview: {visible: false}},
        global: {
            display: {focus_window: window},
            workspace_manager: {
                n_workspaces: count,
                get_workspace_by_index: id => workspaces[id],
            },
            get_current_time: () => 123,
        },
    });
    vm.runInContext(source + '\nthis.bridge = new Bridge();', context);
    for (const [action, step] of [['moveWindowToNextDesktop', 1], ['moveWindowToPreviousDesktop', -1]]) {
        index = 0;
        for (let press = 0; press < count * 3; press++) {
            const expected = (index + step + count) % count;
            context.bridge._action(action);
            assert.equal(index, expected);
            assert.equal(followed, expected);
        }
    }
    window.is_on_all_workspaces = () => true;
    assert.throws(() => context.bridge._action('moveWindowToNextDesktop'), /all workspaces/);
    assert.throws(() => context.bridge._action('moveWindowToPreviousDesktop'), /all workspaces/);
}
'''
        result = subprocess.run(["node", "-e", script, str(extension)], capture_output=True, text=True)
        self.assertEqual(result.returncode, 0, result.stderr)

    def test_clipboard_changed_signal_emits_only_for_non_null_clipboard_owner(self):
        extension = Path(__file__).resolve().parents[4] / "crates/tecloid-core/assets/gnome-extension/tecloid@bozonx.dev/extension.js"
        script = r'''
const assert = require('node:assert/strict');
const fs = require('node:fs');
const vm = require('node:vm');
const source = fs.readFileSync(process.argv[1], 'utf8')
    .replace(/^import .*;$/gm, '')
    .replace('export default class Bridge', 'class Bridge');

const emitted = [];
let exportedXml = null;
let unexported = false;
const handlers = new Map();
let nextId = 1;
const makeSignalHost = () => ({
    connect(name, fn) {
        const id = nextId++;
        handlers.set(id, {name, fn});
        return id;
    },
    disconnect(id) {
        handlers.delete(id);
    },
});

const selection = makeSignalHost();
const display = Object.assign(makeSignalHost(), {
    focus_window: null,
    get_selection: () => selection,
});
const windowManager = makeSignalHost();
const sources = Object.assign(makeSignalHost(), {
    keyboardManager: makeSignalHost(),
});

const context = vm.createContext({
    Extension: class {},
    GLib: {uuid_string_random: () => 'test-uuid'},
    Meta: {SelectionType: {SELECTION_PRIMARY: 0, SELECTION_CLIPBOARD: 1, SELECTION_DND: 2}},
    Gio: {
        DBus: {session: {}},
        DBusExportedObject: {
            wrapJSObject(xml) {
                exportedXml = xml;
                return {
                    export() {},
                    unexport() { unexported = true; },
                    emit_signal(name, payload) { emitted.push([name, payload]); },
                };
            },
        },
    },
    Keyboard: {getInputSourceManager: () => sources},
    global: {display, window_manager: windowManager},
});

vm.runInContext(source + '\nthis.bridge = new Bridge();', context);
context.bridge.enable();
assert.ok(exportedXml.includes('<signal name="ClipboardChanged"/>'));

const ownerHandler = [...handlers.values()].find(h => h.name === 'owner-changed');
assert.ok(ownerHandler, 'owner-changed handler should be connected');
emitted.length = 0;

// Primary selection and null source must not emit ClipboardChanged.
ownerHandler.fn(selection, 0, {mime: 'text/plain'});
ownerHandler.fn(selection, 1, null);
assert.deepEqual(emitted, []);

// Non-null clipboard owner emits ClipboardChanged.
ownerHandler.fn(selection, 1, {mime: 'text/plain'});
assert.deepEqual(emitted, [['ClipboardChanged', null]]);

// disable() disconnects the owner-changed handler and unexports the object.
context.bridge.disable();
assert.equal(unexported, true);
assert.equal([...handlers.values()].filter(h => h.name === 'owner-changed').length, 0);
'''
        subprocess.run(["node", "-e", script, str(extension)], check=True, capture_output=True, text=True)

    def test_boundary_noops_and_app_launcher_toggle(self):
        extension = Path(__file__).resolve().parents[4] / "crates/tecloid-core/assets/gnome-extension/tecloid@bozonx.dev/extension.js"
        script = r'''
const assert = require('node:assert/strict');
const fs = require('node:fs');
const vm = require('node:vm');
const source = fs.readFileSync(process.argv[1], 'utf8')
    .replace(/^import .*;$/gm, '')
    .replace('export default class Bridge', 'class Bridge');

let activated = [];
let movedMonitors = [];
let overviewCalls = [];
const overview = {
    visible: false,
    dash: {showAppsButton: {checked: false}},
    showApps() { overviewCalls.push('showApps'); this.visible = true; this.dash.showAppsButton.checked = true; },
    hide() { overviewCalls.push('hide'); this.visible = false; this.dash.showAppsButton.checked = false; },
    toggle() { overviewCalls.push('toggle'); this.visible = !this.visible; },
};
const workspaces = [
    {activate: ts => activated.push([0, ts])},
    {activate: ts => activated.push([1, ts])},
];
let activeWorkspace = 0;
const window = {
    get_monitor: () => 0,
    move_to_monitor: m => movedMonitors.push(m),
};
const context = vm.createContext({
    Extension: class {},
    Main: {overview},
    global: {
        display: {
            focus_window: window,
            get_n_monitors: () => 1,
        },
        workspace_manager: {
            get_active_workspace_index: () => activeWorkspace,
            get_workspace_by_index: id => workspaces[id] ?? null,
        },
        get_current_time: () => 42,
    },
});
vm.runInContext(source + '\nthis.bridge = new Bridge();', context);

// Boundary desktop switches are no-ops instead of throwing.
context.bridge._action('switchToPreviousDesktop');
assert.deepEqual(activated, []);
activeWorkspace = 1;
context.bridge._action('switchToNextDesktop');
assert.deepEqual(activated, []);
context.bridge._action('switchToPreviousDesktop');
assert.deepEqual(activated, [[0, 42]]);

// Single-monitor screen moves are no-ops instead of throwing.
context.bridge._action('moveWindowToNextScreen');
context.bridge._action('moveWindowToPreviousScreen');
assert.deepEqual(movedMonitors, []);

// showAppLauncher toggles between opening apps and hiding the overview.
context.bridge._action('showAppLauncher');
context.bridge._action('showAppLauncher');
assert.deepEqual(overviewCalls, ['showApps', 'hide']);
'''
        subprocess.run(["node", "-e", script, str(extension)], check=True, capture_output=True, text=True)


if __name__ == "__main__":
    unittest.main()
