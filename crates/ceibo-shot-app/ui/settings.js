(function () {
  "use strict";
  const { invoke } = window.__TAURI__.core;
  const L = window.CeiboSettings;
  const $ = (id) => document.getElementById(id);

  const REVEAL_HELP = {
    macos: "Abre Finder con el archivo seleccionado.",
    windows: "Abre el Explorador con el archivo seleccionado.",
    linux: "Abre el gestor de archivos en la carpeta.",
  };
  const SHORTCUT_HELP = {
    macos: "Atajo global. Nunca ⇧⌘4: lo usa macOS.",
    windows: "Atajo global.",
    linux: "Atajo global. En GNOME Wayland lo registra la extensión.",
  };

  let view = null; // last View from the app (the last saved state)
  let draft = null; // the editable copy, see L.draftFrom
  let recording = false;
  let justSaved = false;

  function showError(slot, message) {
    const el = slot === "general" ? $("general-error") : $(slot.replace("_", "-") + "-error");
    el.textContent = message || "";
    el.hidden = !message;
    if (slot === "save_folder") {
      $("folder-path").setAttribute("aria-invalid", message ? "true" : "false");
      // An error must not hide in a collapsed card.
      if (message) $("folder-path").closest("details").open = true;
    }
    if (slot === "shortcut" && message) $("shortcut-key").closest("details").open = true;
  }

  function clearErrors() {
    ["shortcut", "save_folder", "general"].forEach((s) => showError(s, ""));
  }

  function render() {
    const platform = view.platform;
    const dirty = L.isDirty(view.settings, draft);
    document.documentElement.dataset.theme = L.themeAttribute(draft.appearance);
    $("version").textContent = "Ceibo Shot " + view.version;

    if (!recording) $("shortcut-key").textContent = L.formatAccelerator(draft.shortcut, platform);
    $("shortcut-help").textContent = (SHORTCUT_HELP[platform] || SHORTCUT_HELP.linux) + " Predeterminado: " + view.default_shortcut_display + ".";
    $("shortcut-reset").disabled = draft.shortcut === view.default_shortcut;
    $("shortcut-button").textContent = recording ? "Cancelar atajo" : "Cambiar…";

    const folder = L.folderDisplay(draft, view.default_folder);
    $("folder-path").textContent = folder.path;
    $("folder-path").title = folder.path;
    $("folder-reset").hidden = !folder.custom;
    document.querySelectorAll("[data-format]").forEach((b) => b.setAttribute("aria-pressed", String(b.dataset.format === draft.format)));
    document.querySelectorAll("[data-appearance]").forEach((b) => b.setAttribute("aria-pressed", String(b.dataset.appearance === draft.appearance)));
    document.querySelectorAll("[data-switch]").forEach((box) => { box.checked = draft[box.dataset.switch]; });
    $("reveal-help").textContent = REVEAL_HELP[platform] || REVEAL_HELP.linux;

    const sums = L.summaries(draft, platform);
    $("sum-shortcut").textContent = sums.shortcut;
    $("sum-capture").textContent = sums.capture;
    $("sum-notices").textContent = sums.notices;
    $("sum-general").textContent = sums.general;

    const status = recording ? { kind: "clean", text: "Presioná las teclas nuevas… (Esc cancela)" } : L.statusLine(dirty, justSaved);
    $("st").className = "st " + status.kind;
    $("status").textContent = status.text;
    $("save").disabled = !dirty;
    $("cancel").disabled = !dirty;

    if (view.shortcut_error && !dirty) {
      showError("shortcut", "Atajo no disponible: " + view.shortcut_error);
    }
  }

  function load(next) {
    view = next;
    draft = L.draftFrom(next.settings);
    render();
  }

  function edit(change) {
    draft = change(draft);
    justSaved = false;
    render();
  }

  function stopRecording() {
    recording = false;
    $("shortcut-key").classList.remove("recording");
    render();
  }

  function startRecording() {
    recording = true;
    $("shortcut-key").classList.add("recording");
    $("shortcut-key").textContent = "Presioná el atajo…";
    showError("shortcut", "");
    render();
  }

  document.addEventListener("keydown", (e) => {
    if (!recording) return;
    e.preventDefault();
    e.stopPropagation();
    const r = L.recordKey(e);
    if (r.cancel) return stopRecording();
    if (r.unsupported) {
      showError("shortcut", "Esa tecla no se puede usar en un atajo.");
      return;
    }
    $("shortcut-key").textContent = L.formatAccelerator(r.accelerator, view.platform) + (r.complete ? "" : "…");
    if (!r.complete) return;
    const problem = L.shortcutProblem(r.accelerator, view.platform);
    if (problem) {
      showError("shortcut", problem);
      return;
    }
    showError("shortcut", "");
    draft = { ...draft, shortcut: r.accelerator };
    justSaved = false;
    stopRecording();
  }, true);

  $("shortcut-button").addEventListener("click", () => (recording ? stopRecording() : startRecording()));
  $("shortcut-reset").addEventListener("click", () => {
    showError("shortcut", "");
    edit((d) => L.resetShortcut(d, view.default_shortcut));
  });

  // "Guardar en": the system folder picker; a cancelled picker changes nothing.
  $("folder-button").addEventListener("click", async () => {
    showError("save_folder", "");
    try {
      const chosen = await invoke("choose_folder", { start: L.folderDisplay(draft, view.default_folder).path || null });
      if (chosen) edit((d) => L.withFolder(d, chosen));
    } catch (error) {
      showError("save_folder", L.errorSlot(error).message);
    }
  });
  $("folder-reset").addEventListener("click", () => {
    showError("save_folder", "");
    edit((d) => L.withFolder(d, null));
  });

  document.querySelectorAll("[data-format]").forEach((b) => b.addEventListener("click", () => edit((d) => ({ ...d, format: b.dataset.format }))));
  document.querySelectorAll("[data-appearance]").forEach((b) => b.addEventListener("click", () => edit((d) => ({ ...d, appearance: b.dataset.appearance }))));
  document.querySelectorAll("[data-switch]").forEach((box) => box.addEventListener("change", () => edit((d) => ({ ...d, [box.dataset.switch]: box.checked }))));

  // "Faltan permisos / requisitos": asked when Settings opens and whenever the window regains
  // focus (grant the permission, come back, the row goes away).
  function renderMissing(block) {
    const model = L.blockView(block);
    $("missing").hidden = !model;
    if (!model) return;
    $("missing-name").textContent = model.title;
    $("missing-rows").replaceChildren(...model.rows.map((row) => {
      const line = document.createElement("div");
      line.className = "r";
      const text = document.createElement("div");
      const name = document.createElement("span");
      name.className = "lb";
      name.textContent = row.title;
      const help = document.createElement("small");
      help.textContent = row.help;
      row.commands.forEach((command) => {
        const code = document.createElement("code");
        code.textContent = command;
        help.append(code);
      });
      text.append(name, help);
      line.append(text);
      if (row.button) {
        const button = document.createElement("button");
        button.type = "button";
        button.className = "primary";
        button.textContent = row.button.label;
        button.setAttribute("aria-label", row.button.aria);
        button.addEventListener("click", () => {
          invoke("open_screen_recording_settings").catch((error) => showError("general", L.errorSlot(error).message));
        });
        line.append(button);
      }
      if (row.copy) {
        const button = document.createElement("button");
        button.type = "button";
        button.textContent = row.copy.label;
        button.setAttribute("aria-label", row.copy.aria);
        button.addEventListener("click", () => {
          invoke("copy_text", { text: row.copy.text })
            .then(() => { $("status").textContent = "Comando copiado"; })
            .catch((error) => showError("general", L.errorSlot(error).message));
        });
        line.append(button);
      }
      return line;
    }));
  }

  // Probes are bounded in the app (about 2 s); here a refresh never stacks on a running one and
  // a stale answer never redraws the block.
  const refresher = L.createRefresher(() => Date.now(), 6000);
  function refreshMissing() {
    const id = refresher.start();
    if (id === null) return;
    invoke("get_requirements").then((block) => {
      if (refresher.finish(id)) renderMissing(block);
    }).catch((error) => {
      if (!refresher.finish(id) || L.isBusy(error)) return;
      console.error("get_requirements failed", error);
      renderMissing(null);
    });
  }
  window.addEventListener("focus", refreshMissing);

  $("save").addEventListener("click", async () => {
    clearErrors();
    $("save").disabled = true;
    try {
      const next = await invoke("set_settings", { settings: L.buildSettings(view.settings, draft) });
      justSaved = true;
      load(next);
    } catch (error) {
      const { slot, message } = L.errorSlot(error);
      showError(slot, message);
      render();
    }
  });

  // Cancelar: back to the last saved state (this also undoes the appearance preview).
  $("cancel").addEventListener("click", () => {
    if (recording) stopRecording();
    clearErrors();
    justSaved = false;
    load(view);
  });

  refreshMissing();
  invoke("get_settings").then((v) => {
    load(v);
    if (v.notice) {
      $("notice").textContent = v.notice;
      $("notice").hidden = false;
    }
  }).catch((error) => showError("general", L.errorSlot(error).message));
})();
