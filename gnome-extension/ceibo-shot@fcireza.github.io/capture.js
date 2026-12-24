// Pure helpers (no GNOME imports) so they can be tested with `node --test`.

export const BINARY = 'ceibo-shot';
const TITLE = 'Ceibo Shot';

/** argv for Gio.Subprocess: no shell involved. `monitor` is the GNOME Shell monitor under the
 * pointer; without a whole rectangle the app picks the monitor itself. */
export function captureArgv(binary = BINARY, monitor = null) {
    const {x, y, width, height} = monitor ?? {};
    if ([x, y, width, height].every(Number.isInteger) && width > 0 && height > 0)
        return [binary, `--capture-at=${x},${y},${width},${height}`];
    return [binary, '--capture'];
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
