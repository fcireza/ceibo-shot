# Settings

[Español](../es/settings.md) | English

One window, with the same sections on every system, in Spanish (the app's interface language; the Spanish label is given first, then its English meaning). Open it from the tray (or menu-bar) icon, **Ajustes…** (Settings…; ⌘, on macOS, Ctrl+, elsewhere). The sections are collapsible cards: **Atajo** (Shortcut) and **Al capturar** (When capturing) start open; **Avisos** (Notices) and **General** start closed and, while closed, show their current value on the right (for example `PNG · carpeta Ceibo Shot`).

Changes do not apply until you press **Guardar** (Save). **Cancelar** (Cancel) goes back to the last saved state (it also undoes the **Apariencia** preview). Both buttons are disabled while there is nothing to save, and the status line in the footer reads *Sin cambios* (no changes), *Cambios sin guardar* (unsaved changes) or *Guardado* (saved).

## Every setting

| Section | Setting | Values | Default |
| --- | --- | --- | --- |
| Atajo | Capturar un área (Capture an area) | editable global shortcut. **Cambiar…** (Change…), press the new combination (a modifier plus a key; Esc cancels) and **Guardar**. **Restablecer** (Reset) puts the default back (still pending until **Guardar**). Never ⇧⌘3, ⇧⌘4 or ⇧⌘5 on macOS: the system owns them | ⌥⌘S (macOS), Ctrl+Alt+S (Windows and Linux) |
| Al capturar | Guardar en (Save to) | the folder path and **Cambiar…**, which opens the system folder picker (macOS, Windows and Linux). **Predeterminada** (Default) appears once you chose another folder and goes back to the default. The folder is created if it does not exist | `Pictures/Ceibo Shot` |
| Al capturar | Formato (Format) | PNG, JPG | PNG |
| Al capturar | Mostrar la carpeta al guardar (Show the folder after saving) | on / off. After a screenshot is saved: Finder with the file selected (macOS), Explorer with the file selected (Windows) or your file manager on the folder (Linux, which has no standard way to select a file) | on |
| Avisos | Captura guardada (Screenshot saved) | on / off. A system notification with the file name | on |
| Avisos | Captura copiada (Screenshot copied) | on / off. A system notification when the image goes to the clipboard | off |
| Avisos | Fallos (Failures) | always. A capture, copy or save that fails (a missing permission included) is always shown and cannot be turned off | always |
| General | Apariencia (Appearance) | Claro (Light), Auto (the system's), Oscuro (Dark) | Auto |
| General | Abrir al iniciar sesión (Open at login) | on / off. Starts Ceibo Shot when you log in. macOS: a login item (LaunchAgent); Windows: the per-user `Run` registry key; Linux: a `~/.config/autostart/` entry | off |

**Abrir al iniciar sesión** shows what the system really has: if you remove the login item in System Settings (or delete the autostart entry), the switch reads off the next time Ajustes opens. If the system refuses the change, nothing is saved and the window says why.

A shortcut that cannot be registered (another app owns it, or the desktop refuses it) is not saved when you change it; if it stops being available later, the tray menu and Ajustes show why and the other settings still save.

The whole app is in Spanish: Ajustes, the tray menu (**Capturar área**, **Abrir carpeta**, **Ajustes…**, **Salir**), the notices and the capture toolbar. The command-line help (`ceibo-shot --help`) stays in English.

## Faltan permisos (Missing permissions, macOS)

Ceibo Shot cannot capture without **Grabación de pantalla** (Screen Recording). If it is missing, Ajustes shows a **Faltan permisos** block at the top with one row, **Grabación de pantalla**, and an **Abrir Ajustes** (Open Settings) button that opens System Settings on the Screen Recording pane. The check (`CGPreflightScreenCaptureAccess`) never prompts.

The block refreshes when Ajustes opens and whenever the window regains focus, and disappears once the permission is granted. macOS may only apply a new grant after the app is reopened. It hides no setting. Windows and Linux have no system permission to grant. If it still fails, see [Troubleshooting](troubleshooting.md#macos).

## Faltan requisitos (Missing requirements, Linux)

Ceibo Shot cannot install system tools. If one is missing, Ajustes shows a **Faltan requisitos** block at the top with one row per requirement, the command that installs it and a **Copiar** (Copy) button that puts it on the clipboard. Nothing is listed on X11, and Windows and macOS never show this block.

| Row | When it appears | How to clear it | How it is checked |
| --- | --- | --- | --- |
| **xdg-desktop-portal** | Wayland session, when the D-Bus name `org.freedesktop.portal.Desktop` has no owner and cannot be started on demand | the row shows the command for your system, with **Copiar** (Copy): Debian/Ubuntu `sudo apt install xdg-desktop-portal xdg-desktop-portal-gnome`, Fedora `sudo dnf install …`, Arch `sudo pacman -S …`, with `-kde` instead of `-gnome` on KDE (from `/etc/os-release` and `XDG_CURRENT_DESKTOP`). On another distribution or desktop it only explains what to install, with no command | `NameHasOwner` and `ListActivatableNames` on the session bus (each probe gives up after 2 s and then shows no row) |
| **Extensión de GNOME para el atajo** (GNOME extension for the shortcut) | GNOME on Wayland (`XDG_CURRENT_DESKTOP` lists `GNOME`), when GNOME Shell does not report the extension as enabled: not installed, disabled, in error, or installed after you logged in. It is what gives Wayland its global shortcut | `gnome-extensions install --force ceibo-shot-gnome-extension-<version>.zip`, `gnome-extensions enable ceibo-shot@fcireza.github.io`, then log out and in | `org.gnome.Shell.Extensions.GetExtensionInfo` for the extension's uuid, state `1` (enabled) |

A check that cannot run (no session bus, GNOME Shell not answering) is "unknown" and shows no row: a failed probe is never reported as a missing tool. The block refreshes when Ajustes opens and whenever the window regains focus (install the portal, come back to the window and the row goes away) and disappears when nothing is missing. It hides no setting.

## Where they are stored

In `settings.json` inside the app's config folder:

| System | Path |
| --- | --- |
| macOS | `~/Library/Application Support/dev.fcireza.ceiboshot/settings.json` |
| Linux | `~/.config/dev.fcireza.ceiboshot/settings.json` (or `$XDG_CONFIG_HOME/…`) |
| Windows | `%APPDATA%\dev.fcireza.ceiboshot\settings.json` |

Keys: `shortcut` (`Ctrl+Alt+S` form), `save_folder` (`null` = default), `format` (`png`/`jpg`), `appearance` (`system`/`light`/`dark`), `open_at_login`, `reveal_after_save`, `notify_saved`, `notify_copied` (booleans). A file from an older version, without the newer keys, keeps the old behavior: `reveal_after_save`, `notify_saved` and `notify_copied` load as off. Only a new install (no settings file) starts with the defaults in the table above. A file that cannot be read (bad JSON, an invalid value) is kept next to it as `settings.json.bak`, the defaults load, and Ajustes tells you where the old one went. Open at login is also stored by the system (see above). Where each system keeps the rest of the data: [How it works](how-it-works.md#where-data-is-stored).
