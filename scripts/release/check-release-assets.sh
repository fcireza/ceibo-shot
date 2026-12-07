#!/bin/bash
# Release gate: every expected asset is present and non-empty, and SHA256SUMS verifies.
# Usage: check-release-assets.sh <dist-dir> <version>
set -euo pipefail
dir="${1:?usage: check-release-assets.sh <dist-dir> <version>}"
v="${2:?usage: check-release-assets.sh <dist-dir> <version>}"
expected=(
  "ceibo-shot-$v-linux-x86_64.tar.gz"
  "ceibo-shot-$v-linux-x86_64.deb"
  "ceibo-shot-$v-linux-x86_64.rpm"
  "ceibo-shot-$v-macos-universal.zip"
  "ceibo-shot-$v-macos-universal.dmg"
  "ceibo-shot-$v-windows-x86_64.zip"
  "ceibo-shot-$v-windows-x86_64-setup.exe"
  "ceibo-shot-gnome-extension-$v.zip"
  SHA256SUMS
)
missing=0
# Exactly this set: anything else in the directory (an AppImage, an .msi, a .sha256) fails the gate.
for f in "$dir"/*; do
  [ -e "$f" ] || continue
  name="${f##*/}"
  case " ${expected[*]} " in *" $name "*) ;; *) echo "Unexpected asset: $name" >&2; missing=1 ;; esac
done
for f in "${expected[@]}"; do
  [ -s "$dir/$f" ] || { echo "Missing or empty asset: $f" >&2; missing=1; }
done
[ "$missing" = 0 ] || exit 1
(cd "$dir" && shasum -a 256 -c SHA256SUMS)
