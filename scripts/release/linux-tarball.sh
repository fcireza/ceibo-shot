#!/bin/bash
# Linux x86_64: packs the release binary, the icons and a .desktop file into
# ceibo-shot-<v>-linux-x86_64.tar.gz (the file the Homebrew formula installs), and renames the
# Tauri .deb, .rpm and .AppImage to the release names. Usage: linux-tarball.sh <version> <out-dir> [target-dir]
set -euo pipefail
version="${1:?usage: linux-tarball.sh <version> <out-dir> [target-dir]}"
out="${2:?usage: linux-tarball.sh <version> <out-dir> [target-dir]}"
target="${3:-target/release}"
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
tar -C "$stage" -czf "$out/ceibo-shot-$version-linux-x86_64.tar.gz" "ceibo-shot-$version-linux-x86_64"
# Tauri names: "Ceibo Shot_<v>_amd64.deb" / ceibo-shot_<v>_amd64.deb and "Ceibo Shot_<v>_amd64.AppImage".
deb="$(find "$target/bundle/deb" -maxdepth 1 -name '*.deb' | head -n 1)"
rpm="$(find "$target/bundle/rpm" -maxdepth 1 -name '*.rpm' | head -n 1)"
appimage="$(find "$target/bundle/appimage" -maxdepth 1 -name '*.AppImage' | head -n 1)"
[ -n "$deb" ] && [ -n "$rpm" ] && [ -n "$appimage" ] || { echo "Missing .deb, .rpm or .AppImage under $target/bundle" >&2; exit 1; }
cp "$deb" "$out/ceibo-shot-$version-linux-amd64.deb"
cp "$rpm" "$out/ceibo-shot-$version-linux-x86_64.rpm"
cp "$appimage" "$out/ceibo-shot-$version-linux-x86_64.AppImage"
ls -l "$out"
