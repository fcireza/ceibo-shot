#!/bin/bash
# Points the Homebrew and AUR files of this tap at the newest stable release (see update-brew.yml):
#   Casks/ceibo-shot.rb    (macOS): version + sha256 of ceibo-shot-<v>-macos-universal.dmg
#   Formula/ceibo-shot.rb  (Linux): url + sha256 of ceibo-shot-<v>-linux-x86_64.tar.gz (no version line:
#                          the version is read from the url)
#   packaging/aur/PKGBUILD + .SRCINFO (Arch, ceibo-shot-bin): pkgver (pkgrel stays 1) + sha256 of the same
#                          tarball. Publishing to the AUR is manual (docs/RELEASING.md).
# A file is only updated when it is behind (never moved backwards). A file whose asset is missing from
# SHA256SUMS is skipped with a ::warning:: (the other one is still updated).
# Subcommands (all but `run` are offline):
#   validate-version <v>             exit 0 if <v> is X.Y.Z
#   is-newer <current> <candidate>   exit 0 if candidate is strictly newer
#   sha <SHA256SUMS file> <asset>    print the asset's SHA-256 (exact name match), exit 1 if absent
#   apply <v> <SHA256SUMS file> <root>
#                                    edit the files under <root>; prints "updated: <files>" or "nothing to do"
#   self-test                        dry run against a fake SHA256SUMS in a temp dir (no network, no git)
#   run                              CI: latest release via gh, apply, then branch + PR (env: REPO, GH_TOKEN and
#                                    BREW_PR_TOKEN, the maintainer's token: its PR merges itself after CI)
set -euo pipefail

cask_file="Casks/ceibo-shot.rb"
formula_file="Formula/ceibo-shot.rb"
pkgbuild_file="packaging/aur/PKGBUILD"
srcinfo_file="packaging/aur/.SRCINFO"
rel_base="https://github.com/fcireza/ceibo-shot/releases/download"

die() { echo "$*" >&2; exit 1; }

validate_version() {
  printf '%s' "$1" | grep -Eq '^[0-9]+\.[0-9]+\.[0-9]+$'
}

is_newer() {
  [ "$1" != "$2" ] && [ "$(printf '%s\n%s\n' "$1" "$2" | sort -V | tail -n 1)" = "$2" ]
}

# sha_of <sums file> <asset>: SHA256SUMS lines are "<64 hex><2 spaces><name>".
sha_of() {
  local s
  s="$(awk -v n="$2" 'substr($0, 67) == n { print substr($0, 1, 64) }' "$1" | head -n 1)"
  printf '%s' "$s" | grep -Eq '^[0-9a-f]{64}$' || return 1
  printf '%s\n' "$s"
}

# cask_version <file>: checks the contract (one `  version "X.Y.Z"`, one `  sha256 "<64 hex>"`) and prints X.Y.Z.
cask_version() {
  local f="$1" v
  [ "$(grep -c '^  version ' "$f" || true)" = 1 ] \
    && v="$(sed -n -E 's/^  version "([0-9]+[.][0-9]+[.][0-9]+)"$/\1/p' "$f")" && [ -n "$v" ] \
    || die "$f: expected one class-level version \"X.Y.Z\" line"
  [ "$(grep -c '^  sha256 ' "$f" || true)" = 1 ] && grep -Eq '^  sha256 "[0-9a-f]{64}"$' "$f" \
    || die "$f: expected one class-level sha256 line with 64 hex characters"
  echo "$v"
}

