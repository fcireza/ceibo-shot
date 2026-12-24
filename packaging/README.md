# Packaging

Fedora and Arch install notes (also in the [README](../README.en.md) and [Installation](../docs/en/install.md#linux)) and the package sources.

## Fedora (`.rpm`)

Download `ceibo-shot-<version>-linux-x86_64.rpm` from the [latest release](https://github.com/fcireza/ceibo-shot/releases/latest) and install it (dnf pulls `webkit2gtk4.1`, `gtk3` and `pipewire-libs`):

```sh
sudo dnf install ./ceibo-shot-<version>-linux-x86_64.rpm
```

On Wayland, screen capture goes through `xdg-desktop-portal` (recommended by the package; GNOME ships it). Requires glibc 2.36 or newer; Ubuntu 22.04 is not supported ([Troubleshooting](../docs/en/troubleshooting.md#linux)).

## Arch Linux (AUR, `ceibo-shot-bin`)

From a clone of this repository (builds from the release tarball):

```sh
cd packaging/aur
makepkg -si
```

Once published on the AUR, use an AUR helper instead:

```sh
yay -S ceibo-shot-bin    # or paru -S ceibo-shot-bin
```

Dependencies: `webkit2gtk-4.1`, `gtk3`, `libpipewire`; optional `xdg-desktop-portal` for Wayland capture.

## GNOME extension

The `.deb`, the `.rpm`, the release tarball and the AUR package carry the extension with its compiled schema (`scripts/release/stage-gnome-extension.sh`); the packages install it in `/usr/share/gnome-shell/extensions/ceibo-shot@fcireza.github.io`. After installing, log out, log back in and open Ceibo Shot once: on GNOME Wayland the app enables it. Nothing is run by hand. The PKGBUILD installs it only when the tarball has it (releases before this change do not). A copy in `~/.local/share/gnome-shell/extensions` takes precedence: remove it with `gnome-extensions uninstall ceibo-shot@fcireza.github.io`. Homebrew does not touch the system directories: use the release zip.

## Files

- `aur/PKGBUILD`, `aur/.SRCINFO`: `pkgver` and `sha256sums` are updated automatically after each release by `scripts/release/update-brew.sh` (PR from the Update brew workflow). Pushing to the AUR is manual: see [`docs/RELEASING.md`](../docs/RELEASING.md#publish-to-the-aur-manual).
