#!/bin/bash
# Fails unless each package installs the GNOME Shell extension system wide (exactly its runtime
# files and compiled schema, world readable) and the update helper with its polkit action,
# writable by root only. Needs dpkg-deb for a .deb and rpm for a .rpm.
# Usage: check-linux-packages.sh <package.deb|package.rpm>...
#        check-linux-packages.sh --listing <file>   ("<mode> <path>" lines; for the tests)
set -euo pipefail
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck source=stage-gnome-extension.sh
source "$here/stage-gnome-extension.sh"
root="usr/share/gnome-shell/extensions/$EXTENSION_UUID"

# check_listing <listing file> <name shown in errors>
check_listing() {
  local f mode path bad=0 wanted=()
  for f in "${EXTENSION_FILES[@]}" schemas/gschemas.compiled; do
    wanted+=("$root/$f")
    grep -Fxq -- "-rw-r--r-- $root/$f" "$1" || { echo "$2: missing or not -rw-r--r--: $root/$f" >&2; bad=1; }
  done
  while read -r mode path; do
    case "$path" in "$root" | "$root"/*) ;; *) continue ;; esac
    case "$mode" in
      d*) [ "$mode" = drwxr-xr-x ] || { echo "$2: directory not readable: $mode $path" >&2; bad=1; } ;;
      *) case " ${wanted[*]} " in *" $path "*) ;; *) echo "$2: unexpected file: $path" >&2; bad=1 ;; esac ;;
    esac
  done < "$1"
  for f in "-rwxr-xr-x usr/lib/ceibo-shot/install-update" \
    "-rw-r--r-- usr/share/polkit-1/actions/dev.fcireza.ceiboshot.policy"; do
    grep -Fxq -- "$f" "$1" || { echo "$2: missing or not ${f%% *}: ${f#* }" >&2; bad=1; }
  done
  # A .rpm may not list the directory; when it is listed, only root may write in it.
  while read -r mode path; do
    case "$path" in usr/lib/ceibo-shot | usr/lib/ceibo-shot/) ;; *) continue ;; esac
    [ "$mode" = drwxr-xr-x ] || { echo "$2: directory writable or not readable: $mode $path" >&2; bad=1; }
  done < "$1"
  return "$bad"
}

# Reduces a `dpkg-deb -c` or `rpm -qlvp` listing to "<mode> <path without leading ./ or />".
modes_and_paths() {
  awk '{ print $1, $NF }' | sed -E 's#^([^ ]+) \.?/#\1 #'
}

if [ "${1:-}" = --listing ]; then
  check_listing "${2:?usage: check-linux-packages.sh --listing <file>}" "$2"
  exit
fi
[ "$#" -gt 0 ] || { echo "usage: check-linux-packages.sh <package.deb|package.rpm>..." >&2; exit 2; }
list="$(mktemp)"
trap 'rm -f "$list"' EXIT
for pkg in "$@"; do
  case "$pkg" in
    *.deb) dpkg-deb -c "$pkg" | modes_and_paths > "$list" ;;
    *.rpm) rpm -qlvp "$pkg" | modes_and_paths > "$list" ;;
    *) echo "Not a .deb or .rpm: $pkg" >&2; exit 2 ;;
  esac
  check_listing "$list" "$pkg"
  echo "$pkg: GNOME extension and update helper present"
  grep -E -- "$root|ceibo-shot/|polkit-1/" "$list"
done
