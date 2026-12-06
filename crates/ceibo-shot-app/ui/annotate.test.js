const test = require("node:test");
const assert = require("node:assert/strict");
const A = require("./annotate.js");

const red = { color: "#ec3a22", width: 3, size: 22 };

test("the palette is the design's five colors, red first", () => {
  assert.deepEqual(A.PALETTE.map((p) => p.color), ["#ec3a22", "#ffb04a", "#28c840", "#0a84ff", "#ffffff"]);
  assert.deepEqual(A.TOOLS, ["pen", "line", "arrow", "rect", "text", "marker", "blur"]);
});

test("the palette names (tooltips and screen reader labels) are in Spanish", () => {
  assert.deepEqual(A.PALETTE.map((p) => p.name), ["Rojo", "Ámbar", "Verde", "Azul", "Blanco"]);
});

test("styleFor scales widths by frame pixels per CSS pixel", () => {
  assert.equal(A.styleFor("pen", 2).width, 6);
  assert.equal(A.styleFor("marker", 2).width, 28);
  assert.equal(A.styleFor("arrow", 1).width, 4);
  assert.equal(A.styleFor("text", 2).size, 44);
});

test("a rectangle dragged up and left normalizes to a positive rectangle", () => {
  const s = A.startShape("rect", { x: 50, y: 40 }, red);
  A.extendShape(s, { x: 10, y: 15 });
  assert.deepEqual(A.shapeRect(s), { x: 10, y: 15, w: 40, h: 25 });
  assert.deepEqual(A.spanRect({ x: 1, y: 9 }, { x: 4, y: 2 }), { x: 1, y: 2, w: 3, h: 7 });
});

test("freehand shapes collect points and skip repeats", () => {
  const s = A.startShape("pen", { x: 1, y: 1 }, red);
  A.extendShape(s, { x: 1, y: 1 });
  A.extendShape(s, { x: 2, y: 3 });
  assert.deepEqual(s.points, [{ x: 1, y: 1 }, { x: 2, y: 3 }]);
});

test("startShape rejects tools that are not dragged", () => {
  assert.throws(() => A.startShape("text", { x: 0, y: 0 }, red));
});

test("stray clicks are degenerate, freehand dots and real shapes are not", () => {
  const click = (tool) => A.startShape(tool, { x: 5, y: 5 }, red);
  assert.equal(A.isDegenerate(click("line")), true);
  assert.equal(A.isDegenerate(click("arrow")), true);
  assert.equal(A.isDegenerate(click("rect")), true);
  assert.equal(A.isDegenerate(click("blur")), true);
  assert.equal(A.isDegenerate(click("pen")), false);
  const thin = A.startShape("rect", { x: 0, y: 0 }, red);
  A.extendShape(thin, { x: 50, y: 1 });
  assert.equal(A.isDegenerate(thin), true);
  const line = A.startShape("line", { x: 0, y: 0 }, red);
  A.extendShape(line, { x: 30, y: 40 });
  assert.equal(A.isDegenerate(line), false);
  assert.equal(A.isDegenerate(A.textShape({ x: 0, y: 0 }, "  ", red)), true);
  assert.equal(A.isDegenerate(A.textShape({ x: 0, y: 0 }, "hi", red)), false);
});

test("undo removes the latest annotation, in order, and stops at empty", () => {
  const stack = A.createStack();
  assert.equal(stack.canUndo(), false);
  assert.equal(stack.undo(), null);
  const a = A.textShape({ x: 0, y: 0 }, "a", red);
  const b = A.textShape({ x: 0, y: 0 }, "b", red);
  stack.push(a);
  stack.push(b);
  assert.equal(stack.canUndo(), true);
  assert.equal(stack.undo(), b);
  assert.deepEqual(stack.shapes, [a]);
  assert.equal(stack.undo(), a);
  assert.equal(stack.undo(), null);
  stack.push(a);
  stack.clear();
  assert.equal(stack.shapes.length, 0);
});

test("hitShape finds lines, outlines, filled blur areas and text", () => {
  const line = A.startShape("line", { x: 0, y: 0 }, red);
  A.extendShape(line, { x: 100, y: 0 });
  assert.equal(A.hitShape(line, { x: 50, y: 3 }, 2), true);
  assert.equal(A.hitShape(line, { x: 50, y: 20 }, 2), false);
  assert.equal(A.hitShape(line, { x: 130, y: 0 }, 2), false);

  const rect = A.startShape("rect", { x: 10, y: 10 }, { color: "#000", width: 2 });
  A.extendShape(rect, { x: 110, y: 90 });
  assert.equal(A.hitShape(rect, { x: 10, y: 50 }, 2), true, "on the outline");
  assert.equal(A.hitShape(rect, { x: 60, y: 50 }, 2), false, "hollow inside");

  const blur = A.startShape("blur", { x: 10, y: 10 }, red);
  A.extendShape(blur, { x: 110, y: 90 });
  assert.equal(A.hitShape(blur, { x: 60, y: 50 }, 2), true);

  const text = A.textShape({ x: 10, y: 10 }, "hello", red);
  assert.equal(A.hitShape(text, { x: 20, y: 20 }, 2), true);
  assert.equal(A.hitShape(text, { x: 400, y: 400 }, 2), false);

  const dot = A.startShape("pen", { x: 5, y: 5 }, red);
  assert.equal(A.hitShape(dot, { x: 6, y: 5 }, 1), true);
  assert.equal(A.hitShape(dot, { x: 50, y: 5 }, 1), false);
});

test("arrowHead points back from the tip, symmetric around the line", () => {
  const head = A.arrowHead({ x: 0, y: 0 }, { x: 100, y: 0 }, 10);
  assert.deepEqual(head.left, { x: 90, y: 5 });
  assert.deepEqual(head.right, { x: 90, y: -5 });
  assert.equal(A.arrowHead({ x: 3, y: 3 }, { x: 3, y: 3 }, 10), null);
});

test("pixelBlock stays between 8 and 32 and grows with the region", () => {
  assert.equal(A.pixelBlock(20, 20), 8);
  assert.equal(A.pixelBlock(160, 400), 20);
  assert.equal(A.pixelBlock(4000, 4000), 32);
});

test("pixelGrid covers the region with whole and partial blocks", () => {
  assert.deepEqual(A.pixelGrid(100, 40, 10), { cols: 10, rows: 4 });
  assert.deepEqual(A.pixelGrid(101, 41, 10), { cols: 11, rows: 5 });
  assert.deepEqual(A.pixelGrid(3, 3, 10), { cols: 1, rows: 1 });
});

test("intersect clips rectangles and returns null when apart or only touching", () => {
  assert.deepEqual(A.intersect({ x: 0, y: 0, w: 10, h: 10 }, { x: 5, y: 5, w: 10, h: 10 }), { x: 5, y: 5, w: 5, h: 5 });
  assert.equal(A.intersect({ x: 0, y: 0, w: 10, h: 10 }, { x: 10, y: 0, w: 5, h: 5 }), null);
  assert.equal(A.intersect({ x: 0, y: 0, w: 1, h: 1 }, { x: 5, y: 5, w: 1, h: 1 }), null);
});
