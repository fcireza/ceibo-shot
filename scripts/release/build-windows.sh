#!/bin/bash
# Windows: builds the .msi and the NSIS installer with the Tauri CLI and names them as the release does.
# The bundler downloads WiX and NSIS tools on first use: a flaky download is retried (3 attempts).
# Run from the repository root (Git Bash on the runner). Usage: build-windows.sh <version> <out-dir>
set -euo pipefail
version="${1:?usage: build-windows.sh <version> <out-dir>}"
out="${2:?usage: build-windows.sh <version> <out-dir>}"
attempt=1
until cargo tauri build --bundles msi,nsis; do
  rc=$?
  if [ "$attempt" -ge 3 ]; then
    echo "::error::cargo tauri build failed after 3 attempts (exit $rc)"
    exit "$rc"
  fi
  echo "::warning::attempt $attempt/3 failed (exit $rc); retrying in $((attempt * 10))s"
  sleep "$((attempt * 10))"
  attempt=$((attempt + 1))
done
mkdir -p "$out"
msi="$(find target/release/bundle/msi -maxdepth 1 -name '*.msi' | head -n 1)"
exe="$(find target/release/bundle/nsis -maxdepth 1 -name '*-setup.exe' | head -n 1)"
[ -n "$msi" ] && [ -n "$exe" ] || { echo "::error::missing .msi or NSIS installer"; exit 1; }
cp "$msi" "$out/CeiboShot-$version-windows-x64.msi"
cp "$exe" "$out/CeiboShot-$version-windows-x64-setup.exe"
