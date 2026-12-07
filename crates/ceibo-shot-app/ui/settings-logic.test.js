const test = require("node:test");
const assert = require("node:assert/strict");
const S = require("./settings-logic.js");

const ev = (code, mods = {}) => ({ code, ctrlKey: false, altKey: false, shiftKey: false, metaKey: false, ...mods });

test("recording uses the key code, not the typed character (Option+S types a different character on a Mac)", () => {
  const r = S.recordKey(ev("KeyS", { altKey: true, metaKey: true }));
  assert.deepEqual(r, { complete: true, cancel: false, unsupported: false, accelerator: "Alt+Super+S" });
});

test("modifiers are written in the stored order whatever the event order", () => {
  const r = S.recordKey(ev("Digit4", { metaKey: true, shiftKey: true, ctrlKey: true, altKey: true }));
  assert.equal(r.accelerator, "Ctrl+Alt+Shift+Super+4");
});

test("holding only modifiers is not complete", () => {
  const r = S.recordKey(ev("AltLeft", { altKey: true }));
  assert.equal(r.complete, false);
  assert.equal(r.accelerator, "Alt");
  assert.equal(S.recordKey(ev("MetaRight", { metaKey: true })).complete, false);
});

test("a bare Escape cancels recording; Escape with a modifier is an unsupported key", () => {
  assert.equal(S.recordKey(ev("Escape")).cancel, true);
  const r = S.recordKey(ev("Escape", { ctrlKey: true }));
  assert.equal(r.cancel, false);
  assert.equal(r.unsupported, true);
});

test("function, named and unknown keys", () => {
  assert.equal(S.recordKey(ev("F12", { ctrlKey: true })).accelerator, "Ctrl+F12");
  assert.equal(S.recordKey(ev("F24")).accelerator, "F24");
  assert.equal(S.recordKey(ev("F25")).unsupported, true);
  assert.equal(S.recordKey(ev("PrintScreen")).accelerator, "PrintScreen");
  assert.equal(S.recordKey(ev("ArrowUp", { ctrlKey: true })).accelerator, "Ctrl+ArrowUp");
  assert.equal(S.recordKey(ev("Backquote", { ctrlKey: true })).unsupported, true);
});

test("display form per platform", () => {
  assert.equal(S.formatAccelerator("Alt+Super+S", "macos"), "⌥⌘S");
  assert.equal(S.formatAccelerator("Ctrl+Alt+Shift+Super+ArrowUp", "macos"), "⌃⌥⇧⌘↑");
  assert.equal(S.formatAccelerator("Ctrl+Alt+S", "linux"), "Ctrl+Alt+S");
  assert.equal(S.formatAccelerator("Super+S", "windows"), "Win+S");
  assert.equal(S.formatAccelerator("Super+S", "linux"), "Super+S");
  assert.equal(S.formatAccelerator("", "linux"), "");
});

test("shortcut problems are caught before asking the app", () => {
  assert.equal(S.shortcutProblem("", "linux"), "Presioná una combinación de teclas.");
  assert.equal(S.shortcutProblem("Ctrl+Alt", "linux"), "Agregá una tecla a los modificadores (por ejemplo S).");
  assert.equal(S.shortcutProblem("S", "linux"), "Agregá una tecla modificadora (Ctrl, Alt, Shift o la tecla del sistema).");
  assert.equal(S.shortcutProblem("F5", "linux"), "");
  assert.equal(S.shortcutProblem("Shift+Super+4", "macos"), "macOS reserva ⇧⌘4 para las capturas de pantalla.");
  assert.equal(S.shortcutProblem("Shift+Super+3", "macos"), "macOS reserva ⇧⌘3 para las capturas de pantalla.");
  assert.equal(S.shortcutProblem("Shift+Super+4", "linux"), "");
  assert.equal(S.shortcutProblem("Ctrl+Shift+Super+4", "macos"), "");
  assert.equal(S.shortcutProblem("Alt+Super+S", "macos"), "");
});

test("a blank folder means the default", () => {
  assert.equal(S.folderFromText("   "), null);
  assert.equal(S.folderFromText(" /tmp/shots "), "/tmp/shots");
  assert.equal(S.folderFromText(undefined), null);
});

