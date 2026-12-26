// A fixed D-Bus API; no evaluation of caller-supplied JavaScript.
import Gio from 'gi://Gio';
import GLib from 'gi://GLib';
import Meta from 'gi://Meta';
import St from 'gi://St';
import Clutter from 'gi://Clutter';
import Shell from 'gi://Shell';
import {Extension} from 'resource:///org/gnome/shell/extensions/extension.js';
import * as Main from 'resource:///org/gnome/shell/ui/main.js';
import * as Keyboard from 'resource:///org/gnome/shell/ui/status/keyboard.js';

const IFACE = 'dev.bozonx.Tecloid.Gnome';
const PATH = '/dev/bozonx/Tecloid/Gnome';
const XML = `<node><interface name="${IFACE}">
<method name="Snapshot"><arg type="b" direction="in"/><arg type="s" direction="out"/></method>
<method name="CommitText"><arg type="s" direction="in"/><arg type="s" direction="in"/></method>
<method name="Windows"><arg type="s" direction="out"/></method>
<method name="Activate"><arg type="s" direction="in"/></method>
<method name="MoveToCurrentWorkspace"><arg type="s" direction="in"/><arg type="b" direction="out"/></method>
<method name="Action"><arg type="s" direction="in"/></method>
<method name="ShowOsd"><arg type="s" direction="in"/></method>
<method name="ShowLayerHint"><arg type="s" direction="in"/><arg type="u" direction="in"/></method>
<signal name="Changed"/>
<signal name="ClipboardChanged"/>
</interface></node>`;

export default class Bridge extends Extension {
    enable() {
        this._epoch = GLib.uuid_string_random();
        this._externalId = null;
        this._sources = Keyboard.getInputSourceManager();
        this._object = Gio.DBusExportedObject.wrapJSObject(XML, this);
        this._object.export(Gio.DBus.session, PATH);
        this._focusId = global.display.connect('notify::focus-window', () => this._watchWindow());
        this._mapId = global.window_manager.connect('map', (_wm, actor) => {
            const window = actor?.meta_window;
            if (window?.get_wm_class() === 'dev.bozonx.tecloid.popup')
                this._centerPopup(window);
        });
        this._sourceId = this._sources.connect('current-source-changed', () => this._changed());
        this._listId = this._sources.connect('sources-changed', () => this._changed());
        this._keymapId = this._sources.keyboardManager?.connect?.('keymap-changed', () => this._changed());
        this._selection = global.display.get_selection?.() ?? null;
        this._selectionId = this._selection?.connect?.('owner-changed', (_selection, type, source) => {
            if (type === Meta.SelectionType.SELECTION_CLIPBOARD && source)
                this._object?.emit_signal('ClipboardChanged', null);
        }) ?? 0;
        this._windowSignals = [];
        this._watchWindow();
    }

    disable() {
        this._hideLayerHint();
        this._changed();
        this._disconnectWindow();
        if (this._selectionId)
            this._selection?.disconnect(this._selectionId);
        this._selectionId = 0;
        this._selection = null;
        global.display.disconnect(this._focusId);
        global.window_manager.disconnect(this._mapId);
        this._sources.disconnect(this._sourceId);
        this._sources.disconnect(this._listId);
        if (this._keymapId)
            this._sources.keyboardManager.disconnect(this._keymapId);
        this._object.unexport();
        this._object = null;
        this._sources = null;
    }

    ShowOsdAsync([text], invocation) {
        this._authorized(invocation, () => {
            const icon = new Gio.ThemedIcon({name: 'input-keyboard-symbolic'});
            const manager = Main.osdWindowManager;
            const monitor = global.display.get_current_monitor();
            if (manager.showOne)
                manager.showOne(monitor, icon, text, null, null);
            else
                manager.show(monitor, icon, text, null, null);
            return null;
        });
    }

