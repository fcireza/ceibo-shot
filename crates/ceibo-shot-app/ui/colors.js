// Color logic for the overlay's color picker, shared by the webview (window.CeiboColors) and the
// Node tests (require): hex/RGB/HSV conversion and validation, the "most used colors" ranking (use
// counts, defaults) and parsing of the stored state. No DOM here.
(function (root) {
  "use strict";

  const MAX_TRACKED = 64; // colors whose use count is kept
  const MAX_COUNT = 1000000;
  const STORAGE_KEY = "ceibo-shot.colors";

  const clamp01 = (x) => Math.max(0, Math.min(1, Number.isFinite(x) ? x : 0));
  const round4 = (x) => Math.round(x * 10000) / 10000;

  /** "#rrggbb" or "#rgb" (the # optional, any case) -> lowercase "#rrggbb", or null. */
  function parseHex(text) {
    if (typeof text !== "string") return null;
    let t = text.trim().replace(/^#/, "");
    if (/^[0-9a-f]{3}$/i.test(t)) t = t.replace(/./g, "$&$&");
    return /^[0-9a-f]{6}$/i.test(t) ? "#" + t.toLowerCase() : null;
  }

  function toHex(rgb) {
    return "#" + rgb.map((x) => x.toString(16).padStart(2, "0")).join("");
  }

  function hexToRgb(hex) {
    const h = parseHex(hex);
    return h ? [1, 3, 5].map((i) => parseInt(h.slice(i, i + 2), 16)) : null;
  }

  /** {h: degrees, s: 0..1, v: 0..1} -> [r, g, b] (0..255). Hue wraps; s and v are clamped. */
  function hsvToRgb({ h, s, v }) {
    const hue = (((h % 360) + 360) % 360) || 0;
    s = clamp01(s);
    v = clamp01(v);
    const f = (n) => {
      const k = (n + hue / 60) % 6;
      return v - v * s * Math.max(0, Math.min(k, 4 - k, 1));
    };
    return [f(5), f(3), f(1)].map((x) => Math.round(x * 255));
  }

  function rgbToHsv([r, g, b]) {
    r /= 255; g /= 255; b /= 255;
    const max = Math.max(r, g, b);
    const d = max - Math.min(r, g, b);
    let h = 0;
    if (d) {
      if (max === r) h = ((g - b) / d + 6) % 6;
      else if (max === g) h = (b - r) / d + 2;
      else h = (r - g) / d + 4;
    }
    return { h: h * 60, s: max ? d / max : 0, v: max };
  }

  const hsvToHex = (hsv) => toHex(hsvToRgb(hsv));
  const hexToHsv = (hex) => {
    const rgb = hexToRgb(hex);
    return rgb ? rgbToHsv(rgb) : null;
  };

  /**
   * Keyboard on the saturation/brightness square: left/right change saturation, up/down
   * brightness, by 1 % (10 % with Shift). Returns the new {h, s, v}, or null for other keys.
   */
  function stepSv(hsv, key, shift) {
    const step = shift ? 0.1 : 0.01;
    let { s, v } = hsv;
    if (key === "ArrowLeft") s -= step;
    else if (key === "ArrowRight") s += step;
    else if (key === "ArrowUp") v += step;
    else if (key === "ArrowDown") v -= step;
    else return null;
    return { h: hsv.h, s: round4(clamp01(s)), v: round4(clamp01(v)) };
  }

  // Defaults for a new user: the app's red (same value as the #notice border token), white, black.
  const DEFAULT_COLORS = ["#ec3a22", "#ffffff", "#000000"];
  const NAMES = { "#ec3a22": "Rojo", "#ffffff": "Blanco", "#000000": "Negro" };
  const colorName = (hex) => NAMES[hex] || String(hex).toUpperCase();

  /**
   * Use counts are an ordered list of [hex, count] pairs, in order of first use (that order breaks
   * ties). Every function returns a new list.
   */

  /** One more use of `hex`. Keeps at most MAX_TRACKED colors: the least used (oldest first) go. */
  function recordUse(uses, hex) {
    const h = parseHex(hex);
    if (!h) return uses.map(([c, n]) => [c, n]);
    const out = uses.map(([c, n]) => [c, c === h ? Math.min(MAX_COUNT, n + 1) : n]);
    if (!out.some(([c]) => c === h)) out.push([h, 1]);
    while (out.length > MAX_TRACKED) {
      let drop = -1;
      out.forEach(([c, n], i) => {
        if (c !== h && (drop < 0 || n < out[drop][1])) drop = i;
      });
      out.splice(drop, 1);
    }
    return out;
  }

  /** The `n` most used colors (ties: first used first), completed with the unused defaults. */
  function mostUsed(uses, n = 3) {
    const ranked = uses
      .map(([c, count], i) => ({ c, count, i }))
      .sort((a, b) => b.count - a.count || a.i - b.i)
      .map((e) => e.c);
    for (const d of DEFAULT_COLORS) if (!ranked.includes(d)) ranked.push(d);
    return ranked.slice(0, n);
  }

  /** Stored text -> {current: hex | null, uses: [[hex, count]]}; anything invalid is dropped. */
  function parseStored(raw) {
    const empty = { current: null, uses: [] };
    let data;
    try {
      data = JSON.parse(raw);
    } catch (_) {
      return empty;
    }
    if (!data || typeof data !== "object" || Array.isArray(data)) return empty;
    const current = parseHex(data.current);
    const uses = [];
    if (Array.isArray(data.uses)) {
      for (const item of data.uses) {
        if (!Array.isArray(item)) continue;
        const c = parseHex(item[0]);
        const count = item[1];
        if (!c || !Number.isInteger(count) || count < 1) continue;
        const n = Math.min(MAX_COUNT, count);
        const seen = uses.find((u) => u[0] === c);
        if (seen) seen[1] = Math.min(MAX_COUNT, seen[1] + n);
        else uses.push([c, n]);
      }
    }
    if (uses.length > MAX_TRACKED) {
      // keep the most used (ties: first stored), in storage order
      const keep = new Set(
        uses.map((u, i) => ({ u, i })).sort((a, b) => b.u[1] - a.u[1] || a.i - b.i).slice(0, MAX_TRACKED).map((e) => e.u),
      );
      return { current, uses: uses.filter((u) => keep.has(u)) };
    }
    return { current, uses };
  }

  const serializeStored = ({ current, uses }) => JSON.stringify({ current, uses });

  const api = {
    MAX_TRACKED, MAX_COUNT, STORAGE_KEY, DEFAULT_COLORS, colorName, parseHex, toHex, hexToRgb, hsvToRgb,
    rgbToHsv, hsvToHex, hexToHsv, stepSv, recordUse, mostUsed, parseStored, serializeStored,
  };
  if (typeof module !== "undefined" && module.exports) {
    module.exports = api;
  } else {
    root.CeiboColors = api;
  }
})(typeof self !== "undefined" ? self : this);
