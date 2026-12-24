#!/bin/bash
# Linux x86_64: packs the release binary, the icons, a .desktop file and the GNOME extension into
# ceibo-shot-<v>-linux-x86_64.tar.gz (the file the Homebrew formula installs), and renames the
# Tauri .deb and .rpm to the release names. Usage: linux-tarball.sh <version> <out-dir> [target-dir]
set -euo pipefail
version="${1:?usage: linux-tarball.sh <version> <out-dir> [target-dir]}"
out="${2:?usage: linux-tarball.sh <version> <out-dir> [target-dir]}"
target="${3:-target/release}"
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
icons="crates/ceibo-shot-app/icons"
[ -x "$target/ceibo-shot" ] || { echo "Missing $target/ceibo-shot" >&2; exit 1; }
mkdir -p "$out"
stage="$(mktemp -d)"
trap 'rm -rf "$stage"' EXIT
pkg="$stage/ceibo-shot-$version-linux-x86_64"
mkdir -p "$pkg/icons"
cp "$target/ceibo-shot" "$pkg/ceibo-shot"
cp "$icons/32x32.png" "$pkg/icons/32x32.png"
cp "$icons/128x128.png" "$pkg/icons/128x128.png"
cp "$icons/128x128@2x.png" "$pkg/icons/256x256.png"
cp "$icons/icon.png" "$pkg/icons/512x512.png"
cat > "$pkg/ceibo-shot.desktop" <<'DESKTOP'
[Desktop Entry]
Type=Application
Name=Ceibo Shot
Comment=One-shortcut screenshots: select, annotate, copy or save
Exec=ceibo-shot
Icon=ceibo-shot
Categories=Utility;Graphics;
Terminal=false
StartupNotify=false
DESKTOP
cp LICENSE "$pkg/LICENSE"
# The AUR package installs it system wide.
"$here/stage-gnome-extension.sh" "$pkg/gnome-extension"
tar -C "$stage" -czf "$out/ceibo-shot-$version-linux-x86_64.tar.gz" "ceibo-shot-$version-linux-x86_64"
# Tauri names: "Ceibo Shot_<v>_amd64.deb" / ceibo-shot_<v>_amd64.deb and ceibo-shot-<v>-1.x86_64.rpm.
deb="$(find "$target/bundle/deb" -maxdepth 1 -name '*.deb' | head -n 1)"
rpm="$(find "$target/bundle/rpm" -maxdepth 1 -name '*.rpm' | head -n 1)"
[ -n "$deb" ] && [ -n "$rpm" ] || { echo "Missing .deb or .rpm under $target/bundle" >&2; exit 1; }
cp "$deb" "$out/ceibo-shot-$version-linux-x86_64.deb"
cp "$rpm" "$out/ceibo-shot-$version-linux-x86_64.rpm"
ls -l "$out"
