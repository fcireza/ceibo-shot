#!/bin/bash
# Tests for updater-signing.sh: the updater assets are signed only when the signing key is in the environment AND
# plugins.updater.pubkey in tauri.conf.json is set (a release signed with the key but without the public key in the
# app would publish files no installed app can verify).
# Usage: scripts/release/test-updater-signing.sh
set -euo pipefail
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
tmp="$(mktemp -d)"; trap 'rm -rf "$tmp"' EXIT
conf() { printf '{\n  "plugins": {\n    "updater": {\n      "endpoints": ["https://example.com/latest.json"],\n      "pubkey": "%s"\n    }\n  }\n}\n' "$1" > "$tmp/tauri.conf.json"; }
# expect <name> <want yes|no> <key value or UNSET> <pubkey> [conf path override]
expect() {
  local name="$1" want="$2" key="$3" pub="$4" got
  conf "$pub"
  if [ "$key" = UNSET ]; then
    got="$(env -u TAURI_SIGNING_PRIVATE_KEY "$here/updater-signing.sh" "$tmp/tauri.conf.json" 2>/dev/null || true)"
  else
    got="$(TAURI_SIGNING_PRIVATE_KEY="$key" "$here/updater-signing.sh" "$tmp/tauri.conf.json" 2>/dev/null || true)"
  fi
  [ "$got" = "$want" ] || { echo "FAIL $name: wanted '$want', got '$got'" >&2; exit 1; }
  echo "  ok: $name -> $got"
}
expect "key and public key set" yes "somekey" "dW50cnVzdGVk"
expect "key set, public key empty" no "somekey" ""
expect "key set, public key blank" no "somekey" "   "
expect "no key, public key set" no UNSET "dW50cnVzdGVk"
expect "empty key, public key set" no "" "dW50cnVzdGVk"
expect "no key, no public key" no UNSET ""
# The warning names the cause when the key is set but the public key is not.
conf ""
err="$(TAURI_SIGNING_PRIVATE_KEY=x "$here/updater-signing.sh" "$tmp/tauri.conf.json" 2>&1 >/dev/null || true)"
printf '%s' "$err" | grep -q "pubkey" || { echo "FAIL: no warning about the empty pubkey: '$err'" >&2; exit 1; }
echo "  ok: warns when the key is set but the public key is empty"
# A missing or unreadable config is an error, not a silent 'no'.
if TAURI_SIGNING_PRIVATE_KEY=x "$here/updater-signing.sh" "$tmp/missing.json" >/dev/null 2>&1; then echo "FAIL: missing config accepted" >&2; exit 1; fi
echo "  ok: missing config -> rejected"
# A config without a "pubkey" line at all (or a layout the extraction cannot read) is an error, never a quiet "no".
printf '{ "plugins": { "updater": { "endpoints": [] } } }\n' > "$tmp/nokey.json"
if TAURI_SIGNING_PRIVATE_KEY=x "$here/updater-signing.sh" "$tmp/nokey.json" >/dev/null 2>&1; then echo "FAIL: a config without a pubkey line was accepted" >&2; exit 1; fi
echo "  ok: config without a pubkey line -> rejected"
# The real config of the repository answers (no key in the environment: 'no').
real="$(env -u TAURI_SIGNING_PRIVATE_KEY "$here/updater-signing.sh" 2>/dev/null || true)"
[ "$real" = no ] || { echo "FAIL: the repository config with no key said '$real'" >&2; exit 1; }
echo "  ok: the repository config with no key -> no"
echo "updater-signing: all tests passed"
