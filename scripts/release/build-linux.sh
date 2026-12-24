#!/bin/bash
# Linux: builds the .deb and .rpm with the Tauri CLI, then names every file as the release
# does (.tar.gz included) and adds the GNOME Shell extension zip. The packages and the tarball also carry
# the extension, laid out for a system wide install. Run from the repository root, with the
# Tauri CLI, the system libraries (linux-build-deps.sh) and the Rust toolchain in place.
# Usage: build-linux.sh <version> <out-dir>
set -euo pipefail
version="${1:?usage: build-linux.sh <version> <out-dir>}"
out="${2:?usage: build-linux.sh <version> <out-dir>}"
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# The extension goes into the packages through a config overlay, not tauri.conf.json: its compiled
# schema is generated here, so a plain `cargo tauri build` needs nothing extra.
stage="$(mktemp -d)"
trap 'rm -rf "$stage"' EXIT
umask 022
"$here/stage-gnome-extension.sh" "$stage"
uuid="ceibo-shot@fcireza.github.io"
files="{\"/usr/share/gnome-shell/extensions/$uuid\":\"$stage/$uuid\"}"
cargo tauri build --bundles deb,rpm \
  --config "{\"bundle\":{\"linux\":{\"deb\":{\"files\":$files},\"rpm\":{\"files\":$files}}}}"
# tauri-cli adds libayatana-appindicator3-1 because the tauri dependency declares tray-icon (for macOS
# and Windows only); the Linux binary does not link it. Drop it from the .deb (see deb-drop-depends.sh).
for deb in "${CARGO_TARGET_DIR:-target}"/release/bundle/deb/*.deb; do
  "$here/deb-drop-depends.sh" "$deb" libayatana-appindicator3-1 libappindicator3-1
done
"$here/linux-tarball.sh" "$version" "$out"
"$here/pack-gnome-extension.sh" "$version" "$out"
"$here/check-linux-packages.sh" "$out/ceibo-shot-$version-linux-x86_64.deb" "$out/ceibo-shot-$version-linux-x86_64.rpm"
