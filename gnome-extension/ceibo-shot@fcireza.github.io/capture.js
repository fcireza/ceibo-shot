// Pure helpers (no GNOME imports) so they can be tested with `node --test`.

export const BINARY = 'ceibo-shot';
const TITLE = 'Ceibo Shot';

// What the app calls on GNOME Shell's bus name (ceibo-shot-core, gnome_extension).
export const OBJECT_PATH = '/dev/fcireza/CeiboShot/Extension';
export const IFACE = `<node><interface name="dev.fcireza.CeiboShot.Extension">
<method name="TakePicture">
<arg type="i" name="x" direction="out"/><arg type="i" name="y" direction="out"/>
<arg type="i" name="width" direction="out"/><arg type="i" name="height" direction="out"/>
<arg type="s" name="picture" direction="out"/>
</method></interface></node>`;

/** The app's single-instance name. */
export const APP_BUS_NAME = 'dev.fcireza.ceiboshot.SingleInstance';

/** Whether the bus connection `sender` belongs to the process of the running app: it holds its
 * bus name on another connection. `pidOf(name)` rejects for a name nobody owns. */
export async function isApp(sender, pidOf) {
    try {
        const [caller, app] = await Promise.all([pidOf(sender), pidOf(APP_BUS_NAME)]);
        return caller === app;
    } catch {
        return false;
    }
}

function isRectangle(monitor) {
    const {x, y, width, height} = monitor ?? {};
    return [x, y, width, height].every(Number.isInteger) && width > 0 && height > 0;
}

/** argv for Gio.Subprocess: no shell involved. `monitor` is the GNOME Shell monitor under the
 * pointer; without a whole rectangle the app picks the monitor itself. `picture` is the file name
 * of the picture taken of that monitor. */
export function captureArgv(binary = BINARY, monitor = null, picture = null) {
    if (!isRectangle(monitor))
        return [binary, '--capture'];
    const {x, y, width, height} = monitor;
    const name = picture ? `,${picture}` : '';
    return [binary, `--capture-at=${x},${y},${width},${height}${name}`];
}

/** GNOME 50 is Wayland only and its mutter no longer has is_wayland_compositor. */
export function isWaylandSession(meta) {
    return meta.is_wayland_compositor?.() ?? true;
}

/** The captures of the extension, one picture at a time. `take(monitor)` resolves to the file
 * name of the picture, and `launch(argv)` to false when the app did not get it.
 * - `launch`: started from the extension. On Wayland the picture first, then the launch of the
 *   app with its file name; without a picture, the plain launch. Calls made while a picture is
 *   being taken are ignored.
 * - `answer`: asked by the app. Resolves to `{area, picture}` or rejects. */
export function createCapture({wayland, monitor, take, launch, discard, log}) {
    let busy = false;
    return {
        async launch(cancelled) {
            if (busy)
                return;
            busy = true;
            try {
                const area = monitor();
                let picture = null;
                if (wayland && isRectangle(area)) {
                    try {
                        picture = await take(area);
                    } catch (e) {
                        log(e);
                    }
                }
                if (cancelled()) {
                    if (picture)
                        discard(picture);
                    return;
                }
                // Not awaited: the launched process may stay as the running app.
                launch(captureArgv(BINARY, area, picture)).then(ok => {
                    if (!ok && picture)
                        discard(picture);
                });
            } finally {
                busy = false;
            }
        },

        async answer(cancelled) {
            if (busy)
                throw new Error('a picture is already being taken');
            busy = true;
            try {
                const area = monitor();
                if (!isRectangle(area))
                    throw new Error('no monitor under the pointer');
                const picture = await take(area);
                if (cancelled()) {
                    discard(picture);
                    throw new Error('the extension was disabled');
                }
                return {area, picture};
            } finally {
                busy = false;
            }
        },
    };
}

/** Notice for a failure to start the process; `notFound`: the executable does not exist
 * (GLib.SpawnError.NOENT, or Gio.IOErrorEnum.NOT_FOUND on some GLib versions). */
export function noticeForError({notFound, message} = {}) {
    if (notFound) {
        return {
            title: TITLE,
            body: 'Ceibo Shot no está instalado o no está en tu PATH. Instalá Ceibo Shot para usar esta extensión.',
        };
    }
    return {title: TITLE, body: `No se pudo abrir Ceibo Shot: ${message || 'error desconocido'}`};
}

/** Notice for a finished process; null when it succeeded or was ended by a signal (logout,
 * or the app itself quitting when this launch became the running instance). */
export function noticeForExit({exited, status}) {
    if (!exited || status === 0)
        return null;
    return {title: TITLE, body: `Ceibo Shot terminó con el código ${status}.`};
}

// Gdk.ModifierType.SHIFT_MASK: Shift alone is not enough (it would take capital letters).
const SHIFT_MASK = 1;

/** Whether a parsed accelerator ([ok, key, mods] from Gtk.accelerator_parse) may become the
 * global shortcut: a bare key, or one with only Shift, would be grabbed everywhere. */
export function acceptShortcut([ok, key, mods]) {
    return Boolean(ok) && key !== 0 && (mods & ~SHIFT_MASK) !== 0;
}
