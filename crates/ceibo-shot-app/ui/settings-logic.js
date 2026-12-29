// Pure Settings-window logic, shared by the webview (window.CeiboSettings) and the Node tests.
(function (root) {
  "use strict";

  const MODIFIER_CODES = /^(Control|Alt|Shift|Meta|OS)(Left|Right)?$/;
  const NAMED_CODES = {
    Space: "Space",
    Enter: "Enter",
    NumpadEnter: "Enter",
    Tab: "Tab",
    ArrowUp: "ArrowUp",
    ArrowDown: "ArrowDown",
    ArrowLeft: "ArrowLeft",
    ArrowRight: "ArrowRight",
    Home: "Home",
    End: "End",
    PageUp: "PageUp",
    PageDown: "PageDown",
    Insert: "Insert",
    Delete: "Delete",
    PrintScreen: "PrintScreen",
  };

  /** The platform key name of `code` (layout independent: Option+S on a Mac types "ß"). */
  function keyFromCode(code) {
    let m = /^Key([A-Z])$/.exec(code || "");
    if (m) return m[1];
    m = /^Digit([0-9])$/.exec(code || "");
    if (m) return m[1];
    m = /^F([1-9]|1[0-9]|2[0-4])$/.exec(code || "");
    if (m) return "F" + m[1];
    return NAMED_CODES[code] || null;
  }

  /**
   * Reads a keydown into the stored shortcut form (`Ctrl+Alt+Shift+Super+Key`, the same order the
   * Rust side writes). `complete` is false while only modifiers are held; `key` is null then.
   * `cancel` is true for a bare Escape. An unsupported key is reported in `unsupported`.
   */
  function recordKey(e) {
    const mods = [];
    if (e.ctrlKey) mods.push("Ctrl");
    if (e.altKey) mods.push("Alt");
    if (e.shiftKey) mods.push("Shift");
    if (e.metaKey) mods.push("Super");
    const code = e.code || "";
    if (MODIFIER_CODES.test(code)) {
      return { complete: false, cancel: false, unsupported: false, accelerator: mods.join("+") };
    }
    if (code === "Escape" && mods.length === 0) {
      return { complete: false, cancel: true, unsupported: false, accelerator: "" };
    }
    const key = keyFromCode(code);
    if (!key) {
      return { complete: false, cancel: false, unsupported: true, accelerator: mods.join("+") };
    }
    return { complete: true, cancel: false, unsupported: false, accelerator: mods.concat(key).join("+") };
  }

  const MAC_KEYS = { ArrowUp: "↑", ArrowDown: "↓", ArrowLeft: "←", ArrowRight: "→", Enter: "↩", Tab: "⇥", Delete: "⌦" };

  /** The form shown to people: ⌥⌘S on macOS, Ctrl+Alt+S elsewhere (Win on Windows). */
  function formatAccelerator(accelerator, platform) {
    const parts = String(accelerator || "").split("+").filter(Boolean);
    if (parts.length === 0) return "";
    if (platform === "macos") {
      const symbols = { Ctrl: "⌃", Alt: "⌥", Shift: "⇧", Super: "⌘" };
      return parts.map((p) => symbols[p] || MAC_KEYS[p] || p).join("");
    }
    const system = platform === "windows" ? "Win" : "Super";
    return parts.map((p) => (p === "Super" ? system : p)).join("+");
  }

  /** Why a recorded combination is refused before asking the app, or "" when it may be tried. */
  function shortcutProblem(accelerator, platform) {
    const parts = String(accelerator || "").split("+").filter(Boolean);
    if (parts.length === 0) return "Presioná una combinación de teclas.";
    const key = parts[parts.length - 1];
    const modifiers = parts.slice(0, -1);
    if (["Ctrl", "Alt", "Shift", "Super"].includes(key)) return "Agregá una tecla a los modificadores (por ejemplo S).";
    const standalone = /^F\d+$/.test(key) || key === "PrintScreen";
    if (modifiers.length === 0 && !standalone) return "Agregá una tecla modificadora (Ctrl, Alt, Shift o la tecla del sistema).";
    if (platform === "macos" && /^[345]$/.test(key) && modifiers.length === 2 && modifiers.includes("Shift") && modifiers.includes("Super")) {
      return "macOS reserva " + formatAccelerator(accelerator, platform) + " para las capturas de pantalla.";
    }
    return "";
  }

  /** Text field to the stored folder: blank means the default folder (null). */
  function folderFromText(text) {
    const t = String(text || "").trim();
    return t === "" ? null : t;
  }

  /**
   * The options that are plain on/off switches, with the value an old settings file without
   * them reads as: off, the behavior before they existed (a new install gets its defaults from
   * the app, which always sends all of them). `check_updates_on_start` is the exception: a file
   * without it reads as on, like the app does.
   */
  const SWITCHES = { open_at_login: false, reveal_after_save: false, notify_saved: false, notify_copied: false, sound_enabled: false, check_updates_on_start: true };

  function switchValue(settings, key) {
    return typeof settings[key] === "boolean" ? settings[key] : SWITCHES[key];
  }

  /** The chosen sound name, or null (an old file has none: the system default is used). */
  function soundName(settings) {
    return typeof settings.sound_name === "string" && settings.sound_name !== "" ? settings.sound_name : null;
  }

  /** The editable draft of the window, from the saved settings. */
  function draftFrom(saved) {
    const draft = {
      shortcut: saved.shortcut,
      folderText: saved.save_folder || "",
      format: saved.format,
      appearance: saved.appearance,
      sound_name: soundName(saved),
    };
    Object.keys(SWITCHES).forEach((key) => { draft[key] = switchValue(saved, key); });
    return draft;
  }

  /** The settings object to send, from the saved one and the draft fields. */
  function buildSettings(saved, draft) {
    const next = {
      shortcut: draft.shortcut,
      save_folder: folderFromText(draft.folderText),
      format: draft.format,
      appearance: draft.appearance,
      sound_name: soundName(draft),
    };
    Object.keys(SWITCHES).forEach((key) => { next[key] = switchValue(draft, key); });
    return next;
  }

  function isDirty(saved, draft) {
    const next = buildSettings(saved, draft);
    return (
      next.shortcut !== saved.shortcut ||
      next.save_folder !== (saved.save_folder || null) ||
      next.format !== saved.format ||
      next.appearance !== saved.appearance ||
      next.sound_name !== soundName(saved) ||
      Object.keys(SWITCHES).some((key) => next[key] !== switchValue(saved, key))
    );
  }

  /** Reset: the draft with the platform default shortcut; nothing else changes. */
  function resetShortcut(draft, defaultShortcut) {
    return { ...draft, shortcut: defaultShortcut };
  }

  /** The "Faltan permisos / requisitos" block to draw, or null when nothing is missing. */
  function blockView(block) {
    if (!block || !Array.isArray(block.rows) || block.rows.length === 0) return null;
    return {
      title: block.title,
      rows: block.rows.map((row) => {
        const commands = Array.isArray(row.commands) ? row.commands : [];
        const action = row.action || null;
        return {
          id: row.id,
          title: row.title,
          help: row.help,
          commands,
          action,
          button: action === "open-screen-recording"
            ? { label: "Abrir Ajustes", aria: "Abrir Ajustes del Sistema: " + row.title }
            : null,
          copy: commands.length === 0
            ? null
            : {
                label: "Copiar",
                aria: (commands.length === 1 ? "Copiar el comando de " : "Copiar los comandos de ") + row.title,
                text: commands.join("\n"),
              },
        };
      }),
    };
  }

  /**
   * Guards the "Faltan permisos / requisitos" refreshes: `start()` returns an id, or null when
   * one is still running (a refresh that never answered stops blocking after `maxAgeMs`);
   * `finish(id)` is true only for the latest refresh, so stale answers are dropped.
   */
  function createRefresher(now, maxAgeMs) {
    let counter = 0;
    let running = null;
    return {
      start() {
        if (running !== null && now() - running.at < maxAgeMs) return null;
        counter += 1;
        running = { id: counter, at: now() };
        return counter;
      },
      finish(id) {
        if (id !== counter) return false;
        running = null;
        return true;
      },
    };
  }

  /** The app answers this when it skipped a refresh because another was running. */
  function isBusy(error) {
    return error === "busy";
  }

  /** The sound the select shows: the saved one, else the system default, else the first. */
  function soundChoice(draft, sounds, defaultName) {
    const list = Array.isArray(sounds) ? sounds : [];
    const name = soundName(draft);
    if (name !== null && list.includes(name)) return name;
    if (defaultName && list.includes(defaultName)) return defaultName;
    return list.length ? list[0] : null;
  }

  /** The draft with `name` as the sound. */
  function withSound(draft, name) {
    return { ...draft, sound_name: name || null };
  }

  /** What the sound row draws: the select, or why there is none. */
  function soundRow(view) {
    const hasSounds = Array.isArray(view.sounds) && view.sounds.length > 0;
    return { hasSounds, message: hasSounds ? "" : String(view.no_sounds_message || "") };
  }

  /** The version of an update waiting to be installed, or null. */
  function availableVersion(info) {
    return info && info.state && info.state.state === "available" ? String(info.state.version || "") : null;
  }

  /** The "Actualizaciones" sidebar entry; a "Nueva" badge while an update is available. */
  function updateEntry(info) {
    const entry = { id: "upd", label: "Actualizaciones" };
    if (availableVersion(info) !== null) {
      entry.badge = "Nueva";
      entry.badgeClass = "new";
      entry.badgeHelp = " versión disponible";
    }
    return entry;
  }

  /**
   * The sidebar entries in order. The permissions/requirements entry comes first, with the number
   * of missing rows, only while something is missing; the other sections always show.
   */
  function panes(block, updateInfo) {
    const list = [];
    if (block && Array.isArray(block.rows) && block.rows.length > 0) {
      const n = block.rows.length;
      const perm = block.kind === "permissions";
      list.push({
        id: "need",
        label: perm ? "Permisos" : "Requisitos",
        badge: String(n),
        badgeHelp: perm ? (n === 1 ? " permiso falta" : " permisos faltan") : (n === 1 ? " requisito falta" : " requisitos faltan"),
      });
    }
    list.push(
      { id: "general", label: "General" },
      { id: "capture", label: "Al capturar" },
      { id: "notices", label: "Notificaciones" },
      updateEntry(updateInfo),
      { id: "about", label: "Acerca de" },
    );
    return list;
  }

  /**
   * What the "Actualizaciones" pane draws for `info` (the app's `Info`, or null before it
   * answers): the version row with "Buscar actualizaciones", one status card, an optional
   * action button, the notes and the hint of installs that do not update themselves. Every
   * decision about which control shows and whether it is enabled is here.
   */
  function updatePane(info) {
    if (!info || !info.state) {
      return { version: "", check: { show: false, label: "Buscar actualizaciones", enabled: false }, card: null, action: null, notes: "", hint: null };
    }
    const st = info.state;
    const busy = st.state === "checking" || st.state === "installing";
    const check = {
      show: Boolean(info.can_check) && st.state !== "installed",
      label: st.state === "checking" ? "Buscando…" : "Buscar actualizaciones",
      enabled: !busy,
    };
    const hint = hintView(info.hint);
    let card = null;
    let action = null;
    let notes = "";
    switch (st.state) {
      case "disabled":
        // A build without a key says so; an install that only shows the hint needs no card.
        if (!info.enabled || !hint) {
          card = { kind: "disabled", role: null, title: String(info.disabled_message || DISABLED_MESSAGE), detail: "" };
        }
        break;
      case "not_checked":
        card = { kind: "unchecked", role: null, title: "Todavía no se buscaron actualizaciones", detail: "" };
        break;
      case "checking":
        card = { kind: "checking", role: "status", title: "Buscando actualizaciones…", detail: "Consultando github.com/fcireza/ceibo-shot." };
        break;
      case "up_to_date":
        card = { kind: "uptodate", role: null, title: "Ceibo Shot está al día", detail: "" };
        break;
      case "available":
        card = {
          kind: "avail",
          role: null,
          title: "Hay una versión nueva: " + st.version,
          detail: info.can_install
            ? "Se descarga e instala sola; Ceibo Shot se reinicia al terminar."
            : "Esta copia no se actualiza sola: seguí los pasos de abajo.",
        };
        notes = st.notes ? String(st.notes) : "";
        if (info.can_install) action = { id: "install", label: "Instalar y reiniciar", enabled: true, primary: true };
        break;
      case "installing":
        card = { kind: "installing", role: "status", title: "Instalando la actualización…", detail: "No cierres Ceibo Shot hasta que termine." };
        if (info.can_install) action = { id: "install", label: "Instalando…", enabled: false, primary: true };
        break;
      case "installed":
        card = { kind: "installed", role: "status", title: "Versión " + st.version + " instalada", detail: ["Reiniciá Ceibo Shot para usarla.", info.installed_note].filter(Boolean).join(" ") };
        action = { id: "restart", label: "Reiniciar ahora", enabled: true, primary: true };
        break;
      case "error":
      case "check_failed": {
        const title = st.state === "error" ? "No se pudo completar la actualización" : "No se pudo buscar actualizaciones";
        card = { kind: "err", role: "alert", title, detail: String(st.message || "") };
        if (info.can_check) action = { id: "retry", label: "Reintentar", enabled: true, primary: false };
        break;
      }
      default:
        break;
    }
    return { version: "Ceibo Shot " + String(info.version || ""), check, card, action, notes, hint };
  }

  /** The hint of an install that cannot update itself: text, commands with their Copiar, the link. */
  function hintView(hint) {
    if (!hint) return null;
    const commands = Array.isArray(hint.commands) ? hint.commands : [];
    return {
      text: String(hint.text || ""),
      commands: commands.map((text) => ({ text, copy: { label: "Copiar", aria: "Copiar el comando: " + text } })),
      link: hint.link ? { id: hint.link, text: "Abrir las versiones en GitHub", aria: "Abrir las versiones de Ceibo Shot en GitHub (se abre en el navegador)" } : null,
    };
  }

  /**
   * The section to show. Something missing selects its entry until the person picks another
   * section; an entry that went away (the permission was granted) falls back to General.
   */
  function currentPane(current, hasMissing, userPicked) {
    if (hasMissing && !userPicked) return "need";
    if (current === "need" && !hasMissing) return "general";
    return current;
  }

  /** The entry a navigation key moves to (wrapping), or null for any other key. */
  function paneAfterKey(ids, current, key) {
    if (!ids.length) return null;
    const at = ids.indexOf(current);
    if (key === "Home") return ids[0];
    if (key === "End") return ids[ids.length - 1];
    if (key === "ArrowDown" || key === "ArrowRight") return ids[(at + 1) % ids.length];
    if (key === "ArrowUp" || key === "ArrowLeft") return ids[(at <= 0 ? ids.length : at) - 1];
    return null;
  }

  /** The section that holds the field of an error slot, so an error never hides. */
  function paneForSlot(slot) {
    return { shortcut: "general", save_folder: "capture" }[slot] || null;
  }

  /** The theme icon buttons: value, accessible name and whether it is the chosen one. */
  function themeButtons(appearance) {
    return [
      { value: "light", label: "Claro" },
      { value: "system", label: "Auto: sigue al sistema" },
      { value: "dark", label: "Oscuro" },
    ].map((b) => ({ ...b, pressed: b.value === appearance }));
  }

  /** The rows of "Acerca de"; `link` is the id the app opens in the browser; `name` is its accessible name when the text alone is not enough. */
  function aboutRows(version) {
    return [
      { label: "Versión", text: String(version || "") },
      { label: "Repositorio", link: "repository", text: "github.com/fcireza/ceibo-shot" },
      { label: "Licencia", text: "MIT" },
      { label: "Proyecto hermano", help: "Ceibo Cap, el grabador de pantalla de un clic.", link: "ceibo-cap", text: "github.com/fcireza/ceibo-cap" },
    ];
  }

  /** What the "Guardar en" row shows: the chosen folder, else the default one. */
  function folderDisplay(draft, defaultFolder) {
    const custom = folderFromText(draft.folderText);
    return { path: custom || defaultFolder || "", custom: custom !== null };
  }

  /** The draft with `path` as the save folder; null goes back to the default folder. */
  function withFolder(draft, path) {
    return { ...draft, folderText: path || "" };
  }

  /** The footer status line: unsaved changes win, then "just saved", then nothing to save. */
  function statusLine(dirty, justSaved) {
    if (dirty) return { kind: "dirty", text: "Cambios sin guardar" };
    if (justSaved) return { kind: "saved", text: "Guardado. Se aplica en la próxima captura." };
    return { kind: "clean", text: "Sin cambios" };
  }

  /** Where an error from `set_settings` is shown: its own field, or the general line. */
  function errorSlot(error) {
    const known = ["shortcut", "save_folder"];
    if (error && typeof error === "object" && known.includes(error.field)) {
      return { slot: error.field, message: String(error.message || "") };
    }
    const message = error && typeof error === "object" ? error.message : error;
    return { slot: "general", message: String(message || "Algo salió mal.") };
  }

  /** The `data-theme` to preview an appearance choice (system leaves it to the OS). */
  function themeAttribute(appearance) {
    return appearance === "light" || appearance === "dark" ? appearance : "";
  }

  // The element that shows a field's error; the folder row's id is "folder-error".
  const ERROR_IDS = { shortcut: "shortcut-error", save_folder: "folder-error", general: "general-error" };
  function errorElementId(slot) {
    return ERROR_IDS[slot] || "general-error";
  }

  const DISABLED_MESSAGE = "Las actualizaciones no están disponibles en esta compilación";

  const api = { updatePane, availableVersion, errorElementId, keyFromCode, recordKey, formatAccelerator, shortcutProblem, folderFromText, draftFrom, buildSettings, isDirty, resetShortcut, blockView, createRefresher, isBusy, folderDisplay, withFolder, statusLine, errorSlot, themeAttribute, soundChoice, withSound, soundRow, panes, currentPane, paneAfterKey, paneForSlot, themeButtons, aboutRows };
  if (typeof module !== "undefined" && module.exports) module.exports = api;
  else root.CeiboSettings = api;
})(typeof window !== "undefined" ? window : globalThis);