const SAVED = {
  shortcut: "Ctrl+Alt+S",
  save_folder: null,
  format: "png",
  appearance: "system",
  open_at_login: false,
  reveal_after_save: true,
  notify_saved: true,
  notify_copied: false,
  sound_enabled: false,
  sound_name: null,
};

test("the draft starts from the saved settings, with a blank folder text for the default", () => {
  assert.deepEqual(S.draftFrom(SAVED), {
    shortcut: "Ctrl+Alt+S",
    folderText: "",
    format: "png",
    appearance: "system",
    open_at_login: false,
    reveal_after_save: true,
    notify_saved: true,
    notify_copied: false,
    sound_enabled: false,
    sound_name: null,
  });
  assert.equal(S.draftFrom({ ...SAVED, save_folder: "/tmp" }).folderText, "/tmp");
});

test("dirty tracking compares the draft with the saved settings", () => {
  const saved = SAVED;
  const draft = S.draftFrom(saved);
  assert.equal(S.isDirty(saved, draft), false);
  assert.equal(S.isDirty(saved, { ...draft, format: "jpg" }), true);
  assert.equal(S.isDirty(saved, { ...draft, folderText: "/tmp" }), true);
  assert.equal(S.isDirty({ ...saved, save_folder: "/tmp" }, { ...draft, folderText: " /tmp " }), false);
  for (const key of ["open_at_login", "reveal_after_save", "notify_saved", "notify_copied", "sound_enabled"]) {
    assert.equal(S.isDirty(saved, { ...draft, [key]: !saved[key] }), true, key);
  }
  assert.deepEqual(S.buildSettings(saved, { ...draft, folderText: "/tmp", appearance: "dark", open_at_login: true, notify_copied: true }), {
    shortcut: "Ctrl+Alt+S",
    save_folder: "/tmp",
    format: "png",
    appearance: "dark",
    open_at_login: true,
    reveal_after_save: true,
    notify_saved: true,
    notify_copied: true,
    sound_enabled: false,
    sound_name: null,
  });
});

test("an old settings object without the new options reads as off (the old behavior) and is not dirty", () => {
  const old = { shortcut: "Ctrl+Alt+S", save_folder: null, format: "png", appearance: "system" };
  const draft = S.draftFrom(old);
  for (const key of ["open_at_login", "reveal_after_save", "notify_saved", "notify_copied", "sound_enabled"]) {
    assert.equal(draft[key], false, key);
  }
  assert.equal(draft.sound_name, null);
  assert.equal(S.isDirty(old, draft), false);
  // Turning one on is a change; the built settings carry all four.
  assert.equal(S.isDirty(old, { ...draft, reveal_after_save: true }), true);
  assert.deepEqual(S.buildSettings(old, draft), { ...old, open_at_login: false, reveal_after_save: false, notify_saved: false, notify_copied: false, sound_enabled: false, sound_name: null });
});

test("Reset puts the platform default shortcut in the draft and touches nothing else", () => {
  const draft = { ...S.draftFrom(SAVED), shortcut: "Ctrl+Shift+F9", format: "jpg" };
  assert.deepEqual(S.resetShortcut(draft, "Ctrl+Alt+S"), { ...draft, shortcut: "Ctrl+Alt+S" });
  assert.equal(draft.shortcut, "Ctrl+Shift+F9");
  assert.equal(S.isDirty({ ...SAVED, shortcut: "Ctrl+Shift+F9" }, S.resetShortcut(S.draftFrom({ ...SAVED, shortcut: "Ctrl+Shift+F9" }), "Ctrl+Alt+S")), true);
});

test("Reset is dirty only when the default shortcut differs from the saved one", () => {
  const same = S.resetShortcut(S.draftFrom(SAVED), "Ctrl+Alt+S");
  assert.equal(S.isDirty(SAVED, same), false);
  const moved = { ...SAVED, shortcut: "Ctrl+Shift+F9" };
  assert.equal(S.isDirty(moved, S.resetShortcut(S.draftFrom(moved), "Ctrl+Alt+S")), true);
  assert.equal(S.isDirty(moved, S.resetShortcut(S.draftFrom(moved), "Ctrl+Shift+F9")), false);
});

