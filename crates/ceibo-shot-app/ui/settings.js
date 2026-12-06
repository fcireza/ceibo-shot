(function () {
  "use strict";
  const { invoke } = window.__TAURI__.core;
  const L = window.CeiboSettings;
  const $ = (id) => document.getElementById(id);

  let view = null; // last View from the app
  let draft = null; // { shortcut, folderText, format, appearance }
  let recording = false;

  function showError(slot, message) {
    const el = slot === "general" ? $("general-error") : $(slot.replace("_", "-") + "-error");
    el.textContent = message || "";
    el.hidden = !message;
    if (slot === "save_folder") $("folder").setAttribute("aria-invalid", message ? "true" : "false");
  }

  function clearErrors() {
    ["shortcut", "save_folder", "general"].forEach((s) => showError(s, ""));
  }

  function render() {
    const platform = view.platform;
    document.documentElement.dataset.theme = L.themeAttribute(draft.appearance);
    $("version").textContent = "Ceibo Shot " + view.version;
    if (!recording) $("shortcut-key").textContent = L.formatAccelerator(draft.shortcut, platform);
    $("shortcut-help").textContent = "Default: " + view.default_shortcut_display + (platform === "macos" ? ". Never ⇧⌘4: macOS owns it." : ".");
    $("shortcut-reset").disabled = draft.shortcut === view.default_shortcut;
    $("shortcut-button").textContent = recording ? "Cancel" : "Change…";
    $("folder").value = draft.folderText;
    $("folder").placeholder = view.default_folder || "Default folder";
    document.querySelectorAll("[data-format]").forEach((b) => b.setAttribute("aria-pressed", String(b.dataset.format === draft.format)));
    document.querySelectorAll("[data-appearance]").forEach((b) => b.setAttribute("aria-pressed", String(b.dataset.appearance === draft.appearance)));
    $("save").disabled = !L.isDirty(view.settings, draft);
    if (view.shortcut_error && !L.isDirty(view.settings, draft)) {
      showError("shortcut", "Shortcut unavailable: " + view.shortcut_error);
    }
  }

  function load(next) {
    view = next;
    const s = next.settings;
    draft = { shortcut: s.shortcut, folderText: s.save_folder || "", format: s.format, appearance: s.appearance };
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
    $("shortcut-key").textContent = "Press the shortcut…";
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
      showError("shortcut", "That key cannot be used in a shortcut.");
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
    draft.shortcut = r.accelerator;
    stopRecording();
  }, true);

  $("shortcut-button").addEventListener("click", () => (recording ? stopRecording() : startRecording()));
  $("shortcut-reset").addEventListener("click", () => {
    draft.shortcut = view.default_shortcut;
    showError("shortcut", "");
    render();
  });
  $("folder").addEventListener("input", (e) => {
    draft.folderText = e.target.value;
    showError("save_folder", "");
    render();
  });
  document.querySelectorAll("[data-format]").forEach((b) => b.addEventListener("click", () => { draft.format = b.dataset.format; render(); }));
  document.querySelectorAll("[data-appearance]").forEach((b) => b.addEventListener("click", () => { draft.appearance = b.dataset.appearance; render(); }));

  $("save").addEventListener("click", async () => {
    clearErrors();
    $("status").textContent = "";
    $("save").disabled = true;
    try {
      load(await invoke("set_settings", { settings: L.buildSettings(view.settings, draft) }));
      $("status").textContent = "Saved.";
    } catch (error) {
      const { slot, message } = L.errorSlot(error);
      showError(slot, message);
      render();
    }
  });
  $("cancel").addEventListener("click", () => invoke("close_settings"));

  invoke("get_settings").then((v) => {
    load(v);
    if (v.notice) {
      $("notice").textContent = v.notice;
      $("notice").hidden = false;
    }
  }).catch((error) => showError("general", L.errorSlot(error).message));
})();