# formula_version <file>: checks the contract (no version line, one class-level url for this repo and a
# matching sha256) and prints X.Y.Z; otherwise prints what is wrong and returns 1.
formula_version() {
  local f="$1" v
  [ "$(grep -c '^ *version ' "$f" || true)" = 0 ] || { echo "unexpected version line (the version lives in the url)"; return 1; }
  [ "$(grep -c '^  url ' "$f" || true)" = 1 ] || { echo "expected exactly one class-level url line"; return 1; }
  v="$(sed -n -E 's#^  url "'"$rel_base"'/v([0-9]+\.[0-9]+\.[0-9]+)/ceibo-shot-([0-9]+\.[0-9]+\.[0-9]+)-linux-x86_64\.tar\.gz"$#\1 \2#p' "$f")"
  set -- $v
  { [ $# = 2 ] && [ "$1" = "$2" ]; } \
    || { echo "expected url \"$rel_base/vX.Y.Z/ceibo-shot-X.Y.Z-linux-x86_64.tar.gz\""; return 1; }
  [ "$(grep -c '^  sha256 ' "$f" || true)" = 1 ] && grep -Eq '^  sha256 "[0-9a-f]{64}"$' "$f" \
    || { echo "expected one class-level sha256 line with 64 hex characters"; return 1; }
  echo "$1"
}

# aur_version <PKGBUILD> <.SRCINFO>: checks the contract (one `pkgver=X.Y.Z` and one `sha256sums=('<64 hex>')` in
# the PKGBUILD; pkgver, source and sha256sums lines in .SRCINFO that agree with it) and prints X.Y.Z;
# otherwise prints what is wrong and returns 1.
aur_version() {
  local p="$1" i="$2" v
  [ "$(grep -c '^pkgver=' "$p" || true)" = 1 ] \
    && v="$(sed -n -E 's/^pkgver=([0-9]+[.][0-9]+[.][0-9]+)$/\1/p' "$p")" && [ -n "$v" ] \
    || { echo "$p: expected one pkgver=X.Y.Z line"; return 1; }
  [ "$(grep -c '^sha256sums=' "$p" || true)" = 1 ] && grep -Eq "^sha256sums=\('[0-9a-f]{64}'\)$" "$p" \
    || { echo "$p: expected one sha256sums=('<64 hex>') line"; return 1; }
  [ "$(grep -c '^	pkgver = ' "$i" || true)" = 1 ] && grep -q "^	pkgver = $v$" "$i" \
    || { echo "$i: pkgver does not match the PKGBUILD ($v)"; return 1; }
  [ "$(grep -c '^	source = ' "$i" || true)" = 1 ] && [ "$(grep -c '^	sha256sums = ' "$i" || true)" = 1 ] \
    || { echo "$i: expected one source and one sha256sums line"; return 1; }
  echo "$v"
}

edit_aur() { # <PKGBUILD> <.SRCINFO> <version> <sha>
  replace_in "$1" '
    /^pkgver=/    { print "pkgver=" v; next }
    /^sha256sums=/ { print "sha256sums=(\x27" s "\x27)"; next }
    { print }' -v v="$3" -v s="$4"
  replace_in "$2" '
    /^\tpkgver = /    { print "\tpkgver = " v; next }
    /^\tpkgrel = /    { print "\tpkgrel = 1"; next }
    /^\tsource = /    { print "\tsource = " b "/v" v "/ceibo-shot-" v "-linux-x86_64.tar.gz"; next }
    /^\tsha256sums = / { print "\tsha256sums = " s; next }
    { print }' -v b="$rel_base" -v v="$3" -v s="$4"
}

# replace_in <file> <awk program> [awk -v args...]: rewrite through a temp file next to the target.
replace_in() {
  local file="$1" prog="$2"; shift 2
  awk "$@" "$prog" "$file" > "$file.tmp" && mv "$file.tmp" "$file"
}

# The url line keeps the "#{version}" placeholder and is rewritten to the current asset name, so a cask
# that still points at a name an older release used (CeiboShot-<v>-...) moves to ceibo-shot-<v>-... exactly
# when a release that has the new name is the one it is bumped to.
edit_cask() { # <file> <version> <sha>
  replace_in "$1" '
    /^  version ".*"$/ { print "  version \"" v "\""; next }
    /^  sha256 ".*"$/  { print "  sha256 \"" s "\""; next }
    /^  url "/         { print "  url \"" b "/v#{version}/ceibo-shot-#{version}-macos-universal.dmg\""; next }
    { print }' -v v="$2" -v s="$3" -v b="$rel_base"
}

edit_formula() { # <file> <version> <sha>
  replace_in "$1" '
    /^  url "/    { print "  url \"" b "/v" v "/ceibo-shot-" v "-linux-x86_64.tar.gz\""; next }
    /^  sha256 "/ { print "  sha256 \"" s "\""; next }
    { print }' -v b="$rel_base" -v v="$2" -v s="$3"
}

