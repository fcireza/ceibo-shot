// Overlay: shows the frozen frame, lets you select an area, annotate it and copy or save it.
(function () {
  "use strict";
  const { invoke } = window.__TAURI__.core;
  const { listen } = window.__TAURI__.event;
  const L = window.CeiboShot;
  const A = window.CeiboAnnotate;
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
    color: A.PALETTE[0].color,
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
      const at = L.placeToolbar(state.sel, { width: tb.offsetWidth, height: tb.offsetHeight }, bounds());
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
    state.stack.clear();
    textInput.hidden = true;
    textInput.value = "";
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

  for (const entry of A.PALETTE) {
    const b = document.createElement("button");
    b.className = "sw";
    b.dataset.color = entry.color;
    b.title = entry.name;
    b.setAttribute("aria-label", entry.name);
    b.style.background = entry.color;
    if (entry.color === "#ffffff") b.style.borderColor = "rgba(255,255,255,.35)";
    $("palette").appendChild(b);
  }

  tb.addEventListener("mousedown", () => commitText(), true);
  tb.addEventListener("click", (e) => {
    const button = e.target.closest("button");
    if (!button) return;
    if (button.dataset.tool) {
      state.tool = state.tool === button.dataset.tool ? null : button.dataset.tool;
    } else if (button.dataset.color) {
      state.color = button.dataset.color;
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
      if (!A.isDegenerate(state.draft)) state.stack.push(state.draft);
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
