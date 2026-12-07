const test = require("node:test");
const assert = require("node:assert/strict");
const T = require("./toolbar.js");

const bounds = { width: 1000, height: 700 };
const size = { width: 400, height: 48 };

test("clampPosition keeps the whole toolbar on screen with a margin", () => {
  assert.deepEqual(T.clampPosition({ x: 100, y: 100 }, size, bounds), { x: 100, y: 100 });
  assert.deepEqual(T.clampPosition({ x: -50, y: -9 }, size, bounds), { x: 8, y: 8 });
  assert.deepEqual(T.clampPosition({ x: 5000, y: 5000 }, size, bounds), { x: 592, y: 644 });
});

test("clampPosition pins a toolbar larger than the screen to the margin", () => {
  assert.deepEqual(T.clampPosition({ x: 300, y: 30 }, { width: 2000, height: 48 }, bounds), { x: 8, y: 30 });
});

test("clampPosition turns non-finite values into the margin", () => {
  assert.deepEqual(T.clampPosition({ x: NaN, y: Infinity }, size, bounds), { x: 8, y: 8 });
});

test("a stored position from a bigger screen is clamped on a smaller one", () => {
  const stored = T.parseStored('{"x":1800,"y":1000}');
  assert.deepEqual(T.clampPosition(stored, size, { width: 800, height: 600 }), { x: 392, y: 544 });
});

test("parseStored reads what serialize wrote, rounding to whole pixels", () => {
  assert.deepEqual(T.parseStored(T.serialize({ x: 10.4, y: 20.6 })), { x: 10, y: 21 });
});

test("parseStored rejects missing, malformed or wrongly typed data", () => {
  for (const bad of [null, undefined, "", "{", "null", "[]", "5", '{"x":1}', '{"x":"1","y":2}', '{"x":null,"y":2}', '{"x":1e999,"y":2}']) {
    assert.equal(T.parseStored(bad), null, String(bad));
  }
});

test("parseStored caps absurd values so a corrupt entry cannot overflow", () => {
  assert.deepEqual(T.parseStored('{"x":1e12,"y":-1e12}'), { x: T.LIMIT, y: -T.LIMIT });
});

test("stepPosition moves 10 px with arrows and 50 px with Shift", () => {
  const p = { x: 100, y: 100 };
  assert.deepEqual(T.stepPosition(p, "ArrowLeft", false), { x: 90, y: 100 });
  assert.deepEqual(T.stepPosition(p, "ArrowRight", false), { x: 110, y: 100 });
  assert.deepEqual(T.stepPosition(p, "ArrowUp", false), { x: 100, y: 90 });
  assert.deepEqual(T.stepPosition(p, "ArrowDown", false), { x: 100, y: 110 });
  assert.deepEqual(T.stepPosition(p, "ArrowRight", true), { x: 150, y: 100 });
  assert.deepEqual(T.stepPosition(p, "ArrowUp", true), { x: 100, y: 50 });
});

test("stepPosition ignores other keys (Home is handled by the caller)", () => {
  for (const k of ["Home", "a", "Enter", "Tab"]) assert.equal(T.stepPosition({ x: 1, y: 1 }, k, false), null, k);
});

test("popoverPlacement opens above when there is room, below otherwise", () => {
  const pop = { width: 224, height: 260 };
  assert.equal(T.popoverPlacement({ left: 300, right: 700, top: 500, bottom: 548 }, pop, bounds).vertical, "above");
  assert.equal(T.popoverPlacement({ left: 300, right: 700, top: 100, bottom: 148 }, pop, bounds).vertical, "below");
});

test("popoverPlacement picks the side with more room when neither fits", () => {
  const pop = { width: 224, height: 500 };
  assert.equal(T.popoverPlacement({ left: 0, right: 400, top: 200, bottom: 248 }, pop, bounds).vertical, "below");
  assert.equal(T.popoverPlacement({ left: 0, right: 400, top: 400, bottom: 448 }, pop, bounds).vertical, "above");
});

test("popoverPlacement aligns to the right edge of the anchor unless that leaves the screen", () => {
  const pop = { width: 224, height: 100 };
  assert.equal(T.popoverPlacement({ left: 300, right: 700, top: 300, bottom: 348 }, pop, bounds).horizontal, "right");
  assert.equal(T.popoverPlacement({ left: 0, right: 150, top: 300, bottom: 348 }, pop, bounds).horizontal, "left");
});

test("stepping from a stored position beyond the bounds moves 10 px from the clamped position", () => {
  const clamped = T.clampPosition({ x: 5000, y: 20 }, size, bounds);
  const next = T.clampPosition(T.stepPosition(clamped, "ArrowLeft", false), size, bounds);
  assert.deepEqual(next, { x: clamped.x - 10, y: 20 });
});

test("the grip keys (arrows, Home) are not overlay shortcuts, so they only ever move the toolbar", () => {
  const L = require("./logic.js");
  for (const key of ["ArrowLeft", "ArrowRight", "ArrowUp", "ArrowDown", "Home"]) {
    assert.equal(L.keyAction({ key }, { editing: false, hasSelection: true }), null, key);
  }
});
