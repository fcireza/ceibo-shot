# Settings

[Español](../es/settings.md) | English

One window, with the same sections on every system, in Spanish (the app's interface language; the Spanish label is given first, then its English meaning). Open it from the tray (or menu-bar) icon, **Ajustes…** (Settings…; ⌘, on macOS, Ctrl+, elsewhere). A sidebar on the left lists the sections and the selected one shows on the right: **Permisos** (Permissions, macOS) or **Requisitos** (Requirements, Linux), only while something is missing and then selected when the window opens; **General**, **Al capturar** (When capturing), **Notificaciones** (Notifications), **Actualizaciones** (Updates) and **Acerca de** (About). At the bottom of the sidebar, three icon buttons choose the theme: sun (**Claro**, Light), half circle (**Auto**, follows the system) and moon (**Oscuro**, Dark). A faint Ceibo Shot mark sits behind the section.

The sidebar works from the keyboard: Tab reaches the selected entry, ↑ and ↓ (or ← and →) move to the previous or next one and select it, Home and End jump to the first and the last. Every control has an accessible name; the theme icons are named *Claro*, *Auto: sigue al sistema* and *Oscuro*.

Changes do not apply until you press **Guardar** (Save). **Cancelar** (Cancel) goes back to the last saved state (it also undoes the theme preview). Both buttons are disabled while there is nothing to save, and the status line next to them reads *Sin cambios* (no changes), *Cambios sin guardar* (unsaved changes) or *Guardado* (saved).

## Every setting

| Section | Setting | Values | Default |
| --- | --- | --- | --- |
| General | Capturar un área (Capture an area) | editable global shortcut. **Cambiar…** (Change…), press the new combination (a modifier plus a key; Esc cancels) and **Guardar**. **Restablecer** (Reset) puts the default back (still pending until **Guardar**). Never ⇧⌘3, ⇧⌘4 or ⇧⌘5 on macOS: the system owns them | ⌥⌘S (macOS), Ctrl+Alt+S (Windows and Linux) |
| General | Abrir al iniciar sesión (Open at login) | on / off. Starts Ceibo Shot when you log in. macOS: a login item (LaunchAgent); Windows: the per-user `Run` registry key; Linux: a `~/.config/autostart/` entry | off |
| Al capturar | Guardar en (Save to) | the folder path and **Cambiar…**, which opens the system folder picker (macOS, Windows and Linux). **Predeterminada** (Default) appears once you chose another folder and goes back to the default. The folder is created if it does not exist | `Pictures/Ceibo Shot` |
| Al capturar | Formato (Format) | PNG, JPG | PNG |
| Al capturar | Mostrar la carpeta al guardar (Show the folder after saving) | on / off. After a screenshot is saved: Finder with the file selected (macOS), Explorer with the file selected (Windows) or your file manager on the folder (Linux, which has no standard way to select a file) | on |
| Notificaciones | Captura guardada (Screenshot saved) | on / off. A system notification with the file name. Clicking it shows the file (Finder selects it on macOS, Explorer on Windows; on Linux the folder opens). On Windows the click is only detected while the toast is on screen, and on Linux it depends on the notification server reporting the click | on |
| Notificaciones | Captura copiada (Screenshot copied) | on / off. A system notification when the image goes to the clipboard | off |
| Notificaciones | Fallos (Failures) | always. A capture, copy or save that fails (a missing permission included) is always shown and cannot be turned off | always |
| Notificaciones | Sonido (Sound) | on / off. When on, every notification shown (saved, copied, failure) also plays the chosen sound | off |
| Notificaciones | Sonido del sistema (System sound) | only while **Sonido** is on: a list of the sounds the system has, with **Probar** (Test), which plays the one chosen in the list without saving. If the saved one no longer exists the system default is used | macOS `Glass`, Windows `Windows Notify System Generic`, Linux `message` (or the first one found) |
| Actualizaciones | Buscar al iniciar la app (Check at startup) | on / off. Looks for a new version every time Ceibo Shot starts (once per launch, in the background, never delaying the start); if there is one it says so in the section and with a **Nueva** (New) badge in the sidebar. With the switch off the app asks nothing on its own: it only checks when you press **Buscar actualizaciones**. Saved with **Guardar** like the others | on |
| Sidebar | Apariencia (Appearance) | the three icon buttons at the bottom of the sidebar: Claro (Light), Auto (the system's), Oscuro (Dark) | Auto |

**Abrir al iniciar sesión** shows what the system really has: if you remove the login item in System Settings (or delete the autostart entry), the switch reads off the next time Ajustes opens. If the system refuses the change, nothing is saved and the window says why.

A shortcut that cannot be registered (another app owns it, or the desktop refuses it) is not saved when you change it; if it stops being available later, the tray menu and Ajustes show why and the other settings still save.

## Sonido (Sound)

The list comes from the real system, read each time Ajustes opens:

| System | Where | Files |
| --- | --- | --- |
| macOS | `/System/Library/Sounds` | `*.aiff` (Basso, Glass, Ping…) |
| Windows | `C:\Windows\Media` | `*.wav` |
| Linux (X11 and Wayland) | the freedesktop sound theme, `/usr/share/sounds/freedesktop/stereo` (also `/usr/local/share/…`) | `*.oga`, `*.ogg`, `*.wav` |

If the folder has no sounds (on Linux, when no sound theme is installed, for example `sound-theme-freedesktop`) the row says that none were found and offers no list or **Probar**. The name is validated when you save: one the system does not have becomes the default of that system.

How it plays: Ceibo Shot plays the file itself, right after showing the notification, with the system player: `afplay` on macOS; on Linux the first that exists of `paplay`, `pw-play` and `canberra-gtk-play -f`; on Windows PowerShell's `System.Media.SoundPlayer` (the path is passed through an environment variable, never in the command text). The notification itself is sent without a sound: on Windows a notification only accepts a few built-in sounds, never a file, so playing the file ourselves keeps the same sound on every system and avoids it playing twice. If no player exists the sound is skipped (the notification still shows) and **Probar** says why.

## Actualizaciones (Updates)

Shows the installed version and a **Buscar actualizaciones** (Check for updates) button for a manual check. Below it, a card with the state:

| State | What you see |
| --- | --- |
| Not available | *Las actualizaciones no están disponibles en esta compilación* (updates are not available in this build): the build has no update signing key. There is no check button and the app contacts nobody |
| Not checked | *Todavía no se buscaron actualizaciones* (no check yet): no check ran in this launch (for example with **Buscar al iniciar la app** off) |
| Checking | *Buscando actualizaciones…*; the button is disabled |
| Up to date | *Ceibo Shot está al día* |
| New version | the version number and its notes. On a copy that updates itself, **Instalar y reiniciar** (Install and restart); on the others, only the steps to update (below) |
| Installing | *Instalando la actualización…* |
| Installed | *Versión X instalada* and **Reiniciar ahora** (Restart now): the app never restarts on its own |
| Check failed | *No se pudo buscar actualizaciones* (could not check), with the technical detail and **Reintentar** (Retry) |
| Install failed | *No se pudo completar la actualización* (could not update), with the reason and **Reintentar**. Failures only show here: no notifications and no dialogs |

What each kind of install shows (see also [Install](install.md#update)):

- **macOS outside Homebrew, and Windows** (installer or portable): update themselves with **Instalar y reiniciar**.
- **Linux `.deb` / `.rpm`:** update themselves with **Instalar y reiniciar**. The app downloads the package, verifies its signature and installs it with `apt-get` or `dnf`; the system's dialog (polkit) asks for your password, the app never sees it. The program that installs as root verifies the signature again by itself: it refuses a package that Ceibo Shot did not sign or that is not newer than the installed one, even with the password, and Settings says so. The dialog says *Ceibo Shot quiere instalar una actualización.* (Ceibo Shot wants to install an update) and asks every time; the update from 0.6.0 still shows the old dialog, with the script, because the installed version opens it. If another package manager is busy, the install waits for it for up to 2 minutes. If you cancel, if there is no such dialog or if the install fails, you see why, **Reintentar** and the commands to do it by hand. Then **Reiniciar ahora**; on GNOME Wayland it also says that the new extension loads at the next login.
- **Homebrew:** only the version and the command, `brew upgrade --cask ceibo-shot` (cask) or `brew upgrade ceibo-shot`, with **Copiar** (Copy).
- **Linux `.tar.gz`** (or a bare binary): the new version, the commands to download and unpack it (`wget` and `tar`) and the Releases link.
- **AUR** (or any copy in `/usr/bin` that is not the `.deb` or `.rpm`): the command that rebuilds the AUR package.

The Releases link opens in your browser (the app only opens fixed addresses). When a new version is available, the **Actualizaciones** sidebar entry carries the **Nueva** badge and the tray menu shows a row that opens this section.

## Acerca de (About)

Ceibo Shot's mark, its version and one line about it, then: **Repositorio** (Repository), `github.com/fcireza/ceibo-shot`, opened in your default browser; **Licencia** (License), MIT; and **Proyecto hermano** (Sister project), `github.com/fcireza/ceibo-cap`, Ceibo Cap, the one-click screen recorder, also opened in the browser. The app opens only these two addresses.

The whole app is in Spanish: Ajustes, the tray menu (**Capturar área**, **Abrir carpeta**, **Ajustes…**, **Salir**), the notices and the capture toolbar. The command-line help (`ceibo-shot --help`) stays in English.

## Faltan permisos (Missing permissions, macOS)

Ceibo Shot cannot capture without **Grabación de pantalla** (Screen Recording). If it is missing, Ajustes shows a **Permisos** entry on top of the sidebar, selected, with a **Faltan permisos** block with one row, **Grabación de pantalla**, and an **Abrir Ajustes** (Open Settings) button that opens System Settings on the Screen Recording pane. The check (`CGPreflightScreenCaptureAccess`) never prompts.

The block refreshes when Ajustes opens and whenever the window regains focus, and disappears once the permission is granted. macOS may only apply a new grant after the app is reopened. The other sections stay reachable. Windows and Linux have no system permission to grant. If it still fails, see [Troubleshooting](troubleshooting.md#macos).

## Faltan requisitos (Missing requirements, Linux)

Ceibo Shot cannot install system tools. If one is missing, Ajustes shows a **Requisitos** entry on top of the sidebar, selected, with a **Faltan requisitos** block with one row per requirement, the command that installs it and a **Copiar** (Copy) button that puts it on the clipboard. Nothing is listed on X11, and Windows and macOS never show this block.

| Row | When it appears | How to clear it | How it is checked |
| --- | --- | --- | --- |
| **xdg-desktop-portal** | Wayland session, when the D-Bus name `org.freedesktop.portal.Desktop` has no owner and cannot be started on demand | the row shows the command for your system, with **Copiar** (Copy): Debian/Ubuntu `sudo apt install xdg-desktop-portal xdg-desktop-portal-gnome`, Fedora `sudo dnf install …`, Arch `sudo pacman -S …`, with `-kde` instead of `-gnome` on KDE (from `/etc/os-release` and `XDG_CURRENT_DESKTOP`). On another distribution or desktop it only explains what to install, with no command | `NameHasOwner` and `ListActivatableNames` on the session bus (each probe gives up after 2 s and then shows no row) |
| **Extensión de GNOME para el atajo** (GNOME extension for the shortcut) | GNOME on Wayland (`XDG_CURRENT_DESKTOP` lists `GNOME`), when GNOME Shell does not report the extension as enabled: not installed, disabled, in error, or installed after you logged in. It is what gives Wayland its global shortcut | if it came with the package (it is in `/usr/share/gnome-shell/extensions`): log out, log back in and open Ceibo Shot; if you disabled it, `gnome-extensions enable ceibo-shot@fcireza.github.io`. Otherwise: `gnome-extensions install --force ceibo-shot-gnome-extension-<version>.zip`, `gnome-extensions enable ceibo-shot@fcireza.github.io`, then log out and in | `org.gnome.Shell.Extensions.GetExtensionInfo` for the extension's uuid, state `1` (enabled) |

A check that cannot run (no session bus, GNOME Shell not answering) is "unknown" and shows no row: a failed probe is never reported as a missing tool. The block refreshes when Ajustes opens and whenever the window regains focus (install the portal, come back to the window and the row goes away) and disappears when nothing is missing. The other sections stay reachable.

## Where they are stored

In `settings.json` inside the app's config folder:

| System | Path |
| --- | --- |
| macOS | `~/Library/Application Support/dev.fcireza.ceiboshot/settings.json` |
| Linux | `~/.config/dev.fcireza.ceiboshot/settings.json` (or `$XDG_CONFIG_HOME/…`) |
| Windows | `%APPDATA%\dev.fcireza.ceiboshot\settings.json` |

Keys: `shortcut` (`Ctrl+Alt+S` form), `save_folder` (`null` = default), `format` (`png`/`jpg`), `appearance` (`system`/`light`/`dark`), `open_at_login`, `reveal_after_save`, `notify_saved`, `notify_copied`, `sound_enabled`, `check_updates_on_start` (booleans), `sound_name` (a system sound name, `null` until one is chosen). A file from an older version, with none of the newer keys, keeps the old behavior: `reveal_after_save`, `notify_saved`, `notify_copied` and `sound_enabled` load as off and `check_updates_on_start` loads as on. A file that has some of them (for example a hand edit) reads each missing one as the default in the table above. Only a new install (no settings file) starts with the defaults in the table above. A file that cannot be read (bad JSON, an invalid value) is kept next to it as `settings.json.bak`, the defaults load, and Ajustes tells you where the old one went. Open at login is also stored by the system (see above). Where each system keeps the rest of the data: [How it works](how-it-works.md#where-data-is-stored).
