#!/bin/bash
# Tests for release-decision.sh (pure function of its arguments; no git, no network).
# Usage: scripts/release/test-release-decision.sh
set -euo pipefail
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"

# expect <name> <wanted "release publish version"> <args...>
expect() {
  local name="$1" want="$2" out got
  shift 2
  out="$("$here/release-decision.sh" "$@" 2>/dev/null)" || { echo "FAIL $name: exited non-zero" >&2; exit 1; }
  got="$(printf '%s\n' "$out" | sed -n -E 's/^(release|publish|version)=(.*)$/\2/p' | paste -sd' ' -)"
  [ "$got" = "$want" ] || { echo "FAIL $name: wanted '$want', got '$got'" >&2; exit 1; }
  printf '%s\n' "$out" | grep -Fxq "tag=v${want##* }" || { echo "FAIL $name: tag line is not v${want##* }" >&2; exit 1; }
  echo "  ok: $name -> $got"
}
# expect_fail <name> <args...>: must exit non-zero
expect_fail() {
  local name="$1"; shift
  if "$here/release-decision.sh" "$@" >/dev/null 2>&1; then echo "FAIL $name: should have failed" >&2; exit 1; fi
  echo "  ok: $name -> rejected"
}
Z=0000000000000000000000000000000000000000

# args: <event> <ref_type> <ref_name> <version at the pushed commit> <version at before> <latest tag>
expect "merge of the release PR (merge commit)" "true true 0.2.0" push branch main 0.2.0 0.1.0 v0.1.0
expect "squash merge of the release PR (same inputs)" "true true 0.2.0" push branch main 0.2.0 0.1.0 v0.1.0
expect "before is two commits back (several commits pushed)" "true true 0.1.1" push branch main 0.1.1 0.1.0 v0.1.0
expect "force-push: before missing" "true true 0.2.0" push branch main 0.2.0 "" v0.1.0
expect "force-push: before all zeros (new branch)" "true true 0.2.0" push branch main 0.2.0 "$Z" v0.1.0
expect "first release: no tag yet" "true true 0.1.0" push branch main 0.1.0 0.0.0 ""
expect "first release: no tag, no before" "true true 0.1.0" push branch main 0.1.0 "" ""
expect "no change" "false false 0.1.0" push branch main 0.1.0 0.1.0 v0.1.0
expect "bumped but the tag already exists" "false false 0.2.0" push branch main 0.2.0 0.1.0 v0.2.0
expect "bumped but a newer tag exists (tag made by hand)" "false false 0.2.0" push branch main 0.2.0 0.1.0 v0.3.0
expect "older than before" "false false 0.1.0" push branch main 0.1.0 0.2.0 v0.1.0
expect "older than the latest tag, before missing" "false false 0.1.0" push branch main 0.1.0 "" v0.2.0
expect "equal to the latest tag, before missing" "false false 0.2.0" push branch main 0.2.0 "" v0.2.0
expect "version compared numerically, not as text" "true true 0.10.0" push branch main 0.10.0 0.9.0 v0.9.0
expect "previous version is a prerelease: counts as unknown, newer than the tag releases" "true true 1.0.0" push branch main 1.0.0 1.0.0-rc1 v0.9.0
expect "previous version is a prerelease: not newer than the tag" "false false 0.9.0" push branch main 0.9.0 1.0.0-rc1 v0.9.0
expect_fail "previous version is garbage" push branch main 0.2.0 abc v0.1.0
expect_fail "previous version has a bad prerelease suffix" push branch main 0.2.0 "0.1.0-" v0.1.0
expect "manual dispatch is a dry run" "true false 0.1.0" workflow_dispatch branch main 0.1.0 "" v0.1.0
expect "manual dispatch ignores the tag comparison" "true false 0.0.9" workflow_dispatch branch main 0.0.9 0.1.0 v0.1.0
expect "tag push" "true true 0.2.0" push tag v0.2.0 0.9.9 "" v0.1.0
expect "tag push ignores the manifests' comparison" "true true 0.2.0" push tag v0.2.0 0.2.0 0.2.0 v0.2.0
expect_fail "tag push with a bad tag name" push tag v1.2 0.1.0 "" ""
expect_fail "tag push with a hostile tag name" push tag 'v1.2.3;id' 0.1.0 "" ""
expect_fail "empty manifest version on a push to main" push branch main "" 0.1.0 v0.1.0
expect_fail "unknown event" pull_request branch main 0.2.0 0.1.0 v0.1.0
expect_fail "missing arguments" push
echo "release-decision: all cases passed"