test("the refresher skips a refresh while one runs and ignores stale answers", () => {
  let now = 1000;
  const r = S.createRefresher(() => now, 5000);
  const first = r.start();
  assert.notEqual(first, null);
  assert.equal(r.start(), null, "no second probe while one is running");
  now += 1000;
  assert.equal(r.start(), null);
  assert.equal(r.finish(first), true, "the answer of the running refresh counts");
  const second = r.start();
  assert.notEqual(second, null, "free again once it answered");
  assert.equal(r.finish(first), false, "an old id never counts again");
  now += 6000;
  const third = r.start();
  assert.notEqual(third, null, "a refresh that never answered stops blocking");
  assert.equal(r.finish(second), false, "the answer of the abandoned one is stale");
  assert.equal(r.finish(third), true);
});

test("a busy answer from the app is not an error to show", () => {
  assert.equal(S.isBusy("busy"), true);
  assert.equal(S.isBusy({ message: "busy" }), false);
  assert.equal(S.isBusy("boom"), false);
});

test("no block when nothing is missing", () => {
  assert.equal(S.blockView(null), null);
  assert.equal(S.blockView(undefined), null);
  assert.equal(S.blockView({ kind: "permissions", title: "Faltan permisos", rows: [] }), null);
});

test("a permission row has an Open Settings button and no copy button", () => {
  const view = S.blockView({
    kind: "permissions",
    title: "Faltan permisos",
    rows: [{ id: "screen-recording", title: "Grabación de pantalla", help: "Necesario.", commands: [], action: "open-screen-recording" }],
  });
  assert.equal(view.title, "Faltan permisos");
  assert.deepEqual(view.rows, [
    {
      id: "screen-recording",
      title: "Grabación de pantalla",
      help: "Necesario.",
      commands: [],
      action: "open-screen-recording",
      button: { label: "Abrir Ajustes", aria: "Abrir Ajustes del Sistema: Grabación de pantalla" },
      copy: null,
    },
  ]);
});

test("a requirement row with commands offers to copy them, one per line", () => {
  const view = S.blockView({
    kind: "requirements",
    title: "Faltan requisitos",
    rows: [
      { id: "p", title: "xdg-desktop-portal", help: "Instalalo con:", commands: ["sudo apt install xdg-desktop-portal"], action: null },
      { id: "e", title: "Extensión de GNOME", help: "Instalala:", commands: ["gnome-extensions install a.zip", "gnome-extensions enable a"], action: null },
      { id: "n", title: "Sin comandos", help: "Nada.", commands: [], action: null },
    ],
  });
  assert.equal(view.rows[0].button, null);
  assert.deepEqual(view.rows[0].copy, { label: "Copiar", aria: "Copiar el comando de xdg-desktop-portal", text: "sudo apt install xdg-desktop-portal" });
  assert.deepEqual(view.rows[1].copy, {
    label: "Copiar",
    aria: "Copiar los comandos de Extensión de GNOME",
    text: "gnome-extensions install a.zip\ngnome-extensions enable a",
  });
  assert.equal(view.rows[2].copy, null);
});

test("a row from an older app without commands still draws", () => {
  const view = S.blockView({ kind: "requirements", title: "Faltan requisitos", rows: [{ id: "x", title: "X", help: "h", action: null }] });
  assert.deepEqual(view.rows[0].commands, []);
  assert.equal(view.rows[0].copy, null);
});

test("the folder row shows the chosen path, else the default, and says which", () => {
  assert.deepEqual(S.folderDisplay({ folderText: "" }, "/Users/ana/Pictures/Ceibo Shot"), { path: "/Users/ana/Pictures/Ceibo Shot", custom: false });
  assert.deepEqual(S.folderDisplay({ folderText: " /tmp/shots " }, "/Users/ana/Pictures/Ceibo Shot"), { path: "/tmp/shots", custom: true });
  assert.deepEqual(S.folderDisplay({ folderText: "" }, null), { path: "", custom: false });
});

test("choosing or clearing the folder changes only the folder", () => {
  const draft = S.draftFrom(SAVED);
  assert.deepEqual(S.withFolder(draft, "/tmp/shots"), { ...draft, folderText: "/tmp/shots" });
  assert.deepEqual(S.withFolder({ ...draft, folderText: "/tmp/shots" }, null), { ...draft, folderText: "" });
  assert.equal(S.isDirty(SAVED, S.withFolder(draft, "/tmp/shots")), true);
});

