#!/bin/bash
# macOS: builds the universal app with the Tauri CLI, then adds Info.plist keys, signs it ad hoc and packs the dmg and the zip
# (macos-dmg.sh). Needs both Rust macOS targets and the Tauri CLI. Run from the repository root.
# Usage: build-macos.sh <version> <out-dir>
set -euo pipefail
version="${1:?usage: build-macos.sh <version> <out-dir>}"
out="${2:?usage: build-macos.sh <version> <out-dir>}"
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
cargo tauri build --target universal-apple-darwin --bundles app
"$here/macos-dmg.sh" "$version" "$out"
