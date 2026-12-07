const test = require("node:test");
const assert = require("node:assert/strict");
const C = require("./colors.js");

test("parseHex accepts #rrggbb and #rgb, with or without #, and normalizes to lowercase #rrggbb", () => {
  assert.equal(C.parseHex("#EC3A22"), "#ec3a22");
  assert.equal(C.parseHex("ec3a22"), "#ec3a22");
  assert.equal(C.parseHex("  #F0a "), "#ff00aa");
  assert.equal(C.parseHex("abc"), "#aabbcc");
});

test("parseHex rejects everything else", () => {
  for (const bad of ["", "#", "#12", "#12345", "#1234567", "#gggggg", "rgb(1,2,3)", "#ec3a2 2", null, undefined, 123, {}]) {
    assert.equal(C.parseHex(bad), null, String(bad));
  }
});

test("rgb <-> hex", () => {
  assert.equal(C.toHex([236, 58, 34]), "#ec3a22");
  assert.equal(C.toHex([0, 0, 0]), "#000000");
  assert.equal(C.toHex([255, 255, 255]), "#ffffff");
  assert.deepEqual(C.hexToRgb("#0a84ff"), [10, 132, 255]);
  assert.equal(C.hexToRgb("nope"), null);
});

test("hsvToRgb on the primaries and the extremes", () => {
  assert.deepEqual(C.hsvToRgb({ h: 0, s: 1, v: 1 }), [255, 0, 0]);
  assert.deepEqual(C.hsvToRgb({ h: 120, s: 1, v: 1 }), [0, 255, 0]);
  assert.deepEqual(C.hsvToRgb({ h: 240, s: 1, v: 1 }), [0, 0, 255]);
  assert.deepEqual(C.hsvToRgb({ h: 60, s: 1, v: 1 }), [255, 255, 0]);
  assert.deepEqual(C.hsvToRgb({ h: 200, s: 0, v: 1 }), [255, 255, 255]);
  assert.deepEqual(C.hsvToRgb({ h: 200, s: 0.5, v: 0 }), [0, 0, 0]);
});

test("rgbToHsv on known colors", () => {
  assert.deepEqual(C.rgbToHsv([255, 0, 0]), { h: 0, s: 1, v: 1 });
  assert.deepEqual(C.rgbToHsv([0, 0, 255]), { h: 240, s: 1, v: 1 });
  assert.deepEqual(C.rgbToHsv([0, 0, 0]), { h: 0, s: 0, v: 0 });
  assert.deepEqual(C.rgbToHsv([128, 128, 128]), { h: 0, s: 0, v: 128 / 255 });
});

test("hex -> hsv -> hex is lossless for every 8-bit step grid, including the presets", () => {
  const colors = ["#ec3a22", "#ffb04a", "#28c840", "#0a84ff", "#ffffff", "#000000", "#7c3aed", "#14b8a6", "#ff4fa3"];
  for (let r = 0; r < 256; r += 15) for (let g = 0; g < 256; g += 15) for (let b = 0; b < 256; b += 15) colors.push(C.toHex([r, g, b]));
  for (const hex of colors) assert.equal(C.hsvToHex(C.hexToHsv(hex)), hex, hex);
});

test("hsv hue is wrapped and saturation/brightness are clamped before converting", () => {
  assert.equal(C.hsvToHex({ h: 360, s: 1, v: 1 }), "#ff0000");
  assert.equal(C.hsvToHex({ h: -120, s: 1, v: 1 }), "#0000ff");
  assert.equal(C.hsvToHex({ h: 0, s: 2, v: 5 }), "#ff0000");
  assert.equal(C.hsvToHex({ h: 0, s: -1, v: -1 }), "#000000");
});

