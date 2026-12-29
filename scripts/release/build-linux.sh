#!/bin/bash
# Linux: builds the .deb and .rpm with the Tauri CLI, then names every file as the release
# does (.tar.gz included) and adds the GNOME Shell extension zip. The packages and the tarball also carry
# the extension, laid out for a system wide install. Run from the repository root, with the
# Tauri CLI, the system libraries (linux-build-deps.sh) and the Rust toolchain in place.
# With the updater key (same environment and rule as build-macos.sh, see updater-signing.sh) the final .deb and .rpm are
# also signed for the updater (.sig next to each); without it nothing else is produced.
# Usage: build-linux.sh <version> <out-dir>
set -euo pipefail
version="${1:?usage: build-linux.sh <version> <out-dir>}"
out="${2:?usage: build-linux.sh <version> <out-dir>}"
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# The .deb and .rpm, which update themselves, also carry the root helper that installs an update
# (crates/ceibo-shot-installer, built here with the same version, profile and architecture as the
# app) and its polkit action (packaging/linux).
# The extension, the helper and the action go into the packages through a config overlay, not
# tauri.conf.json: the compiled schema is generated here, so a plain `cargo tauri build` needs nothing extra.
stage="$(mktemp -d)"
trap 'rm -rf "$stage"' EXIT
umask 022
"$here/stage-gnome-extension.sh" "$stage"
uuid="ceibo-shot@fcireza.github.io"
linux="$here/../../packaging/linux"
policy="dev.fcireza.ceiboshot.policy"
cargo build --release --locked -p ceibo-shot-installer
install -m 755 "${CARGO_TARGET_DIR:-target}/release/ceibo-shot-installer" "$stage/install-update"
install -m 644 "$linux/$policy" "$stage/$policy"
files="{\"/usr/share/gnome-shell/extensions/$uuid\":\"$stage/$uuid\""
files+=",\"/usr/lib/ceibo-shot/install-update\":\"$stage/install-update\""
files+=",\"/usr/share/polkit-1/actions/$policy\":\"$stage/$policy\"}"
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
# Last, so that the signed bytes are the published ones: the .deb was repacked and both renamed above.
# Assigned on its own so that set -e stops the build if the helper fails (a missing config must not mean "no signing").
sign_updater="$("$here/updater-signing.sh")"
if [ "$sign_updater" = yes ]; then
  for kind in deb rpm; do
    package="$out/ceibo-shot-$version-linux-x86_64.$kind"
    cargo tauri signer sign --app-version "$version" "$package" > /dev/null
    [ -s "$package.sig" ] || { echo "::error::missing $package.sig"; exit 1; }
  done
fi
