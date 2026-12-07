# release-automation: a release for every merge to main, and no AppImage
Every merge to main that brings releasable commits leads to a published release: the version is decided from the Conventional Commits since the last tag through a release PR. The Linux AppImage is no longer built or shipped. Previous plans: odd/tasks/colors-sounds-updates.md (L17-L18), odd/tasks/ceibo-shot-mvp.md (T13, L17-L22).

## Specs
- S1: "sube un fix quitando Appimage entonces" — the AppImage is removed from the Linux build, CI packaging, the release assets, checksums and every doc; the .deb, .rpm and .tar.gz stay.
- S2: "Ademas con cada merge a main debe salir una Release, porque no esta saliendo? Soluciona eso" — answered "Automática por commits (recomendado)": on every push to main, a workflow computes the next version from the Conventional Commits since the latest vX.Y.Z tag (feat → minor, fix and other releasable types → patch; a "!" or "BREAKING CHANGE" → major once past 1.0, minor before 1.0) and opens or updates one PR "chore(release): vX.Y.Z" that bumps the version in Cargo.toml (workspace), crates' tauri.conf.json and Cargo.lock; merging that PR publishes the release (tag vX.Y.Z created by the release workflow) and the Homebrew/AUR update follows as today. Commits that are only docs/ci/chore/test/style/refactor do not open a release PR (they ride along with the next one). Why it did not release before: release.yml runs only on vX.Y.Z tags or by hand, and nothing creates a tag on merge.
- S3: "Dame el paso a paso para la clave, comando a comando" — answered in the conversation (not code).

## Tasks
- [ ] T1 (S1) Remove the AppImage (route: worker)
- [ ] T2 (S2) Release PR on merge + publish on release PR merge, with tested version logic (route: worker)

## Log
- L1: "sube un fix quitando Appimage entonces\n\nAdemas con cada merge a main debe salir una Release, porque no esta saliendo?\n\nSoluciona eso y luego:\nDame el paso a paso para la clave, comando a comando". Answer to the release strategy: "Automática por commits (recomendado)". Branch `feat/release-automation`.