test("stepSv moves saturation with left/right and brightness with up/down", () => {
  const p = { h: 10, s: 0.5, v: 0.5 };
  assert.deepEqual(C.stepSv(p, "ArrowRight", false), { h: 10, s: 0.51, v: 0.5 });
  assert.deepEqual(C.stepSv(p, "ArrowLeft", false), { h: 10, s: 0.49, v: 0.5 });
  assert.deepEqual(C.stepSv(p, "ArrowUp", false), { h: 10, s: 0.5, v: 0.51 });
  assert.deepEqual(C.stepSv(p, "ArrowDown", false), { h: 10, s: 0.5, v: 0.49 });
});

test("stepSv with Shift takes steps of 10 %, clamps at 0 and 1, and ignores other keys", () => {
  assert.deepEqual(C.stepSv({ h: 0, s: 0.5, v: 0.5 }, "ArrowRight", true), { h: 0, s: 0.6, v: 0.5 });
  assert.deepEqual(C.stepSv({ h: 0, s: 0.95, v: 0.02 }, "ArrowRight", true), { h: 0, s: 1, v: 0.02 });
  assert.deepEqual(C.stepSv({ h: 0, s: 0.95, v: 0.02 }, "ArrowDown", true), { h: 0, s: 0.95, v: 0 });
  assert.equal(C.stepSv({ h: 0, s: 0.5, v: 0.5 }, "a", false), null);
  assert.equal(C.stepSv({ h: 0, s: 0.5, v: 0.5 }, "Enter", true), null);
});

test("the defaults are red (the app's red), white and black, in that order", () => {
  assert.deepEqual(C.DEFAULT_COLORS, ["#ec3a22", "#ffffff", "#000000"]);
  assert.equal(C.colorName("#ec3a22"), "Rojo");
  assert.equal(C.colorName("#ffffff"), "Blanco");
  assert.equal(C.colorName("#000000"), "Negro");
  assert.equal(C.colorName("#12abef"), "#12ABEF");
});

test("mostUsed of a new user is the defaults", () => {
  assert.deepEqual(C.mostUsed([]), ["#ec3a22", "#ffffff", "#000000"]);
});

test("recordUse counts one use per call, keeps first-use order and does not mutate", () => {
  const a = [];
  const b = C.recordUse(a, "#0A84FF");
  assert.deepEqual(a, []);
  assert.deepEqual(b, [["#0a84ff", 1]]);
  const c = C.recordUse(C.recordUse(b, "#ffffff"), "#0a84ff");
  assert.deepEqual(c, [["#0a84ff", 2], ["#ffffff", 1]]);
});

test("recordUse ignores an invalid color", () => {
  assert.deepEqual(C.recordUse([["#111111", 1]], "red"), [["#111111", 1]]);
});

test("mostUsed ranks by count; used colors come before the unused defaults", () => {
  const uses = [["#0a84ff", 5], ["#ffffff", 2], ["#28c840", 3]];
  assert.deepEqual(C.mostUsed(uses), ["#0a84ff", "#28c840", "#ffffff"]);
  assert.deepEqual(C.mostUsed([["#0a84ff", 1]]), ["#0a84ff", "#ec3a22", "#ffffff"]);
  assert.deepEqual(C.mostUsed([["#0a84ff", 1], ["#ec3a22", 1]]), ["#0a84ff", "#ec3a22", "#ffffff"]);
});

test("mostUsed breaks ties by first use", () => {
  assert.deepEqual(C.mostUsed([["#111111", 2], ["#222222", 2], ["#333333", 2], ["#444444", 2]]), ["#111111", "#222222", "#333333"]);
  assert.deepEqual(C.mostUsed([["#111111", 1], ["#222222", 2], ["#333333", 2]]), ["#222222", "#333333", "#111111"]);
});

test("mostUsed takes n and never lists a color twice", () => {
  assert.deepEqual(C.mostUsed([["#ffffff", 9]], 2), ["#ffffff", "#ec3a22"]);
  assert.equal(new Set(C.mostUsed([["#ffffff", 9], ["#000000", 1]])).size, 3);
});

