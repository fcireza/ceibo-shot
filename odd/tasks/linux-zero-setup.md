# Linux without manual setup

On GNOME Wayland the capture needed terminal commands (portal permission, GNOME extension) and opened on the wrong monitor. This makes both work after installing the package. Branch: `feat/linux-zero-setup`. Previous: PR #40 (v0.4.3).

## Specs

- S1 (capture permission): "Automático, sin preguntar". GNOME Shell shows the portal's access dialog only for the focused app ("Only the focused app is allowed to show a system access dialog"), so a tray app is refused (response 2) with nothing stored. On GNOME Wayland, right before the silent portal request, the app stores `yes` for its own app id in the permission store (`org.freedesktop.impl.portal.PermissionStore`, table `screenshot`, id `screenshot`).
  - The app id is derived the way xdg-desktop-portal derives it for a host app: the systemd user unit of the process (`app[-<launcher>]-<ApplicationID>-<RANDOM>.scope`, or the autostart `.service` form, unescaped, for example `app-gnome-Ceibo\x20Shot-1234.scope` gives `Ceibo Shot`).
  - Only Ceibo Shot's own ids (`Ceibo Shot`, `ceibo-shot`) are stored: started from some terminals the process has the terminal's id, which must not get the permission.
  - Without an app id nothing is stored: the empty id is shared by every unsandboxed app, and GNOME does show its dialog in that case.
  - An existing entry for the app id (a stored `no` included) is never overwritten.
  - A failure to read or write the store never stops the capture: the request goes on as before.
  - The docs (es, en) say that the app grants itself this permission and how to revoke it.
- S2 (GNOME extension): "agregame todo esto al instalador, que corra automatico al instalar" and "La activa la app sola, una vez". The `.deb`, the `.rpm` and the AUR package install the extension in `/usr/share/gnome-shell/extensions/ceibo-shot@fcireza.github.io` (compiled schema included). On GNOME Wayland (on X11 the app already has its own shortcut, S4) the app enables it once, when GNOME Shell knows it (after the next login), and remembers that it did: if the person disables it later, the app does not enable it again.
- S3 (monitor): "validemos porque no me marca la pantalla en donde tengo el mouse sino que me toma otra". On GNOME Wayland a capture started from the extension (shortcut or panel button) captures the monitor under the pointer and shows the overlay on that same monitor. The overlay is always on the monitor that was captured, also when the pointer is unknown.
- S4 (parity): macOS, Windows and Linux X11 already follow the cursor and use no portal; their behavior does not change.
- S5 (silent capture): "sigue haciendo el ruido nativo. Y no deberia". A capture started from the GNOME extension on Wayland makes no GNOME sound and no flash: the extension takes the picture itself inside GNOME Shell (`Shell.Screenshot`, which plays nothing) and hands it to the app, without going through the portal. If the extension cannot take it, the capture goes on through the portal as before.
  - The picture is private: written with owner-only access under `$XDG_RUNTIME_DIR/ceibo-shot/`, and deleted by the app as soon as it is read (also when reading fails). The app reads and deletes only files directly in that directory.
- S6 (validation): "ademas valida". The flow runs in a real GNOME Shell (headless, two virtual monitors, in a container) before the user gets a package.
- S7 (silent from the app too): "Sabes que la extension de GNOME no me hace ruido, pero la app si. Es ubuntu". With the extension enabled on GNOME Wayland, a capture started from the app itself (tray click, tray menu, `ceibo-shot --capture`) is as silent as one started from the extension, with no flash and no portal, and takes the monitor under the pointer: the app asks the extension for the picture. Without the extension, or with an older one still loaded, the capture goes through the portal as before. The picture stays as private as in S5.

## Tasks

- [x] T1 (S3, S4) Pointer from the extension, overlay on the captured monitor (route: worker; commit: 91f3709)
- [x] T2 (S1, S4) Own portal permission (route: worker, own commit, native review: security; commits: 5b16056, f1f061a)
- [x] T3 (S2, S4) Extension inside the packages, enabled once (route: worker; commit: 2a2081f)
- [x] T4 (S5, S3, S4) The extension takes the picture silently (route: worker, own commit, native review: private data; commit: 8cb693c)
- [x] T6 (S3) Overlay size and position on scaled Wayland monitors: D1, D2, P1 of L10 (route: worker; commit: the one that adds this line)
- [x] T5 (S6) Validation in headless GNOME Shell (route: verify)
- [x] T7 (S7, S5, S3, S4) The app asks the extension for the picture (route: worker, own commit, native review: private data; commit: 3b86e39)

