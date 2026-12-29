# Usage

The app's own text is in Spanish; this page gives each label in bold with its English meaning.

## Take a screenshot

1. **Press the shortcut**: **⌥⌘S** on macOS, **Ctrl+Alt+S** on Windows and Linux (changeable in [Settings](settings.md)). Or pick **Capturar área** in the tray menu, or run `ceibo-shot --capture` ([below](#from-a-terminal-or-a-launcher)).
2. The screen of the monitor under the cursor freezes (on Wayland: on GNOME with the extension it is the monitor under the pointer, wherever the capture starts; without it or on other Wayland desktops, the primary or first one).
3. **Drag** an area. Release to keep it; an area smaller than 4 px is discarded. The size shows in a badge.
4. Adjust it if you need to: drag inside it to **move** it, or drag one of its eight handles to **resize** it. Drag outside it to start a new area.
5. Annotate it ([below](#annotate)), then **Copiar** (Copy) or **Guardar** (Save).

**Esc** cancels at any time and closes the overlay.

## Annotate

A toolbar appears next to the selection. Click a tool to turn it on (click it again to turn it off and go back to moving the selection), then drag inside the selection.

| Tool (toolbar tooltip) | What it draws |
| --- | --- |
| **Lápiz** (Pen) | Free-hand line. |
| **Línea** (Line) | Straight line. |
| **Flecha** (Arrow) | Line with an arrowhead. |
| **Rectángulo** (Rectangle) | Rectangle outline. |
| **Texto** (Text) | Click, type and press Enter (or click elsewhere) to place the text. Esc while typing discards it. |
| **Marcador** (Marker) | A thick highlighter stroke. |
| **Pixelar** (Pixelate) | Pixelates the area you drag, to hide sensitive content. |

Colors: **Rojo** (Red, the default), **Ámbar** (Amber), **Verde** (Green), **Azul** (Blue) and **Blanco** (White). **Deshacer** (Undo, Ctrl/Cmd+Z) removes the last annotation.

## Copy or save

| Button | Shortcut | What it does |
| --- | --- | --- |
| **Copiar** (Copy, the primary action) | Enter or Ctrl/Cmd+C | Puts the image on the clipboard as a PNG image. |
| **Guardar** (Save) | Ctrl/Cmd+S | Writes a file to the save folder in the chosen format (PNG or JPG). |
| ✕ (**Cancelar**, Cancel) | Esc | Closes without copying or saving. |

The result is the selected pixels at full resolution (a Retina or scaled monitor is not downscaled) with the annotations on top. If copying or saving fails, the overlay stays open with the message (for example **No se pudo guardar: …**).

### Where screenshots go

By default `Pictures/Ceibo Shot` in your home folder; change it in Settings > **Al capturar** > **Guardar en** > **Cambiar…**. The folder is created if it does not exist.

Files are named `Ceibo Shot YYYY-MM-DD at HH.mm.ss.png` (or `.jpg`). Two screenshots in the same second never overwrite each other: the second gets ` (2)` before the extension, and so on.

After saving, if **Mostrar la carpeta al guardar** is on, the folder opens with the file selected (Finder, Explorer) or your file manager on the folder (Linux). If **Captura guardada** is on, a notification shows the file name.

## From a terminal or a launcher

```sh
ceibo-shot --capture
```

If Ceibo Shot is running, it asks the running app for a capture. If it is not, it starts the app and captures. It works the same on macOS, Linux and Windows, and is how you bind a shortcut on Wayland or from your desktop's settings. `--capture-at=X,Y,W,H[,NAME]` is what the GNOME extension sends: the same capture, of the monitor with that GNOME Shell rectangle (used on Wayland only; elsewhere the cursor decides); `NAME` is the [picture the extension already took](how-it-works.md#silent-capture-with-the-gnome-extension). Other options: `ceibo-shot --help` (English), `ceibo-shot --version`. Only one instance of the app runs: starting it again does nothing.

## The tray menu

**Left click** the icon in the menu bar or tray to **capture** (same as the shortcut); **right click** opens the menu. The icon is always the color one, on every system (on macOS it is not tinted by the bar). The menu is the same everywhere, except the first item (macOS only):

| Item | What it does |
| --- | --- |
| **Dar permiso de pantalla…** (Grant screen permission…) | macOS only, at the top, and only while the Screen Recording permission is missing: it requests it and opens System Settings on that pane. It disappears once granted. |
| **Capturar área** (Capture area) | Starts a capture. It shows the saved shortcut on the right while the shortcut is registered. |
| **Atajo no disponible: …** (Shortcut not available: …) | Only shown when the shortcut cannot be registered (another app owns it, or Wayland); it says why. |
| **Abrir carpeta** (Open folder) | Opens the save folder. |
| **Ajustes…** (Settings…) | Opens the [Settings](settings.md) window (⌘, on macOS, Ctrl+, elsewhere). |
| Ceibo Shot *version* | A disabled line with the version. |
| **Salir** (Quit) | Closes Ceibo Shot (⌘Q on macOS, Ctrl+Q elsewhere). |

On Linux the icon is Ceibo Shot's own StatusNotifierItem: it needs a desktop that shows those (KDE Plasma, XFCE, Cinnamon, MATE, or GNOME with the extension; see [Troubleshooting](troubleshooting.md)).

The tooltip of the icon reads `Ceibo Shot (⌥⌘S)` with the current shortcut.

## Notices

Set in Settings > **Notificaciones** (Notifications), which can also play a system sound: **Captura guardada** (on by default) and **Captura copiada** (off by default). A failed capture, copy or save is always shown. When the Screen Recording permission is missing on macOS, the first capture asks for it and opens the right System Settings pane.

## The app on each system

<p align="center"><img src="../images/design-macos.png" alt="Ceibo Shot on macOS: menu bar with the colour icon, its menu with “Dar permiso de pantalla…” and Settings with “Faltan permisos”" width="860"><br><sub>macOS: the menu bar menu (with “Dar permiso de pantalla…” while the Screen Recording permission is missing) and Settings with the “Faltan permisos” notice.</sub></p>

<p align="center"><img src="../images/design-windows.png" alt="Ceibo Shot on Windows: tray with the colour icon, its menu and Settings" width="860"><br><sub>Windows (experimental): the tray menu and Settings with the Ctrl shortcuts.</sub></p>

<p align="center"><img src="../images/design-linux.png" alt="Ceibo Shot on Linux: GNOME panel with the extension, its menu and Settings with “Faltan requisitos”" width="860"><br><sub>Linux (GNOME, Wayland): the extension in the top panel with its menu, and Settings with the “Faltan requisitos” notice (xdg-desktop-portal and the GNOME extension).</sub></p>
