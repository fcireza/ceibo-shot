<p align="center"><img src="brand/png/banner.png" alt="Ceibo Shot, capturas de pantalla de un atajo" width="760"></p>

**Un atajo y captura.** **Ceibo Shot** (Ceibo Screenshot) vive en la barra de menú (o en la bandeja): apretás el atajo, arrastrás un área, anotás y copiás o guardás. Sin cuentas, sin nube, sin links.

[English](README.en.md)

Hermana de [Ceibo Cap](https://github.com/fcireza/ceibo-cap), el grabador de pantalla de un clic. macOS y Linux primero, Windows después (experimental). Un solo stack: Rust + Tauri 2.

> Estado: MVP en desarrollo. El plan está en [`odd/tasks/ceibo-shot-mvp.md`](odd/tasks/ceibo-shot-mvp.md) y el diseño en [`design/ceibo-shot/`](design/ceibo-shot/).

## Qué hace

- Congela la pantalla y te deja arrastrar el área que querés.
- Anota: lápiz, línea, flecha, rectángulo, texto, marcador y difuminado, con deshacer.
- Copia al portapapeles (acción por defecto) o guarda en Imágenes. `Esc` cancela.
- Vive en la barra de menú o la bandeja. Sin cuentas ni nube.

## Atajo

| Sistema | Atajo (configurable) |
|---|---|
| macOS | ⌥⌘S |
| Linux y Windows | Ctrl+Alt+S |

También podés capturar desde una terminal o cualquier lanzador con `ceibo-shot --capture`: si la app ya está abierta, le pide la captura; si no, la abre y captura.

## Instalación

Los archivos están en [Releases](https://github.com/fcireza/ceibo-shot/releases); cada release trae `SHA256SUMS`.

### macOS (Homebrew)

```sh
brew tap fcireza/ceibo-shot https://github.com/fcireza/ceibo-shot
brew trust fcireza/ceibo-shot   # Homebrew 7+ pide confiar en taps de terceros
brew install --cask ceibo-shot
```

O bajá `CeiboShot-<versión>-macos-universal.dmg` (universal: Apple Silicon e Intel) y arrastrá la app a Aplicaciones. La app está firmada ad hoc, sin notarizar: la primera vez abrila desde Ajustes del Sistema > Privacidad y seguridad > Abrir igualmente.

**Permiso de Grabación de pantalla:** para capturar, macOS pide el permiso en Ajustes del Sistema > Privacidad y seguridad > Grabación de pantalla. Activalo para Ceibo Shot y volvé a abrir la app. Al ir firmada ad hoc, macOS puede pedirlo de nuevo después de cada actualización.

### Linux

- **Homebrew (x86_64):** `brew tap fcireza/ceibo-shot https://github.com/fcireza/ceibo-shot`, `brew trust fcireza/ceibo-shot` y `brew install ceibo-shot`. Necesita `webkit2gtk-4.1`, `gtk3`, `ayatana-appindicator` y `libpipewire` del sistema.
- **Debian/Ubuntu:** `sudo apt install ./ceibo-shot-<versión>-linux-amd64.deb`
- **Fedora:** `sudo dnf install ./ceibo-shot-<versión>-linux-x86_64.rpm`
- **Arch Linux:** desde un clon del repo, `cd packaging/aur && makepkg -si` (paquete `ceibo-shot-bin`, armado desde el `tar.gz` del release); cuando esté publicado en el AUR, `yay -S ceibo-shot-bin`.
- **AppImage:** `chmod +x ceibo-shot-<versión>-linux-x86_64.AppImage && ./ceibo-shot-<versión>-linux-x86_64.AppImage`
- **tar.gz:** `ceibo-shot-<versión>-linux-x86_64.tar.gz` trae el binario, los íconos y el `.desktop`.

Los paquetes de Linux son x86_64 y necesitan glibc 2.36 o más nuevo: Debian 12+, Ubuntu 24.04+, Fedora y Arch actuales (Ubuntu 22.04 no está soportado).

X11 captura directo. **Wayland es experimental:** usa el portal xdg-desktop-portal Screenshot (necesita `xdg-desktop-portal` y el backend de tu escritorio, que puede pedir permiso una vez) y todavía no se probó en una máquina real. En Wayland:

- la app no puede registrar un atajo global (Wayland no deja que las apps capturen teclas): en GNOME instalá la extensión de abajo; en otros escritorios usá **Capture area** en el menú de la bandeja o asigná `ceibo-shot --capture` a un atajo de tu escritorio;
- la captura siempre abre en el monitor principal, porque Wayland no le dice a las apps dónde está el cursor.

### Extensión de GNOME (Ubuntu, Fedora, Arch y otras con GNOME 45 a 51)

Agrega un botón en el panel superior y el atajo global Ctrl+Alt+S, que funcionan también en Wayland, y llaman a `ceibo-shot --capture` (la app tiene que estar instalada y en el `PATH`). Bajá `ceibo-shot-gnome-extension-<versión>.zip` del release y:

```sh
gnome-extensions install --force ceibo-shot-gnome-extension-<versión>.zip
# cerrá sesión y volvé a entrar (Wayland), y después:
gnome-extensions enable ceibo-shot@fcireza.github.io
```

El atajo se cambia en las preferencias de la extensión. En X11 (GNOME 49 o anterior) la app también registra su propio atajo: dejá activo uno solo. Detalles en [`gnome-extension/README.md`](gnome-extension/README.md). En macOS y Windows no hace falta: la app ya tiene su ícono en la barra de menú o la bandeja y su atajo global.

### Windows (experimental)

Bajá uno de los dos instaladores de [Releases](https://github.com/fcireza/ceibo-shot/releases) y ejecutalo:

- `CeiboShot-<versión>-windows-x64.msi` (instalador MSI), o
- `CeiboShot-<versión>-windows-x64-setup.exe` (instalador NSIS, por usuario, sin permisos de administrador).

Verificá el archivo con `SHA256SUMS` (`Get-FileHash <archivo>` en PowerShell). Los instaladores no están firmados, así que SmartScreen puede avisar: "Más información" y "Ejecutar de todas formas". Necesita WebView2 (ya viene en Windows 10/11; si falta, el instalador lo descarga).

Atajo `Ctrl+Alt+S`; el ícono queda en la bandeja (si no lo ves, está en el menú de íconos ocultos). La captura cubre el monitor donde está el cursor, también la barra de tareas, con la escala de cada monitor. La captura en Windows todavía no se probó en una máquina real.

## Compilar desde el código

Necesitás Rust estable y, en Linux, las librerías de Tauri (`libwebkit2gtk-4.1-dev`, `libayatana-appindicator3-dev`, `librsvg2-dev`, `libxdo-dev`, `libssl-dev`, `patchelf` y las de captura).

```sh
cargo build -p ceibo-shot-app --release     # binario en target/release/ceibo-shot
cargo install tauri-cli --version "^2" --locked
cargo tauri build                           # instaladores del sistema actual
```

Cómo se publica una versión: [`docs/RELEASING.md`](docs/RELEASING.md).

## Licencia

MIT, ver [`LICENSE`](LICENSE).
