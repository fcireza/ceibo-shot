<p align="center"><img src="brand/png/banner.png" alt="Ceibo Shot, one-shortcut screenshots" width="760"></p>

**One shortcut, one screenshot.** **Ceibo Shot** (Ceibo Screenshot) lives in the menu bar (or the tray): press the shortcut, drag an area, annotate it and copy or save it. No accounts, no cloud, no links.

[Español](README.md)

Sister of [Ceibo Cap](https://github.com/fcireza/ceibo-cap), the one-click screen recorder. macOS and Linux first, Windows later (experimental). One stack: Rust + Tauri 2.

> Status: MVP in development. The plan is in [`odd/tasks/ceibo-shot-mvp.md`](odd/tasks/ceibo-shot-mvp.md) and the design in [`design/ceibo-shot/`](design/ceibo-shot/).

## Features

- Freezes the screen and lets you drag the area you want.
- Annotate: pen, line, arrow, rectangle, text, marker and blur, with undo.
- Copy to the clipboard (default) or save to Pictures. `Esc` cancels.
- Lives in the menu bar or tray. No accounts, no cloud.

## Shortcut

| System | Shortcut (configurable) |
|---|---|
| macOS | ⌥⌘S |
| Linux and Windows | Ctrl+Alt+S |

You can also capture from a terminal or any launcher with `ceibo-shot --capture`: if the app is running it asks it for a capture; otherwise it starts the app and captures.

## Install

Files are on [Releases](https://github.com/fcireza/ceibo-shot/releases); every release ships `SHA256SUMS`.

### macOS (Homebrew)

```sh
brew tap fcireza/ceibo-shot https://github.com/fcireza/ceibo-shot
brew trust fcireza/ceibo-shot   # Homebrew 7+ asks to trust third-party taps
brew install --cask ceibo-shot
```

Or download `CeiboShot-<version>-macos-universal.dmg` (universal: Apple Silicon and Intel) and drag the app to Applications. The app is ad-hoc signed, not notarized: the first time, open it from System Settings > Privacy & Security > Open Anyway.

**Screen Recording permission:** to capture, macOS asks for the permission in System Settings > Privacy & Security > Screen Recording. Turn it on for Ceibo Shot and reopen the app. Because the app is ad-hoc signed, macOS may ask again after each update.

### Linux

- **Homebrew (x86_64):** `brew tap fcireza/ceibo-shot https://github.com/fcireza/ceibo-shot`, `brew trust fcireza/ceibo-shot`, then `brew install ceibo-shot`. It needs the system `webkit2gtk-4.1`, `gtk3`, `ayatana-appindicator` and `libpipewire`.
- **Debian/Ubuntu:** `sudo apt install ./ceibo-shot-<version>-linux-amd64.deb`
- **Fedora:** `sudo dnf install ./ceibo-shot-<version>-linux-x86_64.rpm`
- **Arch Linux:** from a clone of this repository, `cd packaging/aur && makepkg -si` (package `ceibo-shot-bin`, built from the release `tar.gz`); once published on the AUR, `yay -S ceibo-shot-bin`.
- **AppImage:** `chmod +x ceibo-shot-<version>-linux-x86_64.AppImage && ./ceibo-shot-<version>-linux-x86_64.AppImage`
- **tar.gz:** `ceibo-shot-<version>-linux-x86_64.tar.gz` holds the binary, the icons and the `.desktop` file.

The Linux packages are x86_64 and need glibc 2.36 or newer: Debian 12+, Ubuntu 24.04+, current Fedora and Arch (Ubuntu 22.04 is not supported).

X11 captures directly. **Wayland is experimental:** it uses the xdg-desktop-portal Screenshot (it needs `xdg-desktop-portal` and your desktop's backend, and your desktop may ask once for permission) and has not been tried on a real machine yet. On Wayland:

- the app cannot register a global shortcut (Wayland does not let apps grab keys): on GNOME install the extension below; elsewhere use **Capture area** in the tray menu or bind `ceibo-shot --capture` to a shortcut in your desktop's settings;
- the capture always opens on the primary monitor, because Wayland does not tell apps where the cursor is.

### GNOME extension (Ubuntu, Fedora, Arch and others with GNOME 45 to 51)

Adds a top-panel button and the global shortcut Ctrl+Alt+S, which also work on Wayland, and run `ceibo-shot --capture` (the app must be installed and in `PATH`). Download `ceibo-shot-gnome-extension-<version>.zip` from the release and:

```sh
gnome-extensions install --force ceibo-shot-gnome-extension-<version>.zip
# log out and back in (Wayland), then:
gnome-extensions enable ceibo-shot@fcireza.github.io
```

Change the shortcut in the extension's preferences. On X11 (GNOME 49 or older) the app registers its own shortcut too: keep only one enabled. Details in [`gnome-extension/README.md`](gnome-extension/README.md). macOS and Windows do not need it: the app already has its menu bar or tray icon and its global shortcut.

### Windows (experimental)

Download one of the two installers from [Releases](https://github.com/fcireza/ceibo-shot/releases) and run it:

- `CeiboShot-<version>-windows-x64.msi` (MSI installer), or
- `CeiboShot-<version>-windows-x64-setup.exe` (NSIS installer, per user, no administrator rights).

Verify the file against `SHA256SUMS` (`Get-FileHash <file>` in PowerShell). The installers are not signed, so SmartScreen may warn: "More info", then "Run anyway". It needs WebView2 (already part of Windows 10/11; the installer downloads it if missing).

Shortcut `Ctrl+Alt+S`; the icon lives in the tray (if you cannot see it, look in the hidden-icons menu). The capture covers the monitor under the cursor, taskbar included, at each monitor's own scale. Windows capture has not been tried on a real machine yet.

## Build from source

You need stable Rust and, on Linux, the Tauri libraries (`libwebkit2gtk-4.1-dev`, `libayatana-appindicator3-dev`, `librsvg2-dev`, `libxdo-dev`, `libssl-dev`, `patchelf` and the capture ones).

```sh
cargo build -p ceibo-shot-app --release     # binary in target/release/ceibo-shot
cargo install tauri-cli --version "^2" --locked
cargo tauri build                           # installers for the current system
```

How a version is published: [`docs/RELEASING.md`](docs/RELEASING.md).

## License

MIT, see [`LICENSE`](LICENSE).
