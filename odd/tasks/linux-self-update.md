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

## Tasks

- [ ] T1 (S4) Pipeline: signed Linux packages in `latest.json` (route: worker, own commit, native review: delivery; commit: )
- [ ] T2 (S1, S2, S3, S5) App: check and install on Linux, docs (route: worker, own commit, native review: installs with privileges; commit: )
- [ ] T3 (S1-S3) Validation: a real update of an installed `.deb` in a container, and a release dry run with signing (route: verify)

## Log

- L1: "fede@fede-ubuntu:~$ sudo apt install ./ceibo-shot-0.5.0-linux-x86_64.deb / Error: Se ha suministrado el fichero no admitido ./ceibo-shot-0.5.0-linux-x86_64.deb en la línea de órdenes"
- L2: "podemos subir un fix para mejorar la forma de actualizacion? desde la Setting?" Answers: "Botón Instalar (recomendado)" (offered against a better command and an apt repository) and "Sí, al iniciar (recomendado)".
