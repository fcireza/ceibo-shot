import Clutter from 'gi://Clutter';
import Gio from 'gi://Gio';
import GLib from 'gi://GLib';
import GObject from 'gi://GObject';
import Meta from 'gi://Meta';
import Shell from 'gi://Shell';
import St from 'gi://St';

import {Extension} from 'resource:///org/gnome/shell/extensions/extension.js';
import * as Main from 'resource:///org/gnome/shell/ui/main.js';
import * as PanelMenu from 'resource:///org/gnome/shell/ui/panelMenu.js';

import {BINARY, captureArgv, noticeForError, noticeForExit} from './capture.js';

const KEY = 'capture-shortcut';

// The class keeps its own name: GObject.registerClass derives the GType name from it. ESLint 10's no-shadow
// flags it as shadowing the constant it is assigned to.
const CeiboButton = GObject.registerClass(
  // eslint-disable-next-line no-shadow
  class CeiboButton extends PanelMenu.Button {
      _init(extension, onCapture) {
          super._init(0.0, 'Ceibo Shot');
          this._onCapture = onCapture;
          this.add_child(
              new St.Icon({
                  gicon: Gio.icon_new_for_string(`${extension.path}/icons/ceibo-shot.svg`),
                  style_class: 'system-status-icon',
              })
          );
          this.menu.addAction('Capturar área', () => onCapture());
          this.menu.addAction('Ajustes del atajo…', () => extension.openPreferences());
      }

      // Primary click captures; any other button opens the menu (the menu handles the keyboard).
      vfunc_event(event) {
          if (event.type() === Clutter.EventType.BUTTON_PRESS) {
              if (event.get_button() === Clutter.BUTTON_PRIMARY)
                  this._onCapture();
              else
                  this.menu.toggle();

              return Clutter.EVENT_STOP;
          }
          return super.vfunc_event(event);
      }
  }
);

export default class CeiboShotExtension extends Extension {
    enable() {
        this._cancellable = new Gio.Cancellable();
        this._settings = this.getSettings();

        this._button = new CeiboButton(this, () => this._capture());
        Main.panel.addToStatusArea(this.uuid, this._button);

        Main.wm.addKeybinding(
            KEY,
            this._settings,
            Meta.KeyBindingFlags.NONE,
            Shell.ActionMode.NORMAL | Shell.ActionMode.OVERVIEW,
            () => this._capture()
        );
    }

    disable() {
        Main.wm.removeKeybinding(KEY);
        this._cancellable?.cancel();
        this._cancellable = null;
        this._button?.destroy();
        this._button = null;
        this._settings = null;
    }

    _notify({title, body}) {
        Main.notify(title, body);
    }

    _capture() {
        let proc;
        try {
            // currentMonitor is the one under the pointer.
            const argv = captureArgv(BINARY, Main.layoutManager.currentMonitor);
            proc = Gio.Subprocess.new(argv, Gio.SubprocessFlags.NONE);
        } catch (e) {
            this._notify(
                noticeForError({
                    // A missing executable is a spawn error (NOENT) or, on some GLib versions, NOT_FOUND.
                    notFound:
            (e.matches?.(GLib.SpawnError, GLib.SpawnError.NOENT) ?? false) ||
            (e.matches?.(Gio.IOErrorEnum, Gio.IOErrorEnum.NOT_FOUND) ?? false),
                    message: e.message,
                })
            );
            return;
        }
        const cancellable = this._cancellable;
        proc.wait_async(cancellable, (p, res) => {
            try {
                p.wait_finish(res);
            } catch {
                return; // cancelled by disable(); the app keeps running on its own
            }
            const exited = p.get_if_exited();
            const notice = noticeForExit({exited, status: exited ? p.get_exit_status() : 0});
            if (notice)
                this._notify(notice);
        });
    }
}
