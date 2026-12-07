#!/bin/bash
# macOS: takes the universal "Ceibo Shot.app" built by `cargo tauri build --target universal-apple-darwin
# --bundles app`, adds NSScreenCaptureUsageDescription to its Info.plist, signs it ad hoc and packs the zip (the .app) and the dmg.
# Usage: macos-dmg.sh <version> <out-dir> [bundle-macos-dir]
set -euo pipefail
version="${1:?usage: macos-dmg.sh <version> <out-dir> [bundle-macos-dir]}"
out="${2:?usage: macos-dmg.sh <version> <out-dir> [bundle-macos-dir]}"
macos_dir="${3:-target/universal-apple-darwin/release/bundle/macos}"
app="$macos_dir/Ceibo Shot.app"
[ -d "$app" ] || { echo "Missing $app" >&2; exit 1; }
plist="$app/Contents/Info.plist"
desc="Ceibo Shot captures the screen so you can select, annotate and copy or save an area."
/usr/libexec/PlistBuddy -c "Delete :NSScreenCaptureUsageDescription" "$plist" 2>/dev/null || true
/usr/libexec/PlistBuddy -c "Add :NSScreenCaptureUsageDescription string $desc" "$plist"
# Ad-hoc signature, like Ceibo Cap (not notarized). It must come after the plist edit.
codesign --force --deep --sign - "$app"
codesign --verify --deep --strict "$app"
mkdir -p "$out"
# ditto keeps the ad-hoc signature, resource forks and symlinks; a plain zip would break them.
ditto -c -k --keepParent "$app" "$out/ceibo-shot-$version-macos-universal.zip"
stage="$(mktemp -d)"
trap 'rm -rf "$stage"' EXIT
cp -R "$app" "$stage/"
ln -s /Applications "$stage/Applications"
hdiutil create -volname "Ceibo Shot" -srcfolder "$stage" -ov -format UDZO "$out/ceibo-shot-$version-macos-universal.dmg"
