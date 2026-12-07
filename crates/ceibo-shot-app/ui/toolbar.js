// Toolbar position logic for the overlay, shared by the webview (window.CeiboToolbar) and the
// Node tests (require): clamping to the screen, keyboard steps, the stored position and which way
// a popover opens. No DOM here.
(function (root) {
  "use strict";

  const STORAGE_KEY = "ceibo-shot.toolbar";
  const MARGIN = 8;
  const LIMIT = 100000; // stored coordinates beyond this are corrupt

  const num = (x, fallback) => (Number.isFinite(x) ? x : fallback);

  /** Keeps the whole toolbar `size` {width, height} inside `bounds` with a margin. */
  function clampPosition(pos, size, bounds, margin = MARGIN) {
    const fit = (v, extent, total) => {
      const max = Math.max(margin, total - extent - margin);
      return Math.max(margin, Math.min(num(v, margin), max));
    };
    return { x: fit(pos.x, size.width, bounds.width), y: fit(pos.y, size.height, bounds.height) };
  }

  const serialize = ({ x, y }) => JSON.stringify({ x: Math.round(x), y: Math.round(y) });

  /** Stored text -> {x, y} (whole pixels), or null when missing or invalid. */
  function parseStored(raw) {
    let data;
    try {
      data = JSON.parse(raw);
    } catch (_) {
      return null;
    }
    if (!data || typeof data !== "object" || Array.isArray(data)) return null;
    if (typeof data.x !== "number" || typeof data.y !== "number") return null;
    if (!Number.isFinite(data.x) || !Number.isFinite(data.y)) return null;
    const cap = (v) => Math.max(-LIMIT, Math.min(LIMIT, Math.round(v)));
    return { x: cap(data.x), y: cap(data.y) };
  }

  /** Arrow keys move 10 px (50 with Shift). Returns the new {x, y}, or null for other keys. */
  function stepPosition(pos, key, shift) {
    const step = shift ? 50 : 10;
    if (key === "ArrowLeft") return { x: pos.x - step, y: pos.y };
    if (key === "ArrowRight") return { x: pos.x + step, y: pos.y };
    if (key === "ArrowUp") return { x: pos.x, y: pos.y - step };
    if (key === "ArrowDown") return { x: pos.x, y: pos.y + step };
    return null;
  }

  /**
   * Which way a popover of `pop` {width, height} opens from `anchor` {left, right, top, bottom}:
   * above when it fits (else below when it fits, else the side with more room); its right edge
   * lines up with the anchor's unless that pushes it off the left of the screen.
   */
  function popoverPlacement(anchor, pop, bounds, gap = 14) {
    const above = anchor.top - gap;
    const below = bounds.height - anchor.bottom - gap;
    let vertical;
    if (above >= pop.height) vertical = "above";
    else if (below >= pop.height) vertical = "below";
    else vertical = below > above ? "below" : "above";
    const horizontal = anchor.right - pop.width >= 0 ? "right" : "left";
    return { vertical, horizontal };
  }

  const api = { STORAGE_KEY, MARGIN, LIMIT, clampPosition, serialize, parseStored, stepPosition, popoverPlacement };
  if (typeof module !== "undefined" && module.exports) {
    module.exports = api;
  } else {
    root.CeiboToolbar = api;
  }
})(typeof self !== "undefined" ? self : this);
