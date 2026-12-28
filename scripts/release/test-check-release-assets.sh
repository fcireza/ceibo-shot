#!/bin/bash
# Tests for check-release-assets.sh (fixtures in a temp dir; offline).
# Usage: scripts/release/test-check-release-assets.sh
set -euo pipefail
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT
v="1.2.3"
base=(
  "ceibo-shot-$v-linux-x86_64.tar.gz" "ceibo-shot-$v-linux-x86_64.deb" "ceibo-shot-$v-linux-x86_64.rpm"
  "ceibo-shot-$v-macos-universal.zip" "ceibo-shot-$v-macos-universal.dmg"
  "ceibo-shot-$v-windows-x86_64.zip" "ceibo-shot-$v-windows-x86_64-setup.exe" "ceibo-shot-gnome-extension-$v.zip"
)
signed=(
  "ceibo-shot-$v-macos-universal.app.tar.gz" "ceibo-shot-$v-macos-universal.app.tar.gz.sig"
  "ceibo-shot-$v-windows-x86_64-setup.exe.sig" latest.json
  "ceibo-shot-$v-linux-x86_64.deb.sig" "ceibo-shot-$v-linux-x86_64.rpm.sig"
)
fail() { echo "FAIL $*" >&2; exit 1; }
# fixture <name> [extra files...]: base assets + extras, with a matching SHA256SUMS.
fixture() {
  d="$tmp/$1"; shift; mkdir -p "$d"
  for f in "${base[@]}" "$@"; do printf '%s' "$f" > "$d/$f"; done
  "$here/release-checksums.sh" "$d" > /dev/null
}
expect() { # <name> <0|1> [stderr substring]
  local rc=0
  "$here/check-release-assets.sh" "$tmp/$1" "$v" > "$tmp/out" 2> "$tmp/err" || rc=$?
  if [ "$2" = 0 ]; then [ "$rc" = 0 ] || { cat "$tmp/err" >&2; fail "$1: expected success, got $rc"; }; return; fi
  [ "$rc" != 0 ] || fail "$1: expected failure"
  cat "$tmp/out" "$tmp/err" > "$tmp/both"   # shasum -c reports FAILED on stdout
  grep -Fq -- "$3" "$tmp/both" || { cat "$tmp/both" >&2; fail "$1: output lacks: $3"; }
}

fixture unsigned;                 expect unsigned 0
fixture signed "${signed[@]}";    expect signed 0
for i in "${!signed[@]}"; do              # every single missing updater asset fails, naming it
  rest=(); for j in "${!signed[@]}"; do [ "$j" = "$i" ] || rest+=("${signed[$j]}"); done
  fixture "half$i" "${rest[@]}";  expect "half$i" 1 "Missing or empty asset: ${signed[$i]}"
done
fixture stray "${signed[@]}" "ceibo-shot-$v-linux-x86_64.AppImage"; expect stray 1 "Unexpected asset: ceibo-shot-$v-linux-x86_64.AppImage"
fixture wrongsig "${signed[@]}" "ceibo-shot-$v-macos-universal.zip.sig"; expect wrongsig 1 "Unexpected asset"
fixture emptysig "${signed[@]}"; : > "$tmp/emptysig/latest.json"; "$here/release-checksums.sh" "$tmp/emptysig" >/dev/null
expect emptysig 1 "Missing or empty asset: latest.json"
fixture badsum "${signed[@]}"; printf 'tampered' > "$tmp/badsum/latest.json"; expect badsum 1 "FAILED"
fixture nosums;  rm "$tmp/nosums/SHA256SUMS"; expect nosums 1 "Missing or empty asset: SHA256SUMS"
# A signed release without the Linux signatures would leave the Linux copies with nothing to check or install.
fixture nolinux "${signed[@]:0:4}"; expect nolinux 1 "Missing or empty asset: ${signed[4]}"
echo "check-release-assets: all tests passed"
