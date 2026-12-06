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
    if (parts.length === 0) return "Press a key combination.";
    const key = parts[parts.length - 1];
    const modifiers = parts.slice(0, -1);
    if (["Ctrl", "Alt", "Shift", "Super"].includes(key)) return "Add a key to the modifiers (for example S).";
    const standalone = /^F\d+$/.test(key) || key === "PrintScreen";
    if (modifiers.length === 0 && !standalone) return "Add a modifier key (Ctrl, Alt, Shift or the system key).";
    if (platform === "macos" && /^[345]$/.test(key) && modifiers.length === 2 && modifiers.includes("Shift") && modifiers.includes("Super")) {
      return formatAccelerator(accelerator, platform) + " is reserved by macOS for screenshots.";
    }
    return "";
  }

  /** Text field to the stored folder: blank means the default folder (null). */
  function folderFromText(text) {
    const t = String(text || "").trim();
    return t === "" ? null : t;
  }

  /** The settings object to send, from the saved one and the draft fields. */
  function buildSettings(saved, draft) {
    return {
      shortcut: draft.shortcut,
      save_folder: folderFromText(draft.folderText),
      format: draft.format,
      appearance: draft.appearance,
    };
  }

  function isDirty(saved, draft) {
    const next = buildSettings(saved, draft);
    return (
      next.shortcut !== saved.shortcut ||
      next.save_folder !== (saved.save_folder || null) ||
      next.format !== saved.format ||
      next.appearance !== saved.appearance
    );
  }

  /** Where an error from `set_settings` is shown: its own field, or the general line. */
  function errorSlot(error) {
    const known = ["shortcut", "save_folder"];
    if (error && typeof error === "object" && known.includes(error.field)) {
      return { slot: error.field, message: String(error.message || "") };
    }
    const message = error && typeof error === "object" ? error.message : error;
    return { slot: "general", message: String(message || "Something went wrong.") };
  }

  /** The `data-theme` to preview an appearance choice (system leaves it to the OS). */
  function themeAttribute(appearance) {
    return appearance === "light" || appearance === "dark" ? appearance : "";
  }

  const api = { keyFromCode, recordKey, formatAccelerator, shortcutProblem, folderFromText, buildSettings, isDirty, errorSlot, themeAttribute };
  if (typeof module !== "undefined" && module.exports) module.exports = api;
  else root.CeiboSettings = api;
})(typeof window !== "undefined" ? window : globalThis);
