# Releasing Ceibo Shot

Part of the [documentation](en/README.md) ([development guide](en/development.md), [install guide](en/install.md)).

`main` is protected by a ruleset: changes land through pull requests with the three CI checks
(`rust (macos-15)`, `rust (ubuntu-latest)`, `rust (windows-2025)`). Nothing here pushes to `main`: the release PR, the brew PR and the release itself (a tag) go through PRs or tags.
The other CI jobs (below) are not required checks, but a red one is a reason not to merge.

## What CI checks on every PR (`.github/workflows/ci.yml`)

- `rust (macos-15)`, `rust (ubuntu-latest)`, `rust (windows-2025)` (required): UI logic tests, GNOME extension tests and schema, `cargo fmt`, `clippy -D warnings`, `cargo test`.
- `package (macos-15)`, `package (linux, rust:1-bookworm)`, `package (windows-2025)`: build the installers exactly like the Release workflow, with the same scripts (`scripts/release/build-macos.sh`, `build-linux.sh`, `build-windows.sh`, `install-tauri-cli.sh`, `linux-build-deps.sh`), so a bundling failure shows up before a tag. Linux runs in the same digest-pinned `rust:1-bookworm` container as `build-linux` (the two digests must match; `workflows-lint` checks it). The files are kept 7 days as the `ci-dist-*` artifacts. `package (asset gate)` then runs the release gate (`check-release-assets.sh`) on them, so the file names stay in step with the release.
- `gnome-extension (lint)`: ESLint with the GNOME Shell rules (`gnome-extension/eslint.config.mjs`, pinned `eslint` and `@eslint/js` in `gnome-extension/package.json` + `package-lock.json`, installed outside the checkout with `npm ci`).
- `brew-formula (ubuntu-latest)`: copies `Formula/ceibo-shot.rb` into a local tap on the runner's Homebrew and runs `brew style`, `brew audit --strict`, `brew install` (downloads the released tarball named in the formula, 3 attempts) and `brew test`.
- `workflows-lint`: `zizmor` 1.33.1 (security audit of the workflows; the wheel is installed with `--require-hashes`), that every workflow uses the same `rust:1-bookworm` digest, `bash -n` of the release scripts and their tests (`scripts/release/test-should-rerun-failed.sh`, `test-next-version.sh`, `test-release-notes.sh`, `test-release-decision.sh`, `update-brew.sh self-test`).
- `secrets-scan`: `gitleaks` 8.30.1 over the full history (the binary is checked against a pinned SHA-256).
- `.github/workflows/rerun-failed-runner-jobs.yml`: after a failed **CI** or **Release** run, reruns the failed jobs only when every failed or cancelled job never got a runner (GitHub cancels a job that waits about 15 minutes for one), at most 3 attempts in total. Real failures are never rerun. In **Release** runs and in the CI runs of the release/brew bot branches (`release/next`, `brew/*`: the `pull_request` run or the `workflow_dispatch` the automation starts) a job cancelled without a single started step also counts, even if a runner name was recorded. The decision is `scripts/release/should-rerun-failed.sh`, tested by `scripts/release/test-should-rerun-failed.sh`; the workflow runs the copy on `main`.
- Bumping a pin: the container digest lives in `ci.yml` and `release.yml` (change both); the Tauri CLI version in `scripts/release/install-tauri-cli.sh`; zizmor and gitleaks versions and hashes in `ci.yml`. After the Formula changes (a release), `brew-formula` re-checks it.

## The flow: merge, release PR, merge, release, brew PR

```
PR merged to main ──► Release PR (release-pr.yml) ──► you merge it ──► Release (release.yml) ──► Update brew PR
 (Conventional Commits)   chore(release): vX.Y.Z        tag + GitHub Release      chore(brew): ceibo-shot X.Y.Z
```

