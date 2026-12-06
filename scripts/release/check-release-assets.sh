#!/bin/bash
# Release gate: every expected asset is present and non-empty, and SHA256SUMS verifies.
# Usage: check-release-assets.sh <dist-dir> <version>
set -euo pipefail
dir="${1:?usage: check-release-assets.sh <dist-dir> <version>}"
v="${2:?usage: check-release-assets.sh <dist-dir> <version>}"
expected=(
  "CeiboShot-$v-macos-universal.dmg"
  "ceibo-shot-$v-linux-x86_64.tar.gz"
  "ceibo-shot-$v-linux-amd64.deb"
  "ceibo-shot-$v-linux-x86_64.rpm"
  "ceibo-shot-gnome-extension-$v.zip"
  "ceibo-shot-$v-linux-x86_64.AppImage"
  "CeiboShot-$v-windows-x64.msi"
  "CeiboShot-$v-windows-x64-setup.exe"
  SHA256SUMS
)
missing=0
for f in "${expected[@]}"; do
  [ -s "$dir/$f" ] || { echo "Missing or empty asset: $f" >&2; missing=1; }
done
[ "$missing" = 0 ] || exit 1
(cd "$dir" && shasum -a 256 -c SHA256SUMS)
