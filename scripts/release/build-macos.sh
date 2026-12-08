#!/bin/bash
# macOS: builds the universal app with the Tauri CLI, then adds Info.plist keys, signs it ad hoc and packs the dmg and the zip
# (macos-dmg.sh). Needs both Rust macOS targets and the Tauri CLI. Run from the repository root.
# When TAURI_SIGNING_PRIVATE_KEY is set AND plugins.updater.pubkey is not empty (updater-signing.sh; the updater key, with TAURI_SIGNING_PRIVATE_KEY_PASSWORD; both read by the Tauri CLI from
# the environment, never printed) it also packs the FINAL app (after the Info.plist edit and the ad-hoc signature, which the
# bundler's own updater archive predates) as ceibo-shot-<v>-macos-universal.app.tar.gz and signs it (.sig next to it).
# Without the key nothing else is produced. The updater needs no bundle.createUpdaterArtifacts for this.
# Usage: build-macos.sh <version> <out-dir>
set -euo pipefail
version="${1:?usage: build-macos.sh <version> <out-dir>}"
out="${2:?usage: build-macos.sh <version> <out-dir>}"
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
cargo tauri build --target universal-apple-darwin --bundles app
"$here/macos-dmg.sh" "$version" "$out"
# Assigned on its own so that set -e stops the build if the helper fails (a missing config must not mean "no signing").
sign_updater="$("$here/updater-signing.sh")"
if [ "$sign_updater" = yes ]; then
  archive="$out/ceibo-shot-$version-macos-universal.app.tar.gz"
  # COPYFILE_DISABLE: no AppleDouble (._*) entries in the archive.
  COPYFILE_DISABLE=1 tar -czf "$archive" -C target/universal-apple-darwin/release/bundle/macos "Ceibo Shot.app"
  cargo tauri signer sign --app-version "$version" "$archive" > /dev/null
  [ -s "$archive.sig" ] || { echo "::error::missing $archive.sig"; exit 1; }
fi
