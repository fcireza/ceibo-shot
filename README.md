<p align="center"><img src="brand/png/banner.png" alt="Ceibo Shot, capturas de pantalla de un atajo" width="760"></p>

Español | [English](README.en.md)

**Un atajo y captura.** **Ceibo Shot** (Ceibo Screenshot) vive en la barra de menú (o en la bandeja): apretás el atajo, arrastrás un área, anotás y copiás o guardás. Sin cuentas, sin nube, sin links.

<p align="center">
  <a href="https://github.com/fcireza/ceibo-shot/releases/latest"><img src="https://img.shields.io/github/v/release/fcireza/ceibo-shot?style=flat-square&color=EC3A22&label=release" alt="Latest release"></a>
  <a href="https://github.com/fcireza/ceibo-shot/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/fcireza/ceibo-shot/ci.yml?branch=main&style=flat-square&label=CI" alt="CI status"></a>
  <a href="LICENSE"><img src="https://img.shields.io/github/license/fcireza/ceibo-shot?style=flat-square" alt="MIT license"></a>
</p>

<p align="center">
  <img src="https://img.shields.io/badge/macOS-13%2B-1A1218?labelColor=1A1218&color=EC3A22&style=for-the-badge" alt="macOS 13+">
  <img src="https://img.shields.io/badge/Windows-experimental-1A1218?labelColor=1A1218&color=FF7A3A&style=for-the-badge" alt="Windows, experimental">
  <img src="https://img.shields.io/badge/Linux-X11%20%C2%B7%20Wayland%20%C2%B7%20GNOME-1A1218?labelColor=1A1218&color=B8161C&style=for-the-badge" alt="Linux X11, Wayland y GNOME">
  <img src="https://img.shields.io/badge/sin%20cuentas%20%C2%B7%20sin%20nube-1A1218?labelColor=1A1218&color=8E8E93&style=for-the-badge" alt="Sin cuentas, sin nube">
</p>

<p align="center">
  <img src="https://img.shields.io/badge/Rust-1A1218?labelColor=1A1218&color=DEA584&style=flat-square" alt="Rust">
  <img src="https://img.shields.io/badge/Tauri-2-1A1218?labelColor=1A1218&color=24C8DB&style=flat-square" alt="Tauri 2">
</p>

<p align="center"><img src="docs/images/capture.png" alt="Ceibo Shot en acción: el área elegida con una flecha, un rectángulo y un texto, y la barra de herramientas con Guardar y Copiar" width="760"></p>