test("the status line follows the draft: unsaved changes, just saved, nothing to save", () => {
  assert.deepEqual(S.statusLine(true, false), { kind: "dirty", text: "Cambios sin guardar" });
  assert.deepEqual(S.statusLine(true, true), { kind: "dirty", text: "Cambios sin guardar" });
  assert.deepEqual(S.statusLine(false, true), { kind: "saved", text: "Guardado. Se aplica en la próxima captura." });
  assert.deepEqual(S.statusLine(false, false), { kind: "clean", text: "Sin cambios" });
});

test("errors land next to their field, anything else on the general line", () => {
  assert.deepEqual(S.errorSlot({ field: "shortcut", message: "Taken." }), { slot: "shortcut", message: "Taken." });
  assert.deepEqual(S.errorSlot({ field: "save_folder", message: "No." }), { slot: "save_folder", message: "No." });
  assert.deepEqual(S.errorSlot({ field: "general", message: "Disk full." }), { slot: "general", message: "Disk full." });
  assert.deepEqual(S.errorSlot("boom"), { slot: "general", message: "boom" });
  assert.deepEqual(S.errorSlot(null), { slot: "general", message: "Algo salió mal." });
});

test("theme attribute only forces light or dark", () => {
  assert.equal(S.themeAttribute("dark"), "dark");
  assert.equal(S.themeAttribute("light"), "light");
  assert.equal(S.themeAttribute("system"), "");
});

const SOUNDS = ["Basso", "Glass", "Ping"];

test("the sound is off by default and an old file loads off", () => {
  const draft = S.draftFrom({ shortcut: "Ctrl+Alt+S", save_folder: null, format: "png", appearance: "system" });
  assert.equal(draft.sound_enabled, false);
  assert.equal(draft.sound_name, null);
  assert.equal(S.isDirty({ shortcut: "Ctrl+Alt+S", save_folder: null, format: "png", appearance: "system" }, draft), false);
});

test("the select shows the saved sound, else the system default, else the first one", () => {
  assert.equal(S.soundChoice({ sound_name: "Ping" }, SOUNDS, "Glass"), "Ping");
  assert.equal(S.soundChoice({ sound_name: null }, SOUNDS, "Glass"), "Glass");
  assert.equal(S.soundChoice({ sound_name: "Gone" }, SOUNDS, "Glass"), "Glass");
  assert.equal(S.soundChoice({ sound_name: null }, SOUNDS, null), "Basso");
  assert.equal(S.soundChoice({ sound_name: "Ping" }, [], null), null);
});

test("choosing a sound or switching it on changes only the sound", () => {
  const draft = S.draftFrom(SAVED);
  assert.deepEqual(S.withSound(draft, "Ping"), { ...draft, sound_name: "Ping" });
  assert.equal(S.isDirty(SAVED, S.withSound(draft, "Ping")), true);
  assert.equal(S.isDirty(SAVED, { ...draft, sound_enabled: true }), true);
  // Switching it on and off again leaves nothing to save.
  assert.equal(S.isDirty(SAVED, { ...draft, sound_enabled: false }), false);
  assert.deepEqual(S.buildSettings(SAVED, S.withSound({ ...draft, sound_enabled: true }, "Ping")), {
    shortcut: "Ctrl+Alt+S", save_folder: null, format: "png", appearance: "system",
    open_at_login: false, reveal_after_save: true, notify_saved: true, notify_copied: false,
    sound_enabled: true, sound_name: "Ping",
  });
});

test("with no system sounds the row explains it and Probar is off", () => {
  assert.deepEqual(S.soundRow({ sounds: SOUNDS, sound_default: "Glass", no_sounds_message: "x" }), { hasSounds: true, message: "" });
  assert.deepEqual(S.soundRow({ sounds: [], sound_default: null, no_sounds_message: "No se encontraron sonidos." }), { hasSounds: false, message: "No se encontraron sonidos." });
  assert.deepEqual(S.soundRow({}), { hasSounds: false, message: "" });
});

