#!/bin/bash
# Linux: builds the .deb, .rpm and .AppImage with the Tauri CLI, then names every file as the release
# does (.tar.gz included) and adds the GNOME Shell extension zip. Run from the repository root, with the
# Tauri CLI, the system libraries (linux-build-deps.sh) and the Rust toolchain in place.
# Usage: build-linux.sh <version> <out-dir>
set -euo pipefail
version="${1:?usage: build-linux.sh <version> <out-dir>}"
out="${2:?usage: build-linux.sh <version> <out-dir>}"
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# The AppImage tools are AppImages themselves: run them extracted, runners have no FUSE.
APPIMAGE_EXTRACT_AND_RUN=1 cargo tauri build --bundles deb,rpm,appimage
# tauri-cli adds libayatana-appindicator3-1 because the tauri dependency declares tray-icon (for macOS
# and Windows only); the Linux binary does not link it. Drop it from the .deb (see deb-drop-depends.sh).
for deb in "${CARGO_TARGET_DIR:-target}"/release/bundle/deb/*.deb; do
  "$here/deb-drop-depends.sh" "$deb" libayatana-appindicator3-1 libappindicator3-1
done
"$here/linux-tarball.sh" "$version" "$out"
"$here/pack-gnome-extension.sh" "$version" "$out"