Hermana de [Ceibo Cap](https://github.com/fcireza/ceibo-cap), el grabador de pantalla de un clic. Un solo stack en todos los sistemas: Rust + Tauri 2.

## Instalación rápida

```sh
# macOS (Apple Silicon e Intel)
brew tap fcireza/ceibo-shot https://github.com/fcireza/ceibo-shot
brew trust fcireza/ceibo-shot     # Homebrew 7 o posterior
brew install --cask ceibo-shot
```

En Linux hay una fórmula de Homebrew (x86_64), y también `.deb`, `.rpm`, `.tar.gz` y un paquete para el AUR. En Windows, un instalador `.exe` o un `.zip` portable. Todo está en [GitHub Releases](https://github.com/fcireza/ceibo-shot/releases/latest); el detalle por sistema está en [Instalar](#instalar) y en la [Instalación](docs/es/install.md). Si bajás el `.dmg` (o el `.zip`) de macOS en vez de usar Homebrew, la primera vez hay que permitir la app en Ajustes del Sistema → Privacidad y seguridad → **Abrir igualmente** ([paso a paso](docs/es/install.md#la-primera-vez-que-abrís-la-app-desde-el-dmg)).

## Documentación

- [Índice](docs/es/README.md): punto de partida de la documentación en español.
- [Instalación](docs/es/install.md): macOS, Linux, Windows y GNOME; actualizar y quitar.
- [Uso](docs/es/usage.md): capturar, seleccionar, anotar, copiar o guardar, y `ceibo-shot --capture`.
- [Ajustes](docs/es/settings.md): cada ajuste, los permisos y requisitos que faltan, y los valores por defecto.
- [Cómo funciona](docs/es/how-it-works.md): captura congelada y overlay, motores de captura por sistema, datos y privacidad.
- [Solución de problemas](docs/es/troubleshooting.md): síntomas, causas y soluciones.
- [Desarrollo](docs/es/development.md): compilar, probar, CI, marca y diseño.
- [Lanzar una versión](docs/RELEASING.md), [Estado por sistema](docs/PLATFORMS.md), [Extensión de GNOME](gnome-extension/README.md), [Paquetes de Fedora y Arch](packaging/README.md), [Diseño](design/ceibo-shot/README.md) y el [plan](odd/tasks/ceibo-shot-mvp.md).

## Cómo se usa

1. **Apretá el atajo** (⌥⌘S en macOS, Ctrl+Alt+S en Linux y Windows): la pantalla se congela.
2. **Arrastrá** el área que querés. Podés moverla y cambiarle el tamaño con las ocho manijas; una insignia muestra las medidas.
3. **Anotá** con la barra de herramientas: **Lápiz**, **Línea**, **Flecha**, **Rectángulo**, **Texto**, **Marcador** y **Pixelar**, en cinco colores y con **Deshacer**.
4. **Copiá** (**Copiar**, `Enter`, Ctrl/⌘+C: es la acción por defecto) o **Guardá** (**Guardar**, Ctrl/⌘+S). `Esc` cancela.

| Acción | macOS | Windows | Linux |
| --- | --- | --- | --- |
| Capturar | ⌥⌘S | Ctrl+Alt+S | Ctrl+Alt+S en X11; en Wayland, la extensión de GNOME o **Capturar área** en el menú de la bandeja |
| Menú del ícono | clic en el ícono de la barra | clic en el ícono de la bandeja | clic en el ícono de la bandeja, o el botón del panel (extensión de GNOME) |
| Ajustes | menú → **Ajustes…** (⌘,) | menú → **Ajustes…** (Ctrl+,) | menú → **Ajustes…** (Ctrl+,) |
| Desde una terminal | `ceibo-shot --capture` | `ceibo-shot --capture` | `ceibo-shot --capture` |

El menú del ícono es el mismo en todos los sistemas: **Capturar área** (con el atajo a la derecha), **Abrir carpeta**, **Ajustes…** y **Salir**. Más en [Uso](docs/es/usage.md).

## Ajustes

Una sola ventana, en español, con las mismas secciones en todos los sistemas, un **Guardar** explícito y un **Cancelar** que vuelve a lo último guardado:

| Sección | Qué configurás |
| --- | --- |
| **Atajo** | El atajo global de captura, con **Cambiar…** y **Restablecer**. |
| **Al capturar** | La carpeta de destino (**Guardar en**, con el selector del sistema), el formato (PNG o JPG) y si se muestra la carpeta al guardar. |
| **Notificaciones** | Captura guardada, captura copiada y un sonido del sistema opcional; los fallos se avisan siempre. |
| **General** | Apariencia (Claro, Auto, Oscuro) y abrir al iniciar sesión. |

Arriba de todo aparece **Faltan permisos** (macOS: Grabación de pantalla, con un botón **Abrir Ajustes**) o **Faltan requisitos** (Linux: `xdg-desktop-portal` en Wayland, la extensión de GNOME para el atajo) cuando algo falta. Cada ajuste, con sus valores y por defecto, en [Ajustes](docs/es/settings.md).

## Estado por sistema

| Sistema | Captura | Estado |
| --- | --- | --- |
| **macOS 13+** (Apple Silicon e Intel) | `xcap` (CoreGraphics), con el permiso de Grabación de pantalla | La más completa. Se instala con Homebrew (`brew install --cask ceibo-shot`, verificado en una Mac real con v0.1.0). |
| **Linux X11** | `xcap` (xcb) | Se probó de punta a punta en Xvfb (escala 96 y 144 dpi); sin probar en un escritorio real. |
| **Linux Wayland** | Portal `xdg-desktop-portal` Screenshot | **Experimental**: sin probar en una sesión real. Sin atajo global propio (Wayland no lo permite) y siempre en el monitor principal. |
| **Windows** | `xcap` | **Experimental**: compila y pasa los tests en CI, y los instaladores se publican; sin probar en una PC real. |
| **GNOME** | Extensión de Shell que ejecuta `ceibo-shot --capture` | Experimental: sin cargar en un GNOME Shell real. |

<p align="center"><img src="docs/images/design-macos.png" alt="Ceibo Shot en macOS: barra de menú con el ícono de color, menú con «Dar permiso de pantalla…» y Ajustes con «Faltan permisos»" width="860"><br><sub>macOS: el menú de la barra (con «Dar permiso de pantalla…» mientras falta el permiso de Grabación de pantalla) y Ajustes con el aviso «Faltan permisos».</sub></p>

<p align="center"><img src="docs/images/design-windows.png" alt="Ceibo Shot en Windows: bandeja con el ícono de color, menú y Ajustes" width="860"><br><sub>Windows (experimental): el menú de la bandeja y Ajustes con los atajos con Ctrl.</sub></p>

<p align="center"><img src="docs/images/design-linux.png" alt="Ceibo Shot en Linux: panel de GNOME con la extensión, su menú y Ajustes con «Faltan requisitos»" width="860"><br><sub>Linux (GNOME, Wayland): la extensión en el panel superior con su menú, y Ajustes con el aviso «Faltan requisitos» (xdg-desktop-portal y la extensión de GNOME).</sub></p>

### Funciones experimentales

Dos cosas están **experimentales y sin verificar en máquinas reales** (se hicieron y se probaron solo en CI, en un contenedor y con simulaciones): la **captura de Wayland** (portal de capturas) y **Windows** (la captura, el atajo, la bandeja y los instaladores). La extensión de GNOME tampoco se cargó en un GNOME Shell real. No tienen un interruptor aparte: el estado es el de la tabla de arriba y el detalle, incluida la deuda técnica, está en [Estado por sistema](docs/PLATFORMS.md). Si algo falla, mirá [Solución de problemas](docs/es/troubleshooting.md).

Linux necesita glibc 2.36 o más nuevo: Debian 12+, Ubuntu 24.04+, Fedora y Arch actuales (Ubuntu 22.04 no está soportado).

## Instalar

Cada release trae `SHA256SUMS` (las sumas de todos los archivos); no hace falta bajarlo. En los ejemplos, cambiá `<versión>` por la que bajes.

| Sistema | Homebrew | Descarga de [Releases](https://github.com/fcireza/ceibo-shot/releases/latest) | Desde el código |
| --- | --- | --- | --- |
| **macOS 13+** | Sí (`brew install --cask ceibo-shot`) | `ceibo-shot-<versión>-macos-universal.dmg` o `.zip` (universal: Apple Silicon e Intel) | `cargo tauri build` |
| **Linux (x86_64)** | Sí, fórmula (`brew install ceibo-shot`) | `.deb`, `.rpm` y `.tar.gz` | `cargo tauri build` |
| **Arch Linux** | No | `ceibo-shot-bin` desde `packaging/aur` | `makepkg -si` |
| **Windows** | No | `ceibo-shot-<versión>-windows-x86_64-setup.exe` (instalador) o `ceibo-shot-<versión>-windows-x86_64.zip` (portable) | `cargo tauri build` |
| **Extensión de GNOME** | No | `ceibo-shot-gnome-extension-<versión>.zip` | `gnome-extension/pack.sh` |

**Verificar una descarga.** Bajá `SHA256SUMS` a la misma carpeta y:

```sh
shasum -a 256 -c --ignore-missing SHA256SUMS      # macOS (en Linux también sha256sum -c --ignore-missing SHA256SUMS)
```

```powershell
# Windows: compará con la línea del archivo en SHA256SUMS
Get-FileHash .\ceibo-shot-<versión>-windows-x86_64-setup.exe -Algorithm SHA256
```

### macOS

Con Homebrew (el cask quita la marca de cuarentena, así que abre sin avisos):

```sh
brew tap fcireza/ceibo-shot https://github.com/fcireza/ceibo-shot
brew trust fcireza/ceibo-shot   # Homebrew 7+ pide confiar en taps de terceros
brew install --cask ceibo-shot
```

Con el `.dmg` de Releases: abrilo y arrastrá **Ceibo Shot** a Aplicaciones. Como alternativa, `ceibo-shot-<versión>-macos-universal.zip` trae la misma app (`Ceibo Shot.app`): descomprimila y movela a Aplicaciones. La app va firmada ad hoc y sin notarizar: la primera vez permitila en Ajustes del Sistema → Privacidad y seguridad → **Abrir igualmente**.

**Permiso de Grabación de pantalla:** para capturar, macOS pide el permiso en Ajustes del Sistema → Privacidad y seguridad → Grabación de pantalla. Activalo para Ceibo Shot y volvé a abrir la app. Al ir firmada ad hoc, macOS puede pedirlo de nuevo después de cada actualización. Ver [Solución de problemas](docs/es/troubleshooting.md#macos).

### Linux

- **Homebrew (x86_64):** `brew tap fcireza/ceibo-shot https://github.com/fcireza/ceibo-shot`, `brew trust fcireza/ceibo-shot` y `brew install ceibo-shot`. Necesita `webkit2gtk-4.1`, `gtk3` y `libpipewire` del sistema. La bandeja es un StatusNotifierItem propio: en GNOME necesitás la extensión de abajo.
- **Debian/Ubuntu:** `sudo apt install ./ceibo-shot-<versión>-linux-x86_64.deb`
- **Fedora:** `sudo dnf install ./ceibo-shot-<versión>-linux-x86_64.rpm`
- **Arch Linux:** desde un clon del repo, `cd packaging/aur && makepkg -si` (paquete `ceibo-shot-bin`, armado desde el `tar.gz` del release); cuando esté publicado en el AUR, `yay -S ceibo-shot-bin`.
- **tar.gz:** `ceibo-shot-<versión>-linux-x86_64.tar.gz` trae el binario, los íconos y el `.desktop`.

X11 captura directo. **Wayland es experimental:** usa el portal `xdg-desktop-portal` Screenshot (necesita `xdg-desktop-portal` y el backend de tu escritorio, que puede pedir permiso una vez). En Wayland:

- la app no puede registrar un atajo global (Wayland no deja que las apps capturen teclas): en GNOME instalá la extensión de abajo; en otros escritorios usá **Capturar área** en el menú de la bandeja o asigná `ceibo-shot --capture` a un atajo de tu escritorio;
- la captura siempre abre en el monitor principal, porque Wayland no le dice a las apps dónde está el cursor.

### Windows (experimental)

Bajá de [Releases](https://github.com/fcireza/ceibo-shot/releases/latest) una de estas dos opciones:

- `ceibo-shot-<versión>-windows-x86_64-setup.exe` (instalador NSIS, por usuario, sin permisos de administrador), o
- `ceibo-shot-<versión>-windows-x86_64.zip` (portable: descomprimilo y ejecutá `ceibo-shot.exe`, sin instalar).

El instalador y el `.exe` portable no están firmados, así que SmartScreen puede avisar: «Más información» y «Ejecutar de todas formas». Necesita WebView2 (si falta, el instalador lo descarga). El atajo es Ctrl+Alt+S y el ícono queda en la bandeja (si no lo ves, está en el menú de íconos ocultos). La captura cubre el monitor donde está el cursor, también la barra de tareas.

### Extensión de GNOME

Para Ubuntu, Fedora, Arch y otras distribuciones con GNOME 45 a 51. Agrega un botón en el panel superior y el atajo global Ctrl+Alt+S, que funcionan también en Wayland y llaman a `ceibo-shot --capture` (la app tiene que estar instalada y en el `PATH`). Bajá `ceibo-shot-gnome-extension-<versión>.zip` del release y:

```sh
gnome-extensions install --force ceibo-shot-gnome-extension-<versión>.zip
# cerrá sesión y volvé a entrar (Wayland), y después:
gnome-extensions enable ceibo-shot@fcireza.github.io
```

El atajo se cambia en las preferencias de la extensión. En X11 (GNOME 49 o anterior) la app también registra su propio atajo: dejá activo uno solo. Detalles en el [README de la extensión](gnome-extension/README.md). En macOS y Windows no hace falta: la app ya tiene su ícono en la barra de menú o la bandeja y su atajo global.

### Desde el código

Necesitás Rust estable y, en Linux, las librerías de Tauri. Los comandos y los chequeos están en [Desarrollo](docs/es/development.md).

```sh
cargo build -p ceibo-shot-app --release     # binario en target/release/ceibo-shot
```

## Licencia

Copyright © 2026 Federico Cireza. [MIT](LICENSE): usalo, modificalo y compartilo, conservando el aviso de copyright.

---

<p align="center">
  <strong>Un atajo y captura.</strong><br>
  Hecho para capturar la pantalla sin pensar en nada más.<br>
  Si te sirvió, dejá una ⭐ en <a href="https://github.com/fcireza/ceibo-shot">GitHub</a>.
</p>
<p align="center"><img src="brand/svg/mark-color.svg" alt="Ceibo Shot" width="120"></p>

<p align="center"><sub>By <a href="https://github.com/fcireza">@fcireza</a></sub></p>
