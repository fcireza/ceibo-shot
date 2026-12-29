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

import {
    IFACE, OBJECT_PATH, createCapture, isApp, isWaylandSession, noticeForError, noticeForExit,
} from './capture.js';

const KEY = 'capture-shortcut';
const ERROR = 'dev.fcireza.CeiboShot.Error.';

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

/** The process id behind a bus name; rejects when nobody owns it. */
function pidOf(connection, name, cancellable) {
    return new Promise((resolve, reject) => {
        connection.call(
            'org.freedesktop.DBus', '/org/freedesktop/DBus', 'org.freedesktop.DBus',
            'GetConnectionUnixProcessID', new GLib.Variant('(s)', [name]), new GLib.VariantType('(u)'),
            Gio.DBusCallFlags.NONE, -1, cancellable, (bus, result) => {
                try {
                    resolve(bus.call_finish(result).deepUnpack()[0]);
                } catch (e) {
                    reject(e);
                }
            });
    });
}

/** A menu that is closing (the app's tray menu that was just clicked) is still fading out and
 * would be in the picture: ends that now. Open menus stay. */
function finishClosingMenus() {
    for (const {menu} of Object.values(Main.panel.statusArea)) {
        if (menu && !menu.isOpen && menu.actor.visible)
            menu.close(BoxPointer.PopupAnimation.NONE);
    }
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
        const wayland = isWaylandSession(Meta);
        this._captures = createCapture({
            wayland,
            // currentMonitor is the one under the pointer.
            monitor: () => Main.layoutManager.currentMonitor,
            take: takePicture,
            launch: argv => this._launch(argv),
            discard: deletePicture,
            log: e => logError(e, 'Ceibo Shot: cannot take the picture'),
        });

        // On X11 the app takes its own pictures, without a sound.
        if (wayland) {
            this._exported = Gio.DBusExportedObject.wrapJSObject(IFACE, {
                TakePictureAsync: (_params, invocation) => this._answerApp(invocation)
                    .catch(e => logError(e, 'Ceibo Shot: cannot answer the app')),
            });
            this._exported.export(Gio.DBus.session, OBJECT_PATH);
        }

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
        this._exported?.unexport();
        this._exported = null;
        this._cancellable?.cancel();
        this._cancellable = null;
        this._button?.destroy();
        this._button = null;
        this._settings = null;
        this._captures = null;
    }

    _notify({title, body}) {
        Main.notify(title, body);
    }

    _capture() {
        const cancellable = this._cancellable;
        this._captures.launch(() => cancellable.is_cancelled())
            .catch(e => logError(e, 'Ceibo Shot: capture failed'));
    }

    /** `TakePicture`: only the running app may get a picture, so another program cannot take one
     * silently just by asking. */
    async _answerApp(invocation) {
        const cancellable = this._cancellable;
        const captures = this._captures;
        const bus = invocation.get_connection();
        const fail = (name, message) => invocation.return_dbus_error(`${ERROR}${name}`, message);
        if (!await isApp(invocation.get_sender(), name => pidOf(bus, name, cancellable))) {
            fail('AccessDenied', 'Only the Ceibo Shot app may ask for a picture');
            return;
        }
        try {
            // disable() may have run while the caller was being checked.
            if (cancellable.is_cancelled())
                throw new Error('the extension was disabled');
            finishClosingMenus();
            const {area, picture} = await captures.answer(() => cancellable.is_cancelled());
            const {x, y, width, height} = area;
            invocation.return_value(new GLib.Variant('(iiiis)', [x, y, width, height, picture]));
        } catch (e) {
            fail('Failed', e.message);
        }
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