1. **Every push to main** runs **Release PR** (`.github/workflows/release-pr.yml`). It reads the commit
   subjects and bodies since the latest `vX.Y.Z` tag (`scripts/release/next-version.sh`):
   - `feat` → minor; `fix`, `perf`, `revert` (and git's `Revert "..."`) → patch;
   - `!` after the type (`feat!:`) or a `BREAKING CHANGE:` footer → major from 1.0.0, minor while below 1.0;
   - only `docs`, `ci`, `chore`, `test`, `style`, `refactor`, `build` (or subjects that are not Conventional Commits) → **no release PR**; those commits ride along with the next release;
   - `chore(release): ...` commits and merge commits are ignored.

   When there is a next version it creates or updates the branch `release/next` and **one** PR titled
   `chore(release): vX.Y.Z`: the commit bumps `version` in `Cargo.toml` (`[workspace.package]`),
   `crates/ceibo-shot-app/tauri.conf.json` and the workspace packages of `Cargo.lock`
   (`scripts/release/bump-version.sh`, offline), and the PR body is the release note in Spanish
   (`scripts/release/release-notes.sh`): *Novedades* (feat), *Arreglos* (fix, perf, revert), *Otros cambios*
   (`refactor` and subjects that are not Conventional Commits), each line with the subject and the short SHA, and the compare link
   (`previous tag...vX.Y.Z`). Every new push to main recomputes the version, the branch and the body (the
   branch is rebuilt from the newest main). The note leaves out what a user does not care about: `docs`, `ci`,
   `test`, `style`, `chore` and `build` commits and anything scoped `odd` or `design` (the automatic `chore(release)` commits are skipped; `feat(release)` and `fix(release)` are shown) (a breaking change
   is always kept), unless nothing else remains, so the note is never empty. `@name`, `#N` and `GH-N` in subjects are
   backslash-escaped, so the note pings and links nothing. If the manifests are already newer than the latest tag (the
   release PR was merged and the release is running) it does nothing.
2. **You land the release PR** (see *What you click* below).
3. The merge is a push to main that raises the Cargo version above the latest tag, so **Release**
   (`.github/workflows/release.yml`) builds every platform, runs the asset gate, creates the tag `vX.Y.Z` at the
   merge commit and publishes the GitHub Release with the notes (regenerated for the commits since the previous
   tag, plus a short Spanish footer) and the assets below. Any other push to main makes Release end green
   without building.
4. When Release succeeds, **Update brew** opens `chore(brew): ceibo-shot <v>` (next section) and you land it too.

### What you click (per release)

`main` requires the three `rust (...)` checks and an approval, and PRs created with the workflow token do not
start `pull_request` workflows (nor can the bot's own approval count), so by hand:

1. Settings → Actions → General → *Allow GitHub Actions to create and approve pull requests* (once).
2. Pull requests → **chore(release): vX.Y.Z** (branch `release/next`). Read the note in the body: it is the release note.
3. CI already runs on the branch (the workflow starts `ci.yml` with `workflow_dispatch`, and those checks report on the PR's commit). If the PR shows *approval required* / waiting checks, open the **Checks** tab or Actions and click **Approve and run** for the `pull_request` run.
4. **Approve** the PR (the `protect-main` ruleset requires an approval for unattributed bot commits), wait for the three `rust (...)` checks, then **Merge** (merge commit or squash; the title stays `chore(release): vX.Y.Z`).
5. Watch Actions → **Release** (about 30-60 min). It publishes by itself. If a build job never got a runner, `rerun-failed-runner-jobs.yml` reruns it; otherwise use *Re-run failed jobs*. If the run fails, **Release failure** opens (or updates) the issue **Release vX.Y.Z failed** with the run link and the retry steps; it closes itself once the release is published.
6. Pull requests → **chore(brew): ceibo-shot X.Y.Z**: same as steps 3-4 (approve the CI run, approve, merge).
7. Only for Arch users: publish the AUR package by hand (below).

If you push a commit to main while the release PR is open, nothing to click: the PR updates itself (and its CI
restarts, so repeat steps 3-4 on the new commit).

### Release assets

Exactly these files, no AppImage, no `.msi` and no per-file `.sha256`:

| Platform | Files |
|---|---|
| Linux x86_64 | `ceibo-shot-<v>-linux-x86_64.tar.gz`, `ceibo-shot-<v>-linux-x86_64.deb`, `ceibo-shot-<v>-linux-x86_64.rpm` |
| macOS (universal arm64 + x86_64) | `ceibo-shot-<v>-macos-universal.zip` (the `.app`), `ceibo-shot-<v>-macos-universal.dmg` |
| Windows x64 | `ceibo-shot-<v>-windows-x86_64.zip` (portable `.exe`), `ceibo-shot-<v>-windows-x86_64-setup.exe` (NSIS) |
| GNOME Shell (Linux) | `ceibo-shot-gnome-extension-<v>.zip` |
| All | `SHA256SUMS` |

The Release job attaches exactly this list (an explicit list in `release.yml`, so a stray file in `dist/` is never
published) after the asset gate (`scripts/release/check-release-assets.sh`) passes.

### Cut a release by hand

Needed when the automation is unavailable, or to re-release after a failed Release run (a failed run is not
retried by the next push: the manifests stay newer than the tag, so Release PR does nothing until the tag exists).
The issue **Release vX.Y.Z failed** (below) lists these steps with the exact commit.

1. Make sure `main` has the version bump: land the `chore(release): vX.Y.Z` PR, or bump by hand:
   `./scripts/release/bump-version.sh X.Y.Z` (Cargo.toml, tauri.conf.json, Cargo.lock), check with
   `./scripts/release/check-version.sh X.Y.Z`, and merge it through a PR.
2. (Optional dry run) Actions → **Release** → *Run workflow* on `main`: builds every platform, runs the asset gate and keeps the files as the `release-dry-run` artifact. No tag, no release.
3. Tag the merge commit on `main` and push the tag (not a push to `main`, so the ruleset does not block it):
   ```sh
   git checkout main && git pull
   git tag -a vX.Y.Z -m "Ceibo Shot X.Y.Z"
   git push origin vX.Y.Z
   ```
   The tag push runs Release the same way: builds, gate, and `gh release create --verify-tag` with the notes since the previous tag.
   If the release was created half way, delete it in the GitHub UI first (`gh release create` fails when it exists).

Preview the next version and note locally (read-only):

```sh
./scripts/release/next-version.sh                    # prints X.Y.Z, or nothing when no release is due
./scripts/release/release-notes.sh "$(./scripts/release/next-version.sh)"
./scripts/release/test-next-version.sh && ./scripts/release/test-release-notes.sh   # offline tests of the logic
```

## What the Release workflow does (`.github/workflows/release.yml`)

- `prepare`: reads the manifests' version at the pushed commit and at the previous tip (empty after a force-push or for a new ref) and the latest tag, and calls `scripts/release/release-decision.sh` (tested offline by `test-release-decision.sh`): on a push to `main` it releases only when the Cargo version is newer than both the previous commit's and the latest `vX.Y.Z` tag (merge commit or squash of the release PR alike); on a tag push the version is the tag's (the workflow also requires the tag commit to be on `main`); a manual run is a dry run. It fails unless Cargo and `tauri.conf.json` have the same version (`scripts/release/check-version.sh`).
- `build-macos` (macos-15): installs the Tauri CLI in CI (`scripts/release/install-tauri-cli.sh`: `cargo install tauri-cli --version "=2.13.0" --locked`), builds a universal (arm64 + x86_64) app, adds `NSScreenCaptureUsageDescription` to its `Info.plist`, signs it ad hoc and packs the `.zip` and `.dmg` (`scripts/release/build-macos.sh`, which runs `macos-dmg.sh`). Not notarized.
- `build-linux` (container `rust:1-bookworm`, glibc 2.36; Ubuntu 22.04 cannot build it: libspa needs a newer PipeWire than its 0.3.48): `.deb`, `.rpm` (Fedora; runtime deps `webkit2gtk4.1`, `gtk3`, `xdg-desktop-portal` recommended, from `bundle.linux.rpm` in `tauri.conf.json`) and a `.tar.gz` with the binary, icons and `.desktop` (`scripts/release/build-linux.sh`, which runs `linux-tarball.sh`; libraries from `linux-build-deps.sh`). It also packs the GNOME Shell extension with `gnome-extension/pack.sh` (needs `zip` and `libglib2.0-bin`, installed in that job; `pack-gnome-extension.sh`) as `ceibo-shot-gnome-extension-<v>.zip`.
- `build-windows` (windows-2025, experimental): the portable `.zip` and the NSIS `-setup.exe` (retried up to 3 times because the bundler downloads NSIS, `scripts/release/build-windows.sh`; per-user NSIS install, WebView2 bootstrapper from `tauri.conf.json`). Not code-signed: SmartScreen warns.
- `publish`: writes `SHA256SUMS`, checks that every expected asset exists and the sums verify (`scripts/release/check-release-assets.sh`), and, on a push, writes the notes (`release-notes.sh`) and creates the tag and the published GitHub Release with `gh release create` (`--target <pushed sha>`; `--verify-tag` when the tag was pushed by hand).
- Concurrency is one group per commit, so a later push to main cannot replace the pending run of a release commit.

## When a Release run fails (`.github/workflows/release-failure.yml`)

A failed Release run of a push (the release PR merge or a pushed tag; manual dry runs are not reported) opens **one**
issue titled `Release vX.Y.Z failed` (the version is read from `Cargo.toml` at the run's commit through the API),
or comments on it when it is already open. The issue links the run and gives the retry steps: `gh run rerun <id> --failed`,
or tag the commit by hand and push the tag (*Cut a release by hand*). It is labelled `release-failed` when that label exists
(create it once if you want it). When a later Release run of that version succeeds **and** the GitHub Release `vX.Y.Z`
exists, the issue is closed (a green run that released nothing never closes it). The workflow runs the copy on `main`,
checks out nothing, has `issues: write` only in its two jobs and takes no untrusted input in its scripts.

## How the Homebrew and AUR PR lands

When a **Release** run succeeds (a Release run that did not publish is a no-op for it), **Update brew** (`.github/workflows/update-brew.yml`) runs
`scripts/release/update-brew.sh run`: it reads the latest published release and its `SHA256SUMS`, updates
`Casks/ceibo-shot.rb` (version + sha256), `Formula/ceibo-shot.rb` (url + sha256) and `packaging/aur/PKGBUILD` + `.SRCINFO` (`pkgver`, source url, sha256 of the `linux-x86_64.tar.gz`; `pkgrel` stays 1) only if they are behind, and
opens a PR `brew/ceibo-shot-<v>` titled `chore(brew): ceibo-shot <v>`. It never moves a file backwards and skips a
file whose asset is missing from `SHA256SUMS` with a warning.

- Setting needed once: Settings → Actions → General → *Allow GitHub Actions to create and approve pull requests*.
- The PR is opened by `github-actions`, so landing it needs a maintainer (seen on v0.1.0, PR #5): approve its `pull_request` CI run (Actions shows it as *approval required*), approve the PR (the `protect-main` ruleset requires approval for unattributed bot commits), then merge once the three `rust (...)` checks pass. The script also starts CI on the brew branch with `workflow_dispatch`; those checks pass on the commit but do not count for the PR.
- The cask and formula start with placeholder `0.0.0` and zero hashes; the first release replaces them.
- Run the update by hand from Actions → **Update brew** → *Run workflow*.
- The PKGBUILD starts with placeholder `0.0.0` and a zero hash too.
- Offline test of the update logic: `./scripts/release/update-brew.sh self-test`.

Users install with:

```sh
brew tap fcireza/ceibo-shot https://github.com/fcireza/ceibo-shot
brew trust fcireza/ceibo-shot    # Homebrew 7+ refuses untrusted third-party taps
brew install --cask ceibo-shot   # macOS
brew install ceibo-shot          # Linux
```

## Publish to the AUR (manual)

The AUR needs the maintainer's account and SSH key, so this step is not automated. After the brew/AUR PR
(`chore(brew): ceibo-shot <v>`) is merged:

```sh
git clone ssh://aur@aur.archlinux.org/ceibo-shot-bin.git aur-ceibo-shot-bin   # first time: creates the empty package
cp packaging/aur/PKGBUILD packaging/aur/.SRCINFO aur-ceibo-shot-bin/
cd aur-ceibo-shot-bin
makepkg --printsrcinfo | diff - .SRCINFO   # must print nothing; otherwise: makepkg --printsrcinfo > .SRCINFO
git add PKGBUILD .SRCINFO && git commit -m "ceibo-shot-bin <v>" && git push
```

Check the package first with `makepkg -si` (or `namcap PKGBUILD`) in `packaging/aur` on Arch.

## Only verifiable on a real release

Verified on v0.1.0 (2026-12-06, with the old asset set that still had an AppImage and an `.msi`): every build job and bundle (`.dmg` universal and ad-hoc signed, `.deb`, `.rpm`, `.tar.gz`, NSIS `.exe`, GNOME extension zip), the dry run, `gh release create` with SHA256SUMS, the brew PR, and `brew install --cask ceibo-shot` on a real Mac (quarantine removed by `postflight_steps`). Not yet tried: the Screen Recording prompt with real content, the rpm on Fedora, the AUR build from the real tarball, the GNOME extension in a real GNOME Shell, and Windows on a real machine.
