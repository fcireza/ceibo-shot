# ci-settings-v2: CI hardening, a richer Settings panel and Ceibo Cap style docs
Ceibo Shot v0.1.0 is released. This feature brings over the Ceibo Cap practices the user picked after the comparison: packages built on every PR, workflow and leaked-credential audits, automatic reruns, a CI check of the brew formula and a lint of the GNOME extension; in Settings, a missing permissions/requirements block plus new options; the docs and READMEs in the Ceibo Cap format; and the parity rule for fixes in AGENTS.md and CLAUDE.md. Plan of record for the MVP: `odd/tasks/ceibo-shot-mvp.md`.

## Specs
- S1: "compara con ceibo-cap. puntos de mejora en worflows, panel de ajustes" (the comparison was delivered; the user then picked the items below).
- S2: Workflows, picked "Paquetes en cada PR (mismo contenedor)": CI builds the installers of the three platforms on every PR the same way the release does (Linux in the same digest-pinned `rust:1-bookworm` container), so a bundling failure shows up before a tag.
- S3: Workflows, picked "zizmor + gitleaks + reintento": a workflow security audit (zizmor), a leaked-credential scan of the full history (gitleaks), and an automatic rerun of jobs that failed only for lack of a runner (Ceibo Cap `rerun-failed-runner-jobs.yml` + `should-rerun-failed.sh`).
- S4: Workflows, picked "brew-formula + lint de la extensión": CI checks the Homebrew formula (style, audit, install, test on Linux) and lints the GNOME extension with the GNOME Shell ESLint rules.
- S5: Settings, picked "Faltan permisos / requisitos": a block at the top of Settings, like Ceibo Cap's "Faltan permisos" (macOS: one row per missing permission with an "Abrir Ajustes" button to the right System Settings pane, Screen Recording here) and "Faltan requisitos" (Linux: one row per missing tool with how to install it, e.g. xdg-desktop-portal on Wayland, the GNOME extension for the shortcut on GNOME Wayland); it refreshes when Settings opens and when the window regains focus, and disappears when nothing is missing.
- S6: Settings, picked "Opciones nuevas": "Abrir al iniciar sesión, mostrar la carpeta al guardar, avisos, Restablecer el atajo" — open at login, show the folder after saving (Finder/Explorer with the file selected, the file manager on Linux), notice toggles, and a Reset button that returns the shortcut to its default; on macOS, Linux and Windows alike.
- S7: "aplica el.mismo gormato de doc/ y readme" — the docs and READMEs follow Ceibo Cap's format: `docs/{es,en}/` with README (index), install, usage, settings, troubleshooting, how-it-works and development, plus `docs/PLATFORMS.md` (state per system) and `docs/RELEASING.md`; README.md (Spanish) and README.en.md with the banner, language switch, badges (release, CI, license), quick install, a documentation index, how it is used, settings, state per system (with the experimental features), install per system, GNOME extension, license.
- S8: "ademas en los Claude.md y Agent.md debe figurar que los fix como funcionalidad deben estar en paridad entre los sistemas" — AGENTS.md and CLAUDE.md state that fixes, like features, ship at parity on every supported system.
- S9: Design review answers: direction "02 Tarjetas plegables" (`design/ajustes-v2/02-tarjetas-plegables.html` is the visual spec; 01 and 03 are alternatives); "Guardar en": "Ruta + Cambiar… (selector nativo)" (the system folder picker on every system); footer: "Cancelar / Guardar" (Cancelar returns to the last saved state).
- S10: Interface language: "Todo en español" — Settings, the tray menu, notices and the overlay in Spanish, like Ceibo Cap; the READMEs stay bilingual.

## Tasks
- [ ] T1 (S2,S3,S4) CI: packages on every PR, zizmor, gitleaks, rerun workflow, brew-formula job, GNOME extension ESLint (route: worker)
- [ ] T2 (S5,S6) Settings: missing permissions/requirements block and the new options, with docs/{en,es}/settings.md (route: worker)
- [ ] T5 (S9,S10) Implement design 02 and the Spanish interface (route: the T2 worker, steered)
- [ ] T3 (S7) Docs and READMEs in the Ceibo Cap format (route: worker, after T2 because both touch docs/)
- [x] T4 (S8) Parity rule for fixes in AGENTS.md and CLAUDE.md (route: inline; commit: e404450)

## Log
- L1: "compara con ceibo-cap. puntos de mejora en worflows, panel de ajustes". The parent compared both repos (an explorer could not read ../ceibo-cap: harness path policy) and recommended items.
- L2: Answers: workflows "Paquetes en cada PR (mismo contenedor), zizmor + gitleaks + reintento, brew-formula + lint de la extensión"; settings "Faltan permisos / requisitos, Opciones nuevas". Not picked: releases as drafts, a shared contract for the extension shortcut, the Experimental section. Branch `feat/ci-and-settings`.
- L3: "aplica el.mismo gormato de doc/ y readme. ademas en los Claude.md y Agent.md debe figurar que los fix como funcionalidad deben estar en paridad entre los sistemas" (S7, S8 added; T3, T4).
- L4: "abrene un design antes de mergear a main" — before merging this feature to main, open a design of the new Settings panel on the canvas for the user to review; apply their comments first.
- L5: Design for review (L4): `design/ajustes-v2/` with 01-una-pagina.html (Una página), 02-tarjetas-plegables.html (Tarjetas plegables, Ceibo Cap style) and 03-barra-lateral.html (Barra lateral); design system synced into design/system.md and design/system.html from settings.css and overlay.css. Waiting for the user to choose a direction and comment.
- L6: Answers: "02 Tarjetas plegables"; "Ruta + Cambiar… (selector nativo)"; "Cancelar / Guardar"; interface language "Todo en español". Handoff: design/ajustes-v2/02-tarjetas-plegables.html is the chosen artboard (01 and 03 are alternatives).

