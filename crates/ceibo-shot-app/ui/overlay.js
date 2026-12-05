// Overlay: shows the frozen frame, reports the first paint, and closes on Esc.
(function () {
  "use strict";
  const { invoke } = window.__TAURI__.core;
  const { listen } = window.__TAURI__.event;
  const { showFrame, clearFrame } = window.CeiboShot;
  const img = document.getElementById("frame");
  clearFrame(img);

  listen("frame", (event) => {
    showFrame({
      img,
      id: event.payload.id,
      userAgent: navigator.userAgent,
      raf: (fn) => requestAnimationFrame(fn),
      onPainted: (id) => invoke("overlay_painted", { id }),
      close: (e) => {
        console.error("frame decode failed", e);
        invoke("overlay_close");
      },
    });
  });

  // The overlay was hidden: forget the frame.
  listen("overlay-closed", () => clearFrame(img));

  window.addEventListener("keydown", (e) => {
    if (e.key === "Escape") {
      clearFrame(img);
      invoke("overlay_close");
    }
  });
})();
