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