Order: T2, T4, T3, T5.

## Log

- L1: "Ahora si, agregame todo esto al instalador, que corra automatico al instalar

Y validemos porque no me marca la pantalla en donde tengo el mouse sino que me toma otra"
- L2: Answers: permission "Automático, sin preguntar" (offered against "Un clic en Permitir (recomendado)", told that it skips GNOME's consent on every user's machine); extension "La activa la app sola, una vez (recomendado)".
- L3: Evidence from the user's Ubuntu (GNOME Wayland, v0.4.3): the permission store had no entry ("No entry for screenshot") while the silent capture was refused; after the manual setup the app's own overlay opens. The extension loaded in a real GNOME Shell for the first time (state ACTIVE).
- L4: Technical debt (parity): on Wayland desktops other than GNOME, or when the capture starts from the tray, nothing tells the app where the pointer is; it uses the primary or first monitor.
- L5: "Sigue ademas valida. Porque sigue haciendo el ruido nativo. Y no deberia"
- L6: Evidence: xdg-desktop-portal-gnome's silent screenshot always goes through GNOME Shell's own screenshot code, which plays `screen-capture` and flashes; the portal has no option for it. `Shell.Screenshot.screenshot`/`screenshot_area` (GNOME 45 to main) play nothing by themselves. Debt: a capture from the tray, or without the extension, still goes through the portal and makes the sound.
- L7: T2 native review approved 5b16056 (risk, resilience, reliability); advisories R1-001 (a "no" under either own id) and R4-001 (log a skipped grant) fixed; R3-001 (the store adapter has no committed test: it was run against the real xdg-permission-store in a container) stays for T5.
- L8: T4 native review approved 8cb693c; advisory R1-001 (the docs must say that a stored "no" covers only portal captures and that disabling the extension stops the silent ones) goes in T3. Noted, not fixed: no time limit on the Shell callback (R3-001, never seen to fail), the picture-or-portal choice has no unit test (R3-003); R3-002 (real Shell run) is T5.
- L9: T3: the automatic enable is for GNOME Wayland only: on X11 the app registers Ctrl+Alt+S itself and the two would fight for it (S4). The marker of "enabled once" is a file beside settings.json, because Settings saves the whole object. The real .deb and .rpm (aarch64 container) carry the extension with its compiled schema.
- L10: T5 first run (Ubuntu 24.04 arm64, GNOME 46, headless, packages of 2a2081f): S1, S2, S5 met; S3 met at 100% only. Defects with a monitor at 200%: D1 the overlay starts below the panel (this branch; ec9c271 starts at y=0), D2 mixed 200%/100% gives an overlay of the wrong size, sometimes on the other monitor, P1 (already in ec9c271) the overlay is oversized at 200%. Not shipped until fixed and validated again. Noted: an app first started by the extension runs in the Shell unit, has no app id, and its first tray capture shows the GNOME dialog.
- L11: T6: a `resizable(false)` window keeps its last requested size (at least 800x600) as min and max size; when that does not fit the monitor, mutter drops the fullscreen state and places it like a normal window. Fix: free those limits on Wayland. Same GNOME 46 harness as L10, 13 scale layouts (100/150/200%, fractional scaling on and off, A-B-A and `--capture`): all exact with the fix, 7 layouts at 50% or less without it. S1, S2 and S5 keep their L10 verdict: the fix touches only the window size hints. Still unverified: physical monitors, x86_64, GNOME other than 46, KDE and wlroots; whether X11 has a related problem with monitors of different sizes was not checked (debt).
- L12: "Sabes que la extension de GNOME no me hace ruido, pero la app si. Es ubuntu": the debt of L6, confirmed on the user's Ubuntu.
- L13: T7 in a real GNOME Shell 46 (headless, two monitors, the built .deb): tray menu, tray double click and `--capture`, app running or not, on both monitors: no portal call, no flash, no `screen-capture` sound, right monitor, private file gone; with the extension disabled or an older one loaded, the portal path works. On Ubuntu a single left click on the tray icon opens the menu and a double click captures (its AppIndicator extension decides that). Limit, in SECURITY.md: a program of the same user outside a sandbox can take the app bus name while the app is closed. Not checked: physical hardware, other GNOME versions.