test("recordUse caps the tracked colors, dropping the least used (oldest first), never the one just used", () => {
  let uses = [];
  for (let i = 0; i < C.MAX_TRACKED; i++) uses = C.recordUse(uses, C.toHex([i, 0, 1]));
  uses = C.recordUse(uses, "#ffffff");
  assert.equal(uses.length, C.MAX_TRACKED);
  assert.deepEqual(uses[uses.length - 1], ["#ffffff", 1]);
  assert.ok(!uses.some(([h]) => h === C.toHex([0, 0, 1])));
  assert.ok(uses.some(([h]) => h === C.toHex([1, 0, 1])));
});

test("recordUse stops counting at MAX_COUNT", () => {
  assert.deepEqual(C.recordUse([["#111111", C.MAX_COUNT]], "#111111"), [["#111111", C.MAX_COUNT]]);
});

test("parseStored reads what serializeStored wrote", () => {
  const raw = C.serializeStored({ current: "#7c3aed", uses: [["#ec3a22", 3], ["#14b8a6", 1]] });
  assert.deepEqual(C.parseStored(raw), { current: "#7c3aed", uses: [["#ec3a22", 3], ["#14b8a6", 1]] });
});

test("parseStored falls back to empty on missing, malformed or wrongly shaped data", () => {
  const empty = { current: null, uses: [] };
  for (const bad of [null, undefined, "", "{", "null", "[]", "42", '"x"', '{"uses":"x"}', '{"current":5,"uses":{}}']) {
    assert.deepEqual(C.parseStored(bad), empty, String(bad));
  }
});

test("parseStored drops invalid entries, normalizes, merges duplicates, keeps order", () => {
  const raw = JSON.stringify({
    current: "#EC3A22",
    uses: [["#AABBCC", 2], "x", ["javascript:alert(1)", 4], ["#111111", 0], ["#111111", -1], ["#111111", 1.5], ["#222222", "3"], ["#aabbcc", 1], ["#333333", 7], null, [], ["#444444"]],
  });
  assert.deepEqual(C.parseStored(raw), { current: "#ec3a22", uses: [["#aabbcc", 3], ["#333333", 7]] });
});

test("parseStored caps huge counts and the number of entries", () => {
  const many = Array.from({ length: C.MAX_TRACKED + 20 }, (_, i) => [C.toHex([i, 1, 1]), 1]);
  assert.equal(C.parseStored(JSON.stringify({ current: null, uses: many })).uses.length, C.MAX_TRACKED);
  const big = C.parseStored(JSON.stringify({ uses: [["#111111", 1e300], ["#222222", 1e999]] }));
  assert.deepEqual(big.uses, [["#111111", C.MAX_COUNT]]);
});

test("parseStored ignores an invalid current color but keeps valid uses", () => {
  assert.deepEqual(C.parseStored('{"current":"red","uses":[["#111111",2]]}'), { current: null, uses: [["#111111", 2]] });
});

test("the old stored shape (recents) is ignored", () => {
  assert.deepEqual(C.parseStored('{"current":"#111111","recents":["#222222"]}'), { current: "#111111", uses: [] });
});

test("storage key", () => {
  assert.equal(C.STORAGE_KEY, "ceibo-shot.colors");
});

test("parseStored over the cap keeps the most used entries, not the first in storage order", () => {
  const many = Array.from({ length: C.MAX_TRACKED + 6 }, (_, i) => [C.toHex([i, 1, 1]), i < C.MAX_TRACKED ? 1 : 5]);
  const { uses } = C.parseStored(JSON.stringify({ uses: many }));
  assert.equal(uses.length, C.MAX_TRACKED);
  for (const [c] of many.slice(C.MAX_TRACKED)) assert.ok(uses.some((u) => u[0] === c && u[1] === 5), c);
  // the first-stored entries with the lowest rank (latest among ties) are the ones dropped
  assert.ok(!uses.some((u) => u[0] === many[C.MAX_TRACKED - 1][0]));
});
