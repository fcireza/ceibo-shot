#!/bin/bash
# Prints "yes" when the updater assets must be signed, "no" otherwise. Both are needed: the signing key in the
# environment (TAURI_SIGNING_PRIVATE_KEY, never printed) and a non-empty plugins.updater.pubkey in tauri.conf.json.
# With only the key set, a release would publish signed files and a latest.json that no installed app can verify
# (the app has no public key), so it says "no" and writes a ::warning:: to stderr.
# Usage: updater-signing.sh [path to tauri.conf.json]   (default: the app's, from the repository root)
set -euo pipefail
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
conf="${1:-$here/../../crates/ceibo-shot-app/tauri.conf.json}"
[ -f "$conf" ] || { echo "updater-signing: missing $conf" >&2; exit 1; }
grep -Eq '^[[:space:]]*"pubkey":' "$conf" || { echo "updater-signing: no \"pubkey\": line in $conf (expected one per line, as the repository formats it)" >&2; exit 1; }
pubkey="$(sed -n -E 's/^[[:space:]]*"pubkey":[[:space:]]*"([^"]*)".*$/\1/p' "$conf" | head -n 1 | tr -d '[:space:]')"
if [ -z "${TAURI_SIGNING_PRIVATE_KEY:-}" ]; then
  echo no
elif [ -z "$pubkey" ]; then
  echo "::warning::the signing key is set but plugins.updater.pubkey in tauri.conf.json is empty: the updater assets are NOT signed (paste the public key first)." >&2
  echo no
else
  echo yes
fi
