# Packaging

Fedora and Arch install notes (also in the main READMEs) and the package sources.

## Fedora (`.rpm`)

Download `ceibo-shot-<version>-linux-x86_64.rpm` from the [latest release](https://github.com/fcireza/ceibo-shot/releases/latest) and install it (dnf pulls `webkit2gtk4.1`, `gtk3`, `libayatana-appindicator-gtk3` and `pipewire-libs`):

```sh
sudo dnf install ./ceibo-shot-<version>-linux-x86_64.rpm
```

On Wayland, screen capture goes through `xdg-desktop-portal` (recommended by the package; GNOME ships it).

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

Dependencies: `webkit2gtk-4.1`, `gtk3`, `libayatana-appindicator`, `libpipewire`; optional `xdg-desktop-portal` for Wayland capture.

## Files

- `aur/PKGBUILD`, `aur/.SRCINFO`: `pkgver` and `sha256sums` are updated automatically after each release by `scripts/release/update-brew.sh` (PR from the Update brew workflow). Pushing to the AUR is manual: see `docs/RELEASING.md`.
