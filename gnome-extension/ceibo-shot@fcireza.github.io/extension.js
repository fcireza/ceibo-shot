import Clutter from 'gi://Clutter';
import Gio from 'gi://Gio';
import GLib from 'gi://GLib';
import GObject from 'gi://GObject';
import Meta from 'gi://Meta';
import Shell from 'gi://Shell';
import St from 'gi://St';

import {Extension} from 'resource:///org/gnome/shell/extensions/extension.js';
import * as BoxPointer from 'resource:///org/gnome/shell/ui/boxpointer.js';
import * as Main from 'resource:///org/gnome/shell/ui/main.js';
import * as PanelMenu from 'resource:///org/gnome/shell/ui/panelMenu.js';

import {createCapture, isWaylandSession, noticeForError, noticeForExit} from './capture.js';

const KEY = 'capture-shortcut';

// The app looks for the picture here (ceibo-shot-core, picture::DIR).
const picturePath = name => `${GLib.getenv('XDG_RUNTIME_DIR')}/ceibo-shot/${name}`;

function deletePicture(name) {
    try {
        Gio.File.new_for_path(picturePath(name)).delete(null);
    } catch (e) {
        // Already deleted by the app.
        if (!e.matches?.(Gio.IOErrorEnum, Gio.IOErrorEnum.NOT_FOUND))
            logError(e, 'Ceibo Shot: cannot delete the picture');
    }
}

/** Takes the picture of `monitor` inside GNOME Shell (no sound, no flash, no cursor) into a new
 * file only the user can read, and resolves to its name. */
function takePicture({x, y, width, height}) {
    return new Promise((resolve, reject) => {
        if (!GLib.getenv('XDG_RUNTIME_DIR'))
            throw new Error('XDG_RUNTIME_DIR is not set');
        const name = `${GLib.uuid_string_random()}.png`;
        const path = picturePath(name);
        const dir = GLib.path_get_dirname(path);
        if (GLib.mkdir_with_parents(dir, 0o700) !== 0 || GLib.chmod(dir, 0o700) !== 0)
            throw new Error(`cannot create ${dir}`);
        // create() fails on an existing file; PRIVATE makes it 0600.
        const stream = Gio.File.new_for_path(path).create(Gio.FileCreateFlags.PRIVATE, null);
        const fail = e => {
            try {
                stream.close(null);
            } catch {
                // The file is deleted anyway.
            }
            deletePicture(name);
            reject(e);
        };
        try {
            new Shell.Screenshot().screenshot_area(x, y, width, height, stream, (shooter, result) => {
                try {
                    // A failed write is only told by the result, without an error.
                    const [ok] = shooter.screenshot_area_finish(result);
                    if (!ok)
                        throw new Error('GNOME Shell could not write the picture');
                    stream.close(null);
                    resolve(name);
                } catch (e) {
                    fail(e);
                }
            });
        } catch (e) {
            fail(e);
        }
    });
}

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
          this.menu.addAction('Capturar área', () => this._startCapture());
          this.menu.addAction('Ajustes del atajo…', () => extension.openPreferences());
      }

      // Primary click captures; any other button opens the menu (the menu handles the keyboard).
      vfunc_event(event) {
          if (event.type() === Clutter.EventType.BUTTON_PRESS) {
              if (event.get_button() === Clutter.BUTTON_PRIMARY)
                  this._startCapture();
              else
                  this.menu.toggle();

              return Clutter.EVENT_STOP;
          }
          return super.vfunc_event(event);
      }

      _startCapture() {
          // At once: the menu closes after its action runs, and would be in the picture.
          this.menu.close(BoxPointer.PopupAnimation.NONE);
          this._onCapture();
      }
  }
);

export default class CeiboShotExtension extends Extension {
    enable() {
        this._cancellable = new Gio.Cancellable();
        this._settings = this.getSettings();
        this._takeAndLaunch = createCapture({
            wayland: isWaylandSession(Meta),
            // currentMonitor is the one under the pointer.
            monitor: () => Main.layoutManager.currentMonitor,
            take: takePicture,
            launch: argv => this._launch(argv),
            discard: deletePicture,
            log: e => logError(e, 'Ceibo Shot: cannot take the picture'),
        });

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
        this._takeAndLaunch = null;
    }

    _notify({title, body}) {
        Main.notify(title, body);
    }

    _capture() {
        const cancellable = this._cancellable;
        this._takeAndLaunch(() => cancellable.is_cancelled())
            .catch(e => logError(e, 'Ceibo Shot: capture failed'));
    }

    /** Resolves to false when the app could not be started or ended in failure. */
    _launch(argv) {
        let proc;
        try {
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
            return Promise.resolve(false);
        }
        return new Promise(resolve => {
            proc.wait_async(this._cancellable, (p, res) => {
                try {
                    p.wait_finish(res);
                } catch {
                    resolve(true); // cancelled by disable(); the app keeps running on its own
                    return;
                }
                const exited = p.get_if_exited();
                const notice = noticeForExit({exited, status: exited ? p.get_exit_status() : 0});
                if (notice)
                    this._notify(notice);
                resolve(p.get_successful());
            });
        });
    }
}