    ShowLayerHintAsync([json, columns], invocation) {
        this._authorized(invocation, () => {
            const hint = JSON.parse(json);
            this._hideLayerHint();
            if (hint === null)
                return null;
            if (typeof hint.name !== 'string' || columns < 1 || columns > 12 ||
                ![hint.left, hint.right].every(keys => Array.isArray(keys) && keys.length <= 72 &&
                    keys.every(key => key === null ||
                        (typeof key?.label === 'string' && typeof key.action === 'string'))))
                throw new Error('Invalid layer hint grid');

            const palette = hint.palette;
            if (palette !== undefined &&
                !['surface', 'card', 'text', 'accent', 'border', 'divider'].every(
                    role => typeof palette?.[role] === 'string' && /^#[0-9a-f]{6}$/i.test(palette[role])))
                throw new Error('Invalid layer hint palette');

            const monitor = Main.layoutManager.focusMonitor ?? Main.layoutManager.currentMonitor;
            if (!monitor)
                return null;
            const keyWidth = Math.min(74, Math.floor((monitor.width - 80) / (2 * columns)));
            const panel = new St.BoxLayout({vertical: true, style_class: 'osd-window',
                style: 'spacing: 8px; padding: 12px; border-radius: 16px;' +
                    (palette ? `background-color: ${palette.surface}; color: ${palette.text}; border: 1px solid ${palette.divider};` : '')});
            this._layerHint = panel;
            panel.add_child(new St.Label({text: hint.name, x_align: Clutter.ActorAlign.CENTER}));
            const hands = new St.BoxLayout({style: 'spacing: 12px;'});
            panel.add_child(hands);
            for (const keys of [hint.left, hint.right]) {
                const hand = new St.BoxLayout({vertical: true, style: 'spacing: 4px;'});
                hands.add_child(hand);
                for (let offset = 0; offset < keys.length; offset += columns) {
                    const row = new St.BoxLayout({style: 'spacing: 4px;'});
                    hand.add_child(row);
                    for (const key of keys.slice(offset, offset + columns)) {
                        const cell = new St.BoxLayout({vertical: true, width: keyWidth, height: 40,
                            style: key ? 'border-radius: 4px; padding: 2px;' +
                                (palette ? `background-color: ${palette.card}; border: 1px solid ${palette.border};` :
                                    'background-color: rgba(128,128,128,0.25);') : ''});
                        row.add_child(cell);
                        if (key) {
                            cell.add_child(new St.Label({text: key.label, x_align: Clutter.ActorAlign.CENTER,
                                style: palette ? `color: ${palette.accent};` : null}));
                            if (key.action) {
                                cell.add_child(new St.Label({text: key.action, x_align: Clutter.ActorAlign.CENTER,
                                    style: 'font-size: 11px;'}));
                            }
                        }
                    }
                }
            }
            Main.uiGroup.add_child(panel);
            const [, width] = panel.get_preferred_width(-1);
            const [, height] = panel.get_preferred_height(width);
            panel.set_position(monitor.x + Math.round((monitor.width - width) / 2),
                monitor.y + monitor.height - height - 32);
            this._layerHintWatch = Gio.bus_watch_name_on_connection(Gio.DBus.session,
                invocation.get_sender(), Gio.BusNameWatcherFlags.NONE, null,
                () => this._hideLayerHint());
            return null;
        });
    }

    _hideLayerHint() {
        if (this._layerHintWatch) {
            Gio.bus_unwatch_name(this._layerHintWatch);
            this._layerHintWatch = 0;
        }
        this._layerHint?.destroy();
        this._layerHint = null;
    }

    _disconnectWindow() {
        for (const [window, id] of this._windowSignals)
            window.disconnect(id);
        this._windowSignals = [];
    }

    _watchWindow() {
        this._disconnectWindow();
        const window = global.display.focus_window;
        if (window) {
            if (window.get_wm_class() !== 'dev.bozonx.tecloid.popup')
                this._externalId = window.get_stable_sequence();
            for (const signal of ['notify::title', 'notify::fullscreen', 'position-changed', 'size-changed'])
                this._windowSignals.push([window, window.connect(signal, () => this._changed())]);
        }
        this._changed();
    }

    _changed() {
        this._object?.emit_signal('Changed', null);
    }

    // The bus authenticates the sender; check its Unix uid before exposing data
    // or manipulating the session. Never block the Shell on another D-Bus peer.
    _authorized(invocation, operation) {
        Gio.DBus.session.call('org.freedesktop.DBus', '/org/freedesktop/DBus',
            'org.freedesktop.DBus', 'GetConnectionUnixUser',
            new GLib.Variant('(s)', [invocation.get_sender()]),
            new GLib.VariantType('(u)'), Gio.DBusCallFlags.NONE, 1000, null,
            (connection, result) => {
                try {
                    const [uid] = connection.call_finish(result).deepUnpack();
                    if (uid !== new Gio.Credentials().get_unix_user() || !this._object)
                        throw new Error('Session user or extension is unavailable');
                    if (Main.sessionMode.isLocked || Main.sessionMode.isGreeter)
                        throw new Error('Session is locked');
                    invocation.return_value(operation());
                } catch (error) {
                    invocation.return_dbus_error(error.dbusName ?? `${IFACE}.Unavailable`, error.message);
                }
            });
    }

    _window(window, titles) {
        if (!window)
            return null;
        const app = Shell.WindowTracker.get_default().get_window_app(window);
        const rect = window.get_frame_rect();
        const monitor = Main.layoutManager.monitors[window.get_monitor()];
        return {
            windowId: `${this._epoch}:${window.get_stable_sequence()}`,
            appId: window.get_wm_class() ?? app?.get_id() ?? '',
            pid: window.get_pid(),
            title: titles ? window.get_title() ?? '' : '',
            fullscreen: window.is_fullscreen() || Boolean(window.get_frame_type() === Meta.FrameType.NONE && monitor &&
                rect.x <= monitor.x && rect.y <= monitor.y &&
                rect.x + rect.width >= monitor.x + monitor.width &&
                rect.y + rect.height >= monitor.y + monitor.height),
        };
    }

    SnapshotAsync([titles], invocation) {
        this._authorized(invocation, () => {
            const layouts = Object.values(this._sources.inputSources).map(source => {
                const [short, variant = ''] = source.xkbId.split('+');
                return {short, variant, index: source.index,
                    display: source.shortName, long: source.displayName};
            });
            const external = global.get_window_actors().map(actor => actor.meta_window)
                .find(window => window.get_stable_sequence() === this._externalId);
            return new GLib.Variant('(s)', [JSON.stringify({version: 1,
                window: this._window(Main.modalCount > 0 || Main.overview.visible
                    ? null : global.display.focus_window, titles),
                externalWindow: this._window(external, titles),
                layouts, current: this._sources.currentSource?.index ?? null,
                textKeymap: this._textKeymap(),
                workspace: global.workspace_manager.get_active_workspace_index()})]);
        });
    }

    _textKeymap() {
        const {currentSource, keyboardManager} = this._sources;
        const layout = keyboardManager?.currentLayout;
        // Use the Shell's rules only while its XKB source is applied.
        // An IBus engine, external keymap or group switch can change the result.
        if (currentSource?.type !== Keyboard.INPUT_SOURCE_TYPE_XKB ||
            !layout || layout.id !== currentSource.xkbId || keyboardManager.isExternal?.() !== false ||
            keyboardManager.displayName !== layout.displayName ||
            keyboardManager.shortName !== layout.shortName)
            return null;
        const rules = keyboardManager._currentKeymap;
        if (!rules)
            return null;
        const {layouts, variants, options, model} = rules;
        return {layouts, variants, options, model: model ?? '', group: layout.groupIndex};
    }

    CommitTextAsync([text, expectedWindow], invocation) {
        this._authorized(invocation, () => {
            const window = global.display.focus_window;
            if (!window || Main.modalCount || Main.overview.visible ||
                expectedWindow !== `${this._epoch}:${window.get_stable_sequence()}`) {
                const error = new Error('The destination window changed');
                error.dbusName = `${IFACE}.DestinationChanged`;
                throw error;
            }
            if (window.get_client_type() !== Meta.WindowClientType.WAYLAND || !Main.inputMethod.currentFocus) {
                const error = new Error('The focused field has no input method context');
                error.dbusName = `${IFACE}.NoInputContext`;
                throw error;
            }
            Main.inputMethod.commit(text);
            return null;
        });
    }

    WindowsAsync(_params, invocation) {
        this._authorized(invocation, () => new GLib.Variant('(s)', [JSON.stringify(
            global.get_window_actors().map(actor => actor.meta_window)
                .filter(window => !window.is_skip_taskbar())
                .map(window => this._window(window, true)))]));
    }

    ActivateAsync([title], invocation) {
        this._withCallerWindow(title, invocation, window => {
            if (window.get_wm_class() === 'dev.bozonx.tecloid.popup')
                this._centerPopup(window);
            Main.activateWindow(window);
            return null;
        });
    }

    _centerPopup(window) {
        const monitor = Main.layoutManager.currentMonitor ?? Main.layoutManager.focusMonitor;
        if (!monitor)
            return;
        const rect = window.get_frame_rect();
        if (rect.width <= 0 || rect.height <= 0)
            return;
        const x = monitor.x + Math.round((monitor.width - rect.width) / 2);
        const y = monitor.y + Math.round((monitor.height - rect.height) / 2);
        window.move_frame(false, x, y);
    }

    MoveToCurrentWorkspaceAsync([title], invocation) {
        this._withCallerWindow(title, invocation, window => {
            const workspace = global.workspace_manager.get_active_workspace();
            let reveal = window.minimized || global.display.focus_window !== window;
            if (!window.located_on_workspace(workspace)) {
                window.change_workspace(workspace);
                reveal = window.located_on_workspace(workspace);
            }
            if (reveal)
                Main.activateWindow(window);
            return new GLib.Variant('(b)', [reveal]);
        });
    }

    _withCallerWindow(title, invocation, operation) {
        Gio.DBus.session.call('org.freedesktop.DBus', '/org/freedesktop/DBus',
            'org.freedesktop.DBus', 'GetConnectionUnixProcessID',
            new GLib.Variant('(s)', [invocation.get_sender()]),
            new GLib.VariantType('(u)'), Gio.DBusCallFlags.NONE, 1000, null,
            (connection, result) => {
                try {
                    const [pid] = connection.call_finish(result).deepUnpack();
                    this._authorized(invocation, () => {
                        const window = global.get_window_actors().map(actor => actor.meta_window)
                            .find(w => w.get_pid() === pid && w.get_title() === title);
                        if (!window) {
                            const error = new Error('Caller window is not mapped');
                            error.dbusName = `${IFACE}.NotMapped`;
                            throw error;
                        }
                        return operation(window);
                    });
                } catch (error) {
                    invocation.return_dbus_error(`${IFACE}.Unavailable`, error.message);
                }
            });
    }

    ActionAsync([action], invocation) {
        if (action === 'turnOffScreen') {
            this._authorizedAsync(invocation, () => {
                // Mutter's display power-save mode 3 (off); any input wakes it.
                Gio.DBus.session.call('org.gnome.Mutter.DisplayConfig', '/org/gnome/Mutter/DisplayConfig',
                    'org.freedesktop.DBus.Properties', 'Set',
                    new GLib.Variant('(ssv)', ['org.gnome.Mutter.DisplayConfig', 'PowerSaveMode',
                        new GLib.Variant('i', 3)]),
                    null, Gio.DBusCallFlags.NONE, 2000, null,
                    (connection, result) => {
                        try {
                            connection.call_finish(result);
                            invocation.return_value(null);
                        } catch (error) {
                            invocation.return_dbus_error(`${IFACE}.Unavailable`, error.message);
                        }
                    });
            });
            return;
        }
        this._authorized(invocation, () => {
            this._action(action);
            return null;
        });
    }

    _authorizedAsync(invocation, operation) {
        Gio.DBus.session.call('org.freedesktop.DBus', '/org/freedesktop/DBus',
            'org.freedesktop.DBus', 'GetConnectionUnixUser',
            new GLib.Variant('(s)', [invocation.get_sender()]),
            new GLib.VariantType('(u)'), Gio.DBusCallFlags.NONE, 1000, null,
            (connection, result) => {
                try {
                    const [uid] = connection.call_finish(result).deepUnpack();
                    if (uid !== new Gio.Credentials().get_unix_user() || !this._object)
                        throw new Error('Session user or extension is unavailable');
                    if (Main.sessionMode.isLocked || Main.sessionMode.isGreeter)
                        throw new Error('Session is locked');
                    operation();
                } catch (error) {
                    invocation.return_dbus_error(error.dbusName ?? `${IFACE}.Unavailable`, error.message);
                }
            });
    }

    _action(action) {
        const match = /^(switchToDesktop|moveWindowToDesktop|switchToKeyboardLayout)([1-9][0-9]*)$/.exec(action);
        const window = Main.modalCount > 0 || Main.overview.visible
            ? null : global.display.focus_window;
        if (match) {
            const index = Number(match[2]) - 1;
            if (match[1] === 'switchToKeyboardLayout') {
                const source = this._sources.inputSources[index];
                if (!source || index >= 10)
                    throw new Error('Input source is unavailable');
                source.activate(true);
                return;
            }
            const workspace = global.workspace_manager.get_workspace_by_index(index);
            if (!workspace || index >= 20)
                throw new Error('Workspace is unavailable');
            if (match[1] === 'switchToDesktop')
                workspace.activate(global.get_current_time());
            else if (!window)
                throw new Error('No focused window');
            else if (window.is_on_all_workspaces())
                throw new Error('Window is on all workspaces');
            else
                window.change_workspace(workspace);
            return;
        }
        switch (action) {
        case 'showOverview': Main.overview.toggle(); return;
        case 'showAppLauncher':
            if (Main.overview.visible && Main.overview.dash?.showAppsButton?.checked)
                Main.overview.hide();
            else
                Main.overview.showApps();
            return;
        case 'switchToNextDesktop':
        case 'switchToPreviousDesktop': {
            const manager = global.workspace_manager;
            const step = action === 'switchToNextDesktop' ? 1 : -1;
            const target = manager.get_workspace_by_index(manager.get_active_workspace_index() + step);
            if (!target)
                return;
            target.activate(global.get_current_time());
            return;
        }
        case 'lockSession':
            if (!Main.screenShield)
                throw new Error('Screen locking is unavailable');
            Main.screenShield.lock(true);
            return;
        }
        if (!window)
            throw new Error('No focused window');
        switch (action) {
        case 'closeWindow': window.delete(global.get_current_time()); return;
        case 'minimizeWindow': window.minimize(); return;
        case 'maximizeWindow':
            if (typeof window.is_maximized !== 'function') {
                const both = Meta.MaximizeFlags.BOTH;
                if (window.get_maximized() === both)
                    window.unmaximize(both);
                else
                    window.maximize(both);
            } else if (window.is_maximized())
                window.unmaximize();
            else
                window.maximize();
            return;
        case 'maximizeWindowVertically':
        case 'maximizeWindowHorizontally': {
            // Partial maximization is public again only in some Mutter
            // releases; without it the action reports itself unsupported.
            const flags = Meta.MaximizeFlags;
            if (!flags)
                throw new Error('Unsupported action');
            const flag = action === 'maximizeWindowVertically'
                ? flags.VERTICAL
                : flags.HORIZONTAL;
            if (typeof window.get_maximized === 'function') {
                if (window.get_maximized() & flag)
                    window.unmaximize(flag);
                else
                    window.maximize(flag);
                return;
            }
            const api = ['get_maximize_flags', 'set_maximize_flags', 'set_unmaximize_flags'];
            if (api.some(method => typeof window[method] !== 'function'))
                throw new Error('Unsupported action');
            if (window.get_maximize_flags() & flag)
                window.set_unmaximize_flags(flag);
            else
                window.set_maximize_flags(flag);
            return;
        }
        case 'moveWindowToNextDesktop':
        case 'moveWindowToPreviousDesktop': {
            // Like KWin, wrap at either end and follow the moved window.
            const current = window.get_workspace();
            if (!current || window.is_on_all_workspaces())
                throw new Error('Window is on all workspaces');
            const step = action === 'moveWindowToNextDesktop' ? 1 : -1;
            const manager = global.workspace_manager;
            const count = manager.n_workspaces;
            if (count < 1)
                throw new Error('Workspace is unavailable');
            const next = manager.get_workspace_by_index((current.index() + step + count) % count);
            if (!next)
                throw new Error('Workspace is unavailable');
            window.change_workspace(next);
            next.activate_with_focus(window, global.get_current_time());
            return;
        }
        case 'moveWindowToNextScreen': {
            const count = global.display.get_n_monitors();
            if (count < 2)
                return;
            window.move_to_monitor((window.get_monitor() + 1) % count);
            return;
        }
        case 'moveWindowToPreviousScreen': {
            const count = global.display.get_n_monitors();
            if (count < 2)
                return;
            window.move_to_monitor((window.get_monitor() + count - 1) % count);
            return;
        }
        case 'keepWindowAbove':
            if (window.is_above()) window.unmake_above(); else window.make_above();
            return;
        default: throw new Error('Unsupported action');
        }
    }
}
