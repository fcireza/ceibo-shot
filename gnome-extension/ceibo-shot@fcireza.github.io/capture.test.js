import test from "node:test";
import assert from "node:assert/strict";
import { BINARY, captureArgv, noticeForError, noticeForExit } from "./capture.js";

test("argv is the binary and --capture, never a shell string", () => {
  assert.deepEqual(captureArgv(), ["ceibo-shot", "--capture"]);
  assert.equal(BINARY, "ceibo-shot");
});

test("argv honours an explicit binary path as a single element", () => {
  assert.deepEqual(captureArgv("/opt/my app/ceibo-shot"), ["/opt/my app/ceibo-shot", "--capture"]);
});

test("a missing binary tells the person to install Ceibo Shot", () => {
  const n = noticeForError({ notFound: true, message: "ignored" });
  assert.equal(n.title, "Ceibo Shot");
  assert.match(n.body, /not installed/i);
  assert.match(n.body, /install Ceibo Shot/i);
});

test("any other spawn error shows its message", () => {
  const n = noticeForError({ notFound: false, message: "Permission denied" });
  assert.equal(n.title, "Ceibo Shot");
  assert.match(n.body, /Permission denied/);
});

test("a spawn error without a message still has a body", () => {
  assert.ok(noticeForError({ notFound: false }).body.length > 0);
});

test("exit 0 shows no notice; a failing exit does", () => {
  assert.equal(noticeForExit(0), null);
  const n = noticeForExit(2);
  assert.equal(n.title, "Ceibo Shot");
  assert.match(n.body, /2/);
});
