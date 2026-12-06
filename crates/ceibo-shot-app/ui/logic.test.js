const test = require("node:test");
const assert = require("node:assert/strict");
const { frameUrl } = require("./logic.js");

test("frame URL uses the frame scheme on macOS and Linux", () => {
  assert.equal(frameUrl(7, "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7)"), "frame://localhost/7.bmp");
  assert.equal(frameUrl(8, "Mozilla/5.0 (X11; Linux x86_64)"), "frame://localhost/8.bmp");
});

test("frame URL uses http://frame.localhost on Windows", () => {
  assert.equal(frameUrl(9, "Mozilla/5.0 (Windows NT 10.0; Win64; x64)"), "http://frame.localhost/9.bmp");
});

const { clearFrame, showFrame } = require("./logic.js");

function fakeImg(decode) {
  const img = {
    attrs: { src: "frame://localhost/1.bmp" },
    style: { visibility: "visible" },
    removeAttribute(name) { delete this.attrs[name]; },
    decode,
    set src(v) { this.attrs.src = v; },
    get src() { return this.attrs.src; },
  };
  return img;
}

test("clearFrame drops the source and hides the image", () => {
  const img = fakeImg(async () => {});
  clearFrame(img);
  assert.equal(img.attrs.src, undefined);
  assert.equal(img.style.visibility, "hidden");
});

test("showFrame keeps the old frame hidden until the new one decodes, then reports the paint", async () => {
  let visibleDuringDecode;
  const img = fakeImg(async function () { visibleDuringDecode = img.style.visibility; });
  const painted = [];
  const result = await showFrame({
    img, id: 5, userAgent: "Macintosh",
    raf: (fn) => fn(),
    onPainted: (id) => painted.push(id),
    close: () => assert.fail("must not close"),
  });
  assert.equal(result, "painted");
  assert.equal(visibleDuringDecode, "hidden");
  assert.equal(img.style.visibility, "visible");
  assert.equal(img.attrs.src, "frame://localhost/5.bmp");
  assert.deepEqual(painted, [5]);
});

test("showFrame waits two animation frames before reporting the paint", async () => {
  const img = fakeImg(async () => {});
  const queue = [];
  const painted = [];
  await showFrame({ img, id: 1, userAgent: "", raf: (fn) => queue.push(fn), onPainted: (id) => painted.push(id), close: () => {} });
  assert.deepEqual(painted, []);
  queue.shift()();
  assert.deepEqual(painted, []);
  queue.shift()();
  assert.deepEqual(painted, [1]);
});

test("a decode failure closes the overlay and leaves nothing visible", async () => {
  const img = fakeImg(async () => { throw new Error("bad bmp"); });
  const closed = [];
  const result = await showFrame({
    img, id: 2, userAgent: "",
    raf: () => assert.fail("must not paint"),
    onPainted: () => assert.fail("must not report a paint"),
    close: (e) => closed.push(e.message),
  });
  assert.equal(result, "closed");
  assert.deepEqual(closed, ["bad bmp"]);
  assert.equal(img.style.visibility, "hidden");
  assert.equal(img.attrs.src, undefined);
});

test("a clear during decode wins: the stale frame is never shown or reported", async () => {
  let release;
  const img = fakeImg(() => new Promise((resolve) => { release = resolve; }));
  const painted = [];
  const pending = showFrame({ img, id: 1, userAgent: "", raf: (fn) => fn(), onPainted: (id) => painted.push(id), close: () => assert.fail("no close") });
  clearFrame(img);
  release();
  assert.equal(await pending, "stale");
  assert.equal(img.style.visibility, "hidden");
  assert.equal(img.attrs.src, undefined);
  assert.deepEqual(painted, []);
});

test("only the latest showFrame paints when two decodes overlap", async () => {
  const releases = [];
  const img = fakeImg(() => new Promise((resolve) => releases.push(resolve)));
  const painted = [];
  const args = (id) => ({ img, id, userAgent: "", raf: (fn) => fn(), onPainted: (i) => painted.push(i), close: () => assert.fail("no close") });
  const first = showFrame(args(1));
  const second = showFrame(args(2));
  releases[1]();
  assert.equal(await second, "painted");
  releases[0]();
  assert.equal(await first, "stale");
  assert.deepEqual(painted, [2]);
  assert.equal(img.style.visibility, "visible");
});

test("a stale decode failure does not close the overlay", async () => {
  let fail;
  const img = fakeImg(() => new Promise((_, reject) => { fail = reject; }));
  const pending = showFrame({ img, id: 3, userAgent: "", raf: () => {}, onPainted: () => {}, close: () => assert.fail("must not close") });
  clearFrame(img);
  fail(new Error("late"));
  assert.equal(await pending, "stale");
});

