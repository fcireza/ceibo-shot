#!/bin/bash
# Tests for next-version.sh and bump-version.sh (throwaway git repos in a temp dir; no network).
# Usage: scripts/release/test-next-version.sh
set -euo pipefail
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
root="$(cd "$here/../.." && pwd)"
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT
export GIT_AUTHOR_NAME=t GIT_AUTHOR_EMAIL=t@example.com GIT_COMMITTER_NAME=t GIT_COMMITTER_EMAIL=t@example.com
export GIT_CONFIG_GLOBAL=/dev/null GIT_CONFIG_SYSTEM=/dev/null

n=0
# new_repo <tag|-> : empty repo with an initial commit, tagged when a tag is given.
new_repo() {
  n=$((n + 1)); repo="$tmp/r$n"
  git init -q "$repo"
  git -C "$repo" commit -q --allow-empty -m "chore: init"
  [ "$1" = "-" ] || git -C "$repo" tag -a "$1" -m "$1"
}
commit() { git -C "$repo" commit -q --allow-empty -m "$1"; }

# expect <name> <wanted> (prints the version, or nothing)
expect() {
  local got
  got="$("$here/next-version.sh" "$repo")" || { echo "FAIL $1: exited non-zero" >&2; exit 1; }
  [ "$got" = "$2" ] && echo "  ok: $1 -> '${got}'" || { echo "FAIL $1: wanted '$2', got '$got'" >&2; exit 1; }
}

new_repo v1.2.3; expect "no commits since the tag" ""
new_repo v1.2.3; commit "feat(ui): add a thing"; expect "feat -> minor" "1.3.0"
new_repo v1.2.3; commit "fix: a bug"; expect "fix -> patch" "1.2.4"
new_repo v1.2.3; commit "perf(core): faster"; expect "perf -> patch" "1.2.4"
new_repo v1.2.3; commit 'Revert "feat: x"'; expect "git revert subject -> patch" "1.2.4"
new_repo v1.2.3; commit "revert: undo x"; expect "revert -> patch" "1.2.4"
new_repo v1.2.3; commit "fix: a"; commit "feat: b"; commit "docs: c"; expect "feat wins over fix" "1.3.0"
new_repo v1.2.3; commit "feat!: drop the old thing"; expect "! -> major" "2.0.0"
new_repo v1.2.3; commit "fix(api)!: change it"; commit "feat: b"; expect "! on a fix -> major" "2.0.0"
new_repo v1.2.3; git -C "$repo" commit -q --allow-empty -m "fix: a" -m "BREAKING CHANGE: the format changed"; expect "BREAKING CHANGE footer -> major" "2.0.0"
new_repo v1.2.3; git -C "$repo" commit -q --allow-empty -m "docs: a" -m "see BREAKING CHANGE in the text"; expect "BREAKING CHANGE mid-line is not a footer" ""
new_repo v0.1.0; commit "feat!: drop the old thing"; expect "! below 1.0 -> minor" "0.2.0"
new_repo v0.1.0; git -C "$repo" commit -q --allow-empty -m "fix: a" -m "BREAKING CHANGE: x"; expect "BREAKING CHANGE below 1.0 -> minor" "0.2.0"
new_repo v0.1.0; commit "feat: a"; expect "feat below 1.0 -> minor" "0.2.0"
new_repo v0.1.0; commit "fix: a"; expect "fix below 1.0 -> patch" "0.1.1"
for t in docs ci chore test style refactor build "docs(readme)" "chore(deps)"; do
  new_repo v1.2.3; commit "$t: something"; expect "only $t -> nothing" ""
