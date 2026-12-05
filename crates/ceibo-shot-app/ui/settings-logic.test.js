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
  assert.equal(S.shortcutProblem("", "linux"), "Press a key combination.");
  assert.equal(S.shortcutProblem("Ctrl+Alt", "linux"), "Add a key to the modifiers (for example S).");
  assert.equal(S.shortcutProblem("S", "linux"), "Add a modifier key (Ctrl, Alt, Shift or the system key).");
  assert.equal(S.shortcutProblem("F5", "linux"), "");
  assert.equal(S.shortcutProblem("Shift+Super+4", "macos"), "⇧⌘4 is reserved by macOS for screenshots.");
  assert.equal(S.shortcutProblem("Shift+Super+3", "macos"), "⇧⌘3 is reserved by macOS for screenshots.");
  assert.equal(S.shortcutProblem("Shift+Super+4", "linux"), "");
  assert.equal(S.shortcutProblem("Ctrl+Shift+Super+4", "macos"), "");
  assert.equal(S.shortcutProblem("Alt+Super+S", "macos"), "");
});

test("a blank folder means the default", () => {
  assert.equal(S.folderFromText("   "), null);
  assert.equal(S.folderFromText(" /tmp/shots "), "/tmp/shots");
  assert.equal(S.folderFromText(undefined), null);
});

test("dirty tracking compares the draft with the saved settings", () => {
  const saved = { shortcut: "Ctrl+Alt+S", save_folder: null, format: "png", appearance: "system" };
  const draft = { shortcut: "Ctrl+Alt+S", folderText: "", format: "png", appearance: "system" };
  assert.equal(S.isDirty(saved, draft), false);
  assert.equal(S.isDirty(saved, { ...draft, format: "jpg" }), true);
  assert.equal(S.isDirty(saved, { ...draft, folderText: "/tmp" }), true);
  assert.equal(S.isDirty({ ...saved, save_folder: "/tmp" }, { ...draft, folderText: " /tmp " }), false);
  assert.deepEqual(S.buildSettings(saved, { ...draft, folderText: "/tmp", appearance: "dark" }), {
    shortcut: "Ctrl+Alt+S",
    save_folder: "/tmp",
    format: "png",
    appearance: "dark",
  });
});

test("errors land next to their field, anything else on the general line", () => {
  assert.deepEqual(S.errorSlot({ field: "shortcut", message: "Taken." }), { slot: "shortcut", message: "Taken." });
  assert.deepEqual(S.errorSlot({ field: "save_folder", message: "No." }), { slot: "save_folder", message: "No." });
  assert.deepEqual(S.errorSlot({ field: "general", message: "Disk full." }), { slot: "general", message: "Disk full." });
  assert.deepEqual(S.errorSlot("boom"), { slot: "general", message: "boom" });
  assert.deepEqual(S.errorSlot(null), { slot: "general", message: "Something went wrong." });
});

test("theme attribute only forces light or dark", () => {
  assert.equal(S.themeAttribute("dark"), "dark");
  assert.equal(S.themeAttribute("light"), "light");
  assert.equal(S.themeAttribute("system"), "");
});
