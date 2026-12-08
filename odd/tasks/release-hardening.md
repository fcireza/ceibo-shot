# release-hardening: make the release pipeline observable and its notes useful, plus two small app debts
Follow-ups of odd/tasks/release-automation.md (L3-L4: native review R3-untested-inline-gating, R3-stuck-after-failed-release, independent verify advisories) and two app debts (odd/tasks/ci-settings-v2.md L7, L15).

## Specs
- S1: "alvo que falte qke podamos fixear?" answered with "1 Decisión de Release a un script con tests (recomendado), 2 Aviso si una Release falla (recomendado), 3 Notas de Release más limpias, 4 Reintento automático de macOS sin runner" and, for the app debts, "Hilo colgado del pedido D-Bus (Linux), Ajustes editados a mano con claves faltantes".
- S2 (item 1): the decision "does this push to main publish a release?" in release.yml `prepare` becomes a script with offline tests (manifest version vs the previous commit and the latest tag; force-push where `before` is missing or all zeros; merge-commit and squash merges of the release PR; manual and tag triggers); the workflow only calls it.
- S3 (item 2): when a Release run for a version fails, a workflow opens (or updates) one issue naming the version, linking the run and giving the exact steps to retry (re-run failed jobs, or push the tag by hand); it closes itself when the release is published.
- S4 (item 3): the release notes leave out the commits that do not matter to a user (`docs`, `ci`, `test`, `style`, `chore` without user effect and anything scoped `odd` or `design`) unless the release has nothing else, and neutralize `@user` mentions and `#N` references in subjects so they ping and link nothing.
- S5 (item 4): the automatic rerun also covers jobs cancelled for lack of a runner (macOS jobs that waited without a runner) in PR runs of the release/brew bot branches and in Release runs; at most the existing attempt limit.
- S6 (app debt): the Linux D-Bus probes (portal, GNOME extension) in crates/ceibo-shot-app/src/requirements.rs have their own timeout inside the probe thread, so a call that never answers ends its thread instead of leaking it.
- S7 (app debt): a settings file that has at least one of the newer keys (open_at_login, reveal_after_save, notify_saved, notify_copied, sound_enabled, sound_name) but not all reads each missing key as the new-install default; a file with none of them keeps the old behavior (missing = off), as today.

## Tasks
- [x] T1 (S2,S3,S4,S5) Release pipeline: gating script, failure issue, cleaner notes, rerun coverage (route: worker)
- [x] T2 (S6,S7) App debts: D-Bus probe timeout inside the thread, partial settings files (route: worker)

## Log
- L1: "alvo que falte qke podamos fixear?" — the parent listed what was fixable; the user picked items 1-4 of the release pipeline and both app debts. Branch fix/release-hardening.
- L2: T1 (da5ad46) and T2 (3762107) done by two workers. T1: release-decision.sh (22 cases), release-failure.yml, cleaner notes with escaping, rerun for runner-less jobs; native review approved with advisories (the all-zeros `before` case is not what the workflow passes; the report/close concurrency group could drop a pending run; the issue logic is inline and untested). T2: block_on_until drops a never-answering D-Bus future inside the probe thread; partial settings files complete missing keys with the new-install defaults (macOS and Linux docker clippy/tests green; the live D-Bus path is unverified).