# apply <version> <sums file> <root>: every lookup happens before any edit.
apply() {
  local version="$1" sums="$2" root="$3" cur cask_sha="" formula_sha="" aur_sha="" do_aur=0 updated="" skipped="" do_cask=0 do_formula=0
  validate_version "$version" || die "Unexpected version: $version"
  if [ -f "$root/$cask_file" ]; then
    cur="$(cask_version "$root/$cask_file")" || exit 1
    if ! is_newer "$cur" "$version"; then
      echo "Cask at $cur: not behind $version." >&2
    elif cask_sha="$(sha_of "$sums" "ceibo-shot-$version-macos-universal.dmg")"; then
      do_cask=1
    else
      skipped="$cask_file (ceibo-shot-$version-macos-universal.dmg missing from SHA256SUMS)"
    fi
  fi
  if [ -f "$root/$formula_file" ]; then
    if ! cur="$(formula_version "$root/$formula_file")"; then
      skipped="${skipped:+$skipped; }$formula_file ($cur)"
    elif ! is_newer "$cur" "$version"; then
      echo "Formula at $cur: not behind $version." >&2
    elif formula_sha="$(sha_of "$sums" "ceibo-shot-$version-linux-x86_64.tar.gz")"; then
      do_formula=1
    else
      skipped="${skipped:+$skipped; }$formula_file (ceibo-shot-$version-linux-x86_64.tar.gz missing from SHA256SUMS)"
    fi
  fi
  if [ -f "$root/$pkgbuild_file" ] && [ -f "$root/$srcinfo_file" ]; then
    if ! cur="$(aur_version "$root/$pkgbuild_file" "$root/$srcinfo_file")"; then
      skipped="${skipped:+$skipped; }$pkgbuild_file ($cur)"
    elif ! is_newer "$cur" "$version"; then
      echo "PKGBUILD at $cur: not behind $version." >&2
    elif aur_sha="$(sha_of "$sums" "ceibo-shot-$version-linux-x86_64.tar.gz")"; then
      do_aur=1
    else
      skipped="${skipped:+$skipped; }$pkgbuild_file (ceibo-shot-$version-linux-x86_64.tar.gz missing from SHA256SUMS)"
    fi
  fi
  [ -z "$skipped" ] || echo "::warning::skipped: $skipped"
  if [ "$do_cask" = 1 ]; then edit_cask "$root/$cask_file" "$version" "$cask_sha"; updated="$cask_file"; fi
  if [ "$do_formula" = 1 ]; then
    edit_formula "$root/$formula_file" "$version" "$formula_sha"
    updated="${updated:+$updated }$formula_file"
  fi
  if [ "$do_aur" = 1 ]; then
    edit_aur "$root/$pkgbuild_file" "$root/$srcinfo_file" "$version" "$aur_sha"
    updated="${updated:+$updated }$pkgbuild_file $srcinfo_file"
  fi
  if [ -n "$updated" ]; then echo "updated: $updated"; else echo "nothing to do"; fi
  [ -z "$skipped" ] || echo "skipped: $skipped"
}

