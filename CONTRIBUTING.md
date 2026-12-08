# Contributing to Ceibo Shot

Thanks for your interest. Ceibo Shot is a small open-source project: a Lightshot-style screenshot tool for macOS, Windows and Linux (Rust + Tauri 2) with a GNOME Shell extension for Wayland.

Documentation is bilingual: [English](docs/en/README.md) · [Español](docs/es/README.md). Developer details: [Development (en)](docs/en/development.md) · [Desarrollo (es)](docs/es/development.md).

## Before you start
- Open an issue for anything bigger than a typo or a small fix, so we agree on the approach first.
- The interface is in Spanish; code, comments, commit messages and developer docs are in English. User-facing docs and the README are bilingual: change both languages together.
- Read `AGENTS.md` (project rules) and `odd/tasks/ceibo-shot-mvp.md` (plan, specs and decisions).
- The layout is `crates/ceibo-shot-core` (platform-independent logic with unit tests), `crates/ceibo-shot-app` (Tauri app: windows, capture, clipboard, tray), `gnome-extension/`, `scripts/release/` and `design/` (the design canvas: mockups, logo and design system; open the HTML files in a browser).

## Build
You need stable Rust and, on Linux, the Tauri libraries (`./scripts/release/linux-build-deps.sh` installs the set CI uses).

```sh
cargo build -p ceibo-shot-app --release   # binary in target/release/ceibo-shot
```

## Checks before a commit
CI runs the same on macOS, Linux and Windows; the three `rust (...)` checks are required to merge.

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
node --test crates/ceibo-shot-app/ui/logic.test.js crates/ceibo-shot-app/ui/annotate.test.js crates/ceibo-shot-app/ui/settings-logic.test.js crates/ceibo-shot-app/ui/colors.test.js crates/ceibo-shot-app/ui/toolbar.test.js
node --test gnome-extension/ceibo-shot@fcireza.github.io/capture.test.js   # when the extension changes
```

When you touch `scripts/release/`, also run its tests:

```sh
for f in scripts/release/*.sh gnome-extension/pack.sh; do bash -n "$f"; done
./scripts/release/test-should-rerun-failed.sh
./scripts/release/test-deb-drop-depends.sh
./scripts/release/test-next-version.sh
./scripts/release/test-release-notes.sh
./scripts/release/test-release-decision.sh
./scripts/release/update-brew.sh self-test
```

Linux code only compiles on Linux; from another system see [Linux checks on another system](docs/en/development.md#linux-checks-on-another-system).

## Rules that shape the code
- **Parity, for features and for fixes:** every change ships on macOS, Linux X11, Linux Wayland and Windows in the same pull request. A bug found on one system is checked and fixed on the others too. If a change only applies to one system, say why in the commit message and the PR.
- **No `unsafe`:** the workspace forbids it (`unsafe_code = "forbid"`), with no exceptions; OS access goes through safe crates. `crates/ceibo-shot-core/tests/policy.rs` fails otherwise. Adding `unsafe` needs the maintainer's explicit approval first.
- **Platform code** that exists on one OS is gated with `cfg` (`target_os = "macos"`, `target_os = "linux"`, `windows`), dependencies included, or CI fails with `-D warnings`.

## Pull requests
- Branch from `main`. `main` is protected: work lands through a pull request with the required CI checks passing.
- Use [Conventional Commits](https://www.conventionalcommits.org/) for commits and the PR title. Releases and release notes are computed from them (see [Releasing](docs/RELEASING.md) and `scripts/release/next-version.sh`): `feat:` bumps the minor version; `fix:`, `perf:` and `revert:` the patch; `!` after the type or a `BREAKING CHANGE:` footer is breaking (minor below 1.0); `docs:`, `ci:`, `chore:`, `test:`, `style:`, `refactor:` and `build:` do not release. Every merge to `main` with a releasable commit publishes a release by itself (no version bump in the PR: the workflow injects it).
- Keep a change focused and small enough to review in one sitting, with tests and docs next to the behavior.

## Reporting bugs
Use the issue templates. For security problems, see [SECURITY.md](SECURITY.md); do not open a public issue.
