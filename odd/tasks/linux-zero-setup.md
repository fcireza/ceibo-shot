# Linux without manual setup

On GNOME Wayland the capture needed terminal commands (portal permission, GNOME extension) and opened on the wrong monitor. This makes both work after installing the package. Branch: `feat/linux-zero-setup`. Previous: PR #40 (v0.4.3).

## Specs

- S1 (capture permission): "Automático, sin preguntar". GNOME Shell shows the portal's access dialog only for the focused app ("Only the focused app is allowed to show a system access dialog"), so a tray app is refused (response 2) with nothing stored. On GNOME Wayland, right before the silent portal request, the app stores `yes` for its own app id in the permission store (`org.freedesktop.impl.portal.PermissionStore`, table `screenshot`, id `screenshot`).
  - The app id is derived the way xdg-desktop-portal derives it for a host app: the systemd user unit of the process (`app[-<launcher>]-<ApplicationID>-<RANDOM>.scope|.slice`, unescaped, for example `app-gnome-Ceibo\x20Shot-1234.scope` gives `Ceibo Shot`).
  - Without an app id nothing is stored: the empty id is shared by every unsandboxed app, and GNOME does show its dialog in that case.
  - An existing entry for the app id (a stored `no` included) is never overwritten.
  - A failure to read or write the store never stops the capture: the request goes on as before.
  - The docs (es, en) say that the app grants itself this permission and how to revoke it.
- S2 (GNOME extension): "agregame todo esto al instalador, que corra automatico al instalar" and "La activa la app sola, una vez". The `.deb`, the `.rpm` and the AUR package install the extension in `/usr/share/gnome-shell/extensions/ceibo-shot@fcireza.github.io` (compiled schema included). On GNOME the app enables it once, when GNOME Shell knows it (after the next login), and remembers that it did: if the person disables it later, the app does not enable it again.
- S3 (monitor): "validemos porque no me marca la pantalla en donde tengo el mouse sino que me toma otra". On GNOME Wayland a capture started from the extension (shortcut or panel button) captures the monitor under the pointer and shows the overlay on that same monitor. The overlay is always on the monitor that was captured, also when the pointer is unknown.
- S4 (parity): macOS, Windows and Linux X11 already follow the cursor and use no portal; their behavior does not change.

## Tasks

- [ ] T1 (S3, S4) Pointer from the extension, overlay on the captured monitor (route: worker; commit: )
- [ ] T2 (S1, S4) Own portal permission (route: worker, own commit, native review: security; commit: )
- [ ] T3 (S2, S4) Extension inside the packages, enabled once (route: worker; commit: )

## Log

- L1: "Ahora si, agregame todo esto al instalador, que corra automatico al instalar

Y validemos porque no me marca la pantalla en donde tengo el mouse sino que me toma otra"
- L2: Answers: permission "Automático, sin preguntar" (offered against "Un clic en Permitir (recomendado)", told that it skips GNOME's consent on every user's machine); extension "La activa la app sola, una vez (recomendado)".
- L3: Evidence from the user's Ubuntu (GNOME Wayland, v0.4.3): the permission store had no entry ("No entry for screenshot") while the silent capture was refused; after the manual setup the app's own overlay opens. The extension loaded in a real GNOME Shell for the first time (state ACTIVE).
- L4: Technical debt (parity): on Wayland desktops other than GNOME, or when the capture starts from the tray, nothing tells the app where the pointer is; it uses the primary or first monitor.
