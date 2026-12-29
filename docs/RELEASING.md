# Releasing Ceibo Shot

Part of the [documentation](en/README.md) ([development guide](en/development.md), [install guide](en/install.md)).

`main` is protected by a ruleset: changes land through pull requests with the three CI checks
(`rust (macos-15)`, `rust (ubuntu-latest)`, `rust (windows-2025)`). The release is not a PR: the Release workflow computes the version, creates the tag and publishes. Only the brew PR goes through a PR.
The other CI jobs (below) are not required checks, but a red one is a reason not to merge.

## What CI checks on every PR (`.github/workflows/ci.yml`)

- `rust (macos-15)`, `rust (ubuntu-latest)`, `rust (windows-2025)` (required): UI logic tests, GNOME extension tests and schema, the extension packaging test on Linux (`test-linux-packages.sh`), `cargo fmt`, `clippy -D warnings`, `cargo test`.
- `package (macos-15)`, `package (linux, rust:1-bookworm)`, `package (windows-2025)`: build the installers exactly like the Release workflow, with the same scripts (`scripts/release/build-macos.sh`, `build-linux.sh`, `build-windows.sh`, `install-tauri-cli.sh`, `linux-build-deps.sh`), so a bundling failure shows up before a tag. Linux runs in the same digest-pinned `rust:1-bookworm` container as `build-linux` (the two digests must match; `workflows-lint` checks it). The files are kept 7 days as the `ci-dist-*` artifacts. `package (asset gate)` then runs the release gate (`check-release-assets.sh`) on them, so the file names stay in step with the release.
- `gnome-extension (lint)`: ESLint with the GNOME Shell rules (`gnome-extension/eslint.config.mjs`, pinned `eslint` and `@eslint/js` in `gnome-extension/package.json` + `package-lock.json`, installed outside the checkout with `npm ci`).
- `brew-formula (ubuntu-latest)`: copies `Formula/ceibo-shot.rb` into a local tap on the runner's Homebrew and runs `brew style`, `brew audit --strict`, `brew install` (downloads the released tarball named in the formula, 3 attempts) and `brew test`.
- `workflows-lint`: `zizmor` 1.33.1 (security audit of the workflows; the wheel is installed with `--require-hashes`), that every workflow uses the same `rust:1-bookworm` digest, `bash -n` of the release scripts and their tests (`scripts/release/test-should-rerun-failed.sh`, `test-next-version.sh`, `test-release-notes.sh`, `test-release-decision.sh`, `test-make-latest-json.sh`, `test-check-release-assets.sh`, `update-brew.sh self-test`, `test-update-brew-run.sh`).
- `secrets-scan`: `gitleaks` 8.30.1 over the full history (the binary is checked against a pinned SHA-256).
- `.github/workflows/rerun-failed-runner-jobs.yml`: after a failed **CI** or **Release** run, reruns the failed jobs only when every failed or cancelled job never got a runner (GitHub cancels a job that waits about 15 minutes for one), at most 3 attempts in total. Real failures are never rerun. In **Release** runs and in the CI runs of the brew bot branches (`brew/*`: the `pull_request` run or the `workflow_dispatch` the automation starts) a job cancelled without a single started step also counts, even if a runner name was recorded. The decision is `scripts/release/should-rerun-failed.sh`, tested by `scripts/release/test-should-rerun-failed.sh`; the workflow runs the copy on `main`.
- Bumping a pin: the container digest lives in `ci.yml` and `release.yml` (change both); the Tauri CLI version in `scripts/release/install-tauri-cli.sh`; zizmor and gitleaks versions and hashes in `ci.yml`. After the Formula changes (a release), `brew-formula` re-checks it.

## The flow: merge to main, release, brew PR

```
PR merged to main ──► Release (release.yml): version, build, tag, publish ──► Update brew PR
 (Conventional Commits)   no PR, no approval                                   chore(brew): ceibo-shot X.Y.Z
```

