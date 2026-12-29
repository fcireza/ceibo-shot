#!/bin/bash
# Tests the extension staged for the Linux packages and the check of their content
# (stage-gnome-extension.sh, check-linux-packages.sh). Needs glib-compile-schemas; offline.
# The real .deb and .rpm are checked by build-linux.sh. Usage: scripts/release/test-linux-packages.sh
set -euo pipefail
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
uuid="ceibo-shot@fcireza.github.io"
src="$here/../../gnome-extension/$uuid"
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT
fail() { echo "FAIL $*" >&2; exit 1; }

# Staged: every runtime file of the source (not the tests) plus the compiled schema, world readable
# whatever the umask of the builder.
(umask 077 && "$here/stage-gnome-extension.sh" "$tmp/stage")
want="$( (cd "$src" && find . -type f ! -name '*.test.js' ! -name gschemas.compiled; echo ./schemas/gschemas.compiled) | LC_ALL=C sort)"
got="$(cd "$tmp/stage/$uuid" && find . -type f | LC_ALL=C sort)"
[ "$got" = "$want" ] || { diff <(echo "$want") <(echo "$got") >&2 || true; fail "staged files differ"; }
[ -s "$tmp/stage/$uuid/schemas/gschemas.compiled" ] || fail "empty compiled schema"
bad="$(find "$tmp/stage" -type f ! -perm 644; find "$tmp/stage/$uuid" -type d ! -perm 755)"
[ -z "$bad" ] || fail "modes: $bad"
[ ! -e "$src/schemas/gschemas.compiled" ] || fail "compiled schema written into the source tree"

# The check of a package listing ("<mode> <path>" lines).
listing() {
  echo "-rwxr-xr-x usr/bin/ceibo-shot"
  echo "drwxr-xr-x usr/share/gnome-shell/extensions/$uuid/"
  echo "drwxr-xr-x usr/lib/ceibo-shot/"
  echo "-rwxr-xr-x usr/lib/ceibo-shot/install-update"
  echo "-rw-r--r-- usr/share/polkit-1/actions/dev.fcireza.ceiboshot.policy"
  (cd "$tmp/stage/$uuid" && find . -type f | sed "s|^\./|-rw-r--r-- usr/share/gnome-shell/extensions/$uuid/|")
}
expect() { # <name> <0|1> [stderr substring]
  local rc=0
  "$here/check-linux-packages.sh" --listing "$tmp/$1" 2> "$tmp/err" || rc=$?
  if [ "$2" = 0 ]; then [ "$rc" = 0 ] || { cat "$tmp/err" >&2; fail "$1: expected success, got $rc"; }; return; fi
  [ "$rc" != 0 ] || fail "$1: expected failure"
  grep -Fq -- "$3" "$tmp/err" || { cat "$tmp/err" >&2; fail "$1: output lacks: $3"; }
}
listing > "$tmp/good";                                       expect good 0
listing | grep -v 'gschemas.compiled$' > "$tmp/nocompiled";  expect nocompiled 1 "schemas/gschemas.compiled"
listing | grep -v '/capture.js$' > "$tmp/nomodule";          expect nomodule 1 "capture.js"
listing | sed '/extension.js$/s/^-rw-r--r--/-rw-------/' > "$tmp/private"; expect private 1 "extension.js"
listing | sed 's/^drwxr-xr-x/drwx------/' > "$tmp/privatedir"; expect privatedir 1 "drwx------"
{ listing; echo "-rw-r--r-- usr/share/gnome-shell/extensions/$uuid/capture.test.js"; } > "$tmp/tests"
expect tests 1 "capture.test.js"
listing | grep -v '/install-update$' > "$tmp/nohelper";      expect nohelper 1 "usr/lib/ceibo-shot/install-update"
listing | sed '/install-update$/s/^-rwxr-xr-x/-rw-r--r--/' > "$tmp/noexec"; expect noexec 1 "usr/lib/ceibo-shot/install-update"
listing | sed '/install-update$/s/^-rwxr-xr-x/-rwxrwxr-x/' > "$tmp/writable"; expect writable 1 "usr/lib/ceibo-shot/install-update"
listing | sed '/ usr\/lib\/ceibo-shot\/$/s/^drwxr-xr-x/drwxrwxr-x/' > "$tmp/writabledir"; expect writabledir 1 "drwxrwxr-x"
listing | grep -v '\.policy$' > "$tmp/nopolicy";             expect nopolicy 1 "dev.fcireza.ceiboshot.policy"
listing | sed '/\.policy$/s/^-rw-r--r--/-rw-rw-rw-/' > "$tmp/openpolicy"; expect openpolicy 1 "dev.fcireza.ceiboshot.policy"
echo "usr/bin only" > "$tmp/none";                           expect none 1 "metadata.json"
echo "linux-packages: all tests passed"
