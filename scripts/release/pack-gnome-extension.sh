#!/bin/bash
# Packs the GNOME Shell extension as <out-dir>/ceibo-shot-gnome-extension-<version>.zip (gnome-extension/pack.sh).
# Usage: pack-gnome-extension.sh <version> <out-dir>
set -euo pipefail
version="${1:?usage: pack-gnome-extension.sh <version> <out-dir>}"
out="${2:?usage: pack-gnome-extension.sh <version> <out-dir>}"
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
mkdir -p "$out"
pack_dir="$(mktemp -d)"
trap 'rm -rf "$pack_dir"' EXIT
"$here/../../gnome-extension/pack.sh" "$pack_dir"
cp "$pack_dir/ceibo-shot@fcireza.github.io.shell-extension.zip" "$out/ceibo-shot-gnome-extension-$version.zip"
