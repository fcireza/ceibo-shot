<p align="center"><img src="brand/png/banner.png" alt="Ceibo Shot, one-shortcut screenshots" width="760"></p>

[Español](README.md) | English

**One shortcut, one screenshot.** **Ceibo Shot** (Ceibo Screenshot) lives in the menu bar (or the system tray): press the shortcut, drag an area, annotate it and copy or save it. No accounts, no cloud, no links.

<p align="center">
  <a href="https://github.com/fcireza/ceibo-shot/releases/latest"><img src="https://img.shields.io/github/v/release/fcireza/ceibo-shot?style=flat-square&color=EC3A22&label=release" alt="Latest release"></a>
  <a href="https://github.com/fcireza/ceibo-shot/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/fcireza/ceibo-shot/ci.yml?branch=main&style=flat-square&label=CI" alt="CI status"></a>
  <a href="LICENSE"><img src="https://img.shields.io/github/license/fcireza/ceibo-shot?style=flat-square" alt="MIT license"></a>
</p>

<p align="center"><img src="docs/images/capture.png" alt="Ceibo Shot in action: the selected area with an arrow, a rectangle and a text, and the toolbar with Save and Copy" width="760"></p>

Sister of [Ceibo Cap](https://github.com/fcireza/ceibo-cap), the one-click screen recorder. One stack for every system: Rust + Tauri 2.

## Quick install

```sh
# macOS (Apple Silicon and Intel)
brew tap fcireza/ceibo-shot https://github.com/fcireza/ceibo-shot
brew trust fcireza/ceibo-shot     # Homebrew 7+
brew install --cask ceibo-shot
```

On Linux Homebrew installs a formula instead (`brew install ceibo-shot`); for the `.deb`, `.rpm`, Arch, Windows and the GNOME extension see [Install](#install); details in [Installation](docs/en/install.md). If you download the macOS `.dmg` instead of using Homebrew, the first time you have to allow the app in System Settings > Privacy & Security > **Open Anyway** (explained in [Installation](docs/en/install.md#the-first-time-you-open-the-app-from-the-dmg)).

## Documentation

- [Index](docs/en/README.md): starting point of the English documentation.
- [Installation](docs/en/install.md): macOS, Linux, Windows and GNOME; update and remove.
- [Usage](docs/en/usage.md): the shortcut, the selection, the annotation tools, copy and save, the tray menu.
- [Settings](docs/en/settings.md): every setting, the defaults and the missing permissions and requirements.
- [How it works](docs/en/how-it-works.md): architecture, capture per system, where data is stored and privacy.
- [Troubleshooting](docs/en/troubleshooting.md): symptoms, causes and fixes.
- [Development](docs/en/development.md): build, test, CI and design.
- [Releasing](docs/RELEASING.md), [State per system](docs/PLATFORMS.md), [GNOME extension](gnome-extension/README.md) and [Packaging](packaging/README.md).

## How to use it

1. **Press the shortcut** (⌥⌘S on macOS, Ctrl+Alt+S on Windows and Linux): the screen freezes.
2. **Drag the area** you want. Move it or resize it from its handles; the size shows in a badge.
3. **Annotate** (optional) with the toolbar: pen, line, arrow, rectangle, text, marker and pixelate, in five colors, with undo.
4. **Copy** (the primary action, Enter) or **Save** (Ctrl/Cmd+S). **Esc** cancels.

| Action | macOS | Windows | Linux |
| --- | --- | --- | --- |
| Capture | ⌥⌘S | Ctrl+Alt+S | Ctrl+Alt+S (X11); on Wayland, the tray's **Capturar área** or the GNOME extension |
| Menu | click the menu-bar icon | click the tray icon | click the tray icon |
| Settings | menu > **Ajustes…** (⌘,) | menu > **Ajustes…** (Ctrl+,) | menu > **Ajustes…** (Ctrl+,) |
| From a terminal | `ceibo-shot --capture` | `ceibo-shot --capture` | `ceibo-shot --capture` |

The tray menu is the same everywhere: **Capturar área** (Capture area), **Abrir carpeta** (Open folder), **Ajustes…** (Settings…) and **Salir** (Quit). The app's own text is in Spanish; this documentation gives each label with its English meaning. All the details are in [Usage](docs/en/usage.md).

## Settings

One window with the same sections on every system and an explicit **Guardar** (Save) (and **Cancelar**, Cancel, to go back):

| Section | What you set |
| --- | --- |
| **Atajo** (Shortcut) | The global shortcut, with a **Restablecer** (Reset) button. |
| **Al capturar** (When capturing) | The save folder (system folder picker), the format (PNG or JPG) and whether to show the folder after saving. |
| **Notificaciones** (Notifications) | Screenshot saved, screenshot copied, optional system sound; failures are always shown. |
| **General** | Appearance (light, auto, dark) and open at login. |

At the top, **Faltan permisos** (macOS: Screen Recording) and **Faltan requisitos** (Linux: xdg-desktop-portal, GNOME extension) list what is missing. Every setting, its values and its default are in [Settings](docs/en/settings.md).

## State per system

| System | App | Capture | Status |
| --- | --- | --- | --- |
| **macOS** 13+ (Apple Silicon and Intel) | Tauri 2, menu bar | CoreGraphics (xcap) | The most complete: installed and run on a real Mac. Asks for the Screen Recording permission; capturing real content with it granted is not yet confirmed. |
| **Linux X11** | Tauri 2, tray | xcb (xcap) | Tried end to end in a virtual X server (Xvfb); not on a real desktop. |
| **Linux Wayland** | Tauri 2, tray | xdg-desktop-portal Screenshot | **Experimental**: not tried on a real machine. |
| **Windows** 10/11 | Tauri 2, tray | xcap | **Experimental**: builds and passes tests in CI; not tried on a real PC. |

The Linux packages are x86_64 and need glibc 2.36 or newer: Debian 12+, Ubuntu 24.04+, current Fedora and Arch (Ubuntu 22.04 is not supported). More in [State per system](docs/PLATFORMS.md).

<p align="center"><img src="docs/images/design-macos.png" alt="Ceibo Shot on macOS: menu bar with the colour icon, its menu with “Dar permiso de pantalla…” and Settings with “Faltan permisos”" width="860"><br><sub>macOS: the menu bar menu (with “Dar permiso de pantalla…” while the Screen Recording permission is missing) and Settings with the “Faltan permisos” notice.</sub></p>

<p align="center"><img src="docs/images/design-windows.png" alt="Ceibo Shot on Windows: tray with the colour icon, its menu and Settings" width="860"><br><sub>Windows (experimental): the tray menu and Settings with the Ctrl shortcuts.</sub></p>

<p align="center"><img src="docs/images/design-linux.png" alt="Ceibo Shot on Linux: GNOME panel with the extension, its menu and Settings with “Faltan requisitos”" width="860"><br><sub>Linux (GNOME, Wayland): the extension in the top panel with its menu, and Settings with the “Faltan requisitos” notice (xdg-desktop-portal and the GNOME extension).</sub></p>

### Experimental features

Wayland and Windows work from the code and from CI, but nobody has tried them on a real machine yet. If one fails, open an issue with your system, desktop, session and the version (`ceibo-shot --version`).

- **Wayland:** the app cannot register a global shortcut there (Wayland does not let apps grab keys), so use **Capturar área** in the tray menu, bind `ceibo-shot --capture` in your desktop's settings, or install the GNOME extension. The capture always opens on the primary monitor, because Wayland does not tell apps where the cursor is.
- **Windows:** the installers are not signed (SmartScreen warns) and the capture covers the monitor under the cursor, taskbar included.

## Install

Files are on [Releases](https://github.com/fcireza/ceibo-shot/releases/latest); every release ships `SHA256SUMS`.

| System | Homebrew | Download from Releases | From source |
| --- | --- | --- | --- |
| **macOS** | Yes (`brew install --cask ceibo-shot`) | `ceibo-shot-<version>-macos-universal.dmg` or `.zip` | `cargo tauri build` |
| **Linux x86_64** | Yes (`brew install ceibo-shot`) | `.deb`, `.rpm`, `.tar.gz`; AUR `ceibo-shot-bin` | `cargo tauri build` |
| **Windows x64** | No | `ceibo-shot-<version>-windows-x86_64-setup.exe` (installer) or `ceibo-shot-<version>-windows-x86_64.zip` (portable) | `cargo tauri build` |
| **GNOME extension** | No | `ceibo-shot-gnome-extension-<version>.zip` | `gnome-extension/pack.sh` |

### macOS

```sh
brew tap fcireza/ceibo-shot https://github.com/fcireza/ceibo-shot
brew trust fcireza/ceibo-shot   # Homebrew 7+ asks you to trust third-party taps
brew install --cask ceibo-shot
```

Or download `ceibo-shot-<version>-macos-universal.dmg` and drag the app to Applications (`ceibo-shot-<version>-macos-universal.zip` holds the same app if you prefer a zip: unzip it and move `Ceibo Shot.app` to Applications). The app is ad-hoc signed, not notarized: the first time, open it from System Settings > Privacy & Security > **Open Anyway**. Then turn on **Screen Recording** for Ceibo Shot (System Settings > Privacy & Security > Screen Recording) and reopen it; because the app is ad-hoc signed, macOS may ask again after each update ([Troubleshooting](docs/en/troubleshooting.md#macos)).

### Linux

- **Homebrew (x86_64):** `brew tap fcireza/ceibo-shot https://github.com/fcireza/ceibo-shot`, `brew trust fcireza/ceibo-shot`, then `brew install ceibo-shot`. It needs the system `webkit2gtk-4.1`, `gtk3` and `libpipewire`. The tray is our own StatusNotifierItem: on GNOME you need the extension below.
- **Debian/Ubuntu:** `sudo apt install ./ceibo-shot-<version>-linux-x86_64.deb`
- **Fedora:** `sudo dnf install ./ceibo-shot-<version>-linux-x86_64.rpm`
- **Arch Linux:** from a clone of this repository, `cd packaging/aur && makepkg -si` (package `ceibo-shot-bin`, built from the release `tar.gz`); once published on the AUR, `yay -S ceibo-shot-bin`.
- **tar.gz:** `ceibo-shot-<version>-linux-x86_64.tar.gz` holds the binary, the icons and the `.desktop` file.

On Wayland, screen capture needs `xdg-desktop-portal` and your desktop's backend; Settings shows a **Faltan requisitos** row when it is missing.

### GNOME extension

For Ubuntu, Fedora, Arch and others with GNOME 45 to 51. It adds a top-panel button and the global shortcut Ctrl+Alt+S, which also work on Wayland, and run `ceibo-shot --capture` (the app must be installed and in `PATH`). Download `ceibo-shot-gnome-extension-<version>.zip` from the release and:

```sh
gnome-extensions install --force ceibo-shot-gnome-extension-<version>.zip
# log out and back in (Wayland), then:
gnome-extensions enable ceibo-shot@fcireza.github.io
```

Change the shortcut in the extension's preferences. On X11 (GNOME 49 or older) the app registers its own shortcut too: keep only one enabled. Details in [`gnome-extension/README.md`](gnome-extension/README.md). macOS and Windows do not need it: the app already has its menu-bar or tray icon and its global shortcut.

### Windows

Download one of these from [Releases](https://github.com/fcireza/ceibo-shot/releases/latest) and run it:

- `ceibo-shot-<version>-windows-x86_64-setup.exe` (NSIS installer, per user, no administrator rights), or
- `ceibo-shot-<version>-windows-x86_64.zip` (portable: unzip it and run `ceibo-shot.exe`, no install).

Verify the file against `SHA256SUMS` (`Get-FileHash <file>` in PowerShell). The installer and the portable `.exe` are not signed, so SmartScreen may warn: "More info", then "Run anyway". It needs WebView2 (part of Windows 10/11; the installer downloads it if missing). The icon lives in the tray (if you cannot see it, look in the hidden-icons menu).

## License

Copyright © 2026 Federico Cireza. [MIT](LICENSE): use it, change it and share it, keeping the copyright notice.
