#!/bin/bash
# Decides what a Release run does (used by the `prepare` job of release.yml; tests: test-release-decision.sh).
# Usage: release-decision.sh <event> <ref_type> <ref_name> <version> <before_version> <latest_tag>
#   event           push | workflow_dispatch
#   ref_type        branch | tag
#   ref_name        the tag name (vX.Y.Z) when ref_type is tag
#   version         X.Y.Z in the manifests at the pushed commit
#   before_version  X.Y.Z in the manifests at the previous tip of the push; empty when that commit does not
#                   exist (force-push) or is all zeros (new ref), or when it is a prerelease such as 1.0.0-rc1 (anything else malformed exits 1):
#                   it counts as 0.0.0
#   latest_tag      the greatest vX.Y.Z tag, empty when there is none
# stdout (GITHUB_OUTPUT format): release=, publish=, version=, tag=. Reasons go to stderr.
#   tag push                      -> release and publish; the version is the tag's
#   manual run                    -> release, no publish (dry run)
#   push to main                  -> release and publish only when version is newer than before_version AND
#                                    than latest_tag (the merge of the release PR, merge commit or squash);
#                                    anything else is a green no-op (release=false)
# Exit 1 on malformed input. Git checks (tag on main, manifests agree) stay in the workflow.
set -euo pipefail
event="${1:?usage: release-decision.sh <event> <ref_type> <ref_name> <version> <before_version> <latest_tag>}"
ref_type="${2:?missing ref_type}"
ref_name="${3-}"
version="${4-}"
before="${5-}"
latest="${6-}"
semver='^[0-9]+\.[0-9]+\.[0-9]+$'
newer() { [ "$1" != "$2" ] && [ "$(printf '%s\n%s\n' "$1" "$2" | sort -V | tail -n 1)" = "$2" ]; }  # $2 is newer than $1
die() { echo "release-decision: $*" >&2; exit 1; }

case "$before" in *[!0]*) ;; *) before="" ;; esac   # empty or all zeros: no previous commit
if [ -n "$before" ] && ! printf '%s' "$before" | grep -Eq "$semver"; then
  # a prerelease or build suffix (1.0.0-rc1) is a real version we do not rank: unknown, not an error
  printf '%s' "$before" | grep -Eq '^[0-9]+\.[0-9]+\.[0-9]+[-+][0-9A-Za-z][0-9A-Za-z.+-]*$' || die "invalid before_version '$before'"
  echo "release-decision: previous version '$before' is not X.Y.Z; treating it as unknown." >&2
  before=""
fi
[ -z "$latest" ] || printf '%s' "$latest" | grep -Eq '^v[0-9]+\.[0-9]+\.[0-9]+$' || die "invalid latest_tag '$latest'"

release=true; publish=true
if [ "$event" = push ] && [ "$ref_type" = tag ]; then
  printf '%s' "$ref_name" | grep -Eq '^v[0-9]+\.[0-9]+\.[0-9]+$' || die "invalid tag name '$ref_name'"
  version="${ref_name#v}"
elif [ "$event" = push ] || [ "$event" = workflow_dispatch ]; then
  printf '%s' "$version" | grep -Eq "$semver" || die "invalid manifest version '$version'"
  if [ "$event" = push ]; then
    if newer "${before:-0.0.0}" "$version" && { [ -z "$latest" ] || newer "${latest#v}" "$version"; }; then
      echo "Version $version is new (before: ${before:-none}, latest tag: ${latest:-none}): releasing." >&2
    else
      echo "Version $version is not newer than ${before:-none} / ${latest:-none}: not a release push." >&2
      release=false; publish=false
    fi
  else
    publish=false # manual run: dry run
  fi
else
  die "unsupported event '$event'"
fi
echo "release=$release"
echo "publish=$publish"
echo "version=$version"
echo "tag=v$version"
