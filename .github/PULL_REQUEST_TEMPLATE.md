## What and why
<!-- One or two sentences. Link the issue if there is one. -->

## How it was checked
<!-- Commands you ran and what you saw. Say what you could not run (for example other operating systems). -->

## Checklist
- [ ] The PR title is a Conventional Commit (`feat:`, `fix:`, `docs:`, `refactor:`, `test:`, `ci:` or `chore:`).
- [ ] Parity: the feature or fix covers macOS, Linux X11, Linux Wayland and Windows, or the PR says why it applies to only some.
- [ ] `cargo fmt --all --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings` and `cargo test --workspace --locked` pass (plus `node --test` when the UI or the GNOME extension changes).
- [ ] Tests and docs are updated next to the behavior (docs in both `docs/es` and `docs/en`).
- [ ] No `unsafe`; code for one OS is gated with `cfg`.
- [ ] The interface text is in Spanish; code, commits and developer docs are in English.
