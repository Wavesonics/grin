/* extension.js
 *
 * This program is free software: you can redistribute it and/or modify
 * it under the terms of the GNU General Public License as published by
 * the Free Software Foundation, either version 2 of the License, or
 * (at your option) any later version.
 *
 * This program is distributed in the hope that it will be useful,
 * but WITHOUT ANY WARRANTY; without even the implied warranty of
 * MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
 * GNU General Public License for more details.
 *
 * You should have received a copy of the GNU General Public License
 * along with this program.  If not, see <http://www.gnu.org/licenses/>.
 *
 * SPDX-License-Identifier: GPL-2.0-or-later
 * 
 * Author: Lorenzo Paderi
 */

import GLib from 'gi://GLib';
import Gio from 'gi://Gio';
import St from 'gi://St';
import Clutter from 'gi://Clutter';

import { Extension } from 'resource:///org/gnome/shell/extensions/extension.js';

// The current app ID, plus the original Smile's, so both can drive pastes.
const APP_IDS = [
    'com.darkrockstudios.apps.smile',
    'it.mijorus.smile',
];

// Window titles of Grin and of the original Smile.
const WINDOW_TITLES = ['Grin', 'Smile'];

const FOCUS_POLL_MS = 20;
const FOCUS_TIMEOUT_MS = 3000;
// Time for the newly focused app to restore focus to its text field.
const FOCUS_SETTLE_MS = 100;

export default class GrinExtension extends Extension {
    constructor(metadata) {
        // console.log('extension initialized');
        super(metadata);
        this.virtualKeyboard = null;
        this.clipboard = null;
        this.dbusSignalIds = [];
        this.timeouts = [];
        this.listenerId = 0;
    }

    getVirtualKeyboard() {
        if (this.virtualKeyboard) {
            return this.virtualKeyboard;
        }

        let deviceType = Clutter.InputDeviceType.KEYBOARD_DEVICE;
        this.virtualKeyboard = Clutter.get_default_backend().get_default_seat().create_virtual_device(deviceType);

        return this.virtualKeyboard;
    }

    disableTimeouts() {
        for (let t of this.timeouts) {
            GLib.Source.remove(t);
        }

        this.timeouts = [];
    }

    pasteEmoji(copiedText) {
        // Ctrl+V reads CLIPBOARD; setting it here does not depend on the app
        // still owning the selection.
        this.clipboard.set_text(St.ClipboardType.CLIPBOARD, copiedText);
        this.clipboard.get_text(St.ClipboardType.PRIMARY, (__, text) => {
            if (text !== copiedText) {
                this.clipboard.set_text(St.ClipboardType.PRIMARY, copiedText);
            }

            this.pasteWhenGrinLosesFocus();
        });
    }

    addTimeout(ms, callback) {
        const id = GLib.timeout_add(GLib.PRIORITY_DEFAULT, ms, () => {
            const again = callback();
            if (!again)
                this.timeouts = this.timeouts.filter(t => t !== id);
            return again;
        });
        this.timeouts.push(id);
    }

    // Grin signals before it quits, and its window can take a while to go away.
    // A Ctrl+V sent before then would land in Grin.
    pasteWhenGrinLosesFocus() {
        this.disableTimeouts();
        const deadline = GLib.get_monotonic_time() + FOCUS_TIMEOUT_MS * 1000;

        this.addTimeout(FOCUS_POLL_MS, () => {
            const focused = global.display.focus_window;
            if (focused && !this.isGrinWindow(focused)) {
                this.addTimeout(FOCUS_SETTLE_MS, () => this.sendCtrlV());
                return GLib.SOURCE_REMOVE;
            }
            if (GLib.get_monotonic_time() >= deadline) {
                console.warn('Grin: no other window took focus, not pasting');
                return GLib.SOURCE_REMOVE;
            }
            return GLib.SOURCE_CONTINUE;
        });
    }

    sendCtrlV() {
        const keyboard = this.getVirtualKeyboard();
        const notify = (key, state) =>
            keyboard.notify_keyval(Clutter.get_current_event_time(), key, state);

        notify(Clutter.KEY_Control_L, Clutter.KeyState.RELEASED);
        notify(Clutter.KEY_Control_L, Clutter.KeyState.PRESSED);
        notify(Clutter.KEY_v, Clutter.KeyState.PRESSED);

        // Not in this.timeouts: cancelling the release would leave Ctrl held.
        GLib.timeout_add(GLib.PRIORITY_DEFAULT, 50, () => {
            notify(Clutter.KEY_v, Clutter.KeyState.RELEASED);
            notify(Clutter.KEY_Control_L, Clutter.KeyState.RELEASED);
            return GLib.SOURCE_REMOVE;
        });
        return GLib.SOURCE_REMOVE;
    }

    isGrinWindow(window) {
        // GTK apps report a GTK application id; other toolkits only set the
        // Wayland app_id / WM_CLASS.
        const ids = [window.get_gtk_application_id(), window.get_wm_class()];
        return WINDOW_TITLES.includes(window.get_title()) && ids.some(id => APP_IDS.includes(id));
    }

    onNewWindowCreated(window) {
        if (this.isGrinWindow(window)) {
            // Mutter 49+ replaced raise_and_make_recent() with a per-workspace variant.
            if (window.raise_and_make_recent_on_workspace)
                window.raise_and_make_recent_on_workspace(global.workspace_manager.get_active_workspace());
            else
                window.raise_and_make_recent();
            window.make_above();
        }
    }

    enable() {
        this.clipboard = St.Clipboard.get_default();
        this.disableTimeouts();

        this.listenerId = global.display.connect('window-created', (_, window) => {
            window.get_compositor_private().connect('realize', () => {
                this.onNewWindowCreated(window)
            });
        })


        this.dbusSignalIds = APP_IDS.map(appId => Gio.DBus.session.signal_subscribe(
            null,
            appId,
            'CopiedEmoji',
            `/${appId.replaceAll('.', '/')}/actions`,
            null,
            Gio.DBusSignalFlags.NONE,
            (connection, sender_name, object_path, interface_name, signal_name, params) => {
                this.pasteEmoji(params.get_child_value(0).get_string()[0]);
            },
        ));
    }

    disable() {
        this.disableTimeouts();
        global.display.disconnect(this.listenerId);

        for (const id of this.dbusSignalIds) {
            Gio.DBus.session.signal_unsubscribe(id);
        }

        this.virtualKeyboard = null;
        this.clipboard = null;
        this.dbusSignalIds = [];
    }
}
