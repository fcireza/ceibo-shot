# Desarrollo

## Estructura del repositorio

```
crates/ceibo-shot-core/   lógica pura (geometría, nombres de archivo, ajustes, atajos, requisitos, CLI) con tests
crates/ceibo-shot-app/    la app (Rust + Tauri 2): src/ (ventanas, captura, bandeja), ui/ (overlay y Ajustes, con tests de Node)
crates/ceibo-shot-installer/  el programa de Linux que, como root, verifica e instala una actualización (.deb, .rpm)
gnome-extension/          extensión de GNOME Shell (con tests, esquema y ESLint)
brand/                    logo y assets (svg/, png/) generados con gen_assets.py
design/                   diseño: ceibo-shot/ (captura, logo, Ajustes, menú) y el sistema de diseño (system.md, system.html)
packaging/                paquete de Arch (aur/) y notas de Fedora
Formula/, Casks/          Homebrew: fórmula de Linux y cask de macOS
scripts/release/          scripts de empaquetado, checksums y reintentos de CI
docs/                     esta documentación (es y en), el estado por sistema y los releases
.github/workflows/        CI, release, reintento de jobs sin runner y actualización de Homebrew
odd/tasks/                especificaciones, decisiones y tareas del proyecto (el plan está en ceibo-shot-mvp.md)
```

## Compilar

Necesitás Rust estable y, en Linux, las librerías de Tauri (`libwebkit2gtk-4.1-dev`, `libdbus-1-dev`, `libpipewire-0.3-dev`, entre otras: la lista completa está en el job `rust` de `.github/workflows/ci.yml` y en `scripts/release/linux-build-deps.sh`).

```sh
cargo build -p ceibo-shot-app --release     # binario en target/release/ceibo-shot
cargo install tauri-cli --version "=2.13.0" --locked   # una vez, para los instaladores
cargo tauri build                                       # desde crates/ceibo-shot-app: instaladores del sistema
```

Los instaladores de un release se arman con los scripts de `scripts/release/` (`build-macos.sh`, `build-linux.sh`, `build-windows.sh`); ver [Lanzar una versión](../RELEASING.md).

## Reglas del repositorio

- **Paridad.** Cada funcionalidad y cada arreglo se entrega igual en macOS, Linux X11, Linux Wayland y Windows en el mismo cambio. Si algo solo aplica a un sistema, el commit dice por qué.
- **Sin `unsafe`.** La política del workspace es `unsafe_code = "forbid"`, sin excepciones: el acceso al sistema pasa por crates seguros. Todos los crates heredan los lints con `[lints] workspace = true`, y `crates/ceibo-shot-core/tests/policy.rs` falla ante cualquier `unsafe` o un lint relajado.
- **Código por sistema.** Lo que solo existe en un sistema va con `cfg` (`target_os = "macos"`, `"linux"`, `windows`), dependencias incluidas (`[target.'cfg(...)'.dependencies]`); sin eso, queda código muerto o una dependencia sin usar y falla `-D warnings` en los otros runners.
- **Dónde va cada cosa.** La lógica independiente del sistema, en `ceibo-shot-core` con tests unitarios; ventanas, captura, portapapeles y bandeja, en `ceibo-shot-app`.

## Probar

Antes de un commit:

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
node --test crates/ceibo-shot-app/ui/logic.test.js crates/ceibo-shot-app/ui/annotate.test.js crates/ceibo-shot-app/ui/settings-logic.test.js   # si cambia la interfaz
node --test gnome-extension/ceibo-shot@fcireza.github.io/capture.test.js                                                                          # si cambia la extensión
```

(`node --test <carpeta>` no corre estos tests: pasá los archivos, como hace el CI.)

### Linux desde otro sistema

El código de Linux (portal, X11, empaquetado) no compila en macOS ni en Windows. Se puede revisar en un contenedor con la misma imagen que usa el release (`rust:1-bookworm`, glibc 2.36); instalá primero las librerías de `scripts/release/linux-build-deps.sh`. Por ejemplo, desde la raíz del repo:

```sh
docker run --rm -v "$PWD":/src -w /src rust:1-bookworm bash -c '
  ./scripts/release/linux-build-deps.sh &&
  rustup component add clippy rustfmt &&
  cargo clippy --workspace --all-targets --locked -- -D warnings &&
  cargo test --workspace --locked'
