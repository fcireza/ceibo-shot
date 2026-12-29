# Troubleshooting

The app's messages are in Spanish; they are quoted as shown, with their meaning.

## macOS

| Symptom | Likely cause | Fix |
| --- | --- | --- |
| «Ceibo Shot necesita el permiso de Grabación de pantalla. Activalo en Ajustes del Sistema > Privacidad y seguridad > Grabación de pantalla y probá de nuevo.» (Ceibo Shot needs the Screen Recording permission) | The permission is not granted. The first capture asks for it and opens the pane | System Settings > Privacy & Security > Screen Recording: turn on Ceibo Shot and **reopen the app** (macOS may only apply a new grant after a restart). Settings shows **Faltan permisos** > **Abrir Ajustes** while it is missing. |
| macOS asks for Screen Recording again after an update | The app is ad-hoc signed, not notarized: macOS sees each build as a different app | Grant it again. There is no signing identity to avoid it. |
| The screenshot shows only the wallpaper and menu bar | Screen Recording is not granted to the app that launched Ceibo Shot (for example a terminal) or to Ceibo Shot itself | Grant the permission and reopen the app. |
| macOS says the app "cannot be opened" or "cannot be verified" (from the `.dmg`) | The app is not notarized | System Settings > Privacy & Security > **Open Anyway** ([step by step](install.md#the-first-time-you-open-the-app-from-the-dmg)). With Homebrew it does not happen: the cask removes the quarantine flag. |
| `brew install` or `brew tap` complains about an untrusted tap | Homebrew 7+ asks you to trust third-party taps | `brew trust fcireza/ceibo-shot`, then install again. Older Homebrew has no `brew trust`. |
| The icon does not appear in the menu bar | The bar is full (especially with a notch) | Close another menu-bar app or reorder icons with ⌘ + drag. |
| Notifications do not arrive | macOS has them off for Ceibo Shot, or the toggle in **Notificaciones** (Notifications) is off | System Settings > Notifications > Ceibo Shot, and Settings > **Notificaciones**. |

## Linux

| Symptom | Likely cause | Fix |
| --- | --- | --- |
| The package does not install, or `ceibo-shot` says `GLIBC_2.36 not found` | An older distribution (Ubuntu 22.04 and older are **not supported**: the build baseline is glibc 2.36) | Use Debian 12+, Ubuntu 24.04+, Fedora or Arch, or build from source. |
| `ceibo-shot` does not start: `error while loading shared libraries: libwebkit2gtk-4.1.so.0` | A system library is missing (WebKitGTK, PipeWire) | Install it with your package manager (Debian/Ubuntu: `sudo apt install libwebkit2gtk-4.1-0 libpipewire-0.3-0`). With the Homebrew formula these come from the system, not from Homebrew. |
| «Las capturas en Wayland necesitan xdg-desktop-portal y el backend de tu escritorio…» (Wayland captures need xdg-desktop-portal and your desktop's backend) | No `xdg-desktop-portal`, or no backend that implements Screenshot | Install them, for example `sudo apt install xdg-desktop-portal xdg-desktop-portal-gnome` (KDE: `xdg-desktop-portal-kde`). Settings > **Faltan requisitos** > **xdg-desktop-portal** shows the command for your distribution with a **Copiar** button. |
| «El escritorio no permitió la captura. Permití que Ceibo Shot capture la pantalla…» (the desktop did not allow the capture) | The portal's permission was denied | Allow it in your desktop's privacy settings and try again. |
| «El escritorio no respondió a la captura. Si pidió permiso, aceptalo y probá de nuevo.» (the desktop did not answer) | A permission dialog nobody answered, or a hung portal (30 s limit) | Accept the dialog and capture again. |
| The shortcut does nothing on Wayland | Wayland does not let apps register global shortcuts | Use the [GNOME extension](install.md#gnome-extension) (included in the `.deb`, `.rpm` and AUR packages; Settings > **Faltan requisitos** > **Extensión de GNOME para el atajo** shows what is left to do), pick **Capturar área** in the tray menu, or bind `ceibo-shot --capture` in your desktop's settings. The tray menu says **Atajo no disponible: …**. |
| The GNOME extension is installed but Settings still lists it as missing | It is disabled, in error, or it was installed after you logged in | With the `.deb`, `.rpm` or AUR package: log out, log back in and open Ceibo Shot; if you disabled it, `gnome-extensions enable ceibo-shot@fcireza.github.io`. From the zip: `gnome-extensions enable ceibo-shot@fcireza.github.io`, then log out and back in (Wayland). If an updated package still runs the old extension, remove the per-user copy with `gnome-extensions uninstall ceibo-shot@fcireza.github.io`. |
| Two captures fire on X11 | The app's own shortcut and the extension's both use Ctrl+Alt+S | Keep only one: set the extension's shortcut to `[]` or change the app's ([GNOME extension README](../../gnome-extension/README.md#x11-two-shortcuts)). The app ignores a second trigger while the overlay is open. |
| On Wayland your desktop's own capture window opens | The portal refused the silent capture: there is a stored "no", or nothing is stored and the desktop did not show its dialog (GNOME shows it only to the focused app) | Pick the full screen there, not an area or a window; you mark the area afterwards in Ceibo Shot. Allow screenshots in your desktop to skip that step (on GNOME, see [the screenshot permission](how-it-works.md#screenshot-permission-on-gnome-wayland): a stored "no" is never overwritten). |
| On Wayland the capture opens on the wrong monitor | Wayland does not tell the app where the cursor is: only the GNOME extension knows. Without it (or with the previous one still loaded) and on other Wayland desktops the primary or first monitor is captured | On GNOME enable the [GNOME extension](install.md#gnome-extension) and, after updating the package, log out and back in. On other desktops, make the monitor you want the primary one. |
| No tray icon on Linux (the terminal prints «no tray icon») | The icon is a StatusNotifierItem: it needs a desktop that shows those, and plain GNOME does not | On GNOME use the panel button of the [GNOME extension](install.md#gnome-extension) (or an AppIndicator extension). On other desktops, enable the system tray / notification area. The icon appears by itself once a host exists. |
| On Linux, **Instalar y reiniciar** fails with *no hubo autorización* (not authorized) | No polkit agent is running to show the password dialog (some window managers have none), or you are not an administrator. The installed version stays as it was | Run the commands Settings shows, or start a polkit agent (`polkit-gnome`, `polkit-kde-agent`, `lxpolkit`), press **Reintentar** and then **Instalar y reiniciar**. |

## Windows

| Symptom | Likely cause | Fix |
| --- | --- | --- |
| SmartScreen warns when you run the installer | The installers are not code-signed | "More info", then "Run anyway". Verify the file against `SHA256SUMS` first. |
| The tray icon is not visible | Windows hides it under the ^ arrow | Drag it to the bar or pin it from the taskbar settings. |
| The installer asks for WebView2 | WebView2 is missing (it ships with Windows 10/11) | The installer downloads it; run it again if that failed. |

Windows capture has not been tried on a real machine yet; please report what you see.

## On any system

| Symptom | Likely cause | Fix |
| --- | --- | --- |
| «No se pudo usar ese atajo…» or **Atajo no disponible** in the menu | Another app or the desktop owns that combination | The previous shortcut stays. Pick another in Ajustes > **Atajo**, or press **Restablecer** to go back to the default (⌥⌘S on macOS, Ctrl+Alt+S elsewhere). |
| «No se pudo guardar: …» or «No se pudo copiar: …» | The folder cannot be written, or the clipboard failed | Pick another folder with **Cambiar…** and try again. The overlay stays open so you do not lose the selection. |
| A setting did not apply | **Guardar** was not pressed | Changes apply only after saving; **Cancelar** goes back to the last saved state. |
| Ajustes says where an old `settings.json.bak` went | The settings file could not be read (bad JSON or an invalid value) | The defaults were loaded and the old file was kept next to it as `settings.json.bak`; fix or delete it. |
| The overlay stays blank right after launch | A capture was requested before the overlay page was ready | The app waits up to 3 seconds; if it still happens, run `ceibo-shot --capture` again and open an issue with the output of running `ceibo-shot` from a terminal. |

## What to report

Open an issue with: your system and version, the desktop and session (X11 or Wayland) on Linux, `ceibo-shot --version`, and the lines `ceibo-shot:` that the app writes to stderr when started from a terminal.
