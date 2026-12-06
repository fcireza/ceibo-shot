// Overlay: shows the frozen frame, lets you select an area, annotate it and copy or save it.
(function () {
  "use strict";
  const { invoke } = window.__TAURI__.core;
  const { listen } = window.__TAURI__.event;
  const L = window.CeiboShot;
  const A = window.CeiboAnnotate;
  const C = window.CeiboColors;
  const T = window.CeiboToolbar;
  const $ = (id) => document.getElementById(id);

  const img = $("frame");
  const dim = $("dim");
  const selEl = $("sel");
  const ann = $("ann");
  const badge = $("size");
  const tb = $("tb");
  const textInput = $("text");
  const notice = $("notice");
  const HANDLE_RADIUS = 9;
  const CURSORS = {
    tl: "nwse-resize", br: "nwse-resize", tr: "nesw-resize", bl: "nesw-resize",
    tm: "ns-resize", bm: "ns-resize", ml: "ew-resize", mr: "ew-resize",
  };

  const state = {
    frame: null, // {id, width, height}: the captured bitmap, in frame pixels
    sel: null, // the selection {x, y, w, h}, in CSS pixels
    tool: null, // an annotation tool, or null to move/resize the selection
    color: C.DEFAULT_COLORS[0],
    uses: [], // [hex, count] pairs: how many annotations each color has drawn, in first-use order
    tbPos: null, // where the user dragged the toolbar ({x, y}), or null to follow the selection
    stack: A.createStack(),
    draft: null, // the shape being dragged
    drag: null, // {kind: "create" | "move" | "resize" | "draw", ...}
    editing: null, // the text being typed: {fp, size, color}
    busy: false,
  };

  const bounds = () => ({ width: window.innerWidth, height: window.innerHeight });
  /** Frame pixels per CSS pixel (stroke widths and text sizes follow it). */
  const scale = () => (state.frame ? state.frame.width / window.innerWidth : 1);
  const toFrame = (p) => ({
    x: (p.x * state.frame.width) / window.innerWidth,
    y: (p.y * state.frame.height) / window.innerHeight,
  });
  const selFrame = () => L.cssRectToFrame(state.sel, bounds(), state.frame);

  // ---- Drawing the UI, at most once per animation frame ----

  let queued = false;
  function schedule() {
    if (queued) return;
    queued = true;
    requestAnimationFrame(() => {
      queued = false;
      render();
    });
  }

  function place(el, x, y, w, h) {
    el.style.left = x + "px";
    el.style.top = y + "px";
    if (w !== undefined) {
      el.style.width = w + "px";
      el.style.height = h + "px";
    }
  }

  function render() {
    dim.hidden = !state.frame || !!state.sel;
    if (!state.sel || !state.frame) {
      selEl.hidden = true;
      tb.hidden = true;
      return;
    }
    const f = selFrame();
    selEl.hidden = false;
    place(selEl, state.sel.x, state.sel.y, state.sel.w, state.sel.h);
    badge.textContent = `${f.w} × ${f.h}`;
    badge.classList.toggle("inside", state.sel.y < 34);

    const creating = state.drag && state.drag.kind === "create";
    tb.hidden = !!creating;
    if (!creating) {
      const size = { width: tb.offsetWidth, height: tb.offsetHeight };
      const at = state.tbPos ? T.clampPosition(state.tbPos, size, bounds()) : L.placeToolbar(state.sel, size, bounds());
      place(tb, at.x, at.y);
    }
    $("undo").disabled = !state.stack.canUndo();
    $("copy").disabled = state.busy;
    $("save").disabled = state.busy;

    if (ann.width !== f.w || ann.height !== f.h) {
      ann.width = f.w;
      ann.height = f.h;
    }
    const ctx = ann.getContext("2d");
    ctx.clearRect(0, 0, f.w, f.h);
    A.renderShapes(ctx, state.draft ? [...state.stack.shapes, state.draft] : state.stack.shapes, {
      origin: { x: f.x, y: f.y },
      size: { w: f.w, h: f.h },
      source: img,
      sourceOrigin: { x: 0, y: 0 },
      sourceSize: { w: state.frame.width, h: state.frame.height },
    });
  }

  // ---- Session ----

  function resetSession() {
    state.sel = null;
    state.tool = null;
    state.draft = null;
    state.drag = null;
    state.editing = null;
    state.busy = false;
    gripDrag = null;
    tb.classList.remove("moving");
    state.stack.clear();
    textInput.hidden = true;
    textInput.value = "";
    closePicker(false);
    showNotice("");
    syncTools();
    document.body.style.cursor = "";
    schedule();
  }

  function clearFrameAndUi() {
    L.clearFrame(img);
    state.frame = null;
    resetSession();
  }

  function showNotice(message) {
    notice.textContent = message;
    notice.hidden = message === "";
  }

  function cancel() {
    clearFrameAndUi();
    invoke("overlay_close");
  }

  // ---- Tools and palette ----

  function syncTools() {
    for (const b of tb.querySelectorAll(".t")) b.setAttribute("aria-pressed", String(b.dataset.tool === state.tool));
    for (const b of tb.querySelectorAll(".sw")) b.setAttribute("aria-pressed", String(b.dataset.color === state.color));
  }

  // ---- Colors: the current one, the most used ones and the picker ----

  // The overlay webview's localStorage keeps them across captures and restarts. It may be
  // unavailable or hold anything: invalid values are dropped, and a failed write is ignored.
  function loadColors() {
    let raw = null;
    try {
      raw = localStorage.getItem(C.STORAGE_KEY);
    } catch (_) { /* storage unavailable: start with the defaults */ }
    const stored = C.parseStored(raw);
    if (stored.current) state.color = stored.current;
    state.uses = stored.uses;
  }

  function saveColors() {
    try {
      localStorage.setItem(C.STORAGE_KEY, C.serializeStored({ current: state.color, uses: state.uses }));
    } catch (_) { /* the colors just won't be remembered */ }
  }

  function renderColors() {
    const cur = $("cur");
    cur.style.background = state.color;
    cur.setAttribute("aria-label", "Color actual: " + state.color.toUpperCase());
    const box = $("recent");
    box.textContent = "";
    const counts = new Map(state.uses);
    for (const c of C.mostUsed(state.uses)) {
      const n = counts.get(c) || 0;
      const label = `Más usado: ${C.colorName(c)}${n ? ` (${n} ${n === 1 ? "uso" : "usos"})` : ""}`;
      const b = document.createElement("button");
      b.type = "button";
      b.className = "sw rc";
      b.dataset.color = c;
      b.style.background = c;
      if (c === "#ffffff") b.style.borderColor = "rgba(255,255,255,.35)";
      b.title = label;
      b.setAttribute("aria-label", label);
      box.appendChild(b);
    }
    syncTools();
  }

  function useColor(c) {
    state.color = c;
    saveColors();
    renderColors();
  }

  /** An annotation was drawn with `color`: one more use. */
  function noteUse(color) {
    state.uses = C.recordUse(state.uses, color);
    saveColors();
    renderColors();
  }

  // The picker: a saturation/brightness square, a hue slider and a hex field.
  const pop = $("pop");
  const pkb = $("pkb");
  const sv = $("sv");
  const hue = $("hue");
  const hex = $("hex");
  let hsv = { h: 0, s: 1, v: 1 };

  function drawPicker(fromHex) {
    const rgb = C.hsvToRgb(hsv);
    const x = C.toHex(rgb);
    sv.style.setProperty("--h", String(Math.round(hsv.h)));
    $("svt").style.left = hsv.s * 100 + "%";
    $("svt").style.top = (1 - hsv.v) * 100 + "%";
    hue.value = String(Math.round(hsv.h) % 360);
    $("prev").style.background = x;
    $("rgb").textContent = rgb.join(", ");
    sv.setAttribute("aria-valuenow", String(Math.round(hsv.s * 100)));
    sv.setAttribute("aria-valuetext", `Saturación ${Math.round(hsv.s * 100)} %, brillo ${Math.round(hsv.v * 100)} %`);
    if (!fromHex) hex.value = x.toUpperCase();
    hex.removeAttribute("aria-invalid");
  }

  const pickerOpen = () => !pop.hidden;

  function closePicker(returnFocus) {
    pop.hidden = true;
    pkb.setAttribute("aria-expanded", "false");
    if (returnFocus) pkb.focus();
  }

  function openPicker() {
    hsv = C.hexToHsv(state.color) || hsv;
    drawPicker(false);
    pop.hidden = false;
    // Open toward the side with room (the toolbar can be anywhere on the screen).
    const way = T.popoverPlacement(
      $("palette").getBoundingClientRect(),
      { width: pop.offsetWidth, height: pop.offsetHeight },
      bounds(),
    );
    pop.classList.toggle("below", way.vertical === "below");
    pop.classList.toggle("left", way.horizontal === "left");
    pkb.setAttribute("aria-expanded", "true");
    sv.focus();
  }

  function svAt(e) {
    const r = sv.getBoundingClientRect();
    hsv = {
      h: hsv.h,
      s: Math.max(0, Math.min(1, (e.clientX - r.left) / r.width)),
      v: 1 - Math.max(0, Math.min(1, (e.clientY - r.top) / r.height)),
    };
    drawPicker(false);
  }

  let draggingSv = false;
  sv.addEventListener("pointerdown", (e) => {
    draggingSv = true;
    sv.setPointerCapture(e.pointerId);
    svAt(e);
    e.preventDefault();
    sv.focus();
  });
  sv.addEventListener("pointermove", (e) => { if (draggingSv) svAt(e); });
  sv.addEventListener("pointerup", () => { draggingSv = false; });
  sv.addEventListener("pointercancel", () => { draggingSv = false; });
  sv.addEventListener("keydown", (e) => {
    const next = C.stepSv(hsv, e.key, e.shiftKey);
    if (!next) return;
    e.preventDefault();
    hsv = next;
    drawPicker(false);
  });
  hue.addEventListener("input", () => {
    hsv = { ...hsv, h: Number(hue.value) };
    drawPicker(false);
  });
  hex.addEventListener("input", () => {
    const x = C.parseHex(hex.value);
    if (x) {
      hsv = C.hexToHsv(x);
      drawPicker(true);
    } else {
      hex.setAttribute("aria-invalid", "true");
    }
  });

  function applyPicker() {
    const x = C.parseHex(hex.value);
    if (!x) {
      hex.setAttribute("aria-invalid", "true");
      hex.focus();
      return;
    }
    useColor(x);
    closePicker(true);
  }

  pkb.addEventListener("click", () => (pickerOpen() ? closePicker(true) : openPicker()));
  $("puse").addEventListener("click", applyPicker);
  $("pcancel").addEventListener("click", () => closePicker(true));
  pop.addEventListener("keydown", (e) => {
    if (e.key === "Escape") {
      e.stopPropagation(); // closes the picker only, never the capture
      closePicker(true);
    } else if (e.key === "Enter" && e.target === hex) {
      e.stopPropagation();
      e.preventDefault();
      applyPicker();
    }
  });
  // A click anywhere outside the picker closes it.
  window.addEventListener("mousedown", (e) => {
    if (pickerOpen() && !pop.contains(e.target) && e.target !== pkb) closePicker(false);
  }, true);

  loadColors();
  renderColors();

  // ---- Toolbar: draggable anywhere by its handle ----

  const grip = $("grip");
  const loadTbPos = () => {
    try {
      return T.parseStored(localStorage.getItem(T.STORAGE_KEY));
    } catch (_) {
      return null; // storage unavailable: the toolbar just follows the selection
    }
  };
  function saveTbPos() {
    try {
      if (state.tbPos) localStorage.setItem(T.STORAGE_KEY, T.serialize(state.tbPos));
      else localStorage.removeItem(T.STORAGE_KEY);
    } catch (_) { /* the position just won't be remembered */ }
  }
  const tbSize = () => ({ width: tb.offsetWidth, height: tb.offsetHeight });
  state.tbPos = loadTbPos();

  let gripDrag = null;
  grip.addEventListener("pointerdown", (ev) => {
    if (ev.button !== 0) return;
    commitText(); // preventDefault below suppresses mousedown, which would have committed it
    gripDrag = { dx: ev.clientX - tb.offsetLeft, dy: ev.clientY - tb.offsetTop };
    grip.setPointerCapture(ev.pointerId);
    tb.classList.add("moving");
    ev.preventDefault();
    ev.stopPropagation();
  });
  grip.addEventListener("pointermove", (ev) => {
    if (!gripDrag) return;
    state.tbPos = T.clampPosition({ x: ev.clientX - gripDrag.dx, y: ev.clientY - gripDrag.dy }, tbSize(), bounds());
    closePicker(false);
    schedule();
  });
  const endGripDrag = () => {
    if (!gripDrag) return;
    gripDrag = null;
    tb.classList.remove("moving");
    saveTbPos();
  };
  grip.addEventListener("pointerup", endGripDrag);
  grip.addEventListener("pointercancel", endGripDrag);
  grip.addEventListener("keydown", (ev) => {
    if (ev.key === "Home") {
      ev.stopPropagation();
      ev.preventDefault();
      state.tbPos = null; // back to following the selection
    } else {
      const stored = state.tbPos || { x: tb.offsetLeft, y: tb.offsetTop };
      const from = T.clampPosition(stored, tbSize(), bounds());
      const next = T.stepPosition(from, ev.key, ev.shiftKey);
      if (!next) return;
      ev.preventDefault();
      ev.stopPropagation();
      state.tbPos = T.clampPosition(next, tbSize(), bounds());
    }
    closePicker(false);
    saveTbPos();
    schedule();
  });

  tb.addEventListener("mousedown", () => commitText(), true);
  tb.addEventListener("click", (e) => {
    const button = e.target.closest("button");
    if (!button) return;
    if (button.dataset.tool) {
      state.tool = state.tool === button.dataset.tool ? null : button.dataset.tool;
    } else if (button.dataset.color) {
      useColor(button.dataset.color);
    } else if (button.id === "undo") {
      undo();
    } else if (button.id === "copy") {
      output("copy");
    } else if (button.id === "save") {
      output("save");
    } else if (button.id === "close") {
      cancel();
    }
    syncTools();
    updateCursor();
  });

  function undo() {
    if (state.editing || state.drag) return;
    state.stack.undo();
    schedule();
  }

  // ---- Text ----

  function beginText(p) {
    const size = A.styleFor("text", scale()).size;
    state.editing = { fp: toFrame(p), size, color: state.color };
    const cssSize = size / scale();
    textInput.hidden = false;
    textInput.value = "";
    place(textInput, p.x, p.y);
    textInput.style.fontSize = cssSize + "px";
    textInput.style.height = cssSize * 1.25 + "px";
    textInput.style.lineHeight = cssSize * 1.25 + "px";
    textInput.style.color = state.color;
    sizeText();
    textInput.focus();
  }

  function sizeText() {
    const cssSize = state.editing ? state.editing.size / scale() : 22;
    textInput.style.width = Math.max(120, (textInput.value.length + 2) * cssSize * 0.62) + "px";
  }

  function commitText() {
    const editing = state.editing;
    if (!editing) return;
    state.editing = null;
    const text = textInput.value;
    textInput.hidden = true;
    textInput.value = "";
    if (text.trim() !== "") {
      state.stack.push(A.textShape(editing.fp, text, { color: editing.color, size: editing.size }));
      noteUse(editing.color);
    }
    schedule();
  }

  function cancelText() {
    state.editing = null;
    textInput.hidden = true;
    textInput.value = "";
  }

  textInput.addEventListener("input", sizeText);
  textInput.addEventListener("blur", commitText);
  textInput.addEventListener("keydown", (e) => {
    if (e.key === "Enter") {
      e.preventDefault();
      commitText();
    }
  });

  // ---- Mouse ----

  function point(e) {
    return L.clampPoint(e.clientX, e.clientY, bounds());
  }

  function updateCursor(p) {
    let cursor = "crosshair";
    const d = state.drag;
    if (d && d.kind === "move") cursor = "move";
    else if (d && d.kind === "resize") cursor = CURSORS[d.handle];
    else if (!d && p && state.sel) {
      const h = L.hitHandle(state.sel, p.x, p.y, HANDLE_RADIUS);
      if (h) cursor = CURSORS[h];
      else if (L.insideRect(state.sel, p.x, p.y)) cursor = state.tool === "text" ? "text" : state.tool ? "crosshair" : "move";
    }
    document.body.style.cursor = cursor;
  }

  window.addEventListener("mousedown", (e) => {
    if (e.button !== 0 || !state.frame || state.busy) return;
    if (tb.contains(e.target) || e.target === textInput) return;
    e.preventDefault();
    showNotice("");
    commitText();
    const p = point(e);
    const sel = state.sel;
    if (sel) {
      const handle = L.hitHandle(sel, p.x, p.y, HANDLE_RADIUS);
      if (handle) {
        state.drag = { kind: "resize", handle };
      } else if (L.insideRect(sel, p.x, p.y)) {
        if (state.tool === "text") {
          beginText(p);
          return;
        }
        if (state.tool) {
          const style = { color: state.color, ...A.styleFor(state.tool, scale()) };
          state.draft = A.startShape(state.tool, toFrame(p), style);
          state.drag = { kind: "draw" };
        } else {
          state.drag = { kind: "move", start: p, rect: sel };
        }
      }
    }
    if (!state.drag) {
      state.drag = { kind: "create", anchor: p };
      state.sel = { x: p.x, y: p.y, w: 0, h: 0 };
    }
    updateCursor(p);
    schedule();
  });

  window.addEventListener("mousemove", (e) => {
    const p = point(e);
    const d = state.drag;
    if (!d) {
      updateCursor(p);
      return;
    }
    if (d.kind === "create") state.sel = L.normalizeRect(d.anchor.x, d.anchor.y, p.x, p.y);
    else if (d.kind === "move") state.sel = L.moveRect(d.rect, p.x - d.start.x, p.y - d.start.y, bounds());
    else if (d.kind === "resize") state.sel = L.resizeRect(state.sel, d.handle, p.x, p.y, bounds());
    else if (d.kind === "draw") A.extendShape(state.draft, toFrame(p));
    schedule();
  });

  window.addEventListener("mouseup", (e) => {
    const d = state.drag;
    if (!d) return;
    state.drag = null;
    if (d.kind === "create" && (state.sel.w < L.MIN_SIZE || state.sel.h < L.MIN_SIZE)) {
      state.sel = null;
    } else if (d.kind === "draw") {
      if (!A.isDegenerate(state.draft)) {
        state.stack.push(state.draft);
        if (state.draft.tool !== "blur") noteUse(state.draft.color); // pixelate draws no color
      }
      state.draft = null;
    }
    updateCursor(point(e));
    schedule();
  });

  // ---- Output ----

  /** Composes the selection at full frame resolution: the original pixels plus the annotations. */
  async function composePng() {
    const f = selFrame();
    const raw = await invoke("frame_crop", { x: f.x, y: f.y, w: f.w, h: f.h });
    if (!(raw instanceof ArrayBuffer) || raw.byteLength !== f.w * f.h * 4) {
      throw new Error("the captured pixels are not available");
    }
    const base = document.createElement("canvas");
    base.width = f.w;
    base.height = f.h;
    base.getContext("2d").putImageData(new ImageData(new Uint8ClampedArray(raw), f.w, f.h), 0, 0);
    const out = document.createElement("canvas");
    out.width = f.w;
    out.height = f.h;
    const ctx = out.getContext("2d");
    ctx.drawImage(base, 0, 0);
    A.renderShapes(ctx, state.stack.shapes, {
      origin: { x: f.x, y: f.y },
      size: { w: f.w, h: f.h },
      source: base,
      sourceOrigin: { x: f.x, y: f.y },
      sourceSize: { w: f.w, h: f.h },
    });
    const blob = await new Promise((resolve, reject) =>
      out.toBlob((b) => (b ? resolve(b) : reject(new Error("cannot encode the image"))), "image/png"),
    );
    return new Uint8Array(await blob.arrayBuffer());
  }

  async function output(kind) {
    if (!state.sel || !state.frame || state.busy || state.drag) return;
    commitText();
    state.busy = true;
    showNotice("");
    render();
    try {
      const png = await composePng();
      await invoke(kind === "copy" ? "output_copy" : "output_save", png);
    } catch (err) {
      state.busy = false;
      showNotice(`${kind === "copy" ? "No se pudo copiar" : "No se pudo guardar"}: ${err && err.message ? err.message : err}`);
      schedule();
      return;
    }
    state.busy = false;
    await invoke("overlay_close");
  }

  // ---- Keyboard ----

  window.addEventListener("keydown", (e) => {
    if (pop.contains(e.target)) return; // the picker handles its own keys
    if (e.key === "Escape" && pickerOpen()) {
      e.preventDefault();
      closePicker(true);
      return;
    }
    const action = L.keyAction(e, { editing: !!state.editing, hasSelection: !!state.sel && !state.drag });
    if (!action) return;
    e.preventDefault();
    if (action === "cancelText") cancelText();
    else if (action === "cancel") cancel();
    else if (action === "undo") undo();
    else output(action);
  });

  window.addEventListener("resize", schedule);

  // ---- Frames from Rust ----

  const frameListener = listen("frame", (event) => {
    resetSession();
    state.frame = { id: event.payload.id, width: event.payload.width, height: event.payload.height };
    schedule();
    L.showFrame({
      img,
      id: event.payload.id,
      userAgent: navigator.userAgent,
      raf: (fn) => requestAnimationFrame(fn),
      onPainted: (id) => invoke("overlay_painted", { id }),
      close: (err) => {
        console.error("frame decode failed", err);
        clearFrameAndUi();
        invoke("overlay_close");
      },
    });
  });

  // The overlay was hidden: forget the frame and everything drawn on it.
  const closedListener = listen("overlay-closed", clearFrameAndUi);

  clearFrameAndUi();

  // Tell Rust the page listens for frames: a capture right after launch waits for this.
  // Report even if a listener failed (logged), so captures never wait the full limit each time.
  Promise.allSettled([frameListener, closedListener]).then((results) => {
    for (const r of results) {
      if (r.status === "rejected") console.error("overlay listener failed", r.reason);
    }
    return invoke("overlay_ready").catch((e) => console.error("overlay_ready failed", e));
  });
})();
