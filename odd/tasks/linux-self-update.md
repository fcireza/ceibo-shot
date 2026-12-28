# Linux: update from Settings

Settings > Actualizaciones in Linux only shows a command that assumes the package is already downloaded. The `.deb` and `.rpm` installs get the same flow as macOS and Windows. Branch: `feat/linux-self-update`. Continues `odd/tasks/updates.md`.

## Specs

- S1 (install): "Botón Instalar": "Ajustes busca la versión nueva, la baja, verifica la firma y la instala. Ubuntu te pide tu contraseña en una ventana. Igual que en Mac y Windows, sin terminal." For the `.deb` and `.rpm` installs, with the existing states and buttons (Buscar actualizaciones, Instalar y reiniciar, Reiniciar ahora, Error with Reintentar).
  - Nothing is installed unless the signature verifies against the public key in the app. The file that is verified is the file that is installed.
  - The system's own dialog (polkit) asks for the password; the app never asks for it, sees it or passes it on. Without that dialog, or when the person cancels it, the installed version stays intact and the pane says what happened and how to update by hand.
- S2 (check): "Sí, al iniciar": "Consulta GitHub una vez por arranque y te muestra un aviso en Ajustes y en la bandeja. Se puede apagar." Same setting and rules as macOS and Windows, on Linux too. The docs that say that Linux never checks by itself change.
- S3 (the other Linux installs): Homebrew, AUR and `.tar.gz` do not install by themselves: they check and show how to update. The commands shown must work as pasted: real version, and a download step when the file is needed. An AUR copy also lives in /usr/bin and must not be taken for a `.deb` or `.rpm`.
- S4 (pipeline): the release signs the `.deb` and the `.rpm` and `latest.json` carries them, without changing what it already publishes for macOS and Windows; without the signing key everything still builds and publishes as before.
- S5 (parity): macOS and Windows keep their behavior.
- S6 (0.6.1, the password dialog): "Después saco una 0.6.1 con el texto de la ventana arreglado, y la instalás desde Ajustes: es la prueba real del botón." The system's dialog says in plain words, in Spanish, that Ceibo Shot wants to install an update, instead of the raw script. Every guarantee of S1 stays: the password is asked every time, only the verified bytes are installed, and what runs as root is not writable by the user.
- S7 (0.6.1, small defects seen in the validation, L7): the install also waits for the lock of apt's download folder; Settings does not say "Ceibo Shot está al día" before any check; a failed check is not titled as a failed update, and its text is in Spanish.

## Tasks

- [x] T1 (S4) Pipeline: signed Linux packages in `latest.json` (route: worker, own commit, native review: delivery; commit: df624fe)
- [x] T2 (S1, S2, S3, S5) App: check and install on Linux, docs (route: worker, own commit, native review: installs with privileges; commits: 5e623b4, 5738657)
- [x] T3 (S1-S3) Validation: a real update of an installed `.deb` in a container, and a release dry run with signing (route: verify)
- [ ] T4 (S6, S7, S5) Dialog text and the small defects (route: worker, own commit, native review: what runs as root; commit: )

## Log

- L1: "fede@fede-ubuntu:~$ sudo apt install ./ceibo-shot-0.5.0-linux-x86_64.deb / Error: Se ha suministrado el fichero no admitido ./ceibo-shot-0.5.0-linux-x86_64.deb en la línea de órdenes"
- L2: "podemos subir un fix para mejorar la forma de actualizacion? desde la Setting?" Answers: "Botón Instalar (recomendado)" (offered against a better command and an apt repository) and "Sí, al iniciar (recomendado)".
- L3: The updater plugin's own Linux installer is not used: when `pkexec` fails (cancel included) it asks for the password itself with zenity or kdialog and runs `sudo -S`, which S1 forbids. The app pipes the verified bytes to a fixed root script run by `pkexec`.
- L4: Native review of T1+T2 required one correction (R1-001, critical): the script compared only the length, so a process of the same user could feed other bytes through the pipe while the dialog was open. Reproduced in a container (the old script installed the swapped package) and fixed with the SHA-256 of the verified bytes (5738657). Also from the review: the Linux signatures are now required in a signed release, and the package manager runs with the normal umask. Noted, not fixed: no check of the package mark in the built binaries (R3-002), an `.rpm` system without dnf fails only after the password (R3-004), a failed install shows only the last error line (R4-001).
- L5: "Todas las ramas dependabot que se abrireron, mergealas a esta antes de pasar a main": #32 serde_json 1.0.157, #35 eslint 10.17.0, #36 tauri 2.13.1, #37 serde 1.0.230, #38 xcap 0.10.2, #39 ksni 0.3.9, merged without conflicts. xcap 0.9.11 to 0.10.2 read by diff: no Linux change; the monitor list, geometry and full-screen capture are the same on macOS and Windows (the changes are HDR, video and window capture, which the app does not use).
- L6: The user authorized replacing the review of the uncorrected code ("Sí, revisar el código corregido"); the successor review-8a497a2a8ee7fef0 approved a1afcd4. From its advisories: the script now waits up to 120 s for another package manager (R4-001, reproduced: apt busy failed at once, now installs) and writes to a file, so an app that quits cannot break the installation (R4-002) and the whole output is kept (part of R4-003).
- L7: T3 on Ubuntu 24.04 (GNOME 46) with real 0.6.0 and 0.7.0 packages, the app's own install function and the real polkit dialog: accept installs; cancel, no agent, truncated or swapped bytes install nothing; a busy apt is waited for; an app that quits does not break it; the restart opens the new version; the rpm script works on Fedora. Defects, all low: the dialog shows the raw script; the wait does not cover /var/cache/apt/archives/lock (fails in 1 s); "al día" before any check when the startup setting is off; a failed check is titled as a failed update with English text. NOT seen: the whole flow from Settings against an update server (the harness guard blocked the throwaway TLS key), so the first real run is the update to 0.6.1.
- L8: PR #46 merged (7011b4c) and v0.6.0 published on 2026-12-28 with signed Linux packages; the user chose "Publicar la 0.6.0 ahora" knowing L7. The update from 0.6.0 to 0.6.1 still shows the old dialog, because the installed version opens it.