# self_test: copies the real Casks/Formula into a temp dir and runs apply against a fake SHA256SUMS.
self_test() {
  local repo tmp fail=0 out
  repo="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
  tmp="$(mktemp -d)"
  trap 'rm -rf "$tmp"' RETURN
  mkdir -p "$tmp/Casks" "$tmp/Formula" "$tmp/packaging/aur"
  cp "$repo/$cask_file" "$tmp/Casks/"
  cp "$repo/$formula_file" "$tmp/Formula/"
  cp "$repo/$pkgbuild_file" "$repo/$srcinfo_file" "$tmp/packaging/aur/"
  local a b
  a="$(printf 'a%.0s' $(seq 1 64))"
  b="$(printf 'b%.0s' $(seq 1 64))"
  printf '%s  ceibo-shot-9.8.7-macos-universal.dmg\n%s  ceibo-shot-9.8.7-linux-x86_64.tar.gz\n' "$a" "$b" > "$tmp/SHA256SUMS"
  local sums_other="$tmp/SUMS_OTHER"
  check() { # <description> <condition exit status>
    if [ "$2" = 0 ]; then echo "ok   - $1"; else echo "FAIL - $1" >&2; fail=1; fi
  }
  validate_version 1.2.3; check "validate-version accepts 1.2.3" $?
  ! validate_version v1.2; check "validate-version rejects v1.2" $?
  is_newer 0.1.0 0.10.0; check "is-newer compares numerically" $?
  ! is_newer 0.2.0 0.1.9; check "is-newer rejects older" $?
  out="$(apply 9.8.7 "$tmp/SHA256SUMS" "$tmp")"
  [ "$out" = "updated: $cask_file $formula_file $pkgbuild_file $srcinfo_file" ]; check "apply updates cask, formula and AUR files ($out)" $?
  grep -q "^  url \"$rel_base/v#{version}/ceibo-shot-#{version}-macos-universal.dmg\"$" "$tmp/$cask_file"; check "cask url uses the new asset name once a release brings it" $?
  grep -q "^pkgver=9.8.7$" "$tmp/$pkgbuild_file"; check "PKGBUILD pkgver" $?
  grep -q "^sha256sums=('$b')$" "$tmp/$pkgbuild_file"; check "PKGBUILD sha256sums" $?
  grep -q "^	pkgver = 9.8.7$" "$tmp/$srcinfo_file"; check ".SRCINFO pkgver" $?
  grep -q "^	pkgrel = 1$" "$tmp/$srcinfo_file"; check ".SRCINFO pkgrel stays 1" $?
  grep -q "^	source = $rel_base/v9.8.7/ceibo-shot-9.8.7-linux-x86_64.tar.gz$" "$tmp/$srcinfo_file"; check ".SRCINFO source url" $?
  grep -q "^	sha256sums = $b$" "$tmp/$srcinfo_file"; check ".SRCINFO sha256sums" $?
  [ "$(grep -c '^pkgver=' "$tmp/$pkgbuild_file")" = 1 ] && [ "$(grep -c 'sha256sums' "$tmp/$srcinfo_file")" = 1 ]; check "AUR files keep one pkgver and one sha256sums" $?
  grep -q "^  version \"9.8.7\"$" "$tmp/$cask_file"; check "cask version" $?
  grep -q "^  sha256 \"$a\"$" "$tmp/$cask_file"; check "cask sha256" $?
  grep -q "^  url \"$rel_base/v9.8.7/ceibo-shot-9.8.7-linux-x86_64.tar.gz\"$" "$tmp/$formula_file"; check "formula url" $?
  grep -q "^  sha256 \"$b\"$" "$tmp/$formula_file"; check "formula sha256" $?
  out="$(apply 9.8.7 "$tmp/SHA256SUMS" "$tmp" 2>/dev/null)"
  [ "$out" = "nothing to do" ]; check "second apply is idempotent" $?
  out="$(apply 9.8.6 "$tmp/SHA256SUMS" "$tmp" 2>/dev/null)"
  [ "$out" = "nothing to do" ]; check "never moves backwards" $?
  # A PKGBUILD ahead of the release is left alone; one missing from SHA256SUMS is skipped.
  printf '%s  ceibo-shot-9.9.0-macos-universal.dmg\n' "$a" > "$sums_other"
  out="$(apply 9.9.0 "$sums_other" "$tmp" 2>/dev/null)"
  printf '%s' "$out" | grep -q "^skipped: .*$pkgbuild_file"; check "AUR files skipped when the tarball is missing from SHA256SUMS" $?
  grep -q "^pkgver=9.8.7$" "$tmp/$pkgbuild_file"; check "PKGBUILD untouched when skipped" $?
  : > "$tmp/EMPTY"
  cp "$repo/$cask_file" "$tmp/$cask_file"
  out="$(apply 9.8.7 "$tmp/EMPTY" "$tmp" 2>/dev/null)"
  printf '%s' "$out" | grep -q '^skipped: '; check "missing assets are skipped with a warning" $?
  [ "$fail" = 0 ] && echo "self-test passed" || { echo "self-test FAILED" >&2; return 1; }
}

# spent <branch>: exit 0 if the branch was already used (merged PR), 1 if it is a leftover of a failed run.
spent() {
  local prs st
  prs="$(gh pr list --head "$1" --state merged --json number --jq '.[].number')" \
    || die "Could not check whether $1 was merged (gh pr list failed): stopping."
  [ -z "$prs" ] || return 0
  st="$(gh api "repos/$REPO/compare/main...$1" --jq '.status')" \
    || die "Could not check whether $1 was merged (gh api compare failed): stopping."
  case "$st" in behind|identical) return 0 ;; *) return 1 ;; esac
}

