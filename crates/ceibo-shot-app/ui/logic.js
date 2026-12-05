// Pure overlay logic, shared by the webview (window.CeiboShot) and the Node tests (require).
(function (root) {
  "use strict";

  /** URL of frame `id` on the custom `frame` protocol (Windows uses http://<scheme>.localhost). */
  function frameUrl(id, userAgent) {
    const windows = /Windows/i.test(userAgent || "");
    const base = windows ? "http://frame.localhost/" : "frame://localhost/";
    return base + encodeURIComponent(String(id)) + ".bmp";
  }

  // The latest showFrame/clearFrame call per image: an older decode that finishes later is stale.
  const tokens = new WeakMap();

  function bump(img) {
    const token = (tokens.get(img) || 0) + 1;
    tokens.set(img, token);
    return token;
  }

  function hide(img) {
    img.removeAttribute("src");
    img.style.visibility = "hidden";
  }

  /** Drops the image and hides it, so a previous capture never shows; cancels a pending decode. */
  function clearFrame(img) {
    bump(img);
    hide(img);
  }

  /**
   * Shows frame `id`: the image stays hidden until it decodes, then the paint is reported
   * (`onPainted`) after two animation frames. A frame that fails to decode closes the overlay
   * (`close`) instead of leaving a black screen. Resolves to "painted", "closed" or "stale"
   * (a newer showFrame or a clearFrame ran while this one decoded: nothing is shown or reported).
   */
  async function showFrame({ img, id, userAgent, raf, onPainted, close }) {
    const token = bump(img);
    hide(img);
    img.src = frameUrl(id, userAgent);
    try {
      await img.decode();
    } catch (e) {
      if (tokens.get(img) !== token) return "stale";
      hide(img);
      close(e);
      return "closed";
    }
    if (tokens.get(img) !== token) return "stale";
    img.style.visibility = "visible";
    // The first frame schedules the paint, the second runs after it reached the screen.
    raf(() => raf(() => onPainted(id)));
    return "painted";
  }

  // ---- Selection geometry, in CSS pixels unless noted ----

  /** Smallest selection edge in CSS pixels; a drag that ends smaller is discarded. */
  const MIN_SIZE = 4;
  /** The eight resize handles: row (t, m, b) then column (l, m, r). */
  const HANDLES = ["tl", "tm", "tr", "ml", "mr", "bl", "bm", "br"];

  function clamp(v, lo, hi) {
    return Math.min(Math.max(v, lo), hi);
  }

  /** The rectangle {x, y, w, h} between two corners, whichever way it was dragged. */
  function normalizeRect(x1, y1, x2, y2) {
    return { x: Math.min(x1, x2), y: Math.min(y1, y2), w: Math.abs(x2 - x1), h: Math.abs(y2 - y1) };
  }

  /** Keeps point (x, y) inside `bounds` ({width, height}). */
  function clampPoint(x, y, bounds) {
    return { x: clamp(x, 0, bounds.width), y: clamp(y, 0, bounds.height) };
  }

  /** Moves `rect` by (dx, dy), stopping at the bounds; the size never changes. */
  function moveRect(rect, dx, dy, bounds) {
    return {
      x: clamp(rect.x + dx, 0, Math.max(0, bounds.width - rect.w)),
      y: clamp(rect.y + dy, 0, Math.max(0, bounds.height - rect.h)),
      w: rect.w,
      h: rect.h,
    };
  }

  /**
   * Drags `handle` of `rect` to pointer (px, py): only the edges that handle owns move, they stay
   * inside the bounds and never cross the opposite edge (the selection keeps at least `min`).
   */
  function resizeRect(rect, handle, px, py, bounds, min = MIN_SIZE) {
    let left = rect.x;
    let top = rect.y;
    let right = rect.x + rect.w;
    let bottom = rect.y + rect.h;
    if (handle.includes("l")) left = clamp(px, 0, Math.max(0, right - min));
    if (handle.includes("r")) right = clamp(px, Math.min(bounds.width, left + min), bounds.width);
    if (handle[0] === "t") top = clamp(py, 0, Math.max(0, bottom - min));
    if (handle[0] === "b") bottom = clamp(py, Math.min(bounds.height, top + min), bounds.height);
    return { x: left, y: top, w: right - left, h: bottom - top };
  }

  /** The handle within `radius` of point (x, y) (the nearest one), or null. */
  function hitHandle(rect, x, y, radius) {
    let best = null;
    let bestDist = Infinity;
    for (const name of HANDLES) {
      const hx = name.includes("l") ? rect.x : name.includes("r") ? rect.x + rect.w : rect.x + rect.w / 2;
      const hy = name[0] === "t" ? rect.y : name[0] === "b" ? rect.y + rect.h : rect.y + rect.h / 2;
      const d = Math.hypot(x - hx, y - hy);
      if (d <= radius && d < bestDist) {
        best = name;
        bestDist = d;
      }
    }
    return best;
  }

  /** True when (x, y) is inside `rect` (edges included). */
  function insideRect(rect, x, y) {
    return x >= rect.x && x <= rect.x + rect.w && y >= rect.y && y <= rect.y + rect.h;
  }

  /**
   * A CSS-pixel rectangle as whole frame pixels. `css` is the window's inner size, `frame` the
   * captured bitmap's size; each axis uses its own ratio, because the bitmap is stretched over
   * the window. The result is at least 1x1 and always inside the frame.
   */
  function cssRectToFrame(rect, css, frame) {
    const sx = frame.width / css.width;
    const sy = frame.height / css.height;
    const x = clamp(Math.round(rect.x * sx), 0, frame.width - 1);
    const y = clamp(Math.round(rect.y * sy), 0, frame.height - 1);
    const right = clamp(Math.round((rect.x + rect.w) * sx), x + 1, frame.width);
    const bottom = clamp(Math.round((rect.y + rect.h) * sy), y + 1, frame.height);
    return { x, y, w: right - x, h: bottom - y };
  }

  /**
   * Where the toolbar goes: below the selection when it fits, else above, else inside at the
   * bottom; left-aligned with the selection but kept on screen. `tb` is {width, height}.
   */
  function placeToolbar(rect, tb, bounds, gap = 12, margin = 8) {
    const x = clamp(rect.x, margin, Math.max(margin, bounds.width - tb.width - margin));
    const below = rect.y + rect.h + gap;
    const above = rect.y - gap - tb.height;
    let y;
    if (below + tb.height + margin <= bounds.height) y = below;
    else if (above >= margin) y = above;
    else y = Math.max(margin, rect.y + rect.h - tb.height - gap);
    return { x, y };
  }

  /**
   * What a key press means: "cancelText" (Esc while typing), "cancel" (Esc), "copy" (Enter,
   * Ctrl/Cmd+C), "save" (Ctrl/Cmd+S), "undo" (Ctrl/Cmd+Z) or null. While a text box is being
   * edited it owns every key except Esc. Copy and save need a selection.
   */
  function keyAction(e, { editing, hasSelection }) {
    if (e.key === "Escape") return editing ? "cancelText" : "cancel";
    if (editing) return null;
    const mod = e.ctrlKey || e.metaKey;
    const key = String(e.key).toLowerCase();
    if (mod && !e.altKey) {
      if (key === "z" && !e.shiftKey) return "undo";
      if (key === "c") return hasSelection ? "copy" : null;
      if (key === "s") return hasSelection ? "save" : null;
      return null;
    }
    if (e.key === "Enter" && hasSelection) return "copy";
    return null;
  }

  const api = {
    frameUrl, clearFrame, showFrame, MIN_SIZE, HANDLES, normalizeRect, clampPoint, moveRect,
    resizeRect, hitHandle, insideRect, cssRectToFrame, placeToolbar, keyAction,
  };
  if (typeof module !== "undefined" && module.exports) {
    module.exports = api;
  } else {
    root.CeiboShot = api;
  }
})(typeof self !== "undefined" ? self : this);
