#!/bin/bash
# Tests for should-rerun-failed.sh (fixture JSON shaped like the jobs API of a workflow run).
# Usage: scripts/release/test-should-rerun-failed.sh
set -euo pipefail
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT

# A job GitHub cancelled after ~15 min without a runner: empty runner name, id 0.
starved='{"name":"rust (macos-15)","conclusion":"cancelled","runner_name":"","runner_id":0}'
failed='{"name":"rust (windows-2025)","conclusion":"failure","runner_name":"GitHub Actions 12","runner_id":12}'
ok='{"name":"rust (ubuntu-latest)","conclusion":"success","runner_name":"GitHub Actions 3","runner_id":3}'

# expect_decision <name> <wanted prefix> <attempt> <stdin>
expect_decision() {
  local got
  got="$(printf '%s' "$4" | RUN_ATTEMPT="$3" "$here/should-rerun-failed.sh")" || { echo "FAIL $1: exited non-zero" >&2; exit 1; }
  case "$got" in
    "$2"*) echo "  ok: $1 -> $got" ;;
    *) echo "FAIL $1: wanted '$2', got '$got'" >&2; exit 1 ;;
  esac
}

expect_decision "runner-starved cancelled" rerun 1 "{\"jobs\":[$ok,$starved]}"
expect_decision "starved, attempt 2" rerun 2 "{\"jobs\":[$ok,$starved]}"
expect_decision "starved, null runner fields" rerun 1 '{"jobs":[{"name":"packages","conclusion":"cancelled","runner_name":null,"runner_id":null}]}'
expect_decision "starved over two pages" rerun 2 "{\"jobs\":[$ok]}{\"jobs\":[$starved]}"
expect_decision "real failure" "skip: real failure in rust (windows-2025)" 1 "{\"jobs\":[$ok,$failed]}"
expect_decision "mixed starved + real" "skip: real failure" 1 "{\"jobs\":[$starved,$failed]}"
expect_decision "cancelled with a runner" "skip: real failure" 1 '{"jobs":[{"name":"x","conclusion":"cancelled","runner_name":"r","runner_id":7}]}'
expect_decision "attempt 3 (cap)" "skip: attempt 3" 3 "{\"jobs\":[$starved]}"
expect_decision "all success" "skip: no failed" 1 "{\"jobs\":[$ok]}"
expect_decision "empty input" "skip: no jobs" 1 ""
expect_decision "bad attempt" "skip: RUN_ATTEMPT" x "{\"jobs\":[$starved]}"
expect_decision "missing attempt" "skip: RUN_ATTEMPT" "" "{\"jobs\":[$starved]}"

# Large job lists (> pipe buffer): the decision must not depend on a pipe that can die of SIGPIPE.
big_jobs() {
  jq -n --argjson last "$1" '{jobs: ([range(0;3000) | {name: "job \(.)", conclusion: "success", runner_name: "GitHub Actions \(.)", runner_id: (. + 1)}] + [$last])}'
}
big_jobs "$starved" > "$tmp/big-starved.json"
big_jobs "$failed" > "$tmp/big-failed.json"
[ "$(wc -c < "$tmp/big-starved.json")" -ge 300000 ] || { echo "FAIL: big fixture is too small" >&2; exit 1; }
expect_decision "big input, starved" rerun 1 "$(cat "$tmp/big-starved.json")"
expect_decision "big input, real failure" "skip: real failure in rust (windows-2025)" 1 "$(cat "$tmp/big-failed.json")"
echo "should-rerun-failed: all cases passed"
