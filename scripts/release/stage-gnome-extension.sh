#!/bin/bash
# Lays out the GNOME Shell extension as the Linux packages install it system wide:
# <dir>/ceibo-shot@fcireza.github.io with the runtime files and the compiled schema (a package
# install does not compile it, unlike `gnome-extensions install`), world readable.
# Needs glib-compile-schemas (libglib2.0-bin). Usage: stage-gnome-extension.sh <dir>
# Sourcing it only defines the uuid and the file list (check-linux-packages.sh).
EXTENSION_UUID="ceibo-shot@fcireza.github.io"
EXTENSION_FILES=(
  metadata.json extension.js prefs.js capture.js icons/ceibo-shot.svg
  schemas/org.gnome.shell.extensions.ceibo-shot.gschema.xml
)

if [ "${BASH_SOURCE[0]}" = "$0" ]; then
  set -euo pipefail
  out="${1:?usage: stage-gnome-extension.sh <dir>}"
  src="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../gnome-extension/$EXTENSION_UUID" && pwd)"
  dest="$out/$EXTENSION_UUID"
  umask 022
  mkdir -p "$dest/icons" "$dest/schemas"
  chmod 755 "$dest" "$dest/icons" "$dest/schemas"
  for f in "${EXTENSION_FILES[@]}"; do
    install -m 644 "$src/$f" "$dest/$f"
  done
  glib-compile-schemas --strict --targetdir="$dest/schemas" "$dest/schemas"
  chmod 644 "$dest/schemas/gschemas.compiled"
fi
