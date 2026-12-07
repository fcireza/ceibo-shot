#!/bin/bash
# Sets the release version in the workspace Cargo.toml ([workspace.package] version), in
# crates/ceibo-shot-app/tauri.conf.json and in Cargo.lock (only the workspace's own path packages, those
# without a `source`, that carry the old version). Offline: no cargo, no network; idempotent.
# Usage: bump-version.sh <version X.Y.Z> [repo-root]
set -euo pipefail
version="${1:?usage: bump-version.sh <version> [repo-root]}"
root="${2:-.}"
printf '%s' "$version" | grep -Eq '^[0-9]+\.[0-9]+\.[0-9]+$' || { echo "Invalid version: $version (expected X.Y.Z)" >&2; exit 1; }
toml="$root/Cargo.toml"; conf="$root/crates/ceibo-shot-app/tauri.conf.json"; lock="$root/Cargo.lock"
for f in "$toml" "$conf" "$lock"; do [ -f "$f" ] || { echo "Missing $f" >&2; exit 1; }; done
old="$(sed -n -E 's/^version = "([^"]+)"$/\1/p' "$toml" | head -n 1)"
[ -n "$old" ] || { echo "No workspace version in $toml" >&2; exit 1; }
tmp="$(mktemp -d)"; trap 'rm -rf "$tmp"' EXIT

# Cargo.toml: the first top-level `version = "..."` line (check-version.sh reads the same one).
awk -v v="$version" '!done && /^version = "[^"]+"$/ { print "version = \"" v "\""; done=1; next } { print }' "$toml" > "$tmp/toml"
# tauri.conf.json: the top-level "version" (two-space indent), not nested keys.
awk -v v="$version" '!done && /^  "version": "[^"]+",?$/ { sub(/"version": "[^"]+"/, "\"version\": \"" v "\""); done=1 } { print }' "$conf" > "$tmp/conf"
# Cargo.lock: [[package]] blocks without a `source` line whose version is the old one.
awk -v old="$old" -v v="$version" '
  function flush() { if (n) { for (i = 1; i <= n; i++) { l = b[i]; if (!src && l == "version = \"" old "\"") l = "version = \"" v "\""; print l } } n = 0; src = 0 }
  /^\[\[package\]\]$/ { flush(); b[++n] = $0; inpkg = 1; next }
  /^\[/ { flush(); inpkg = 0 }
  inpkg { if ($0 ~ /^source = /) src = 1; b[++n] = $0; next }
  { print }
  END { flush() }
' "$lock" > "$tmp/lock"

grep -q "\"version\": \"$version\"" "$tmp/conf" || { echo "Could not set the version in $conf" >&2; exit 1; }
cat "$tmp/toml" > "$toml"; cat "$tmp/conf" > "$conf"; cat "$tmp/lock" > "$lock"
echo "Version set to $version (was $old)."
