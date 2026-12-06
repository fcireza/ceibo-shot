// Annotation model and canvas rendering, shared by the webview (window.CeiboAnnotate) and the
// Node tests (require). Shapes live in frame pixels (the captured bitmap's own coordinates), so
// the overlay preview and the final full-resolution image draw exactly the same thing.
(function (root) {
  "use strict";

  const TOOLS = ["pen", "line", "arrow", "rect", "text", "marker", "blur"];

  // The Ceibo Shot palette (design/ceibo-shot/01-captura.html).
  const PALETTE = [
    { name: "Rojo", color: "#ec3a22" },
    { name: "Ámbar", color: "#ffb04a" },
    { name: "Verde", color: "#28c840" },
    { name: "Azul", color: "#0a84ff" },
    { name: "Blanco", color: "#ffffff" },
  ];

  const MARKER_ALPHA = 0.4;
  const MIN_SHAPE = 2;

  /**
   * Stroke widths and text size in frame pixels. `k` is frame pixels per CSS pixel, so a pen
   * looks the same thickness on a Retina screen and on a 1x one.
   */
  function styleFor(tool, k) {
    switch (tool) {
      case "marker": return { width: 14 * k };
      case "arrow": return { width: 4 * k };
      case "text": return { size: 22 * k };
      default: return { width: 3 * k };
    }
  }

  /** Starts a shape at point `p` ({x, y}); `style` is `{color, width?, size?}`. */
  function startShape(tool, p, style) {
    const base = { tool, color: style.color };
    switch (tool) {
      case "pen":
      case "marker":
        return { ...base, width: style.width, points: [{ x: p.x, y: p.y }] };
      case "line":
      case "arrow":
      case "rect":
        return { ...base, width: style.width, a: { x: p.x, y: p.y }, b: { x: p.x, y: p.y } };
      case "blur":
        return { tool, a: { x: p.x, y: p.y }, b: { x: p.x, y: p.y } };
      default:
        throw new Error("not a drag tool: " + tool);
    }
  }

  /** A text shape; `p` is its top-left corner. */
  function textShape(p, text, style) {
    return { tool: "text", color: style.color, size: style.size, x: p.x, y: p.y, text };
  }

  /** Moves the free end of a drag shape (or adds a point to a freehand one) to `p`. */
  function extendShape(shape, p) {
    if (shape.points) {
      const last = shape.points[shape.points.length - 1];
      if (last.x !== p.x || last.y !== p.y) shape.points.push({ x: p.x, y: p.y });
    } else if (shape.b) {
      shape.b = { x: p.x, y: p.y };
    }
    return shape;
  }

  /** Normalized rectangle {x, y, w, h} spanned by `a` and `b` (any drag direction). */
  function spanRect(a, b) {
    return {
      x: Math.min(a.x, b.x),
      y: Math.min(a.y, b.y),
      w: Math.abs(b.x - a.x),
      h: Math.abs(b.y - a.y),
    };
  }

  /** The rectangle of a rect or blur shape. */
  function shapeRect(shape) {
    return spanRect(shape.a, shape.b);
  }

  /** Intersection of two {x, y, w, h} rectangles, or null when they do not overlap. */
  function intersect(r1, r2) {
    const x = Math.max(r1.x, r2.x);
    const y = Math.max(r1.y, r2.y);
    const right = Math.min(r1.x + r1.w, r2.x + r2.w);
    const bottom = Math.min(r1.y + r1.h, r2.y + r2.h);
    return right > x && bottom > y ? { x, y, w: right - x, h: bottom - y } : null;
  }

  /** True when the shape would draw nothing useful (a stray click). Freehand dots are kept. */
  function isDegenerate(shape) {
    switch (shape.tool) {
      case "pen":
      case "marker":
        return shape.points.length === 0;
      case "line":
      case "arrow":
        return Math.hypot(shape.b.x - shape.a.x, shape.b.y - shape.a.y) < MIN_SHAPE;
      case "rect":
      case "blur": {
        const r = shapeRect(shape);
        return r.w < MIN_SHAPE || r.h < MIN_SHAPE;
      }
      case "text":
        return shape.text.trim() === "";
      default:
        return true;
    }
  }

  function distanceToSegment(p, a, b) {
    const dx = b.x - a.x;
    const dy = b.y - a.y;
    const len2 = dx * dx + dy * dy;
    const t = len2 === 0 ? 0 : Math.max(0, Math.min(1, ((p.x - a.x) * dx + (p.y - a.y) * dy) / len2));
    return Math.hypot(p.x - (a.x + t * dx), p.y - (a.y + t * dy));
  }

  /** Rough size of a text shape in frame pixels (lines are split on "\n"). */
  function textBox(shape) {
    const lines = shape.text.split("\n");
    const longest = Math.max(...lines.map((l) => l.length));
    return { x: shape.x, y: shape.y, w: longest * shape.size * 0.6, h: lines.length * shape.size * 1.25 };
  }

  /** True when point `p` touches the shape, within `tolerance` frame pixels. */
  function hitShape(shape, p, tolerance) {
    const tol = tolerance + (shape.width || 0) / 2;
    switch (shape.tool) {
      case "pen":
      case "marker":
        if (shape.points.length === 1) return Math.hypot(p.x - shape.points[0].x, p.y - shape.points[0].y) <= tol;
        return shape.points.some((q, i) => i > 0 && distanceToSegment(p, shape.points[i - 1], q) <= tol);
      case "line":
      case "arrow":
        return distanceToSegment(p, shape.a, shape.b) <= tol;
      case "rect": {
        const r = shapeRect(shape);
        const inside = p.x >= r.x - tol && p.x <= r.x + r.w + tol && p.y >= r.y - tol && p.y <= r.y + r.h + tol;
        const deep = p.x > r.x + tol && p.x < r.x + r.w - tol && p.y > r.y + tol && p.y < r.y + r.h - tol;
        return inside && !deep;
      }
      case "blur": {
        const r = shapeRect(shape);
        return p.x >= r.x && p.x <= r.x + r.w && p.y >= r.y && p.y <= r.y + r.h;
      }
      case "text": {
        const b = textBox(shape);
        return p.x >= b.x - tol && p.x <= b.x + b.w + tol && p.y >= b.y - tol && p.y <= b.y + b.h + tol;
      }
      default:
        return false;
    }
  }

  /** The two wing points of an arrow head at `b` for a line from `a`; null for a zero-length line. */
  function arrowHead(a, b, size) {
    const dx = b.x - a.x;
    const dy = b.y - a.y;
    const len = Math.hypot(dx, dy);
    if (len === 0) return null;
    const ux = dx / len;
    const uy = dy / len;
    const back = { x: b.x - ux * size, y: b.y - uy * size };
    const side = size * 0.5;
    return {
      left: { x: back.x - uy * side, y: back.y + ux * side },
      right: { x: back.x + uy * side, y: back.y - ux * side },
    };
  }

  /** Pixelation block edge in frame pixels for a region of `w` x `h`: coarse enough to hide text. */
  function pixelBlock(w, h) {
    return Math.max(8, Math.min(32, Math.round(Math.min(w, h) / 8)));
  }

  /** Number of blocks (the last column and row may be partial) covering `w` x `h`. */
  function pixelGrid(w, h, block) {
    return { cols: Math.max(1, Math.ceil(w / block)), rows: Math.max(1, Math.ceil(h / block)) };
  }

  /** Annotations in drawing order with undo. */
  function createStack() {
    const shapes = [];
    return {
      shapes,
      push(shape) { shapes.push(shape); },
      undo() { return shapes.pop() || null; },
      canUndo() { return shapes.length > 0; },
      clear() { shapes.length = 0; },
    };
  }

  // ---- Canvas rendering (browser only; not covered by the Node tests) ----

  function defaultCanvas(w, h) {
    const c = document.createElement("canvas");
    c.width = w;
    c.height = h;
    return c;
  }

  function pixelate(ctx, shape, o) {
    const sel = shapeRect(shape);
    // Only pixels inside the canvas and the source are pixelated, so the preview and the final
    // image (whose source is just the crop) use the same blocks.
    const region0 = intersect(sel, { x: o.origin.x, y: o.origin.y, w: o.size.w, h: o.size.h });
    const region = region0 && intersect(region0, {
      x: o.sourceOrigin.x, y: o.sourceOrigin.y, w: o.sourceSize.w, h: o.sourceSize.h,
    });
    if (!region) return;
    const rx = Math.round(region.x);
    const ry = Math.round(region.y);
    const rw = Math.max(1, Math.round(region.w));
    const rh = Math.max(1, Math.round(region.h));
    const { cols, rows } = pixelGrid(rw, rh, pixelBlock(rw, rh));
    const tiny = (o.makeCanvas || defaultCanvas)(cols, rows);
    const tctx = tiny.getContext("2d");
    tctx.imageSmoothingEnabled = true;
    tctx.imageSmoothingQuality = "high";
    tctx.drawImage(o.source, rx - o.sourceOrigin.x, ry - o.sourceOrigin.y, rw, rh, 0, 0, cols, rows);
    ctx.save();
    ctx.imageSmoothingEnabled = false;
    ctx.drawImage(tiny, 0, 0, cols, rows, rx, ry, rw, rh);
    ctx.restore();
  }

  function drawPath(ctx, points) {
    ctx.beginPath();
    ctx.moveTo(points[0].x, points[0].y);
    if (points.length === 1) ctx.lineTo(points[0].x + 0.01, points[0].y);
    for (let i = 1; i < points.length; i++) ctx.lineTo(points[i].x, points[i].y);
    ctx.stroke();
  }

  /**
   * Draws `shapes` (frame pixels) on `ctx`, whose (0, 0) is frame pixel `origin` and whose size is
   * `size` ({w, h}). `source` is the bitmap pixelation samples, placed at `sourceOrigin` with
   * `sourceSize` in frame pixels: the whole frame for the preview, the crop for the final image.
   */
  function renderShapes(ctx, shapes, o) {
    ctx.save();
    ctx.beginPath();
    ctx.rect(0, 0, o.size.w, o.size.h);
    ctx.clip();
    ctx.translate(-o.origin.x, -o.origin.y);
    ctx.lineCap = "round";
    ctx.lineJoin = "round";
    for (const shape of shapes) {
      ctx.save();
      ctx.strokeStyle = shape.color;
      ctx.fillStyle = shape.color;
      ctx.lineWidth = shape.width || 1;
      switch (shape.tool) {
        case "pen":
          drawPath(ctx, shape.points);
          break;
        case "marker":
          ctx.globalAlpha = MARKER_ALPHA;
          ctx.lineCap = "butt";
          drawPath(ctx, shape.points);
          break;
        case "line":
        case "arrow": {
          ctx.beginPath();
          ctx.moveTo(shape.a.x, shape.a.y);
          ctx.lineTo(shape.b.x, shape.b.y);
          ctx.stroke();
          const head = shape.tool === "arrow" && arrowHead(shape.a, shape.b, shape.width * 4);
          if (head) {
            ctx.beginPath();
            ctx.moveTo(shape.b.x, shape.b.y);
            ctx.lineTo(head.left.x, head.left.y);
            ctx.lineTo(head.right.x, head.right.y);
            ctx.closePath();
            ctx.fill();
          }
          break;
        }
        case "rect": {
          const r = shapeRect(shape);
          ctx.strokeRect(r.x, r.y, r.w, r.h);
          break;
        }
        case "text":
          ctx.font = `800 ${shape.size}px ui-rounded, "SF Pro Rounded", system-ui, sans-serif`;
          ctx.textBaseline = "top";
          shape.text.split("\n").forEach((line, i) => ctx.fillText(line, shape.x, shape.y + i * shape.size * 1.25));
          break;
        case "blur":
          pixelate(ctx, shape, o);
          break;
        default:
          break;
      }
      ctx.restore();
    }
    ctx.restore();
  }

  const api = {
    TOOLS, PALETTE, MARKER_ALPHA, styleFor, startShape, textShape, extendShape, spanRect, shapeRect,
    intersect, isDegenerate, hitShape, arrowHead, pixelBlock, pixelGrid, createStack, renderShapes,
  };
  if (typeof module !== "undefined" && module.exports) {
    module.exports = api;
  } else {
    root.CeiboAnnotate = api;
  }
})(typeof self !== "undefined" ? self : this);
