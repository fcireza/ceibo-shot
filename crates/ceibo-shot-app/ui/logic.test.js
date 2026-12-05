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
