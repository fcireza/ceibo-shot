#!/bin/bash
# Tests for make-latest-json.sh (fixtures in a temp dir; offline).
# Usage: scripts/release/test-make-latest-json.sh
set -euo pipefail
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT
export PUB_DATE="2026-12-08T10:20:30Z"
repo_url="https://github.com/acme/widget"
v="1.2.3"
mac="ceibo-shot-$v-macos-universal.app.tar.gz"
win="ceibo-shot-$v-windows-x86_64-setup.exe"

fail() { echo "FAIL $*" >&2; exit 1; }
# fresh <name>: a dist dir with the unsigned assets (and the notes file) in $tmp/<name>.
fresh() {
  d="$tmp/$1"; mkdir -p "$d"
  printf 'app' > "$d/$mac"; printf 'exe' > "$d/$win"
  printf 'zip' > "$d/ceibo-shot-$v-macos-universal.zip"; printf 'sums' > "$d/SHA256SUMS"
}
sign_mac() { printf 'MACSIG==\n' > "$d/$mac.sig"; }
sign_win() { printf 'WINSIG==\n' > "$d/$win.sig"; }
notes() { printf '%s' "$1" > "$tmp/notes.md"; }
# run <name> <expected-exit>: runs the script on $tmp/<name>, checks exit code and silence on success.
run() {
  local rc=0
  "$here/make-latest-json.sh" "$v" "$tmp/notes.md" "$tmp/$1" "$repo_url" >"$tmp/out" 2>"$tmp/err" || rc=$?
  [ "$rc" = "$2" ] || { cat "$tmp/err" >&2; fail "$1: exit $rc, expected $2"; }
  if [ "$2" = 0 ]; then [ ! -s "$tmp/out" ] && [ ! -s "$tmp/err" ] || fail "$1: expected no output"; fi
  if [ "$2" != 0 ]; then [ -s "$tmp/err" ] || fail "$1: expected an error message on stderr"; fi
}
# jsoncheck <name> <python expr over j>: asserts on the parsed latest.json.
jsoncheck() {
  python3 -I - "$tmp/$1/latest.json" "$2" <<'PY' || fail "$1: json check failed: $2"
import json, sys
j = json.load(open(sys.argv[1], encoding="utf-8"))
assert eval(sys.argv[2]), j
PY
}

# 1. signed: both platforms, the universal archive for both mac keys.
fresh signed; sign_mac; sign_win; notes 'Novedades'
run signed 0
jsoncheck signed "j['version']=='1.2.3' and j['notes']=='Novedades' and j['pub_date']=='2026-12-08T10:20:30Z'"
jsoncheck signed "sorted(j['platforms'])==['darwin-aarch64','darwin-x86_64','windows-x86_64']"
mac_url="$repo_url/releases/download/v$v/$mac"
jsoncheck signed "j['platforms']['darwin-aarch64']=={'signature':'MACSIG==','url':'$mac_url'}"
jsoncheck signed "j['platforms']['darwin-x86_64']==j['platforms']['darwin-aarch64']"
jsoncheck signed "j['platforms']['windows-x86_64']=={'signature':'WINSIG==','url':'$repo_url/releases/download/v$v/$win'}"
cp "$tmp/signed/latest.json" "$tmp/first.json"
run signed 0
cmp -s "$tmp/first.json" "$tmp/signed/latest.json" || fail "signed: not deterministic"
# The other assets are left alone.
[ "$(cat "$tmp/signed/SHA256SUMS")" = sums ] || fail "signed: SHA256SUMS touched"

# 2. unsigned: no .sig at all -> silent success, no latest.json.
fresh unsigned; notes 'x'
run unsigned 0
[ ! -e "$tmp/unsigned/latest.json" ] || fail "unsigned: latest.json written"

# 3. half-signed: one .sig missing -> error, nothing written (each side).
fresh nowin; sign_mac; notes 'x'
run nowin 1
[ ! -e "$tmp/nowin/latest.json" ] || fail "nowin: latest.json written"
fresh nomac; sign_win
run nomac 1
[ ! -e "$tmp/nomac/latest.json" ] || fail "nomac: latest.json written"

# 4. malformed pairs: a .sig without its artifact, an empty .sig.
fresh orphan; sign_mac; sign_win; rm "$d/$win"
run orphan 1
fresh emptysig; sign_mac; sign_win; : > "$d/$win.sig"
run emptysig 1
[ ! -e "$tmp/emptysig/latest.json" ] || fail "emptysig: latest.json written"

# 5. special characters in the notes survive the JSON round trip byte for byte.
fresh special; sign_mac; sign_win
special=$'Línea "uno" \\ barra\n\n- @octocat #12 `code` $HOME \t tab\n- ñandú 日本語 😀 <b>&amp;</b>\n'
printf '%s' "$special" > "$tmp/notes.md"
run special 0
python3 -I - "$tmp/special/latest.json" "$tmp/notes.md" <<'PY' || fail "special: notes differ"
import json, sys
j = json.load(open(sys.argv[1], encoding="utf-8"))
assert j["notes"] == open(sys.argv[2], encoding="utf-8").read(), j["notes"]
PY

# 6. usage errors.
rc=0; "$here/make-latest-json.sh" "$v" "$tmp/notes.md" >/dev/null 2>&1 || rc=$?
[ "$rc" != 0 ] || fail "missing args accepted"
rc=0; "$here/make-latest-json.sh" "$v" "$tmp/nonexistent.md" "$tmp/signed" "$repo_url" >/dev/null 2>&1 || rc=$?
[ "$rc" != 0 ] || fail "missing notes file accepted"
echo "make-latest-json: all tests passed"