```

Es un ejemplo: el CI hace lo mismo en `ubuntu-latest`. Xvfb sirve para probar la captura de X11 de punta a punta, pero no emula dos monitores: el caso de varios monitores está cubierto solo por tests unitarios.

## Integración continua

Corre en cada pull request y a mano (`.github/workflows/ci.yml`). Los chequeos:

| Chequeo | Qué hace |
| --- | --- |
| `rust (macos-15)`, `rust (ubuntu-latest)`, `rust (windows-2025)` | Los tres obligatorios en `main`: tests de la interfaz, extensión de GNOME y esquema (solo Linux), `cargo fmt`, `clippy -D warnings` y `cargo test`. |
| `package (macos-15)`, `package (linux, rust:1-bookworm)`, `package (windows-2025)` | Arman los instaladores igual que el release, con los mismos scripts, para que un fallo de empaquetado aparezca antes de un tag. Los archivos se guardan 7 días como `ci-dist-*`. |
| `package (asset gate)` | Corre sobre esos archivos el control de nombres del release (`check-release-assets.sh`). |
| `gnome-extension (lint)` | ESLint con las reglas de GNOME Shell. |
| `brew-formula (ubuntu-latest)` | Revisa la fórmula de Homebrew: `brew style`, `brew audit --strict`, `brew install` y `brew test`. |
| `workflows-lint` | Audita los workflows con zizmor, comprueba que todos usen el mismo digest de `rust:1-bookworm` y los scripts de release. |
| `secrets-scan` | Busca credenciales filtradas en todo el historial con gitleaks. |

`rerun-failed-runner-jobs.yml` reintenta (hasta 3 veces en total) los jobs de CI o Release que fallaron solo por no conseguir un runner; una falla real nunca se reintenta. Las acciones están fijadas por SHA de commit. El detalle de cada chequeo y cómo actualizar los pines está en [Lanzar una versión](../RELEASING.md).

## Lanzar una versión

Ver [Lanzar una versión](../RELEASING.md) (en inglés): cada push a `main` con commits que justifican un release (Conventional Commits) publica solo: el workflow de release calcula la versión, la inyecta al compilar (los manifiestos del repositorio conservan el número anterior a propósito), crea el tag y publica. No hay pull request de release; `docs`, `ci`, `chore`, `test`, `style`, `refactor` y `build` no publican.

## Marca

El logo sale de un solo script. Para regenerar `brand/svg` y `brand/png`:

```sh
python3 brand/gen_assets.py
```

El mismo script genera `brand/png/social-preview.png` (1280×640): la imagen para **Settings → General → Social preview** del repositorio en GitHub, que no se puede subir por API y se carga a mano una vez. Es determinista: regenerarla sin cambios no modifica el archivo.

## Imágenes del README

Las imágenes de `docs/images/` (`capture.png`, `design-macos.png`, `design-windows.png`, `design-linux.png`, de 1920×1230, y `settings.png`, la ventana de Ajustes sola, de 1200×820) salen de las maquetas de `design/ceibo-shot/` (menú de la barra, Ajustes y captura). Para regenerarlas hace falta Google Chrome (con `CHROME=/ruta/al/binario` se usa otro) y se versionan los PNG:

```sh
python3 design/ceibo-shot/gen_readme_images.py
```

Cuando cambia una maqueta o el logo, regeneralas y mirá cada imagen antes de commitear.

## Diseño

Las maquetas están en `design/ceibo-shot/` (captura, logo y paleta, Ajustes, menú de la barra; ver [design/ceibo-shot/README.md](../../design/ceibo-shot/README.md)). Ahí también están los estados de Ajustes y dos alternativas que no se implementaron. El sistema de diseño sincronizado con `settings.css` y `overlay.css` está en `design/system.md` y `design/system.html`.

## Convenciones

- Commits en inglés con **Conventional Commits** (`feat:`, `fix:`, `docs:`, `ci:`…), pequeños y con las pruebas y la documentación junto al cambio.
- La rama principal es `main`; el trabajo va en ramas y se integra con un pull request.
- La interfaz está en español; el código, los commits y los documentos técnicos, en inglés. El README para usuarios es bilingüe.
- El plan, las especificaciones y las decisiones están en `odd/tasks/ceibo-shot-mvp.md`.