done
new_repo v1.2.3; commit "just a sentence"; expect "non-conventional subject -> nothing" ""
new_repo v1.2.3; commit "chore(release): v1.3.0"; expect "release commit ignored" ""
new_repo v1.2.3; commit "feat!: x"; git -C "$repo" commit -q --allow-empty -m "chore(release): v2.0.0" -m "BREAKING CHANGE: y"; commit "docs: z"
expect "release commit does not add to a real one" "2.0.0"
new_repo v1.2.3; git -C "$repo" commit -q --allow-empty -m "chore(release): v9.0.0" -m "BREAKING CHANGE: y"; expect "release commit body ignored" ""
# Merge commits are ignored, the commits they bring count.
new_repo v1.2.3
git -C "$repo" checkout -q -b topic; commit "fix: on the branch"
git -C "$repo" checkout -q -; commit "docs: on main"
git -C "$repo" merge -q --no-ff topic -m "Merge pull request #1 from x/topic" -m "BREAKING CHANGE: merge text"
expect "merge commit ignored, branch commit counted" "1.2.4"
new_repo v1.2.3; git -C "$repo" checkout -q -b topic; commit "docs: a"; git -C "$repo" checkout -q -
git -C "$repo" merge -q --no-ff topic -m "feat: pretend merge subject"; expect "merge commit with feat subject ignored" ""
# Only commits after the LATEST tag count; tags that are not vX.Y.Z are ignored; version sort, not text sort.
new_repo v1.9.0; commit "feat: old"; git -C "$repo" tag -a v1.10.0 -m x; git -C "$repo" tag nightly; git -C "$repo" tag v1.10.0-rc1; commit "fix: new"
expect "latest tag by version order" "1.10.1"
new_repo v1.2.3; commit "feat: a"; git -C "$repo" tag v1.3.0; expect "lightweight tag counts" ""
# No tag at all: the whole history counts, from 0.0.0.
new_repo -; commit "feat: first"; expect "no tag, feat" "0.1.0"
new_repo -; commit "fix: first"; expect "no tag, fix" "0.0.1"
new_repo -; expect "no tag, only chore" ""
# Defaults to the current directory.
new_repo v1.2.3; commit "fix: a"
got="$(cd "$repo" && "$here/next-version.sh")"; [ "$got" = "1.2.4" ] && echo "  ok: current directory" || { echo "FAIL cwd: $got" >&2; exit 1; }

# bump-version.sh: Cargo.toml (workspace), tauri.conf.json and Cargo.lock path packages only.
fx="$tmp/fx"; mkdir -p "$fx/crates/ceibo-shot-app"
cat > "$fx/Cargo.toml" <<'T'
[workspace]
members = ["crates/*"]

[workspace.package]
edition = "2024"
version = "0.1.0"

[workspace.dependencies]
serde = { version = "1.0.0" }
T
cat > "$fx/crates/ceibo-shot-app/tauri.conf.json" <<'T'
{
  "productName": "Ceibo Shot",
  "version": "0.1.0",
  "bundle": { "x": "1" }
}
T
cat > "$fx/Cargo.lock" <<'T'
# This file is automatically @generated by Cargo.
version = 4

[[package]]
name = "ceibo-shot-app"
version = "0.1.0"
dependencies = [
 "serde",
]

[[package]]
name = "serde"
version = "0.1.0"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "abc"

[[package]]
name = "ceibo-shot-core"
version = "0.1.0"
T
"$here/bump-version.sh" 0.2.0 "$fx" >/dev/null
"$here/check-version.sh" 0.2.0 "$fx" >/dev/null || { echo "FAIL bump: check-version" >&2; exit 1; }
[ "$(grep -c '^version = "0.2.0"$' "$fx/Cargo.lock")" = 2 ] || { echo "FAIL bump: Cargo.lock path packages" >&2; exit 1; }
grep -q -A2 'name = "serde"' "$fx/Cargo.lock" && grep -A1 'name = "serde"' "$fx/Cargo.lock" | grep -q 'version = "0.1.0"' || { echo "FAIL bump: registry package touched" >&2; exit 1; }
grep -q '^version = 4$' "$fx/Cargo.lock" || { echo "FAIL bump: lock format version touched" >&2; exit 1; }
grep -q 'serde = { version = "1.0.0" }' "$fx/Cargo.toml" || { echo "FAIL bump: dependency version touched" >&2; exit 1; }
echo "  ok: bump-version"
cp -R "$fx" "$tmp/fx2"; "$here/bump-version.sh" 0.2.0 "$tmp/fx2" >/dev/null
diff -r "$fx" "$tmp/fx2" >/dev/null && echo "  ok: bump-version idempotent" || { echo "FAIL bump: not idempotent" >&2; exit 1; }
if "$here/bump-version.sh" 1.2 "$fx" >/dev/null 2>&1; then echo "FAIL bump: accepted 1.2" >&2; exit 1; fi
echo "  ok: bump-version rejects a bad version"
# The real manifests stay consistent with the check (read-only).
"$here/check-version.sh" "$(sed -n -E 's/^version = "([^"]+)"$/\1/p' "$root/Cargo.toml" | head -n 1)" "$root" >/dev/null
echo "next-version tests passed."
