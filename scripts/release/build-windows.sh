#!/bin/bash
# Windows: builds the NSIS installer with the Tauri CLI, zips the portable exe and names both as the release does.
# The bundler downloads the NSIS tools on first use: a flaky download is retried (3 attempts).
# Run from the repository root (Git Bash on the runner). Usage: build-windows.sh <version> <out-dir>
set -euo pipefail
version="${1:?usage: build-windows.sh <version> <out-dir>}"
out="${2:?usage: build-windows.sh <version> <out-dir>}"
attempt=1
until cargo tauri build --bundles nsis; do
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
exe="$(find target/release/bundle/nsis -maxdepth 1 -name '*-setup.exe' | head -n 1)"
[ -n "$exe" ] || { echo "::error::missing NSIS installer"; exit 1; }
[ -f target/release/ceibo-shot.exe ] || { echo "::error::missing target/release/ceibo-shot.exe"; exit 1; }
cp "$exe" "$out/ceibo-shot-$version-windows-x86_64-setup.exe"
# Portable app: the exe alone (Git Bash on the runner has no zip; PowerShell does).
exe_win="$(cygpath -w "$PWD/target/release/ceibo-shot.exe")"
out_abs="$(cd "$out" && pwd)"
zip_win="$(cygpath -w "$out_abs/ceibo-shot-$version-windows-x86_64.zip")"
powershell.exe -NoProfile -Command "Compress-Archive -LiteralPath '$exe_win' -DestinationPath '$zip_win' -Force"
