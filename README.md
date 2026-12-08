<p align="center"><img src="brand/png/banner.png" alt="Ceibo Shot, herramienta de capturas de pantalla de un atajo para macOS, Windows y Linux" width="760"></p>

Español | [English](README.en.md)

**Un atajo y captura.** **Ceibo Shot** (Ceibo Screenshot) es una herramienta de capturas de pantalla de código abierto, una alternativa a Lightshot para **macOS, Windows y Linux** (X11, Wayland y GNOME). Vive en la barra de menú o la bandeja: apretás el atajo, arrastrás un área, la anotás con flechas, texto o pixelado, y la copiás o la guardás. Sin cuentas, sin nube, sin links.

<p align="center">
  <a href="https://github.com/fcireza/ceibo-shot/releases/latest"><img src="https://img.shields.io/github/v/release/fcireza/ceibo-shot?style=flat-square&color=EC3A22&label=release" alt="Latest release"></a>
  <a href="https://github.com/fcireza/ceibo-shot/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/fcireza/ceibo-shot/ci.yml?branch=main&style=flat-square&label=CI" alt="CI status"></a>
  <a href="LICENSE"><img src="https://img.shields.io/github/license/fcireza/ceibo-shot?style=flat-square" alt="MIT license"></a>
</p>

<p align="center">
  <img src="https://img.shields.io/badge/macOS-13%2B-1A1218?labelColor=1A1218&color=EC3A22&style=for-the-badge" alt="macOS 13+">
  <img src="https://img.shields.io/badge/Windows-experimental-1A1218?labelColor=1A1218&color=FF7A3A&style=for-the-badge" alt="Windows, experimental">
  <img src="https://img.shields.io/badge/Linux-X11%20%C2%B7%20Wayland%20%C2%B7%20GNOME-1A1218?labelColor=1A1218&color=B8161C&style=for-the-badge" alt="Linux X11, Wayland and GNOME">
  <img src="https://img.shields.io/badge/sin%20cuentas%20%C2%B7%20sin%20nube-1A1218?labelColor=1A1218&color=8E8E93&style=for-the-badge" alt="Sin cuentas, sin nube">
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

Los paquetes de Linux (`.deb`, `.rpm`, `.tar.gz`, AUR, fórmula de Homebrew), el instalador de Windows y la extensión de GNOME están en [GitHub Releases](https://github.com/fcireza/ceibo-shot/releases/latest). El detalle por sistema, con la verificación de la descarga, está en [Instalación](docs/es/install.md).

## Cómo se usa

1. **Apretá el atajo** (⌥⌘S en macOS, Ctrl+Alt+S en Windows y Linux): la pantalla se congela.
2. **Arrastrá** el área que querés; podés moverla y cambiarle el tamaño.
3. **Anotá** con lápiz, línea, flecha, rectángulo, texto, marcador o pixelado.
4. **Copiá** (`Enter`) o **guardá** (Ctrl/⌘+S); `Esc` cancela. Desde una terminal: `ceibo-shot --capture`.

Más en [Uso](docs/es/usage.md).

## Plataformas

- **macOS 13+** (Apple Silicon e Intel): la más completa, verificada en una Mac real.
- **Linux X11**: probada de punta a punta en Xvfb; necesita glibc 2.36 o más nuevo.
- **Linux Wayland** y **Windows**: experimentales, sin probar en máquinas reales.
- **GNOME**: una extensión agrega el botón en el panel y el atajo, también en Wayland.

El detalle y la deuda técnica están en [Estado por sistema](docs/PLATFORMS.md).

## Documentación

- [Índice](docs/es/README.md), [Instalación](docs/es/install.md), [Uso](docs/es/usage.md) y [Ajustes](docs/es/settings.md).
- [Cómo funciona](docs/es/how-it-works.md), [Solución de problemas](docs/es/troubleshooting.md) y [Desarrollo](docs/es/development.md).
- [Estado por sistema](docs/PLATFORMS.md), [Lanzar una versión](docs/RELEASING.md), [Extensión de GNOME](gnome-extension/README.md) y [Paquetes de Fedora y Arch](packaging/README.md).
- [Contribuir](CONTRIBUTING.md) y [Seguridad](SECURITY.md).

## Licencia

Copyright © 2026 Federico Cireza. [MIT](LICENSE): usalo, modificalo y compartilo, conservando el aviso de copyright.

---

<p align="center">
  <strong>Un atajo y captura.</strong><br>
  Si te sirvió, dejá una ⭐ en <a href="https://github.com/fcireza/ceibo-shot">GitHub</a>.
</p>
<p align="center"><img src="brand/svg/mark-color.svg" alt="Ceibo Shot" width="120"></p>

<p align="center"><sub>By <a href="https://github.com/fcireza">@fcireza</a></sub></p>
