#!/bin/bash
# Tests for release-decision.sh (pure function of its arguments; no git, no network).
# Usage: scripts/release/test-release-decision.sh
set -euo pipefail
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"

# expect <name> <wanted "release publish version"> <args...>; the tag line must be v<version> (empty when no version)
expect() {
  local name="$1" want="$2" out got tag_want=""
  shift 2
  out="$("$here/release-decision.sh" "$@" 2>/dev/null)" || { echo "FAIL $name: exited non-zero" >&2; exit 1; }
  got="$(printf '%s\n' "$out" | sed -n -E 's/^(release|publish|version)=(.*)$/\2/p' | paste -sd' ' -)"
  got="${got% }"
  [ "$got" = "$want" ] || { echo "FAIL $name: wanted '$want', got '$got'" >&2; exit 1; }
  if [ "$(printf '%s\n' "$out" | sed -n 's/^version=//p')" != "" ]; then tag_want="v$(printf '%s\n' "$out" | sed -n 's/^version=//p')"; fi
  printf '%s\n' "$out" | grep -Fxq "tag=$tag_want" || { echo "FAIL $name: tag line is not '$tag_want'" >&2; exit 1; }
  echo "  ok: $name -> $got"
}
# expect_fail <name> <args...>: must exit non-zero
expect_fail() {
  local name="$1"; shift
  if "$here/release-decision.sh" "$@" >/dev/null 2>&1; then echo "FAIL $name: should have failed" >&2; exit 1; fi
  echo "  ok: $name -> rejected"
}

# args: <event> <ref_type> <ref_name> <next_version (next-version.sh output, '' = nothing releasable)> <latest tag>
expect "releasable push" "true true 0.3.0" push branch main 0.3.0 v0.2.0
expect "nothing releasable" "false false" push branch main "" v0.2.0
expect "next equals the latest tag" "false false" push branch main 0.2.0 v0.2.0
expect "next older than the latest tag" "false false" push branch main 0.1.5 v0.2.0
expect "0.10 is newer than 0.9 (numeric order)" "true true 0.10.0" push branch main 0.10.0 v0.9.0
expect "0.9 is older than 0.10 (numeric order)" "false false" push branch main 0.9.0 v0.10.0
expect "first release: no tags yet" "true true 0.1.0" push branch main 0.1.0 ""
expect "no tags and nothing releasable" "false false" push branch main "" ""
expect "tag push" "true true 0.2.0" push tag v0.2.0 "" v0.1.0
expect "tag push ignores next_version and the latest tag" "true true 0.2.0" push tag v0.2.0 0.9.9 v0.2.0
expect_fail "tag push with a bad tag name" push tag v1.2 "" ""
expect_fail "tag push with a hostile tag name" push tag 'v1.2.3;id' "" ""
expect "dispatch uses next_version when present (dry run)" "true false 0.3.0" workflow_dispatch branch main 0.3.0 v0.2.0
expect "dispatch without next_version: latest tag patch+1" "true false 0.2.1" workflow_dispatch branch main "" v0.2.0
expect "dispatch patch+1 is numeric (0.9.9 -> 0.9.10)" "true false 0.9.10" workflow_dispatch branch main "" v0.9.9
expect "dispatch without tags: 0.1.0" "true false 0.1.0" workflow_dispatch branch main "" ""
expect_fail "invalid next_version" push branch main abc v0.1.0
expect_fail "invalid next_version with a suffix" push branch main 0.2.0-rc1 v0.1.0
expect_fail "invalid latest tag" push branch main 0.2.0 0.1.0
expect_fail "unsupported event" pull_request branch main 0.2.0 v0.1.0
expect_fail "missing arguments" push
expect_fail "no arguments"
echo "release-decision: all cases passed"