run() {
  : "${REPO:?REPO is required}"
  local tag version sums out files skip base branch n open title body b
  # Newest published, non-prerelease. None yet (a dry run before the first release): nothing to do.
  tag="$(gh api "repos/$REPO/releases/latest" --jq '.tag_name' 2>/dev/null)" \
    || { echo "No published release yet: nothing to do."; exit 0; }
  version="${tag#v}"
  validate_version "$version" || die "Unexpected tag: $tag"
  sums="$(mktemp)"
  gh release download "$tag" --repo "$REPO" --pattern SHA256SUMS --output "$sums" --clobber
  base="brew/ceibo-shot-$version"
  title="chore(brew): ceibo-shot $version"
  # Any open PR for this version (or a follow-up -<n>) ends the job; a later run opens the follow-up.
  open="$(gh pr list --state open --limit 1000 --json headRefName --jq '.[].headRefName')" \
    || die "Could not list open PRs (gh pr list failed): stopping."
  for b in $open; do
    case "$b" in "$base"|"$base"-[0-9]*) echo "A PR for $b is already open."; exit 0 ;; esac
  done
  out="$(apply "$version" "$sums" .)"
  echo "$out"
  files="$(printf '%s\n' "$out" | sed -n 's/^updated: //p')"
  [ -n "$files" ] || exit 0
  skip="$(printf '%s\n' "$out" | sed -n 's/^skipped: //p')"
  body="Points the Homebrew and AUR files ($files) at $tag (SHA-256 from the release's SHA256SUMS).${skip:+ Skipped: $skip.}"
  use_maintainer_token
  # A spent branch (merged PR) is skipped: the follow-up uses <base>-2, -3, ... A branch with no open and
  # no merged PR is a run whose PR creation failed: open its PR.
  branch="$base"; n=1
  while git ls-remote --exit-code --heads origin "$branch" >/dev/null 2>&1; do
    if ! spent "$branch"; then
      # This run did not write that branch, so its PR never merges itself.
      open_pr "$branch" "$title" "$body" leftover
    fi
    n=$((n + 1)); branch="$base-$n"
  done
  git config user.name "$author"
  git config user.email "$author_email"
  git checkout -b "$branch"
  # shellcheck disable=SC2086 # $files is a space-separated list of fixed paths
  git commit -m "$title" -- $files
  push "$branch"
  open_pr "$branch" "$title" "$body"
}

# A PR of the workflow's bot needs a person to approve its CI run and the PR itself. With the maintainer's
# token (BREW_PR_TOKEN) the PR and its commit are theirs, so CI runs and the PR merges itself. Sets `maintainer`
# and the commit author; without a working token everything stays with the bot.
use_maintainer_token() {
  maintainer=0
  author="github-actions[bot]"
  author_email="41898282+github-actions[bot]@users.noreply.github.com"
  [ -n "${BREW_PR_TOKEN:-}" ] || return 0
  local user
  user="$(GH_TOKEN="$BREW_PR_TOKEN" gh api user --jq '"\(.id) \(.login)"')" || return 0
  maintainer=1
  author="${user#* }"
  author_email="${user%% *}+$author@users.noreply.github.com"
  export GH_TOKEN="$BREW_PR_TOKEN"
}

push() {
  if [ "$maintainer" = 0 ]; then git push origin "$1"; return; fi
  # Not the workflow token that checkout stored: a push of the maintainer's own.
  git -c http.https://github.com/.extraheader= -c credential.helper= \
    -c credential.helper='!gh auth git-credential' push "https://github.com/$REPO.git" "$1"
}

# Opens the PR and makes it merge itself once the required checks pass. The bot's PR cannot: CI is started by
# hand on its branch (a PR of the workflow token triggers none) and the run fails so that it gets noticed.
open_pr() {
  local url
  url="$(gh pr create --base main --head "$1" --title "$2" --body "$3")"
  echo "$url"
  if [ "$maintainer" = 1 ] && [ "${4:-}" = leftover ]; then
    echo "::error::$url comes from a branch of an earlier run: check it and merge it by hand."
    exit 1
  fi
  if [ "$maintainer" = 1 ]; then
    gh pr merge "$url" --auto --merge \
      || { echo "::error::$url will not merge by itself (is \"Allow auto-merge\" on in the repository settings?): merge it by hand."; exit 1; }
    return
  fi
  gh workflow run ci.yml --ref "$1"
  echo "::error::Homebrew is not updated yet: BREW_PR_TOKEN is missing or expired, so $url waits for a person. Approve its CI run and the PR, merge it, and renew the token (docs/RELEASING.md)."
  exit 1
}

cmd="${1:-}"; [ $# -eq 0 ] || shift
case "$cmd" in
  validate-version) [ $# -eq 1 ] || die "usage: update-brew.sh validate-version <v>"; validate_version "$1" ;;
  is-newer) [ $# -eq 2 ] || die "usage: update-brew.sh is-newer <current> <candidate>"; is_newer "$1" "$2" ;;
  sha) [ $# -eq 2 ] || die "usage: update-brew.sh sha <SHA256SUMS> <asset>"; sha_of "$1" "$2" || die "No SHA-256 for $2 in $1" ;;
  apply) [ $# -eq 3 ] || die "usage: update-brew.sh apply <version> <SHA256SUMS> <root>"; apply "$1" "$2" "$3" ;;
  self-test) self_test ;;
  run) run ;;
  *) die "usage: update-brew.sh validate-version|is-newer|sha|apply|self-test|run ..." ;;
esac
