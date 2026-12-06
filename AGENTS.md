# Agent rules

## Parity: features and fixes
- Every feature **and every fix** ships at parity on every supported platform (macOS, Linux X11, Linux Wayland, Windows) in the same change. A bug found on one system is checked and fixed on the others too; a fix that only applies to one system says why in the commit message (for example, the code it touches only exists there).
- If a feature or a fix is requested for only one system, do not build it elsewhere and do not skip the others silently: record the missing platforms in the feature document under `odd/tasks/` (a Log line quoting the request verbatim) as technical debt.

## Unsafe code
- The workspace policy is `unsafe_code = "forbid"` with **no exceptions**: OS access goes through safe crates (decision L9 in `odd/tasks/ceibo-shot-mvp.md`).
- Every crate inherits the workspace lints with `[lints] workspace = true` and has no `[lints.*]` table of its own.
- `crates/ceibo-shot-core/tests/policy.rs` fails on `unsafe` or `allow(unsafe_code)` in any crate and on a relaxed lint table.
- Adding `unsafe` needs the user's explicit approval first; then follow the Ceibo Cap pattern (its own file, `// SAFETY:` on every block, a containment test).

## Platform code
- Code that only exists on one OS is gated with `cfg` (`cfg(target_os = "macos")`, `cfg(target_os = "linux")`, `cfg(windows)`), dependencies included (`[target.'cfg(...)'.dependencies]`). Ungated, it is dead code or an unused dependency and fails `-D warnings` on the other CI runners.
- Platform-independent logic (geometry, annotations, file naming) lives in `ceibo-shot-core` with unit tests; `ceibo-shot-app` owns windows, capture, clipboard and the tray.

## Checks
- Before a commit: `cargo fmt --all --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings`, `cargo test --workspace --locked`, and `node --test crates/ceibo-shot-app/ui/` when the UI changes.
- Generated technical artifacts (code, comments, commits, docs in English) follow English; user-facing README is bilingual.

## Plan
- The MVP plan, specs and decisions live in `odd/tasks/ceibo-shot-mvp.md`. Read it before working.
