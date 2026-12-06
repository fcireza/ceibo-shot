#!/usr/bin/env bash
# Validate the GSettings schema and build ceibo-shot@fcireza.github.io.shell-extension.zip.
# Usage: gnome-extension/pack.sh [output-dir]   (default: current directory)
set -euo pipefail

UUID="ceibo-shot@fcireza.github.io"
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
src="$here/$UUID"
mkdir -p "${1:-.}"
out="$(cd "${1:-.}" && pwd)"

if command -v glib-compile-schemas >/dev/null 2>&1; then
  glib-compile-schemas --strict --dry-run "$src/schemas"
else
  echo "warning: glib-compile-schemas not found; schema not checked" >&2
fi

if command -v gnome-extensions >/dev/null 2>&1; then
  gnome-extensions pack --force --out-dir "$out" \
    --schema=schemas/org.gnome.shell.extensions.ceibo-shot.gschema.xml \
    --extra-source=capture.js --extra-source=icons \
    "$src"
else
  command -v zip >/dev/null 2>&1 || { echo "error: need gnome-extensions or zip" >&2; exit 1; }
  (cd "$src" && zip -qrFS "$out/$UUID.shell-extension.zip" \
    metadata.json extension.js prefs.js capture.js icons schemas/org.gnome.shell.extensions.ceibo-shot.gschema.xml)
fi
echo "$out/$UUID.shell-extension.zip"
