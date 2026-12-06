# Releasing Ceibo Shot

Part of the [documentation](en/README.md) ([development guide](en/development.md), [install guide](en/install.md)).

`main` is protected by a ruleset: changes land through pull requests with the three CI checks
(`rust (macos-15)`, `rust (ubuntu-latest)`, `rust (windows-2025)`). Nothing here pushes to `main`.
The other CI jobs (below) are not required checks, but a red one is a reason not to merge.

## What CI checks on every PR (`.github/workflows/ci.yml`)

- `rust (macos-15)`, `rust (ubuntu-latest)`, `rust (windows-2025)` (required): UI logic tests, GNOME extension tests and schema, `cargo fmt`, `clippy -D warnings`, `cargo test`.
- `package (macos-15)`, `package (linux, rust:1-bookworm)`, `package (windows-2025)`: build the installers exactly like the Release workflow, with the same scripts (`scripts/release/build-macos.sh`, `build-linux.sh`, `build-windows.sh`, `install-tauri-cli.sh`, `linux-build-deps.sh`), so a bundling failure shows up before a tag. Linux runs in the same digest-pinned `rust:1-bookworm` container as `build-linux` (the two digests must match; `workflows-lint` checks it). The files are kept 7 days as the `ci-dist-*` artifacts. `package (asset gate)` then runs the release gate (`check-release-assets.sh`) on them, so the file names stay in step with the release.
- `gnome-extension (lint)`: ESLint with the GNOME Shell rules (`gnome-extension/eslint.config.mjs`, pinned `eslint` and `@eslint/js` in `gnome-extension/package.json` + `package-lock.json`, installed outside the checkout with `npm ci`).
- `brew-formula (ubuntu-latest)`: copies `Formula/ceibo-shot.rb` into a local tap on the runner's Homebrew and runs `brew style`, `brew audit --strict`, `brew install` (downloads the released tarball named in the formula, 3 attempts) and `brew test`.
- `workflows-lint`: `zizmor` 1.33.1 (security audit of the workflows; the wheel is installed with `--require-hashes`), that every workflow uses the same `rust:1-bookworm` digest, `bash -n` of the release scripts and their tests (`scripts/release/test-should-rerun-failed.sh`, `update-brew.sh self-test`).
- `secrets-scan`: `gitleaks` 8.30.1 over the full history (the binary is checked against a pinned SHA-256).
- `.github/workflows/rerun-failed-runner-jobs.yml`: after a failed **CI** or **Release** run, reruns the failed jobs only when every failed or cancelled job never got a runner (GitHub cancels a job that waits about 15 minutes for one), at most 3 attempts in total. Real failures are never rerun. The decision is `scripts/release/should-rerun-failed.sh`, tested by `scripts/release/test-should-rerun-failed.sh`; the workflow runs the copy on `main`.
- Bumping a pin: the container digest lives in `ci.yml` and `release.yml` (change both); the Tauri CLI version in `scripts/release/install-tauri-cli.sh`; zizmor and gitleaks versions and hashes in `ci.yml`. After the Formula changes (a release), `brew-formula` re-checks it.

## Cut v0.1.0 (or any X.Y.Z)

1. Bump the version in **both** places, to the same value:
   - `version = "X.Y.Z"` under `[workspace.package]` in `Cargo.toml` (then `cargo check` so `Cargo.lock` follows);
   - `"version": "X.Y.Z"` in `crates/ceibo-shot-app/tauri.conf.json`.
   `./scripts/release/check-version.sh X.Y.Z` checks both locally.
2. Open a PR to `main`, wait for the three checks, merge it.
3. (Optional dry run) Actions → **Release** → *Run workflow* on `main`: builds every platform, runs the asset gate and keeps the files as the `release-dry-run` artifact. No tag, no release.
4. Tag the merge commit on `main` and push the tag:
   ```sh
   git checkout main && git pull
   git tag -a vX.Y.Z -m "Ceibo Shot X.Y.Z"
   git push origin vX.Y.Z
   ```
   Pushing a tag is not a push to `main`, so the ruleset does not block it.

## What the Release workflow does (`.github/workflows/release.yml`)

- `prepare`: takes the version from the tag, requires the tag commit to be on `main`, and fails unless Cargo and `tauri.conf.json` have the same version (`scripts/release/check-version.sh`).
- `build-macos` (macos-15): installs the Tauri CLI in CI (`scripts/release/install-tauri-cli.sh`: `cargo install tauri-cli --version "=2.13.0" --locked`), builds a universal (arm64 + x86_64) app, adds `NSScreenCaptureUsageDescription` to its `Info.plist`, signs it ad hoc and packs `CeiboShot-<v>-macos-universal.dmg` (`scripts/release/build-macos.sh`, which runs `macos-dmg.sh`). Not notarized.
- `build-linux` (container `rust:1-bookworm`, glibc 2.36; Ubuntu 22.04 cannot build it: libspa needs a newer PipeWire than its 0.3.48): `.deb`, `.rpm` (Fedora; runtime deps `webkit2gtk4.1`, `gtk3`, `libayatana-appindicator-gtk3`, `xdg-desktop-portal` recommended, from `bundle.linux.rpm` in `tauri.conf.json`), `.AppImage` and a `.tar.gz` with the binary, icons and `.desktop` (`scripts/release/build-linux.sh`, which runs `linux-tarball.sh`; libraries from `linux-build-deps.sh`). It also packs the GNOME Shell extension with `gnome-extension/pack.sh` (needs `zip` and `libglib2.0-bin`, installed in that job; `pack-gnome-extension.sh`) as `ceibo-shot-gnome-extension-<v>.zip`.
- `build-windows` (windows-2025, experimental): `.msi` and NSIS `-setup.exe` (`cargo tauri build --bundles msi,nsis`, retried up to 3 times because the bundler downloads WiX/NSIS, `scripts/release/build-windows.sh`; per-user NSIS install, WebView2 bootstrapper from `tauri.conf.json`). Not code-signed: SmartScreen warns.
- `publish`: writes `SHA256SUMS` plus one `.sha256` per file, checks that every expected asset exists and the sums verify (`scripts/release/check-release-assets.sh`), and, on a tag push, creates the published GitHub Release.

| Platform | Files |
|---|---|
| macOS | `CeiboShot-<v>-macos-universal.dmg` |
| Linux x86_64 | `ceibo-shot-<v>-linux-amd64.deb`, `ceibo-shot-<v>-linux-x86_64.rpm`, `ceibo-shot-<v>-linux-x86_64.AppImage`, `ceibo-shot-<v>-linux-x86_64.tar.gz` |
| GNOME Shell (Linux) | `ceibo-shot-gnome-extension-<v>.zip` |
| Windows x64 | `CeiboShot-<v>-windows-x64.msi`, `CeiboShot-<v>-windows-x64-setup.exe` |
| All | `SHA256SUMS`, `<file>.sha256` |

## How the Homebrew and AUR PR lands

When a **Release** run succeeds, **Update brew** (`.github/workflows/update-brew.yml`) runs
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

Verified on v0.1.0 (2026-12-06): every build job and bundle (`.dmg` universal and ad-hoc signed, `.deb`, `.rpm`, `.AppImage`, `.tar.gz`, `.msi`, NSIS `.exe`, GNOME extension zip), the dry run, `gh release create` with SHA256SUMS, the brew PR, and `brew install --cask ceibo-shot` on a real Mac (quarantine removed by `postflight_steps`). Not yet tried: the Screen Recording prompt with real content, the rpm on Fedora, the AUR build from the real tarball, the GNOME extension in a real GNOME Shell, and Windows on a real machine.
