#!/bin/bash
# Writes the checksum files of a release directory: SHA256SUMS listing every asset
# (never itself). Usage: release-checksums.sh <dist-dir>
set -euo pipefail
dir="${1:?usage: release-checksums.sh <dist-dir>}"
cd "$dir"
find . -maxdepth 1 -type f -name 'SHA256SUMS' -delete
assets=()
while IFS= read -r f; do assets+=("$f"); done < <(find . -maxdepth 1 -type f -exec basename {} \; | LC_ALL=C sort)
[ "${#assets[@]}" -gt 0 ] || { echo "No assets in $dir" >&2; exit 1; }
shasum -a 256 -- "${assets[@]}" > SHA256SUMS
cat SHA256SUMS
