(function () {
  "use strict";
  const { invoke } = window.__TAURI__.core;
  const { listen } = window.__TAURI__.event;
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
  let missing = null; // last "faltan permisos / requisitos" block, or null
  let pane = "general";
  let userPicked = false;
  let updateInfo = null; // last Info of the updater (see updates.rs), or null before it answers
  const SOUND_HELP = {
    macos: "Sonidos de macOS (/System/Library/Sounds).",
    windows: "Sonidos de Windows (C:\\Windows\\Media).",
    linux: "Sonidos del tema de sonidos del sistema (freedesktop).",
  };

  // The sidebar: a vertical tablist. Arrow keys move the focus and the selection, Home and End
  // jump to the ends, and only the selected entry is in the Tab order.
  function renderTabs() {
    const list = L.panes(missing, updateInfo);
    pane = L.currentPane(pane, list[0].id === "need", userPicked);
    const tabs = $("tabs");
    const hadFocus = tabs.contains(document.activeElement);
    tabs.replaceChildren(...list.map((p) => {
      const b = document.createElement("button");
      b.type = "button";
      b.id = "tab-" + p.id;
      b.dataset.pane = p.id;
      b.setAttribute("role", "tab");
      b.setAttribute("aria-controls", "pane-" + p.id);
      b.setAttribute("aria-selected", String(p.id === pane));
      b.tabIndex = p.id === pane ? 0 : -1;
      if (p.id === "need") b.append(document.querySelector("#missing-title .wi").cloneNode(true));
      b.append(document.createTextNode(p.label));
      if (p.badge) {
        const badge = document.createElement("span");
        badge.className = "badge" + (p.badgeClass ? " " + p.badgeClass : "");
        badge.append(document.createTextNode(p.badge));
        const sr = document.createElement("span");
        sr.className = "sr";
        sr.textContent = p.badgeHelp;
        badge.append(sr);
        b.append(badge);
      }
      b.addEventListener("click", () => selectPane(p.id, true));
      return b;
    }));
    if (hadFocus) $("tab-" + pane).focus();
    document.querySelectorAll(".pane").forEach((el) => { el.hidden = el.id !== "pane-" + pane; });
  }

  function selectPane(id, picked) {
    if (picked) userPicked = true;
    pane = id;
    renderTabs();
  }

  $("tabs").addEventListener("keydown", (e) => {
    const ids = L.panes(missing, updateInfo).map((p) => p.id);
    const next = L.paneAfterKey(ids, pane, e.key);
    if (next === null) return;
    e.preventDefault();
    selectPane(next, true);
    $("tab-" + next).focus();
  });

  // `reveal` opens the section that holds the field, so an error never hides; the standing
  // "shortcut unavailable" line passes false to leave the section the person is in alone.
  function showError(slot, message, reveal = true) {
    const el = $(L.errorElementId(slot));
    el.textContent = message || "";
    el.hidden = !message;
    if (slot === "save_folder") $("folder-path").setAttribute("aria-invalid", message ? "true" : "false");
    // An error must not hide in another section.
    const target = L.paneForSlot(slot);
    if (message && target && reveal) selectPane(target, true);
  }

  function clearErrors() {
    ["shortcut", "save_folder", "general"].forEach((s) => showError(s, ""));
  }

  function render() {
    const platform = view.platform;
    const dirty = L.isDirty(view.settings, draft);
    document.documentElement.dataset.theme = L.themeAttribute(draft.appearance);
    renderAbout();

    if (!recording) $("shortcut-key").textContent = L.formatAccelerator(draft.shortcut, platform);
    $("shortcut-help").textContent = (SHORTCUT_HELP[platform] || SHORTCUT_HELP.linux) + " Predeterminado: " + view.default_shortcut_display + ".";
    $("shortcut-reset").disabled = draft.shortcut === view.default_shortcut;
    $("shortcut-button").textContent = recording ? "Cancelar atajo" : "Cambiar…";

    const folder = L.folderDisplay(draft, view.default_folder);
    $("folder-path").textContent = folder.path;
    $("folder-path").title = folder.path;
    $("folder-reset").hidden = !folder.custom;
    document.querySelectorAll("[data-format]").forEach((b) => b.setAttribute("aria-pressed", String(b.dataset.format === draft.format)));
    L.themeButtons(draft.appearance).forEach((t) => {
      const button = document.querySelector('[data-appearance="' + t.value + '"]');
      button.setAttribute("aria-pressed", String(t.pressed));
      button.setAttribute("aria-label", t.label);
    });
    document.querySelectorAll("[data-switch]").forEach((box) => { box.checked = draft[box.dataset.switch]; });
    $("reveal-help").textContent = REVEAL_HELP[platform] || REVEAL_HELP.linux;

    renderSound();

    const status = recording ? { kind: "clean", text: "Presioná las teclas nuevas… (Esc cancela)" } : L.statusLine(dirty, justSaved);
    $("st").className = "st " + status.kind;
    $("status").textContent = status.text;
    $("save").disabled = !dirty;
    $("cancel").disabled = !dirty;

    if (view.shortcut_error && !dirty) {
      showError("shortcut", "Atajo no disponible: " + view.shortcut_error, false);
    }
  }

  // "Sonido": the select and Probar only while the sound is on; with no sounds on the system the
  // row says so.
  function renderSound() {
    $("sound-row").hidden = !draft.sound_enabled;
    const row = L.soundRow(view);
    const select = $("sound-select");
    select.hidden = !row.hasSounds;
    $("sound-play").hidden = !row.hasSounds;
    $("sound-help").textContent = row.hasSounds ? (SOUND_HELP[view.platform] || SOUND_HELP.linux) : row.message;
    if (!row.hasSounds) return;
    if (select.options.length !== view.sounds.length || view.sounds.some((n, i) => select.options[i].value !== n)) {
      select.replaceChildren(...view.sounds.map((n) => {
        const o = document.createElement("option");
        o.value = n;
        o.textContent = n;
        return o;
      }));
    }
    select.value = L.soundChoice(draft, view.sounds, view.sound_default);
  }

  // "Acerca de": the rows come from L.aboutRows; the links open in the browser through the app,
  // which only knows the three ids.
  function renderAbout() {
    $("about-rows").replaceChildren(...L.aboutRows(view.version).map((row) => {
      const line = document.createElement("div");
      line.className = "r";
      const text = document.createElement("div");
      const name = document.createElement("span");
      name.className = "lb";
      name.textContent = row.label;
      text.append(name);
      if (row.help) {
        const help = document.createElement("small");
        help.textContent = row.help;
        text.append(help);
      }
      line.append(text);
      if (row.link) {
        const button = document.createElement("button");
        button.type = "button";
        button.className = "lnk";
        button.textContent = row.text;
        button.setAttribute("aria-label", (row.name || row.label + ": " + row.text) + " (se abre en el navegador)");
        button.addEventListener("click", () => {
          invoke("open_link", { id: row.link }).catch((error) => showError("general", L.errorSlot(error).message));
        });
        line.append(button);
      } else {
        const value = document.createElement("span");
        value.textContent = row.text;
        line.append(value);
      }
      return line;
    }));
  }

  // "Actualizaciones": everything drawn comes from L.updatePane(updateInfo).
  function copyCommand(text) {
    invoke("copy_text", { text })
      .then(() => { $("status").textContent = "Comando copiado"; })
      .catch((error) => showError("general", L.errorSlot(error).message));
  }

  function renderUpdates() {
    const m = L.updatePane(updateInfo);
    $("upd-version").textContent = m.version;
    const check = $("upd-check");
    check.hidden = !m.check.show;
    check.disabled = !m.check.enabled;
    check.textContent = m.check.label;
    check.setAttribute("aria-busy", String(!m.check.enabled && m.check.show));

    const card = $("upd-card");
    card.hidden = m.card === null;
    if (m.card) {
      card.className = "upd" + (m.card.kind === "avail" ? " avail" : "") + (m.card.kind === "err" ? " error" : "");
      if (m.card.role) card.setAttribute("role", m.card.role);
      else card.removeAttribute("role");
      $("upd-title").textContent = m.card.title;
      $("upd-detail").textContent = m.card.detail;
      $("upd-detail").hidden = m.card.detail === "";
    }
    const action = $("upd-action");
    action.hidden = m.action === null;
    if (m.action) {
      action.dataset.action = m.action.id;
      action.textContent = m.action.label;
      action.disabled = !m.action.enabled;
      action.className = m.action.primary ? "primary" : "";
    }
    $("upd-notes").textContent = m.notes;
    $("upd-notes").hidden = m.notes === "";

    $("upd-hint").hidden = m.hint === null;
    if (m.hint) {
      $("upd-hint-text").textContent = m.hint.text;
      $("upd-hint-commands").replaceChildren(...m.hint.commands.map((c) => {
        const line = document.createElement("div");
        line.className = "cmd";
        const code = document.createElement("code");
        code.textContent = c.text;
        const button = document.createElement("button");
        button.type = "button";
        button.textContent = c.copy.label;
        button.setAttribute("aria-label", c.copy.aria);
        button.addEventListener("click", () => copyCommand(c.text));
        line.append(code, button);
        return line;
      }));
      const link = $("upd-hint-link");
      link.hidden = m.hint.link === null;
      if (m.hint.link) {
        link.textContent = m.hint.link.text;
        link.setAttribute("aria-label", m.hint.link.aria);
        link.dataset.link = m.hint.link.id;
      }
    }
  }

  // A new Info (from a command or the "update-state" event): the pane and the sidebar badge
  // follow it; the settings draft is not touched.
  function setUpdateInfo(next) {
    updateInfo = next;
    renderUpdates();
    renderTabs();
  }

  function updateError(error) {
    showError("general", L.errorSlot(error).message, false);
  }

  function checkNow() {
    invoke("check_for_update").then(setUpdateInfo).catch(updateError);
  }
  $("upd-check").addEventListener("click", checkNow);
  $("upd-action").addEventListener("click", () => {
    const id = $("upd-action").dataset.action;
    if (id === "install") invoke("install_update").then(setUpdateInfo).catch((e) => { updateError(e); refreshUpdateInfo(); });
    else if (id === "restart") invoke("restart_app").catch(updateError);
    else if (id === "retry") checkNow();
  });
  $("upd-hint-link").addEventListener("click", () => {
    invoke("open_link", { id: $("upd-hint-link").dataset.link }).catch(updateError);
  });
  function refreshUpdateInfo() {
    invoke("get_update_info").then(setUpdateInfo).catch(updateError);
  }
  listen("update-state", (event) => setUpdateInfo(event.payload));

  // A tray row can open Settings on a given section (take_pending_pane / "select-pane").
  function takePendingPane() {
    invoke("take_pending_pane").then((id) => {
      if (id && L.panes(missing, updateInfo).some((p) => p.id === id)) selectPane(id, true);
    }).catch(() => {});
  }
  listen("select-pane", takePendingPane);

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
  $("sound-select").addEventListener("change", () => edit((d) => L.withSound(d, $("sound-select").value)));
  $("sound-play").addEventListener("click", () => {
    $("sound-error").hidden = true;
    invoke("play_sound", { name: L.soundChoice(draft, view.sounds, view.sound_default) }).catch((error) => {
      $("sound-error").textContent = L.errorSlot(error).message;
      $("sound-error").hidden = false;
    });
  });
  document.querySelectorAll("[data-switch]").forEach((box) => box.addEventListener("change", () => edit((d) => ({ ...d, [box.dataset.switch]: box.checked }))));

  // "Faltan permisos / requisitos": asked when Settings opens and whenever the window regains
  // focus (grant the permission, come back, the row goes away).
  function renderMissing(block) {
    const model = L.blockView(block);
    missing = model ? block : null;
    renderTabs();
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

  renderTabs();
  renderUpdates();
  refreshMissing();
  refreshUpdateInfo();
  takePendingPane();
  invoke("get_settings").then((v) => {
    load(v);
    if (v.notice) {
      $("notice").textContent = v.notice;
      $("notice").hidden = false;
    }
  }).catch((error) => showError("general", L.errorSlot(error).message));
})();
