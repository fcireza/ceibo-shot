#!/bin/bash
# Tests `update-brew.sh run` with a fake gh and a local bare repository: who opens the brew PR, and that it
# merges itself or the run fails. Offline. Usage: scripts/release/test-update-brew-run.sh
set -euo pipefail
repo="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT
fail() { echo "FAIL $*" >&2; exit 1; }

mkdir "$tmp/bin"
cat > "$tmp/bin/gh" <<'GH'
#!/bin/bash
# Logs "<token> <args>"; answers what update-brew.sh asks. The token "expired" is rejected.
echo "$GH_TOKEN $*" >> "$GH_LOG"
[ "$GH_TOKEN" != expired ] || { echo "HTTP 401: Bad credentials" >&2; exit 1; }
case "$1 $2" in
  "api user") echo "42 someone" ;;
  "api repos/o/r/releases/latest") echo v9.8.7 ;;
  "release download")
    while [ $# -gt 0 ]; do [ "$1" != --output ] || out="$2"; shift; done
    a="$(printf 'a%.0s' $(seq 1 64))"
    printf '%s  ceibo-shot-9.8.7-macos-universal.dmg\n%s  ceibo-shot-9.8.7-linux-x86_64.tar.gz\n' "$a" "$a" > "$out" ;;
  "pr list" | "workflow run") ;;
  "api repos/o/r/compare/main...brew/ceibo-shot-9.8.7") echo ahead ;;
  "pr create") echo "https://github.com/o/r/pull/7" ;;
  "pr merge") [ -z "${NO_AUTO_MERGE:-}" ] || { echo "Auto merge is not allowed" >&2; exit 1; } ;;
  *) echo "unexpected gh $*" >&2; exit 1 ;;
esac
GH
chmod +x "$tmp/bin/gh"

# scenario <name> <expected exit code> [VAR=value...]
scenario() {
  local name="$1" want="$2" rc=0
  shift 2
  git init -q --bare "$tmp/$name.git"
  git init -q -b main "$tmp/$name"
  mkdir -p "$tmp/$name/packaging"
  cp -R "$repo/Casks" "$repo/Formula" "$tmp/$name/"
  cp -R "$repo/packaging/aur" "$tmp/$name/packaging/"
  (
    cd "$tmp/$name"
    git -c user.name=t -c user.email=t@t add -A
    git -c user.name=t -c user.email=t@t -c commit.gpgsign=false commit -qm base
    git config commit.gpgsign false
    git remote add origin "$tmp/$name.git"
    git config "url.$tmp/$name.git.insteadOf" https://github.com/o/r.git
    [ "$name" != leftover ] || git push -q origin main:brew/ceibo-shot-9.8.7
    env PATH="$tmp/bin:$PATH" GH_LOG="$tmp/$name.log" REPO=o/r GH_TOKEN=bot "$@" \
      "$repo/scripts/release/update-brew.sh" run
  ) > "$tmp/$name.out" 2>&1 || rc=$?
  [ "$rc" = "$want" ] || { cat "$tmp/$name.out" >&2; fail "$name: exit $rc, expected $want"; }
}
author() { git -C "$tmp/$1.git" log -1 --format='%an <%ae>' brew/ceibo-shot-9.8.7; }
called() { grep -Fq -- "$2" "$tmp/$1.log" || { cat "$tmp/$1.log" >&2; fail "$1: no call: $2"; }; }
not_called() { ! grep -Fq -- "$2" "$tmp/$1.log" || fail "$1: unexpected call: $2"; }
says() { grep -Fq -- "$2" "$tmp/$1.out" || { cat "$tmp/$1.out" >&2; fail "$1: output lacks: $2"; }; }

# With the maintainer's token: their PR, their commit, merged by itself after CI (which the PR triggers).
scenario token 0 BREW_PR_TOKEN=mine
[ "$(author token)" = "someone <42+someone@users.noreply.github.com>" ] || fail "token: author $(author token)"
called token "mine pr create --base main --head brew/ceibo-shot-9.8.7"
called token "mine pr merge https://github.com/o/r/pull/7 --auto --merge"
not_called token "workflow run"

# Without it, or once it expired: the bot's PR as a fallback, and a red run that says what to do.
for name in missing expired; do
  if [ "$name" = expired ]; then scenario expired 1 BREW_PR_TOKEN=expired; else scenario missing 1 BREW_PR_TOKEN=; fi
  [ "$(author "$name")" = "github-actions[bot] <41898282+github-actions[bot]@users.noreply.github.com>" ] \
    || fail "$name: author $(author "$name")"
  called "$name" "bot pr create --base main --head brew/ceibo-shot-9.8.7"
  called "$name" "bot workflow run ci.yml --ref brew/ceibo-shot-9.8.7"
  not_called "$name" "pr merge"
  says "$name" "::error::"
  says "$name" "BREW_PR_TOKEN"
done

# The PR exists but cannot merge itself: a red run too.
scenario noauto 1 BREW_PR_TOKEN=mine NO_AUTO_MERGE=1
says noauto "::error::"

# A branch some earlier run left without a PR: this run did not write its content, so a person merges it.
scenario leftover 1 BREW_PR_TOKEN=mine
called leftover "mine pr create --base main --head brew/ceibo-shot-9.8.7"
not_called leftover "pr merge"
says leftover "::error::"
echo "update-brew run: all tests passed"
