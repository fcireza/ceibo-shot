# ceibo-shot-mvp: Ceibo Shot, one-shortcut screenshots for macOS and Linux (Windows later)
Lightshot-style capture: a global shortcut freezes the screen, you drag an area, annotate it and copy or save it. Same family and philosophy as Ceibo Cap: tray app, no accounts, no cloud.

## Specs
- S1: "similar a esa app pero para MacOs, Linux y en un futuro para Windows" (the app is Lightshot; macOS and Linux first, Windows later but never designed out)
- S2: "1. tauri." (one Tauri 2 stack on every system; no Swift split like Ceibo Cap)
- S3: "2. Copiar y guardaeñr." (the only outputs are copy to the clipboard and save to disk; no upload, no share link, no backend)
- S4: "3. Repo separado." (own repository `fcireza/ceibo-shot`, not inside `ceibo-cap`)
- S5: "Confirmo ceibo shot." (product name **Ceibo Shot**, code name `ceibo-shot`, following "ceibo-cap")
- S6: "genera el ODD y el design con el Logo y paleta de colores. siguiendo lo visual de ceibocap" (this document, `design/ceibo-shot/`, and the logo and palette in `brand/`, same visual language as Ceibo Cap)
- S7 (derived from the accepted proposal, not a user quote): capture the whole screen as a bitmap first and draw the selection overlay over that frozen image, so no transparent window is needed; the overlay must appear in under 150 ms (measured, spike T4).
- S8 (derived): MVP tools are pen, line, arrow, rectangle, text, marker, blur/pixelate and undo; outputs are copy (default action) and save to the Pictures folder; Esc cancels.
- S9 (derived): default shortcut ⌥⌘S on macOS and Ctrl+Alt+S on Windows and Linux (the Ceibo Cap ⌥⌘R / Ctrl+Alt+R pattern), configurable; never ⌘⇧4, which macOS owns.
- S10 (derived): Linux X11 captures directly; Linux Wayland uses the xdg-desktop-portal Screenshot and draws the overlay over the returned image; both are experimental until tried on a real machine, as in Ceibo Cap.
- S12: "tambien vamos a necesitar los file de instalacion de cada sistema y poder instalarlo por homebrew" (an installable release file per system and a Homebrew install; derived detail following Ceibo Cap `docs/RELEASING.md`: macOS `.dmg` plus cask `Casks/ceibo-shot.rb`, Linux packages (`.deb`, `.AppImage`, `.tar.gz`) plus formula `Formula/ceibo-shot.rb`, Windows installer (`.msi` or NSIS `.exe`) when Windows lands; the tap lives in this repo: `brew tap fcireza/ceibo-shot https://github.com/fcireza/ceibo-shot`)
- S11 (derived): the Ceibo Cap rules apply: feature parity on every supported platform in the same change, `unsafe_code = forbid` (any exception needs approval and its own file), OS-only code gated with `cfg`.

## Tasks
- [x] T1 (S5,S6) Brand: mark, app icon, menu-bar/tray icons, banner and `brand/gen_assets.py` (commit: b8e2636)
- [x] T2 (S6) Design: `design/ceibo-shot/` with the overlay, logo and palette, Settings and tray menu (commit: 8bf35d3)
- [x] T3 (S2,S4,S11) Scaffold: Cargo workspace (`ceibo-shot-core`, `ceibo-shot-app`), Tauri 2, `AGENTS.md`, CI (build, clippy `-D warnings`, tests), policy tests for `unsafe` (commits: 81604b1, 097bd3e, a6f8242; native review approved both slices; first CI run failed on `node --test <dir>`, fixed in T4)
- [x] T4 (S7) Spike: macOS overlay latency. Frozen full-screen capture shown in a borderless webview; record the time from shortcut to first painted frame; decide Tauri overlay vs. a native macOS overlay if over 150 ms. Result (L10): Tauri overlay kept (commit: fbffc8a; CI green on macOS, Linux, Windows)
- [x] T5 (S1,S7) `Capturer` trait and the macOS capture (ScreenCaptureKit), multi-monitor and HiDPI, screen-recording permission flow (commit: 06a6c38, see L12)
- [x] T6 (S7,S8) Selection: drag, move, eight resize handles, size badge, Esc (commits: f7ad5a5, b9cb852, ef47db5)
- [x] T7 (S8) Annotation canvas and tools, color palette, undo (commits: f7ad5a5, b9cb852)
- [x] T8 (S3,S8) Copy to clipboard and save (PNG default, JPG option), notices on failure (commits: f7ad5a5, ef47db5)
- [x] T9 (S9) Tray, global shortcut (with a notice when it cannot be registered), Settings window (shortcut, save folder, format, appearance), design 03 and 04 (commits: f7ad5a5, ef47db5, d0a3bc0)
- [ ] T10 (S10) Linux X11 capture
- [ ] T11 (S10) Linux Wayland capture through the portal
- [ ] T12 (S1) Windows capture (Windows.Graphics.Capture or DXGI)
- [x] T13 (S12) Installers per system: macOS `.dmg` (Tauri bundler, ad-hoc signed like Ceibo Cap), Linux `.deb`, `.AppImage` and `.tar.gz` (x86_64), Windows `.msi`/NSIS `.exe` (with T12); release workflow that uploads them and checksums (commits: d8b8aa3, c42e17c)
- [ ] T14 (S12) Homebrew: `Casks/ceibo-shot.rb` (macOS) and `Formula/ceibo-shot.rb` (Linux), updated by a release script like Ceibo Cap `Builds/release/update-brew.sh`; `brew install --cask ceibo-shot` verified on a real Mac
- [x] T15 (S4,S5) Docs: bilingual README with `brand/png/banner.png`, install guide per system, `docs/RELEASING.md` (commits: d8b8aa3)

