#!/bin/bash
# Tests the Depends rewrite of deb-drop-depends.sh (the repack itself needs dpkg-deb and runs in the
# Linux build). Usage: scripts/release/test-deb-drop-depends.sh
set -euo pipefail
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck source=deb-drop-depends.sh
source "$here/deb-drop-depends.sh"

fail=0
check() {
  local got="$1" want="$2" name="$3"
  if [ "$got" = "$want" ]; then
    echo "ok   - $name"
  else
    echo "FAIL - $name: got '$got', want '$want'"
    fail=1
  fi
}

check "$(without_packages 'libwebkit2gtk-4.1-0, libayatana-appindicator3-1, libgtk-3-0' libayatana-appindicator3-1)" \
  'libwebkit2gtk-4.1-0, libgtk-3-0' "drops a package in the middle"
check "$(without_packages 'libayatana-appindicator3-1, libgtk-3-0' libayatana-appindicator3-1)" \
  'libgtk-3-0' "drops the first package"
check "$(without_packages 'libgtk-3-0, libayatana-appindicator3-1' libayatana-appindicator3-1)" \
  'libgtk-3-0' "drops the last package"
check "$(without_packages 'libgtk-3-0, libayatana-appindicator3-1, libgtk-3-0, libayatana-appindicator3-1' libayatana-appindicator3-1)" \
  'libgtk-3-0, libgtk-3-0' "drops every occurrence"
check "$(without_packages 'libpipewire-0.3-0, libgtk-3-0' libayatana-appindicator3-1)" \
  'libpipewire-0.3-0, libgtk-3-0' "leaves other packages alone"
check "$(without_packages 'libayatana-appindicator3-1-extra, libgtk-3-0' libayatana-appindicator3-1)" \
  'libayatana-appindicator3-1-extra, libgtk-3-0' "matches whole package names only"
check "$(without_packages 'libgtk-3-0 (>= 3.24), libappindicator3-1' libayatana-appindicator3-1 libappindicator3-1)" \
  'libgtk-3-0 (>= 3.24)' "keeps version constraints and drops several names"
check "$(without_packages 'pulseaudio-utils | pipewire-bin, libayatana-appindicator3-1' libayatana-appindicator3-1)" \
  'pulseaudio-utils | pipewire-bin' "keeps alternatives"

check "$(without_packages 'libayatana-appindicator3-1 | libappindicator3-1, libgtk-3-0' libayatana-appindicator3-1)" \
  'libappindicator3-1, libgtk-3-0' "drops the first alternative of a group and keeps the rest"
check "$(without_packages 'foo | libayatana-appindicator3-1 (>= 1), libgtk-3-0' libayatana-appindicator3-1)" \
  'foo, libgtk-3-0' "drops a later alternative of a group"
check "$(without_packages 'libayatana-appindicator3-1 | libappindicator3-1' libayatana-appindicator3-1 libappindicator3-1)" \
  '' "drops a group whose alternatives are all dropped"
check "$(without_packages 'libayatana-appindicator3-1' libayatana-appindicator3-1)" \
  '' "an all-dropped list is empty"
check "$(without_packages '' libayatana-appindicator3-1)" '' "an empty list stays empty"

if [ "$fail" -ne 0 ]; then
  echo "deb-drop-depends tests failed"
  exit 1
fi
echo "all cases passed"
