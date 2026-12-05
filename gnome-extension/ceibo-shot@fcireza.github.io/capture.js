// Pure helpers (no GNOME imports) so they can be tested with `node --test`.

export const BINARY = "ceibo-shot";
const TITLE = "Ceibo Shot";

/** argv for Gio.Subprocess: no shell involved. */
export function captureArgv(binary = BINARY) {
  return [binary, "--capture"];
}

/** Notice for a failure to start the process; `notFound` is G_IO_ERROR_NOT_FOUND. */
export function noticeForError({ notFound, message } = {}) {
  if (notFound) {
    return {
      title: TITLE,
      body: "Ceibo Shot is not installed or is not in your PATH. Install Ceibo Shot to use this extension.",
    };
  }
  return { title: TITLE, body: `Could not start Ceibo Shot: ${message || "unknown error"}` };
}

/** Notice for a finished process; null when it succeeded. */
export function noticeForExit(status) {
  if (status === 0) return null;
  return { title: TITLE, body: `Ceibo Shot exited with status ${status}.` };
}
