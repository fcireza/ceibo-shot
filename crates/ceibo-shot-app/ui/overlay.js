// Overlay: shows the frozen frame, reports the first paint, and closes on Esc.
(function () {
  "use strict";
  const { invoke } = window.__TAURI__.core;
  const { listen } = window.__TAURI__.event;
  const img = document.getElementById("frame");

  listen("frame", async (event) => {
    const { id } = event.payload;
    img.src = window.CeiboShot.frameUrl(id, navigator.userAgent);
    try {
      await img.decode();
    } catch (e) {
      console.error("frame decode failed", e);
      return;
    }
    // Two frames: the first schedules the paint, the second runs after it reached the screen.
    requestAnimationFrame(() => requestAnimationFrame(() => invoke("overlay_painted", { id })));
  });

  window.addEventListener("keydown", (e) => {
    if (e.key === "Escape") {
      invoke("overlay_close");
    }
  });
})();
