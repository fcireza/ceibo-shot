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

# expect_decision <name> <wanted prefix> <attempt> <stdin>   (context: env RUN_WORKFLOW/RUN_EVENT/RUN_BRANCH, if set)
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

# Cancelled WITH a runner recorded but no step ever started (a runner that never picked the job up; seen as
# started -> completed about 15 min later). Only trusted in the brew bot PR runs and in Release runs.
nostep='{"name":"package (macos-15)","conclusion":"cancelled","runner_name":"GitHub Actions 9","runner_id":9,"started_at":"2026-12-07T10:00:00Z","completed_at":"2026-12-07T10:15:02Z","steps":[{"name":"Set up job","status":"completed","conclusion":"cancelled","started_at":null,"completed_at":null}]}'
nosteps='{"name":"package (macos-15)","conclusion":"cancelled","runner_name":null,"runner_id":null,"steps":[]}'
ran='{"name":"package (macos-15)","conclusion":"cancelled","runner_name":"GitHub Actions 9","runner_id":9,"steps":[{"name":"Set up job","status":"completed","conclusion":"success","started_at":"2026-12-07T10:00:01Z"},{"name":"Build","status":"completed","conclusion":"cancelled","started_at":"2026-12-07T10:01:00Z"}]}'
# with_ctx <workflow> <event> <branch> then the usual call
ctx() { RUN_WORKFLOW="$1" RUN_EVENT="$2" RUN_BRANCH="$3" expect_decision "${@:4}"; }
ctx CI pull_request brew/ceibo-shot-0.3.0 "no-step cancel, CI PR from a brew branch, other jobs ok" rerun 1 "{\"jobs\":[$ok,$nostep]}"
ctx CI pull_request brew/ceibo-shot-0.2.0 "no-step cancel, CI PR from a brew branch" rerun 2 "{\"jobs\":[$nostep]}"
ctx CI workflow_dispatch brew/ceibo-shot-0.3.0 "no-step cancel, CI dispatched on a brew branch" rerun 1 "{\"jobs\":[$nostep]}"
ctx Release push main "no-step cancel, Release run" rerun 1 "{\"jobs\":[$ok,$nostep,$starved]}"
ctx Release push v0.2.0 "no-step cancel, Release run of a tag" rerun 1 "{\"jobs\":[$nostep]}"
ctx Release workflow_dispatch main "no-step cancel, Release dry run" rerun 1 "{\"jobs\":[$nosteps]}"
ctx CI pull_request brew/ceibo-shot-0.3.0 "cancelled that ran steps stays real" "skip: real failure in package (macos-15)" 1 "{\"jobs\":[$ran]}"
ctx CI pull_request brew/ceibo-shot-0.3.0 "no-step cancel + real failure" "skip: real failure in rust (windows-2025)" 1 "{\"jobs\":[$nostep,$failed]}"
ctx CI pull_request brew/ceibo-shot-0.3.0 "attempt cap still applies" "skip: attempt 3" 3 "{\"jobs\":[$nostep]}"
ctx CI pull_request feat/something "no-step cancel, CI PR of an ordinary branch" "skip: real failure" 1 "{\"jobs\":[$nostep]}"
ctx CI pull_request brew-evil/x "lookalike branch" "skip: real failure" 1 "{\"jobs\":[$nostep]}"
ctx CI push main "no-step cancel, CI push to main" "skip: real failure" 1 "{\"jobs\":[$nostep]}"
ctx CI workflow_dispatch feat/x "no-step cancel, CI dispatched on another branch" "skip: real failure" 1 "{\"jobs\":[$nostep]}"
expect_decision "no context: no-step cancel is real" "skip: real failure" 1 "{\"jobs\":[$nostep]}"
ctx CI pull_request brew/ceibo-shot-0.3.0 "starved still reruns in context" rerun 1 "{\"jobs\":[$starved]}"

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