1. **Every push to main** runs **Release** (`.github/workflows/release.yml`). `prepare` reads the commit
   subjects and bodies since the latest `vX.Y.Z` tag (`scripts/release/next-version.sh`):
   - `feat` → minor; `fix`, `perf`, `revert` (and git's `Revert "..."`) → patch;
   - `!` after the type (`feat!:`) or a `BREAKING CHANGE:` footer → major from 1.0.0, minor while below 1.0;
   - only `docs`, `ci`, `chore`, `test`, `style`, `refactor`, `build` (or subjects that are not Conventional Commits) → **nothing to release**: the run ends green without building and those commits ride along with the next release;
   - `chore(release): ...` commits and merge commits are ignored.

   `scripts/release/release-decision.sh` turns that into the decision: release and publish iff there is a next
   version **and** it is newer than the latest tag (never equal or older, so a version is never released twice).
2. When it releases, every build job (macOS, Linux, Windows) first runs `scripts/release/bump-version.sh <version>` on its
   checkout (`Cargo.toml`, `crates/ceibo-shot-app/tauri.conf.json` and the workspace packages of `Cargo.lock`, offline)
   and `check-version.sh` to prove it took, then builds. So the shipped app (`ceibo-shot --version`, Settings), the
   `.deb`/`.rpm` and the other packages carry the new version. **The version is never committed**: the repository
   manifests keep the old number on purpose (like Ceibo Cap) and nobody has to merge a version bump.
3. After every build is green, `publish` runs the asset gate, creates the tag `vX.Y.Z` at the pushed commit and
   publishes the GitHub Release with the notes (`scripts/release/release-notes.sh`, regenerated for the commits since the
   previous tag, plus a short Spanish footer) and the assets below. The tag exists only if the whole release succeeded.
4. When Release succeeds, **Update brew** opens `chore(brew): ceibo-shot <v>` (next section), which merges itself after CI.

The release note is in Spanish: *Novedades* (feat), *Arreglos* (fix, perf, revert), *Otros cambios*
(`refactor` and subjects that are not Conventional Commits), each line with the subject and the short SHA, and the compare link
(`previous tag...vX.Y.Z`). It leaves out what a user does not care about: `docs`, `ci`, `test`, `style`, `chore` and
`build` commits and anything scoped `odd` or `design` (`chore(release)` commits are skipped; `feat(release)` and `fix(release)` are shown)
(a breaking change is always kept), unless nothing else remains, so the note is never empty. `@name`, `#N` and `GH-N`
in subjects are backslash-escaped, so the note pings and links nothing.

### Serialization

All Release runs share one concurrency group (`release-main`, no cancel): they run one at a time, and each run
recomputes the version from the latest tag when it starts. A push that arrives during a release waits, then
releases whatever is new since the tag just created (GitHub keeps one pending run, but the newest pending run
covers the commits of a replaced one). Two runs can never release the same version.

### What you do (per release)

Nothing for the release: merge your PR to main (title in Conventional Commits). To steer it:

- **Skip a release**: use `docs`, `ci`, `chore`, `test`, `style`, `refactor` or `build` types only; the push ends green with no release.
- **Force a release**: land at least one `fix` or `feat` commit (or a `!`/`BREAKING CHANGE:`).
- **Try the build without releasing**: Actions → **Release** → *Run workflow* (dry run, below).
- Watch Actions → **Release** (about 30-60 min). If a build job never got a runner, `rerun-failed-runner-jobs.yml` reruns it; otherwise use *Re-run failed jobs*. If the run fails, **Release failure** opens an issue (below).
- Nothing for Homebrew either: its PR merges itself. If **Update brew** fails, see the brew section.
- Only for Arch users: publish the AUR package by hand (below).

### Release assets

Exactly these files, no AppImage, no `.msi` and no per-file `.sha256`:

| Platform | Files |
|---|---|
| Linux x86_64 | `ceibo-shot-<v>-linux-x86_64.tar.gz`, `ceibo-shot-<v>-linux-x86_64.deb`, `ceibo-shot-<v>-linux-x86_64.rpm` |
| macOS (universal arm64 + x86_64) | `ceibo-shot-<v>-macos-universal.zip` (the `.app`), `ceibo-shot-<v>-macos-universal.dmg` |
| Windows x64 | `ceibo-shot-<v>-windows-x86_64.zip` (portable `.exe`), `ceibo-shot-<v>-windows-x86_64-setup.exe` (NSIS) |
| GNOME Shell (Linux) | `ceibo-shot-gnome-extension-<v>.zip` |
| All | `SHA256SUMS` |
| Updater (**only when the release is signed**, see below) | `ceibo-shot-<v>-macos-universal.app.tar.gz` and `.app.tar.gz.sig`, `ceibo-shot-<v>-windows-x86_64-setup.exe.sig`, `ceibo-shot-<v>-linux-x86_64.deb.sig` and `.rpm.sig`, `latest.json` |

The Release job attaches exactly this list (an explicit list in `release.yml`, so a stray file in `dist/` is never
published) after the asset gate (`scripts/release/check-release-assets.sh`) passes. The updater assets are
optional but all-or-none (the two Linux signatures included): the gate fails on a half-signed set (and on any other stray file), and `SHA256SUMS` covers them when present.

The `.deb` and `.rpm` also carry the root helper of the in-app update (`crates/ceibo-shot-installer`, installed as
`/usr/lib/ceibo-shot/install-update`) and its polkit action (`packaging/linux`), added by `build-linux.sh`, which builds the helper
with the same version, profile and architecture as the app; `check-linux-packages.sh` requires both, writable by root only.
A plain `cargo tauri build` does not add them, so such a package cannot update itself.

The helper verifies each update itself, against the `plugins.updater.pubkey` compiled into it, and reads the signed trusted
comment: it installs only `ceibo-shot-<v>-linux-<arch>.{deb,rpm}` (the name it was signed with) with `version:<v>` (from
`--app-version`) newer than its own version. Renaming the assets or signing without `--app-version` breaks in-app updates on
Linux; a build without a usable key makes a helper that refuses everything.

### The updater signing key and `latest.json`

The in-app updater (Settings → Actualizaciones: macOS app, Windows, and on Linux the `.deb` and `.rpm` installs) only installs
files signed with the **updater key**, a minisign-style key pair made with `cargo tauri signer generate` (this is not the Apple
or Windows code signing: the app stays ad-hoc signed and the installer unsigned).

- **Public key**: committed in `crates/ceibo-shot-app/tauri.conf.json` → `plugins.updater.pubkey` (the only place; the Linux root helper reads it from there at build time). While it is
  empty, the app reports updates as unavailable in that build instead of failing. The endpoint is
  `https://github.com/fcireza/ceibo-shot/releases/latest/download/latest.json`.
- **Private key**: never in the repository. Two repository secrets (Settings → Secrets and variables → Actions):
  `TAURI_SIGNING_PRIVATE_KEY` (the content of the generated key file, not its path) and `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`.
  `release.yml` passes them through `env:` to the `build-macos`, `build-linux` and `build-windows` build steps only (no other job or step sees them).
  Keep an offline backup of the key and its password: if they are lost, installed apps can never be updated again, because their
  embedded public key will not match anything you sign.
- **What the build does when the key exists**: `build-macos.sh` packs the final app (after the `Info.plist` edit and the ad-hoc
  signature) as `ceibo-shot-<v>-macos-universal.app.tar.gz` and signs it with `cargo tauri signer sign --app-version <v>`;
  `build-windows.sh` signs the NSIS installer the same way, and `build-linux.sh` the final `.deb` and `.rpm` (after the `.deb` is
  repacked and both are renamed). Each signature is a `.sig` file next to its asset. The bundler's own
  updater output (`bundle.createUpdaterArtifacts`) is not used: it archives the app before the `Info.plist` edit and the ad-hoc signature.
- **Both halves are needed**: `scripts/release/updater-signing.sh` (tested by `test-updater-signing.sh`) says to sign only when the secret is set
  AND `plugins.updater.pubkey` in `crates/ceibo-shot-app/tauri.conf.json` is not empty. With only the secret set, the build warns and signs nothing: a release
  signed without the public key in the app would publish files that no installed app can verify. So the order is: public key committed first (or
  together), secrets set, then the next release signs.
- **What happens when it is absent** (secret not set, empty, the public key empty, a fork, local builds, CI `package` jobs, dry runs without the secret):
  nothing is signed, no `.sig` and no `latest.json` exist, and the release has exactly the assets of the table above.
- **`latest.json`**: in `publish`, `scripts/release/make-latest-json.sh <version> <notes> dist <repo-url>` (tested offline by
  `test-make-latest-json.sh`) builds it from the `.sig` files: `version`, `notes` (the release notes), `pub_date` (UTC, `$PUB_DATE` or now) and
  `platforms` `darwin-aarch64` and `darwin-x86_64` (both the universal `.app.tar.gz`) `windows-x86_64` (the setup `.exe`), and `linux-x86_64-deb` and `linux-x86_64-rpm`, each with
  `url` and `signature`. There is no bare `linux-x86_64` entry. Linux installs without their own package (tarball, Homebrew, AUR)
  read the `-deb` entry only to learn the newest version. With no `.sig` it prints nothing and writes nothing; with a half-signed or malformed set it exits 1 and the release stops.
- **Rotate the key**: `cargo tauri signer generate -w <file>` (choose a password), replace both secrets, and put the new public key in
  `plugins.updater.pubkey`. Apps already installed trust only the old key, so they cannot update to a build signed with the new one:
  ship the first release with the new key as a manual download (users reinstall once); from then on updates work again. On Linux the installed helper also trusts only the old key.
- Never paste the private key or its password in an issue, a PR or a log.

### Cut a release by hand

Needed when the automation is unavailable, or to release a specific commit after a failed run. The issue
**Release of <sha> failed** (below) lists the same steps with the exact commit. No version bump has to be merged:
the workflow injects the version.

1. (Optional dry run) Actions → **Release** → *Run workflow* on `main`: builds every platform with the bumped version
   (the next version, or the latest tag's patch + 1, or 0.1.0 when there is no tag; the log says which), runs the asset gate and keeps the files as
   the `release-dry-run` artifact. No tag, no release.
2. Tag the commit on `main` and push the tag (not a push to `main`, so the ruleset does not block it):
   ```sh
   git checkout main && git pull
   git tag -a vX.Y.Z -m "Ceibo Shot X.Y.Z"
   git push origin vX.Y.Z
   ```
   The tag push runs Release the same way: it builds with X.Y.Z injected, runs the gate, and `gh release create --verify-tag` with the notes since the previous tag.
   If the release was created half way, delete it in the GitHub UI first (`gh release create` fails when it exists).

Preview the next version and note locally (read-only):

```sh
./scripts/release/next-version.sh                    # prints X.Y.Z, or nothing when no release is due
./scripts/release/release-notes.sh "$(./scripts/release/next-version.sh)"
./scripts/release/test-next-version.sh && ./scripts/release/test-release-notes.sh   # offline tests of the logic
```

## What the Release workflow does (`.github/workflows/release.yml`)

- `prepare`: full checkout, computes the next version (`next-version.sh`) and the latest tag and calls `scripts/release/release-decision.sh` (tested offline by `test-release-decision.sh`): on a push to `main` it releases only when there is a next version newer than the latest `vX.Y.Z` tag; on a tag push the version is the tag's (the workflow also requires the tag commit to be on `main`); a manual run is a dry run that always builds.
- Each build job: `bump-version.sh "$VERSION"` + `check-version.sh "$VERSION"` right after the checkout, then the build below.
- `build-macos` (macos-15): installs the Tauri CLI in CI (`scripts/release/install-tauri-cli.sh`: `cargo install tauri-cli --version "=2.13.0" --locked`), builds a universal (arm64 + x86_64) app, adds `NSScreenCaptureUsageDescription` to its `Info.plist`, signs it ad hoc and packs the `.zip` and `.dmg` (`scripts/release/build-macos.sh`, which runs `macos-dmg.sh`). Not notarized. With the updater key it also produces the signed `.app.tar.gz` (above).
- `build-linux` (container `rust:1-bookworm`, glibc 2.36; Ubuntu 22.04 cannot build it: libspa needs a newer PipeWire than its 0.3.48): `.deb`, `.rpm` (Fedora; runtime deps `webkit2gtk4.1`, `gtk3`, `xdg-desktop-portal` recommended, from `bundle.linux.rpm` in `tauri.conf.json`) and a `.tar.gz` with the binary, icons and `.desktop` (`scripts/release/build-linux.sh`, which runs `linux-tarball.sh`; libraries from `linux-build-deps.sh`; with the updater key the final `.deb` and `.rpm` also get their `.sig`). The `.deb`, `.rpm` and `.tar.gz` carry the extension laid out for a system wide install, with its compiled schema (`stage-gnome-extension.sh`; the packages get it through a `--config` overlay in `build-linux.sh`, so a plain `cargo tauri build` does not include it), and `check-linux-packages.sh` fails the build if the `.deb` or `.rpm` lacks it. It also packs the GNOME Shell extension with `gnome-extension/pack.sh` (needs `zip` and `libglib2.0-bin`, installed in that job; `pack-gnome-extension.sh`) as `ceibo-shot-gnome-extension-<v>.zip`.
- `build-windows` (windows-2025, experimental): the portable `.zip` and the NSIS `-setup.exe` (retried up to 3 times because the bundler downloads NSIS, `scripts/release/build-windows.sh`; per-user NSIS install, WebView2 bootstrapper from `tauri.conf.json`). Not code-signed: SmartScreen warns. With the updater key the installer also gets its `.sig` (above).
- `publish`: writes the release notes, builds `latest.json` when the build jobs signed (`make-latest-json.sh`), writes `SHA256SUMS`, checks that every expected asset exists and the sums verify (`scripts/release/check-release-assets.sh`), and, on a push, writes the notes (`release-notes.sh`) and creates the tag and the published GitHub Release with `gh release create` (`--target <pushed sha>`; `--verify-tag` when the tag was pushed by hand); the tag is created only here, after every build is green.
- Concurrency: one group `release-main`, runs serialized and never cancelled (see *Serialization*).

## When a Release run fails (`.github/workflows/release-failure.yml`)

A failed Release run of a push (a push to main or a pushed tag; manual dry runs are not reported) opens **one**
issue titled `Release of <short sha> failed`. The version is not in any manifest (the run computes it), so the issue is
keyed by the run's commit; every attempt of the same run shares it and comments on the open issue instead of opening another.
The issue links the run and gives the retry steps: `gh run rerun <id> --failed`; or fix forward (the next push to main
recomputes the version and covers the commit); or tag the commit by hand (*Cut a release by hand*). It is labelled `release-failed` when that label exists
(create it once if you want it). When a later Release run publishes a release **at its own commit** (the latest release's tag
points at the run's head SHA), every open issue whose commit is that one or an ancestor of it is closed (a green run that released nothing never closes anything).
The workflow runs the copy on `main`, checks out nothing, has `issues: write` only in its two jobs and takes no untrusted input in its scripts.

## How the Homebrew and AUR PR lands

When a **Release** run succeeds (a Release run that did not publish is a no-op for it), **Update brew** (`.github/workflows/update-brew.yml`) runs
`scripts/release/update-brew.sh run`: it reads the latest published release and its `SHA256SUMS`, updates
`Casks/ceibo-shot.rb` (version + sha256), `Formula/ceibo-shot.rb` (url + sha256) and `packaging/aur/PKGBUILD` + `.SRCINFO` (`pkgver`, source url, sha256 of the `linux-x86_64.tar.gz`; `pkgrel` stays 1) only if they are behind, and
opens a PR `brew/ceibo-shot-<v>` titled `chore(brew): ceibo-shot <v>`. It never moves a file backwards and skips a
file whose asset is missing from `SHA256SUMS` with a warning.

- **It lands by itself.** The PR is opened with the maintainer's token (secret `BREW_PR_TOKEN`), so CI runs on it, it needs no approval, and auto-merge lands it when the three `rust (...)` checks pass. Homebrew is up to date some 20 minutes after the release.
- **Token, once and at every expiry:** a [fine-grained personal access token](https://github.com/settings/personal-access-tokens/new) with *Only select repositories* → `ceibo-shot` and the repository permissions *Contents: Read and write* and *Pull requests: Read and write*. Store it with `gh secret set BREW_PR_TOKEN --repo fcireza/ceibo-shot` (it asks for the value; never paste it in a command, an issue or a chat).
- **Settings, once:** Settings → General → *Allow auto-merge*, and for the fallback below Settings → Actions → General → *Allow GitHub Actions to create and approve pull requests*.
- **Without the token, or once it expired,** `github-actions` opens the PR and the **Update brew** run fails, so that GitHub notifies it. That PR needs a person: approve its `pull_request` CI run (Actions shows it as *approval required*), approve the PR (the `protect-main` ruleset requires approval for unattributed bot commits) and merge it.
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
