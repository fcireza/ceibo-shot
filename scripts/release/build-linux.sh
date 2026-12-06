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
"$here/linux-tarball.sh" "$version" "$out"
"$here/pack-gnome-extension.sh" "$version" "$out"
