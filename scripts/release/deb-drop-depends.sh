#!/bin/bash
# Removes packages from a .deb's Depends and repacks it.
#
# Why: tauri-cli adds libayatana-appindicator3-1 to the .deb Depends whenever the tauri dependency
# declares the tray-icon feature, without looking at the target: Ceibo Shot enables it only for macOS
# and Windows, and its Linux binary does not link appindicator (its tray is its own
# StatusNotifierItem). The build fails afterwards if a dropped package is still listed.
#
# Usage: deb-drop-depends.sh <file.deb> <package>...
# Sourcing it only defines without_packages (tested by test-deb-drop-depends.sh).

# Prints a Depends value without the given packages (whole names; version constraints and the other
# alternatives of a group are kept).
without_packages() {
  local value="$1"
  shift
  local out=() entry name drop
  local IFS=','
  read -r -a entries <<<"$value"
  for entry in "${entries[@]}"; do
    entry="${entry#"${entry%%[![:space:]]*}"}"
    entry="${entry%"${entry##*[![:space:]]}"}"
    [ -z "$entry" ] && continue
    name="${entry%% *}"
    drop=0
    for p in "$@"; do
      if [ "$name" = "$p" ]; then
        drop=1
      fi
    done
    [ "$drop" -eq 0 ] && out+=("$entry")
  done
  local joined=""
  for entry in "${out[@]}"; do
    joined="${joined:+$joined, }$entry"
  done
  printf '%s' "$joined"
}

if [ "${BASH_SOURCE[0]}" = "$0" ]; then
  set -euo pipefail
  deb="${1:?usage: deb-drop-depends.sh <file.deb> <package>...}"
  shift
  [ "$#" -gt 0 ] || { echo "usage: deb-drop-depends.sh <file.deb> <package>..." >&2; exit 2; }
  work="$(mktemp -d)"
  trap 'rm -rf "$work"' EXIT
  dpkg-deb -R "$deb" "$work/pkg"
  control="$work/pkg/DEBIAN/control"
  depends="$(sed -n 's/^Depends: //p' "$control")"
  new="$(without_packages "$depends" "$@")"
  if [ -n "$new" ]; then
    sed -i "s/^Depends: .*/Depends: $(printf '%s' "$new" | sed 's/[\/&]/\\&/g')/" "$control"
  else
    sed -i '/^Depends: /d' "$control"
  fi
  dpkg-deb --root-owner-group --build "$work/pkg" "$deb" >/dev/null
  after="$(dpkg-deb -f "$deb" Depends)"
  if [ "$(without_packages "$after" "$@")" != "$after" ]; then
    echo "error: a dropped package is still in Depends of $deb: $after" >&2
    exit 1
  fi
  echo "Depends: $after"
fi
