#!/bin/bash
# Prints the next release version (X.Y.Z, no v), or nothing when no commit since the latest vX.Y.Z tag
# is releasable. Conventional Commits:
#   feat                                        -> minor
#   fix, perf, revert (and git's `Revert "..."`) -> patch
#   "!" after the type, or a "BREAKING CHANGE:" footer, on any type -> major from 1.0.0, minor below 1.0
#   docs, ci, chore, test, style, refactor, build, unknown types, non-conventional subjects -> nothing
# Ignored: merge commits (the commits they bring count) and "chore(release): ..." commits.
# With no vX.Y.Z tag, the whole history counts from 0.0.0.
# Usage: next-version.sh [repo-dir] [rev]     (defaults: current directory, HEAD)
set -euo pipefail
repo="${1:-.}"
rev="${2:-HEAD}"
g() { git -C "$repo" "$@"; }

latest="$(g tag --merged "$rev" --list 'v*' | grep -E '^v[0-9]+\.[0-9]+\.[0-9]+$' | sort -V | tail -n 1 || true)"
range="$rev"
[ -z "$latest" ] || range="$latest..$rev"
base="${latest#v}"; base="${base:-0.0.0}"

level=0   # 0 nothing, 1 patch, 2 minor, 3 breaking
re='^([A-Za-z]+)(\([^)]*\))?(!)?: '
while IFS= read -r sha; do
  [ -n "$sha" ] || continue
  subject="$(g log -1 --format=%s "$sha")"
  case "$subject" in "chore(release): "*) continue ;; esac
  l=0
  if [[ "$subject" =~ $re ]]; then
    type="$(printf '%s' "${BASH_REMATCH[1]}" | tr 'A-Z' 'a-z')"
    case "$type" in
      feat) l=2 ;;
      fix|perf|revert) l=1 ;;
    esac
    [ -z "${BASH_REMATCH[3]}" ] || l=3
  elif [[ "$subject" == 'Revert "'* ]]; then
    l=1
  fi
  if g log -1 --format=%b "$sha" | grep -Eq '^BREAKING[ -]CHANGE: '; then l=3; fi
  [ "$l" -le "$level" ] || level="$l"
done < <(g log --no-merges --format=%H "$range")

[ "$level" -gt 0 ] || exit 0
IFS=. read -r major minor patch <<< "$base"
if [ "$level" = 3 ] && [ "$major" -ge 1 ]; then
  echo "$((major + 1)).0.0"
elif [ "$level" -ge 2 ]; then
  echo "$major.$((minor + 1)).0"
else
  echo "$major.$minor.$((patch + 1))"
fi