## Log
- L1: "comoces Lightshot? sigiendo Ceibo Cap me gustaria generar CeiboShot  similar a esa app pero para MacOs, Linux y en un futuro para Windows. Podemos bajar la idea? la arquitectura, lenguaje, nombre (siguiendo ceibo-cap)"
- L2: "1. tauri. 2. Copiar y guardaeñr.3. Repo separado. Dime que nombrea lea pondrias para sefuir mi marca/firma como Ceibo Cap antes de arrancar"
- L3: "Confirmo ceibo shot. genera el ODD y el design con el Logo y paleta de colores. siguiendo lo visual de ceibocap"
- L4: Name availability checked read-only on 2026-12-04: `ceibo-shot` and `ceibo-shot-core` return 404 on crates.io, `fcireza/ceibo-shot` 404 on GitHub, `ceibo-shot` 404 as Homebrew formula and cask.
- L5: Design created in `design/ceibo-shot/` (01 overlay, 02 logo and palette, 03 Settings, 04 tray menu). Palette and gradients are taken from `ceibo-cap/brand/gen_assets.py`; only the record dot changes into viewfinder corners (`#ffb04a`).
- L6: "guarda en engram de ceibo-short, tambien vamos a necesitar los file de instalacion de cada sistema y poder instalarlo por homebrew" (S12 added; old T13 split into T13 installers, T14 Homebrew, T15 docs. Engram project used: `ceibo-shot`, read as a typo of "ceibo-short")
- L7: "guarda y seguimos en otra sesion" (session closed after T1-T2; next: T3 scaffold)
- L8: "retome ceibo-shot-mvp" then "quiero que hagas todo de forma automatica hasta tener le mvp. solicita ya los permisos necesarios" (work continues on branch `feat/mvp`)
- L9: Permissions answered on 2026-12-04: read `../ceibo-cap` this session: yes. GitHub: "Privado: crear y pushear la rama" (private `fcireza/ceibo-shot`, push `feat/mvp`). Release: "Sí, publicar v0.1.0 cuando esté verde". Global tools: "No, solo lo que ya hay" (no `cargo install tauri-cli` locally; bundling runs in CI). unsafe: "Solo crates seguros, sin unsafe propio" (`unsafe_code = forbid` everywhere, no exceptions; capture through safe crates). Open point for T14: a public Homebrew install from a private repo needs a token, so it needs a decision before T14.
- L10: T4 spike on this Mac (release build, 2940x1912 frame, `CEIBO_SHOT_SPIKE=10`): min 89.8 ms, median 112.2 ms, max 194.6 ms (the first, cold run) from trigger to first painted frame; capture 21-84 ms (xcap, CGWindowListCreateImage), BMP encode 5-11 ms, webview 47-118 ms. Decision: keep the pre-warmed Tauri overlay (S7 budget met at the median; a cold first run exceeds it). The harness terminal has no Screen Recording permission: `screencapture` fails and xcap returns only wallpaper and menu bar, so the real-content check and the overlay coverage check wait for the user to grant it.
- L11: Homebrew answer: "hacelo publico, genera workflows para releases y tag. y protege main" (repo goes public before v0.1.0; release workflow on tags; ruleset protecting main). Screen Recording: "Después, seguí sin eso" (real-content checks stay pending until the user grants it).
- L12: T5 by a worker: `Capturer` trait (`capture.rs`, xcap), `core::monitor::choose` (origin, then unique size, then a single source, else none), overlay closes on any open error, stale-frame clear and decode-failure close in the overlay JS, macOS permission via the safe `objc2_core_graphics::CGPreflightScreenCaptureAccess` / `CGRequestScreenCaptureAccess` (opens the Screen Recording pane when denied). Not exercised: the permission flow (no permission in this terminal) and multi-monitor on hardware (one display). The BMP is still copied once per capture (Tauri protocol body is `Cow<'static,[u8]>`).
- L13: T6-T9 by two parallel workers plus parent wiring; T13-T15 by a third. Checks on this Mac: Rust 50 tests, JS 45 tests, clippy -D warnings, release build, spike median 106.7 ms; the app starts in the tray and registers the shortcut. Not exercised interactively: drag/handles/toolbar/text/copy/save in the webview, the Settings window and theme switch (no UI driver here, no Screen Recording permission). Deferred from the design: folder picker (text field, no dialog plugin), Print Screen / copy / launch-at-login toggles, permission banner and menu items, update item. Review fixes in d0a3bc0: one capture at a time (atomic flag), an unavailable shortcut no longer blocks saving other settings. T14 stays open until `brew install --cask ceibo-shot` runs on a real Mac.