test("the sidebar lists the sections in the design order, the permissions entry first only when needed", () => {
  assert.deepEqual(S.panes(null).map((p) => p.id), ["general", "capture", "notices", "about"]);
  assert.deepEqual(S.panes(null).map((p) => p.label), ["General", "Al capturar", "Notificaciones", "Acerca de"]);
  const perms = { kind: "permissions", title: "Faltan permisos", rows: [{ id: "a" }] };
  const reqs = { kind: "requirements", title: "Faltan requisitos", rows: [{ id: "a" }, { id: "b" }] };
  assert.deepEqual(S.panes(perms)[0], { id: "need", label: "Permisos", badge: "1", badgeHelp: " permiso falta" });
  assert.deepEqual(S.panes(reqs)[0], { id: "need", label: "Requisitos", badge: "2", badgeHelp: " requisitos faltan" });
  assert.equal(S.panes({ kind: "requirements", title: "x", rows: [{ id: "a" }] })[0].badgeHelp, " requisito falta");
  assert.equal(S.panes(perms).length, 5);
  assert.equal(S.panes({ kind: "permissions", title: "x", rows: [] }).length, 4);
});

test("the pane shown: missing things win until the person picks another, and it never stays on a gone entry", () => {
  assert.equal(S.currentPane("general", true, false), "need");
  assert.equal(S.currentPane("general", true, true), "general");
  assert.equal(S.currentPane("need", true, true), "need");
  assert.equal(S.currentPane("need", false, true), "general");
  assert.equal(S.currentPane("need", false, false), "general");
  assert.equal(S.currentPane("about", false, false), "about");
});

test("arrow keys, Home and End move through the sidebar and wrap", () => {
  const ids = ["need", "general", "capture"];
  assert.equal(S.paneAfterKey(ids, "need", "ArrowDown"), "general");
  assert.equal(S.paneAfterKey(ids, "capture", "ArrowDown"), "need");
  assert.equal(S.paneAfterKey(ids, "need", "ArrowUp"), "capture");
  assert.equal(S.paneAfterKey(ids, "general", "ArrowRight"), "capture");
  assert.equal(S.paneAfterKey(ids, "general", "ArrowLeft"), "need");
  assert.equal(S.paneAfterKey(ids, "capture", "Home"), "need");
  assert.equal(S.paneAfterKey(ids, "need", "End"), "capture");
  assert.equal(S.paneAfterKey(ids, "need", "Tab"), null);
  assert.equal(S.paneAfterKey(ids, "gone", "ArrowDown"), "need");
});

test("an error opens the pane that holds its field", () => {
  assert.equal(S.paneForSlot("shortcut"), "general");
  assert.equal(S.paneForSlot("save_folder"), "capture");
  assert.equal(S.paneForSlot("general"), null);
});

test("the theme buttons have accessible names and mark the chosen one", () => {
  assert.deepEqual(S.themeButtons("system"), [
    { value: "light", label: "Claro", pressed: false },
    { value: "system", label: "Auto: sigue al sistema", pressed: true },
    { value: "dark", label: "Oscuro", pressed: false },
  ]);
  assert.equal(S.themeButtons("dark").find((b) => b.pressed).value, "dark");
});

test("Acerca de shows the version, license, author and the three links", () => {
  assert.deepEqual(S.aboutRows("0.1.0"), [
    { label: "Versión", text: "0.1.0" },
    { label: "Repositorio", link: "repository", text: "github.com/fcireza/ceibo-shot" },
    { label: "Licencia", text: "MIT" },
    { label: "Desarrollado por", link: "author", name: "Federico Cireza en GitHub", text: "Federico Cireza" },
    { label: "Proyecto hermano", help: "Ceibo Cap, el grabador de pantalla de un clic.", link: "ceibo-cap", text: "github.com/fcireza/ceibo-cap" },
  ]);
});

test("every error slot has its element in settings.html (Guardar, Cancelar and Cambiar… clear them all)", () => {
  const html = require("node:fs").readFileSync(require("node:path").join(__dirname, "settings.html"), "utf8");
  for (const slot of ["shortcut", "save_folder", "general"]) {
    const id = S.errorElementId(slot);
    assert.ok(html.includes(`id="${id}"`), `${slot} -> #${id} missing`);
  }
  assert.equal(S.errorElementId("save_folder"), "folder-error");
});
