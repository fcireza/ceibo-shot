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
   * the app, which always sends all four).
   */
  const SWITCHES = { open_at_login: false, reveal_after_save: false, notify_saved: false, notify_copied: false };

  function switchValue(settings, key) {
    return typeof settings[key] === "boolean" ? settings[key] : SWITCHES[key];
  }

  /** The editable draft of the window, from the saved settings. */
  function draftFrom(saved) {
    const draft = {
      shortcut: saved.shortcut,
      folderText: saved.save_folder || "",
      format: saved.format,
      appearance: saved.appearance,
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

  const APPEARANCE_LABELS = { light: "Claro", system: "Auto", dark: "Oscuro" };

  /** The last folder name of a path typed with `/` or `\`, ignoring a trailing separator. */
  function folderName(path) {
    const parts = String(path || "").split(/[\\/]+/).filter(Boolean);
    return parts.length ? parts[parts.length - 1] : String(path || "");
  }

  /** The value each collapsed card shows next to its title. */
  function summaries(draft, platform) {
    const notices = [];
    if (draft.notify_saved) notices.push("Guardada");
    if (draft.notify_copied) notices.push("Copiada");
    const custom = folderFromText(draft.folderText);
    return {
      shortcut: formatAccelerator(draft.shortcut, platform),
      capture: String(draft.format).toUpperCase() + " · carpeta " + (custom ? folderName(custom) : "Ceibo Shot"),
      notices: notices.length ? notices.join(" · ") : "Solo fallos",
      general: (APPEARANCE_LABELS[draft.appearance] || APPEARANCE_LABELS.system) + (draft.open_at_login ? " · abre al iniciar" : ""),
    };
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

  const api = { keyFromCode, recordKey, formatAccelerator, shortcutProblem, folderFromText, draftFrom, buildSettings, isDirty, resetShortcut, blockView, createRefresher, isBusy, summaries, folderDisplay, withFolder, statusLine, errorSlot, themeAttribute };
  if (typeof module !== "undefined" && module.exports) module.exports = api;
  else root.CeiboSettings = api;
})(typeof window !== "undefined" ? window : globalThis);
