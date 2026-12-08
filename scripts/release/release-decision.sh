#!/bin/bash
# Decides what a Release run does (used by the `prepare` job of release.yml; tests: test-release-decision.sh).
# Usage: release-decision.sh <event> <ref_type> <ref_name> <next_version> <latest_tag>
#   event         push | workflow_dispatch
#   ref_type      branch | tag
#   ref_name      the tag name (vX.Y.Z) when ref_type is tag
#   next_version  X.Y.Z printed by scripts/release/next-version.sh on the checked-out history; empty when
#                 no commit since the latest tag is releasable
#   latest_tag    the greatest vX.Y.Z tag, empty when there is none
# stdout (GITHUB_OUTPUT format): release=, publish=, version=, tag=. Reasons go to stderr.
#   tag push        -> release and publish; the version is the tag's
#   manual run      -> release, no publish (dry run): next_version when present, else the latest tag's
#                      patch + 1, else 0.1.0 (so a dry run always builds something to test)
#   push to main    -> release and publish only when next_version is non-empty AND newer than latest_tag
#                      (never equal or older); anything else is a green no-op (release=false, empty version/tag)
# Exit 1 on malformed input. Git checks (tag on main) stay in the workflow.
set -euo pipefail
event="${1:?usage: release-decision.sh <event> <ref_type> <ref_name> <next_version> <latest_tag>}"
ref_type="${2:?missing ref_type}"
ref_name="${3-}"
next="${4-}"
latest="${5-}"
semver='^[0-9]+\.[0-9]+\.[0-9]+$'
newer() { [ "$1" != "$2" ] && [ "$(printf '%s\n%s\n' "$1" "$2" | sort -V | tail -n 1)" = "$2" ]; }  # $2 is newer than $1
die() { echo "release-decision: $*" >&2; exit 1; }

[ -z "$next" ] || printf '%s' "$next" | grep -Eq "$semver" || die "invalid next_version '$next'"
[ -z "$latest" ] || printf '%s' "$latest" | grep -Eq '^v[0-9]+\.[0-9]+\.[0-9]+$' || die "invalid latest_tag '$latest'"

release=true; publish=true; version=""
if [ "$event" = push ] && [ "$ref_type" = tag ]; then
  printf '%s' "$ref_name" | grep -Eq '^v[0-9]+\.[0-9]+\.[0-9]+$' || die "invalid tag name '$ref_name'"
  version="${ref_name#v}"
elif [ "$event" = push ]; then
  if [ -z "$next" ]; then
    echo "Nothing releasable since ${latest:-the start}: not a release push." >&2
    release=false; publish=false
  elif [ -n "$latest" ] && ! newer "${latest#v}" "$next"; then
    echo "Next version $next is not newer than the latest tag $latest: not a release push." >&2
    release=false; publish=false
  else
    version="$next"
    echo "Version $version is new (latest tag: ${latest:-none}): releasing." >&2
  fi
elif [ "$event" = workflow_dispatch ]; then
  publish=false # manual run: dry run
  if [ -n "$next" ]; then
    version="$next"
    echo "Dry run: building the next version $version." >&2
  elif [ -n "$latest" ]; then
    IFS=. read -r major minor patch <<< "${latest#v}"
    version="$major.$minor.$((patch + 1))"
    echo "Dry run: nothing releasable, building a test version $version (latest tag $latest, patch + 1)." >&2
  else
    version="0.1.0"
    echo "Dry run: no tags and nothing releasable, building a test version $version." >&2
  fi
else
  die "unsupported event '$event'"
fi
echo "release=$release"
echo "publish=$publish"
echo "version=$version"
if [ -n "$version" ]; then echo "tag=v$version"; else echo "tag="; fi
