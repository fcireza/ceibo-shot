# Installation

Releases are on [GitHub Releases](https://github.com/fcireza/ceibo-shot/releases/latest); every release ships `SHA256SUMS`. You can also build from source ([Development](development.md#build-and-test)). To publish a version, see [Releasing](../RELEASING.md).

In the examples, replace `<version>` with the version you download.

## macOS

Requirements: macOS 13 or later (Apple Silicon or Intel; the `.dmg` is universal).

### With Homebrew

```sh
brew tap fcireza/ceibo-shot https://github.com/fcireza/ceibo-shot
brew trust fcireza/ceibo-shot    # Homebrew 7+ asks you to trust third-party taps; older versions have no such command
brew install --cask ceibo-shot
```

This installs the latest published release. The app is ad-hoc signed, not notarized; the cask removes the quarantine flag, so it opens without the first-launch prompt. Update with `brew upgrade --cask ceibo-shot`.

### With the `.dmg`

Download `ceibo-shot-<version>-macos-universal.dmg`, open it and drag **Ceibo Shot** to Applications.

Alternatively, `ceibo-shot-<version>-macos-universal.zip` holds the same app: unzip it and move it to Applications (the ad-hoc signature is kept; the first-open steps below apply too).

#### The first time you open the app from the `.dmg`

The app is not notarized by Apple, so macOS blocks it the first time. To allow it:

1. Try to open **Ceibo Shot** once and dismiss the notice.
2. Open **System Settings > Privacy & Security**, scroll to the message about "Ceibo Shot" and click **Open Anyway**.
3. Confirm with your password or Touch ID and open it again. It does not ask again.

From Terminal: `xattr -dr com.apple.quarantine "/Applications/Ceibo Shot.app"`. With Homebrew none of this is needed. The recording permission is a separate matter, below.

### Screen Recording permission

To capture, macOS asks for **Screen Recording** (System Settings > Privacy & Security > Screen Recording). Turn it on for Ceibo Shot and reopen the app. Settings shows **Faltan permisos** (Missing permissions) with an **Abrir Ajustes** (Open Settings) button while it is missing ([Settings](settings.md#faltan-permisos-missing-permissions-macos)). Because the app is ad-hoc signed, macOS may ask again after each update ([Troubleshooting](troubleshooting.md#macos)).

## Linux

The Linux packages are x86_64 and need glibc 2.36 or newer: Debian 12+, Ubuntu 24.04+, current Fedora and Arch. **Ubuntu 22.04 is not supported.**

- **Homebrew (x86_64):** `brew tap fcireza/ceibo-shot https://github.com/fcireza/ceibo-shot`, `brew trust fcireza/ceibo-shot`, then `brew install ceibo-shot` (no `--cask`: on Linux it is a formula). It needs the system `webkit2gtk-4.1`, `gtk3` and `libpipewire`.
- **Debian/Ubuntu:** `sudo apt install ./ceibo-shot-<version>-linux-x86_64.deb`
- **Fedora:** `sudo dnf install ./ceibo-shot-<version>-linux-x86_64.rpm` (dnf pulls `webkit2gtk4.1`, `gtk3` and `pipewire-libs`).
- **Arch Linux (AUR, `ceibo-shot-bin`):** from a clone of this repository, `cd packaging/aur && makepkg -si` (built from the release `tar.gz`); once published on the AUR, `yay -S ceibo-shot-bin`.
- **tar.gz:** `ceibo-shot-<version>-linux-x86_64.tar.gz` holds the binary, the icons and the `.desktop` file.

X11 captures directly. **Wayland is experimental:** capture goes through `xdg-desktop-portal` (and your desktop's backend; the desktop may ask once for permission; on GNOME the app [grants itself the screenshot permission](how-it-works.md#screenshot-permission-on-gnome-wayland), where revoking it is explained), and the app cannot register a global shortcut there: use the [GNOME extension](#gnome-extension) (included in the `.deb`, `.rpm` and AUR packages), use **Capturar área** in the tray menu, or bind `ceibo-shot --capture` in your desktop's settings. On Wayland: on GNOME with the extension it is the monitor under the pointer; without it or on other Wayland desktops it is the primary or first one. Settings shows **Faltan requisitos** (Missing requirements) rows for what is missing ([Settings](settings.md#faltan-requisitos-missing-requirements-linux)). Fedora and Arch notes: [Packaging](../../packaging/README.md).

The tray icon is a StatusNotifierItem, so it needs a desktop with a tray host. Plain GNOME has none: use the GNOME extension below, which adds its own panel button, or an AppIndicator extension.

## Windows

Experimental. Download one of these:

- `ceibo-shot-<version>-windows-x86_64-setup.exe` (NSIS installer, per user, no administrator rights), or
- `ceibo-shot-<version>-windows-x86_64.zip` (portable: unzip it and run `ceibo-shot.exe`, no install).

Verify the file against `SHA256SUMS` (`Get-FileHash <file>` in PowerShell). The installer and the portable `.exe` are not signed, so SmartScreen may warn: "More info", then "Run anyway". It needs WebView2 (part of Windows 10/11; the installer downloads it if missing). The icon lives in the tray (if you cannot see it, look in the hidden-icons menu).

## GNOME extension

For Ubuntu, Fedora, Arch and others with GNOME 45 to 51. The app must be installed and `ceibo-shot` must be in your `PATH`.

**With the `.deb`, the `.rpm` or the AUR package there is nothing to install or run by hand:** the extension comes in the package. After installing, log out, log back in and open Ceibo Shot once. On GNOME Wayland the app enables it by itself, only once: if you disable it later, it stays disabled (and nothing changes if you have user extensions turned off). On GNOME X11 the app does not enable it: there the app already registers its shortcut.

A copy installed earlier from the zip, in `~/.local/share/gnome-shell/extensions`, takes precedence over the packaged one and is not updated with it. Remove it with `gnome-extensions uninstall ceibo-shot@fcireza.github.io`, then log out and back in (if it ends up disabled: `gnome-extensions enable ceibo-shot@fcireza.github.io`).

**With the `.tar.gz` or Homebrew** install it by hand from the zip:

```sh
gnome-extensions install --force ceibo-shot-gnome-extension-<version>.zip
# log out and back in (Wayland), then:
gnome-extensions enable ceibo-shot@fcireza.github.io
```

It adds a top-panel button and the global shortcut Ctrl+Alt+S (changeable in the extension's preferences). On Wayland, with the extension enabled a capture is [silent](how-it-works.md#silent-capture-with-the-gnome-extension) (no sound or flash, no portal), also from the tray or `ceibo-shot --capture`; without the extension GNOME plays its sound and flashes, which the app cannot turn off. After updating the package, the new extension loads at the next login. On X11 the app registers its own shortcut too: keep only one. macOS and Windows do not need it. Details: [GNOME extension README](../../gnome-extension/README.md).

## Update

How a copy updates depends on how it was installed. **Ajustes → Actualizaciones** (Settings → Updates; see [Settings](settings.md#actualizaciones-updates)) shows what applies to your copy:

- **Update themselves** (**Instalar y reiniciar**, Install and restart, in Settings): macOS from the `.dmg` or `.zip` (outside Homebrew), Windows, from the installer or the portable `.exe`, and Linux from the `.deb` or `.rpm`. The app downloads the new version, verifies its signature, installs it and asks you to restart. Ad-hoc signed: macOS may ask for the Screen Recording permission again. On Linux it installs with `apt-get` or `dnf` and the system's dialog (polkit) asks for the password (from 0.6.1 on it says that Ceibo Shot wants to install an update; the update from 0.6.0 still shows the old one): the app never sees it (since 0.6.1 the program that installs as root also verifies the signature and that the version is newer); if you cancel or there is no dialog, the version you had stays and Settings shows how to update by hand.
- **Show the command:** Homebrew, `brew upgrade --cask ceibo-shot` (macOS) or `brew upgrade ceibo-shot` (Linux).
- **Linux `.tar.gz` and AUR:** they do not install by themselves. Settings shows the commands: for the `.tar.gz`, download and unpack the new version; for the AUR, rebuild the package with `makepkg`.
- **GNOME:** with the `.deb`, the `.rpm` or the AUR package the extension updates with the package (log out and back in). Installed from the zip, install the new `ceibo-shot-gnome-extension-<version>.zip` again; it does not update itself.

**From 0.5.0 or older on Linux, once by hand.** Those versions cannot update themselves: install 0.6.0 like this, and from then on do it from Settings.

```sh
wget https://github.com/fcireza/ceibo-shot/releases/download/v0.6.0/ceibo-shot-0.6.0-linux-x86_64.deb
sudo apt install ./ceibo-shot-0.6.0-linux-x86_64.deb
```

On Fedora:

```sh
wget https://github.com/fcireza/ceibo-shot/releases/download/v0.6.0/ceibo-shot-0.6.0-linux-x86_64.rpm
sudo dnf install ./ceibo-shot-0.6.0-linux-x86_64.rpm
```

**What the app does:** it contacts GitHub (`github.com`) only to look for a new version, and only if **Buscar al iniciar la app** (Check at startup) is on (once per launch) or when you press **Buscar actualizaciones**; with the setting off it asks nothing on its own. It sends nothing about you and has no telemetry: it fetches the public file describing the latest release. A build without the update signing key says *Las actualizaciones no están disponibles en esta compilación* and contacts nobody. The same on macOS, Windows and Linux.

## Remove

- **macOS:** `brew uninstall --cask ceibo-shot`, or move `Ceibo Shot.app` to the Trash. Settings stay in `~/Library/Application Support/dev.fcireza.ceiboshot/` (see [How it works](how-it-works.md#where-data-is-stored)); your screenshots are not touched.
- **Linux:** `brew uninstall ceibo-shot`, or remove the package with `apt`, `dnf` or `pacman`, or delete the extracted `.tar.gz`.
- **Windows:** uninstall **Ceibo Shot** from Settings > Apps.
- **GNOME:** the packaged extension is removed with the package. The one installed from the zip: `gnome-extensions disable ceibo-shot@fcireza.github.io` and `gnome-extensions uninstall ceibo-shot@fcireza.github.io`.
