#!/bin/bash
# Fails unless <version> (X.Y.Z, no v) equals the workspace Cargo version and the tauri.conf.json version.
# Usage: check-version.sh <version> [repo-root]
set -euo pipefail
version="${1:?usage: check-version.sh <version> [repo-root]}"
root="${2:-.}"
printf '%s' "$version" | grep -Eq '^[0-9]+\.[0-9]+\.[0-9]+$' || { echo "Invalid version: $version (expected X.Y.Z)" >&2; exit 1; }
cargo_v="$(sed -n -E 's/^version = "([^"]+)"$/\1/p' "$root/Cargo.toml" | head -n 1)"
# Same line bump-version.sh edits: the top-level "version" (two-space indent). sed only, so it also runs in
# the Linux build container, which may not have python3.
tauri_v="$(sed -n -E 's/^  "version": "([^"]+)",?$/\1/p' "$root/crates/ceibo-shot-app/tauri.conf.json" | head -n 1)"
rc=0
[ "$cargo_v" = "$version" ] || { echo "Cargo.toml version is '$cargo_v', the tag says '$version'" >&2; rc=1; }
[ "$tauri_v" = "$version" ] || { echo "tauri.conf.json version is '$tauri_v', the tag says '$version'" >&2; rc=1; }
[ "$rc" = 0 ] && echo "Version $version matches Cargo.toml and tauri.conf.json."
exit "$rc"
