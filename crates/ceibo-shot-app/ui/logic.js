// Pure overlay logic, shared by the webview (window.CeiboShot) and the Node tests (require).
(function (root) {
  "use strict";

  /** URL of frame `id` on the custom `frame` protocol (Windows uses http://<scheme>.localhost). */
  function frameUrl(id, userAgent) {
    const windows = /Windows/i.test(userAgent || "");
    const base = windows ? "http://frame.localhost/" : "frame://localhost/";
    return base + encodeURIComponent(String(id)) + ".bmp";
  }

  /** Drops the image and hides it, so a previous capture never shows. */
  function clearFrame(img) {
    img.removeAttribute("src");
    img.style.visibility = "hidden";
  }

  /**
   * Shows frame `id`: the image stays hidden until it decodes, then the paint is reported
   * (`onPainted`) after two animation frames. A frame that fails to decode closes the overlay
   * (`close`) instead of leaving a black screen. Resolves to "painted" or "closed".
   */
  async function showFrame({ img, id, userAgent, raf, onPainted, close }) {
    clearFrame(img);
    img.src = frameUrl(id, userAgent);
    try {
      await img.decode();
    } catch (e) {
      clearFrame(img);
      close(e);
      return "closed";
    }
    img.style.visibility = "visible";
    // The first frame schedules the paint, the second runs after it reached the screen.
    raf(() => raf(() => onPainted(id)));
    return "painted";
  }

  const api = { frameUrl, clearFrame, showFrame };
  if (typeof module !== "undefined" && module.exports) {
    module.exports = api;
  } else {
    root.CeiboShot = api;
  }
})(typeof self !== "undefined" ? self : this);
