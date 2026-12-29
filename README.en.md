<p align="center"><img src="brand/png/banner.png" alt="Ceibo Shot, one-shortcut screenshot tool for macOS, Windows and Linux" width="760"></p>

[Español](README.md) | English

**One shortcut, one screenshot.** **Ceibo Shot** (Ceibo Screenshot) is an open-source screenshot tool, a Lightshot alternative for **macOS, Windows and Linux** (X11, Wayland and GNOME). It lives in the menu bar or the system tray: press the shortcut, drag an area, annotate it with arrows, text or pixelation, and copy or save it. No accounts, no cloud, no links.

<p align="center">
  <a href="https://github.com/fcireza/ceibo-shot/releases/latest"><img src="https://img.shields.io/github/v/release/fcireza/ceibo-shot?style=flat-square&color=EC3A22&label=release" alt="Latest release"></a>
  <a href="https://github.com/fcireza/ceibo-shot/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/fcireza/ceibo-shot/ci.yml?branch=main&style=flat-square&label=CI" alt="CI status"></a>
  <a href="LICENSE"><img src="https://img.shields.io/github/license/fcireza/ceibo-shot?style=flat-square" alt="MIT license"></a>
</p>

<p align="center">
  <img src="https://img.shields.io/badge/macOS-13%2B-1A1218?labelColor=1A1218&color=EC3A22&style=for-the-badge" alt="macOS 13+">
  <img src="https://img.shields.io/badge/Windows-experimental-1A1218?labelColor=1A1218&color=FF7A3A&style=for-the-badge" alt="Windows, experimental">
  <img src="https://img.shields.io/badge/Linux-X11%20%C2%B7%20Wayland%20%C2%B7%20GNOME-1A1218?labelColor=1A1218&color=B8161C&style=for-the-badge" alt="Linux X11, Wayland and GNOME">
  <img src="https://img.shields.io/badge/no%20accounts%20%C2%B7%20no%20cloud-1A1218?labelColor=1A1218&color=8E8E93&style=for-the-badge" alt="No accounts, no cloud">
</p>

<p align="center"><img src="docs/images/capture.png" alt="Ceibo Shot in action: the selected area with an arrow, a rectangle and a text, and the toolbar with Save and Copy" width="760"></p>

Sister of [Ceibo Cap](https://github.com/fcireza/ceibo-cap), the one-click screen recorder. One stack for every system: Rust + Tauri 2.

## Installation

Pick your system and the way you prefer: Homebrew or the files on [GitHub Releases](https://github.com/fcireza/ceibo-shot/releases/latest) (each release has a `SHA256SUMS`).

| System | With Homebrew | With the Releases files |
| --- | --- | --- |
| **macOS** (Apple Silicon and Intel) | `brew tap fcireza/ceibo-shot https://github.com/fcireza/ceibo-shot`<br>`brew trust fcireza/ceibo-shot` (Homebrew 7+)<br>`brew install --cask ceibo-shot` | `macos-universal.dmg` or `.zip` |
| **Linux** (x86_64, glibc 2.36+) | the same first two lines, then `brew install ceibo-shot` | `linux-x86_64.deb`, `.rpm` or `.tar.gz`; AUR (`ceibo-shot-bin`) |
| **Windows** (experimental) | | `windows-x86_64-setup.exe` or `windows-x86_64.zip` (portable) |
| **GNOME** (Wayland) | | included in `.deb`, `.rpm` and AUR (log out, log back in and open Ceibo Shot); with `.tar.gz` or Homebrew, `ceibo-shot-gnome-extension-<version>.zip` |

The steps, how to verify a download and what to do the first time on each system are in [Installation](docs/en/install.md).

## How to use it

1. **Press the shortcut** (⌥⌘S on macOS, Ctrl+Alt+S on Windows and Linux): the screen freezes.
2. **Drag the area** you want; move it or resize it from its handles.
3. **Annotate** with pen, line, arrow, rectangle, text, marker or pixelate.
4. **Copy** (`Enter`) or **Save** (Ctrl/Cmd+S); `Esc` cancels. From a terminal: `ceibo-shot --capture`.

More in [Usage](docs/en/usage.md).

## Settings

<p align="center"><img src="docs/images/settings.png" alt="Ceibo Shot Settings: sidebar with General, Al capturar, Notificaciones and Acerca de, and the shortcut to capture an area" width="720"></p>

The interface is in Spanish, so the labels below appear as they are in the app. From the icon's menu (**Ajustes…**, Settings) you can:

- change the capture **shortcut** and choose whether the app **opens at login**;
- pick the **folder** where captures are saved, the **format** (PNG or JPG) and whether the folder is shown after saving;
- turn on **notifications** for saved or copied captures, with a system **sound** of your choice;
- change the **appearance**: light, dark or the system's.

Every setting is explained in [Settings](docs/en/settings.md).

## Platforms

- **macOS 13+** (Apple Silicon and Intel): the most complete, tried on a real Mac.
- **Linux X11**: tried end to end in Xvfb; needs glibc 2.36 or newer.
- **Linux Wayland** and **Windows**: experimental, not tried on real machines.
- **GNOME**: an extension adds the panel button and the shortcut, on Wayland too, where it silently captures the monitor under the pointer, also when you capture from the tray or with `ceibo-shot --capture` (without the extension or on other Wayland desktops, the primary or first one).

Details and known gaps are in [State per system](docs/PLATFORMS.md).

## Documentation

- [Index](docs/en/README.md), [Installation](docs/en/install.md), [Usage](docs/en/usage.md) and [Settings](docs/en/settings.md).
- [How it works](docs/en/how-it-works.md), [Troubleshooting](docs/en/troubleshooting.md) and [Development](docs/en/development.md).
- [State per system](docs/PLATFORMS.md), [Releasing](docs/RELEASING.md), [GNOME extension](gnome-extension/README.md) and [Packaging](packaging/README.md).
- [Contributing](CONTRIBUTING.md) and [Security](SECURITY.md).

## License

Copyright © 2026 Federico Cireza. [MIT](LICENSE): use it, change it and share it, keeping the copyright notice.

---

<p align="center">
  <strong>One shortcut, one screenshot.</strong><br>
  If it helped you, leave a ⭐ on <a href="https://github.com/fcireza/ceibo-shot">GitHub</a>.
</p>
<p align="center"><img src="brand/svg/mark-color.svg" alt="Ceibo Shot" width="120"></p>

<p align="center"><sub>By <a href="https://github.com/fcireza">@fcireza</a></sub></p>
