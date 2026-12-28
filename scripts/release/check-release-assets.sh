#!/bin/bash
# Release gate: every expected asset is present and non-empty, and SHA256SUMS verifies.
# The updater assets (signed releases only) are optional but all-or-none: the macOS .app.tar.gz and its .sig, the installer
# .sig and latest.json. A half-signed set fails the gate. The Linux signatures (.deb.sig and .rpm.sig) are both or neither,
# and need the rest of the signed set; a signed release without them passes.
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
signed=(
  "ceibo-shot-$v-macos-universal.app.tar.gz"
  "ceibo-shot-$v-macos-universal.app.tar.gz.sig"
  "ceibo-shot-$v-windows-x86_64-setup.exe.sig"
  latest.json
)
linux_signed=(
  "ceibo-shot-$v-linux-x86_64.deb.sig"
  "ceibo-shot-$v-linux-x86_64.rpm.sig"
)
missing=0
present=0
for f in "${signed[@]}"; do
  [ -e "$dir/$f" ] && present=$((present + 1))
done
for f in "${linux_signed[@]}"; do
  if [ -e "$dir/$f" ]; then
    expected+=("${linux_signed[@]}")
    present=$((present + 1))
    break
  fi
done
if [ "$present" -gt 0 ]; then
  # Some updater asset exists: they all must (and be non-empty).
  expected+=("${signed[@]}")
fi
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