const G = require("./logic.js");
const BOUNDS = { width: 1000, height: 800 };

test("normalizeRect handles every drag direction", () => {
  assert.deepEqual(G.normalizeRect(10, 20, 110, 70), { x: 10, y: 20, w: 100, h: 50 });
  assert.deepEqual(G.normalizeRect(110, 70, 10, 20), { x: 10, y: 20, w: 100, h: 50 });
  assert.deepEqual(G.normalizeRect(110, 20, 10, 70), { x: 10, y: 20, w: 100, h: 50 });
});

test("clampPoint keeps the pointer on screen", () => {
  assert.deepEqual(G.clampPoint(-5, 900, BOUNDS), { x: 0, y: 800 });
  assert.deepEqual(G.clampPoint(500, 400, BOUNDS), { x: 500, y: 400 });
});

test("moveRect moves freely and stops at each edge without resizing", () => {
  const r = { x: 100, y: 100, w: 200, h: 100 };
  assert.deepEqual(G.moveRect(r, 50, -20, BOUNDS), { x: 150, y: 80, w: 200, h: 100 });
  assert.deepEqual(G.moveRect(r, -500, -500, BOUNDS), { x: 0, y: 0, w: 200, h: 100 });
  assert.deepEqual(G.moveRect(r, 5000, 5000, BOUNDS), { x: 800, y: 700, w: 200, h: 100 });
});

test("resizeRect moves only the edges the handle owns", () => {
  const r = { x: 100, y: 100, w: 200, h: 100 };
  assert.deepEqual(G.resizeRect(r, "br", 400, 300, BOUNDS), { x: 100, y: 100, w: 300, h: 200 });
  assert.deepEqual(G.resizeRect(r, "tl", 50, 60, BOUNDS), { x: 50, y: 60, w: 250, h: 140 });
  assert.deepEqual(G.resizeRect(r, "tm", 999, 40, BOUNDS), { x: 100, y: 40, w: 200, h: 160 });
  assert.deepEqual(G.resizeRect(r, "mr", 450, 999, BOUNDS), { x: 100, y: 100, w: 350, h: 100 });
  assert.deepEqual(G.resizeRect(r, "bm", 0, 260, BOUNDS), { x: 100, y: 100, w: 200, h: 160 });
  assert.deepEqual(G.resizeRect(r, "ml", 60, 0, BOUNDS), { x: 60, y: 100, w: 240, h: 100 });
  assert.deepEqual(G.resizeRect(r, "tr", 350, 50, BOUNDS), { x: 100, y: 50, w: 250, h: 150 });
  assert.deepEqual(G.resizeRect(r, "bl", 40, 250, BOUNDS), { x: 40, y: 100, w: 260, h: 150 });
});

test("resizeRect clamps to the bounds and never crosses the opposite edge", () => {
  const r = { x: 100, y: 100, w: 200, h: 100 };
  assert.deepEqual(G.resizeRect(r, "br", 5000, 5000, BOUNDS), { x: 100, y: 100, w: 900, h: 700 });
  assert.deepEqual(G.resizeRect(r, "tl", -50, -50, BOUNDS), { x: 0, y: 0, w: 300, h: 200 });
  assert.deepEqual(G.resizeRect(r, "br", 0, 0, BOUNDS), { x: 100, y: 100, w: G.MIN_SIZE, h: G.MIN_SIZE });
  assert.deepEqual(G.resizeRect(r, "tl", 900, 900, BOUNDS), { x: 296, y: 196, w: G.MIN_SIZE, h: G.MIN_SIZE });
});

test("hitHandle finds the nearest of the eight handles within the radius", () => {
  const r = { x: 100, y: 100, w: 200, h: 100 };
  assert.deepEqual(G.HANDLES.length, 8);
  assert.equal(G.hitHandle(r, 102, 98, 8), "tl");
  assert.equal(G.hitHandle(r, 200, 100, 8), "tm");
  assert.equal(G.hitHandle(r, 300, 100, 8), "tr");
  assert.equal(G.hitHandle(r, 100, 150, 8), "ml");
  assert.equal(G.hitHandle(r, 300, 150, 8), "mr");
  assert.equal(G.hitHandle(r, 100, 200, 8), "bl");
  assert.equal(G.hitHandle(r, 200, 205, 8), "bm");
  assert.equal(G.hitHandle(r, 300, 200, 8), "br");
  assert.equal(G.hitHandle(r, 200, 150, 8), null);
  assert.equal(G.hitHandle(r, 120, 100, 8), null);
});

