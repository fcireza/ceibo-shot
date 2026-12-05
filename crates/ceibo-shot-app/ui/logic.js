// Pure overlay logic, shared by the webview (window.CeiboShot) and the Node tests (require).
(function (root) {
  "use strict";

  /** URL of frame `id` on the custom `frame` protocol (Windows uses http://<scheme>.localhost). */
  function frameUrl(id, userAgent) {
    const windows = /Windows/i.test(userAgent || "");
    const base = windows ? "http://frame.localhost/" : "frame://localhost/";
    return base + encodeURIComponent(String(id)) + ".bmp";
  }

  const api = { frameUrl };
  if (typeof module !== "undefined" && module.exports) {
    module.exports = api;
  } else {
    root.CeiboShot = api;
  }
})(typeof self !== "undefined" ? self : this);
