#!/bin/bash
# Installs the system libraries and tools the Linux bundles need (Tauri, capture, packing the GNOME extension,
# listing the .rpm).
# Runs as root (the rust:1-bookworm container) or through sudo (a hosted runner).
# Only the network phases (update, --download-only) are killed after 300 s and retried 3 times; the final
# install is local from the cache and is never killed (killing dpkg mid-unpack breaks retries).
# Usage: linux-build-deps.sh
set -euo pipefail
retry() {
  local attempt=1 max=3 rc
  until "$@"; do
    rc=$?
    if [ "$attempt" -ge "$max" ]; then
      echo "::error::failed after $max attempts (exit $rc): $*"
      return "$rc"
    fi
    echo "::warning::attempt $attempt/$max failed (exit $rc): $*; retrying in $((attempt * 10))s"
    sleep "$((attempt * 10))"
    attempt=$((attempt + 1))
  done
}
as_root=()
if [ "$(id -u)" -ne 0 ]; then as_root=(sudo); fi
# libayatana-appindicator3-dev: build time only. The Linux binary does not link it (its tray is
# our own StatusNotifierItem), but tauri-cli refuses to bundle for Linux without an appindicator
# library because the tauri dependency declares tray-icon for macOS and Windows.
PKGS="libayatana-appindicator3-dev libwebkit2gtk-4.1-dev librsvg2-dev libxdo-dev libssl-dev zip libglib2.0-bin libxcb1-dev libxrandr-dev libdbus-1-dev libpipewire-0.3-dev libwayland-dev libegl-dev libgbm-dev clang file rpm"
export DEBIAN_FRONTEND=noninteractive
retry timeout -k 10 300 "${as_root[@]}" apt-get update
retry timeout -k 10 300 "${as_root[@]}" apt-get install -y --no-install-recommends --download-only $PKGS
"${as_root[@]}" apt-get install -y --no-install-recommends $PKGS