test("on a tiny selection the nearest handle wins", () => {
  const r = { x: 100, y: 100, w: 6, h: 6 };
  assert.equal(G.hitHandle(r, 100, 100, 8), "tl");
  assert.equal(G.hitHandle(r, 106, 106, 8), "br");
});

test("insideRect includes the edges", () => {
  const r = { x: 10, y: 10, w: 20, h: 20 };
  assert.equal(G.insideRect(r, 10, 30), true);
  assert.equal(G.insideRect(r, 9, 20), false);
});

test("cssRectToFrame scales by frame width over window width and rounds", () => {
  const css = { width: 1470, height: 956 };
  const frame = { width: 2940, height: 1912 };
  assert.deepEqual(G.cssRectToFrame({ x: 100, y: 50, w: 320.4, h: 190 }, css, frame), { x: 200, y: 100, w: 641, h: 380 });
  assert.deepEqual(G.cssRectToFrame({ x: 0, y: 0, w: 1470, h: 956 }, css, frame), { x: 0, y: 0, w: 2940, h: 1912 });
});

test("cssRectToFrame at 1x is the identity and never leaves the frame or goes empty", () => {
  const same = { width: 800, height: 600 };
  assert.deepEqual(G.cssRectToFrame({ x: 10, y: 20, w: 30, h: 40 }, same, { width: 800, height: 600 }), { x: 10, y: 20, w: 30, h: 40 });
  assert.deepEqual(G.cssRectToFrame({ x: 790, y: 590, w: 50, h: 50 }, same, { width: 800, height: 600 }), { x: 790, y: 590, w: 10, h: 10 });
  assert.deepEqual(G.cssRectToFrame({ x: 799.9, y: 599.9, w: 0.1, h: 0.1 }, same, { width: 800, height: 600 }), { x: 799, y: 599, w: 1, h: 1 });
});

test("the toolbar goes below, then above, then inside, and stays on screen", () => {
  const tb = { width: 400, height: 44 };
  assert.deepEqual(G.placeToolbar({ x: 100, y: 100, w: 300, h: 200 }, tb, BOUNDS), { x: 100, y: 312 });
  assert.deepEqual(G.placeToolbar({ x: 100, y: 500, w: 300, h: 280 }, tb, BOUNDS), { x: 100, y: 444 });
  assert.deepEqual(G.placeToolbar({ x: 100, y: 10, w: 300, h: 780 }, tb, BOUNDS), { x: 100, y: 734 });
  assert.equal(G.placeToolbar({ x: 900, y: 100, w: 90, h: 50 }, tb, BOUNDS).x, 592);
  assert.equal(G.placeToolbar({ x: -20, y: 100, w: 90, h: 50 }, tb, BOUNDS).x, 8);
});

test("keyAction maps keys to actions", () => {
  const on = { editing: false, hasSelection: true };
  assert.equal(G.keyAction({ key: "Escape" }, on), "cancel");
  assert.equal(G.keyAction({ key: "Escape" }, { editing: true, hasSelection: true }), "cancelText");
  assert.equal(G.keyAction({ key: "Enter" }, on), "copy");
  assert.equal(G.keyAction({ key: "c", ctrlKey: true }, on), "copy");
  assert.equal(G.keyAction({ key: "c", metaKey: true }, on), "copy");
  assert.equal(G.keyAction({ key: "s", metaKey: true }, on), "save");
  assert.equal(G.keyAction({ key: "S", ctrlKey: true }, on), "save");
  assert.equal(G.keyAction({ key: "z", metaKey: true }, on), "undo");
  assert.equal(G.keyAction({ key: "Z", ctrlKey: true }, on), "undo");
});

test("keyAction ignores copy and save without a selection, and every key while typing", () => {
  const none = { editing: false, hasSelection: false };
  assert.equal(G.keyAction({ key: "Enter" }, none), null);
  assert.equal(G.keyAction({ key: "c", ctrlKey: true }, none), null);
  assert.equal(G.keyAction({ key: "s", ctrlKey: true }, none), null);
  assert.equal(G.keyAction({ key: "Escape" }, none), "cancel");
  const typing = { editing: true, hasSelection: true };
  assert.equal(G.keyAction({ key: "Enter" }, typing), null);
  assert.equal(G.keyAction({ key: "z", ctrlKey: true }, typing), null);
  assert.equal(G.keyAction({ key: "a" }, { editing: false, hasSelection: true }), null);
  assert.equal(G.keyAction({ key: "z", ctrlKey: true, shiftKey: true }, { editing: false, hasSelection: true }), null);
});
