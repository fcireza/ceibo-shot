# Instalación

Las versiones están en [GitHub Releases](https://github.com/fcireza/ceibo-shot/releases/latest); también se puede compilar desde el código. Para publicar una versión, ver [Lanzar una versión](../RELEASING.md).

Cada release trae `SHA256SUMS` (las sumas de todos los archivos). En los ejemplos, cambiá `<versión>` por la que bajes.

**Verificar una descarga.** Bajá `SHA256SUMS` a la misma carpeta y:

```sh
shasum -a 256 -c --ignore-missing SHA256SUMS      # macOS (en Linux también sha256sum -c --ignore-missing SHA256SUMS)
```

```powershell
# Windows: compará con la línea del archivo en SHA256SUMS
Get-FileHash .\ceibo-shot-<versión>-windows-x86_64-setup.exe -Algorithm SHA256
```

## macOS

Requisitos: macOS 13 o superior (Apple Silicon o Intel; el `.dmg` es universal).

### Con Homebrew

```sh
brew tap fcireza/ceibo-shot https://github.com/fcireza/ceibo-shot
brew trust fcireza/ceibo-shot     # Homebrew 7 o posterior pide confiar en taps de terceros; las versiones anteriores no tienen este comando
brew install --cask ceibo-shot
```

Instala la última versión publicada. La app va firmada ad hoc y sin notarizar, pero el cask quita la marca de cuarentena, así que abre sin avisos. Se actualiza con `brew upgrade --cask ceibo-shot`, y `brew uninstall --cask --zap ceibo-shot` la quita con sus datos.

### Con el `.dmg`

Bajá `ceibo-shot-<versión>-macos-universal.dmg` de Releases, abrilo y arrastrá **Ceibo Shot** a Aplicaciones.

Como alternativa, `ceibo-shot-<versión>-macos-universal.zip` trae la misma app: descomprimila y movela a Aplicaciones (conserva la firma ad hoc; vale lo de abajo sobre la primera vez).

### La primera vez que abrís la app desde el `.dmg`

La app no está notarizada por Apple, así que macOS la bloquea la primera vez («no se puede verificar…»). Para permitirla:

1. Intentá abrir **Ceibo Shot** una vez y cerrá el aviso.
2. Abrí **Ajustes del Sistema → Privacidad y seguridad**, bajá hasta el mensaje sobre «Ceibo Shot» y tocá **Abrir igualmente**.
3. Confirmá con tu contraseña o Touch ID y volvé a abrirla. Después de esto no te lo vuelve a pedir.

Por Terminal: `xattr -dr com.apple.quarantine "/Applications/Ceibo Shot.app"`. Con Homebrew no hace falta nada de esto.

### Permiso de Grabación de pantalla

Para capturar, macOS pide **Grabación de pantalla** (Ajustes del Sistema → Privacidad y seguridad → Grabación de pantalla). Activalo para Ceibo Shot y volvé a abrir la app. Al ir firmada ad hoc, macOS puede pedirlo de nuevo después de cada actualización. Si falta, Ajustes muestra **Faltan permisos** con un botón **Abrir Ajustes** (ver [Ajustes](settings.md#faltan-permisos-macos)).

## Linux

Requisitos: x86_64 con glibc 2.36 o más nuevo (Debian 12+, Ubuntu 24.04+, Fedora y Arch actuales). **Ubuntu 22.04 no está soportado.** Las librerías `webkit2gtk-4.1`, `gtk3` y `libpipewire` tienen que estar en el sistema (los paquetes `.deb`, `.rpm` y el de Arch las declaran). El ícono de la bandeja es un StatusNotifierItem propio: necesita un escritorio que lo muestre. GNOME puro no lo hace: usá la [extensión de GNOME](#extensión-de-gnome), que agrega su botón en el panel.

| Formato | Cómo |
| --- | --- |
| `.deb` (Debian, Ubuntu) | `sudo apt install ./ceibo-shot-<versión>-linux-x86_64.deb` |
| `.rpm` (Fedora) | `sudo dnf install ./ceibo-shot-<versión>-linux-x86_64.rpm` |
| `.tar.gz` | `ceibo-shot-<versión>-linux-x86_64.tar.gz` trae el binario, los íconos y el `.desktop` |
| AUR (Arch) | desde un clon del repo, `cd packaging/aur && makepkg -si` (paquete `ceibo-shot-bin`, armado desde el `tar.gz` del release); cuando esté publicado en el AUR, `yay -S ceibo-shot-bin` |
| Homebrew | ver abajo |

### Con Homebrew

Hay una fórmula `ceibo-shot` (el mismo tap que el cask de macOS) para Linux x86_64:

```sh
brew tap fcireza/ceibo-shot https://github.com/fcireza/ceibo-shot
brew trust fcireza/ceibo-shot     # Homebrew 7 o posterior
brew install ceibo-shot           # sin --cask: en Linux es una fórmula
```

Las bibliotecas del sistema no vienen con Homebrew: instalá `webkit2gtk-4.1`, `gtk3` y `libpipewire` con el gestor de paquetes de tu distribución (la fórmula muestra los nombres de Debian/Ubuntu al terminar). Se actualiza con `brew upgrade ceibo-shot` y se quita con `brew uninstall ceibo-shot`.

### X11 y Wayland

X11 captura directo. **Wayland es experimental:** usa el portal `xdg-desktop-portal` Screenshot (necesita `xdg-desktop-portal` y el backend de tu escritorio, que puede pedir permiso una vez; en GNOME la app [se concede sola el permiso de capturas](how-it-works.md#permiso-de-captura-en-gnome-wayland), y ahí se explica cómo revocarlo). En Wayland:

- la app no puede registrar un atajo global: en GNOME usá la [extensión](#extensión-de-gnome) (incluida en el `.deb`, el `.rpm` y el AUR); en otros escritorios usá **Capturar área** en el menú de la bandeja o asigná `ceibo-shot --capture` a un atajo de tu escritorio;
- en GNOME con la extensión la captura es del monitor que está bajo el puntero, también desde la bandeja o `ceibo-shot --capture`; sin ella o en otros escritorios Wayland, del principal o el primero, porque Wayland no le dice a las apps dónde está el cursor.

## Windows (experimental)

Bajá de Releases una de estas dos opciones:

- `ceibo-shot-<versión>-windows-x86_64-setup.exe` (instalador NSIS, por usuario, sin permisos de administrador), o
- `ceibo-shot-<versión>-windows-x86_64.zip` (portable: descomprimilo y ejecutá `ceibo-shot.exe`, sin instalar).

El instalador y el `.exe` portable no están firmados, así que SmartScreen puede avisar: **Más información** y **Ejecutar de todas formas**. Necesita WebView2 (si falta, el instalador lo descarga). El atajo es Ctrl+Alt+S y el ícono queda en la bandeja (si no lo ves, está en el menú de íconos ocultos). Windows es experimental: compila y pasa los tests en CI, pero no se probó en una PC real.

## Extensión de GNOME

GNOME en Wayland no deja que una app registre un atajo global. La extensión agrega un botón en el panel superior (clic: capturar; clic derecho: **Capturar área** y **Ajustes del atajo…**) y el atajo Ctrl+Alt+S, y ambos ejecutan `ceibo-shot --capture-at=X,Y,W,H[,NAME]` con el rectángulo del monitor que está bajo el puntero (sin ese dato, `--capture`). En Wayland, con la extensión activada la captura es [silenciosa](how-it-works.md#captura-silenciosa-con-la-extensión-de-gnome) (sin ruido ni destello, sin portal), también desde la bandeja o `ceibo-shot --capture`; sin la extensión GNOME hace su sonido y el destello, y la app no los puede apagar. Después de actualizar el paquete, la extensión nueva se carga en el próximo inicio de sesión. Sirve para GNOME 45 a 51; la app tiene que estar instalada y `ceibo-shot` en el `PATH`.

**Con el `.deb`, el `.rpm` o el paquete del AUR no hay que instalar ni ejecutar nada:** la extensión viene en el paquete. Después de instalar, cerrá sesión, volvé a entrar y abrí Ceibo Shot una vez. En GNOME Wayland la app la activa sola, una única vez: si después la desactivás, no la vuelve a activar (tampoco si tenés apagadas las extensiones de usuario). En GNOME X11 no la activa: ahí la app ya registra su atajo.

Una copia instalada antes desde el zip, en `~/.local/share/gnome-shell/extensions`, tiene prioridad sobre la del paquete y no se actualiza con él. Quitala con `gnome-extensions uninstall ceibo-shot@fcireza.github.io`, cerrá sesión y volvé a entrar (si queda desactivada: `gnome-extensions enable ceibo-shot@fcireza.github.io`).

**Con el `.tar.gz` o Homebrew** se instala a mano desde el zip:

```sh
gnome-extensions install --force ceibo-shot-gnome-extension-<versión>.zip
# cerrá sesión y volvé a entrar (Wayland), y después:
gnome-extensions enable ceibo-shot@fcireza.github.io
```

Es experimental: nunca se cargó en un GNOME Shell real. El atajo se cambia en las preferencias de la extensión; en X11 la app también registra el suyo, así que dejá activo uno solo. Detalles en el [README de la extensión](../../gnome-extension/README.md) (en inglés). Desde el código: `gnome-extension/pack.sh`.

## Desde el código

Ver [Desarrollo](development.md).

## Actualizar

Cómo se actualiza depende de cómo la instalaste. **Ajustes → Actualizaciones** (ver [Ajustes](settings.md#actualizaciones)) muestra lo que corresponde a tu copia:

- **Se actualizan solas** (**Instalar y reiniciar** en Ajustes): macOS con el `.dmg` o el `.zip` (fuera de Homebrew), Windows, con el instalador o el portable, y Linux con el `.deb` o el `.rpm`. La app baja la versión nueva, verifica su firma, la instala y te pide reiniciar. En Linux la instala con `apt-get` o `dnf` y la contraseña la pide la ventana del sistema (polkit; desde la 0.6.1 dice que Ceibo Shot quiere instalar una actualización, y al actualizar desde la 0.6.0 todavía se ve la anterior): la app nunca la ve. Desde la 0.6.1, el programa que instala como root también verifica la firma y que la versión sea más nueva; si cancelás o no hay ventana, queda la versión que tenías y Ajustes muestra cómo actualizar a mano.
- **Muestran el comando:** Homebrew, `brew upgrade --cask ceibo-shot` (macOS) o `brew upgrade ceibo-shot` (Linux).
- **Linux, `.tar.gz` y AUR:** no se instalan solos. Ajustes muestra los comandos: con el `.tar.gz`, bajar y descomprimir la versión nueva; con el AUR, volver a armar el paquete con `makepkg`.
- **GNOME:** con el `.deb`, el `.rpm` o el AUR la extensión se actualiza con el paquete (cerrá sesión y volvé a entrar). Instalada desde el zip, volvé a instalar el `ceibo-shot-gnome-extension-<versión>.zip` nuevo; no se actualiza sola.

**Desde la 0.5.0 o anterior en Linux, una vez a mano.** Esas versiones no saben actualizarse: instalá la 0.6.0 así y de ahí en más se hace desde Ajustes.

```sh
wget https://github.com/fcireza/ceibo-shot/releases/download/v0.6.0/ceibo-shot-0.6.0-linux-x86_64.deb
sudo apt install ./ceibo-shot-0.6.0-linux-x86_64.deb
```

En Fedora:

```sh
wget https://github.com/fcireza/ceibo-shot/releases/download/v0.6.0/ceibo-shot-0.6.0-linux-x86_64.rpm
sudo dnf install ./ceibo-shot-0.6.0-linux-x86_64.rpm
```

**Qué hace la app:** solo contacta a GitHub (`github.com`) para buscar una versión nueva, y solo si **Buscar al iniciar la app** está activado (una vez por arranque) o si apretás **Buscar actualizaciones**; con el ajuste apagado no consulta nada por su cuenta. No envía datos tuyos ni telemetría: pide el archivo público de la última versión. Una compilación sin la clave de firma de las actualizaciones dice *Las actualizaciones no están disponibles en esta compilación* y no contacta a nadie. Esto vale igual en macOS, Windows y Linux.

## Quitar

- **macOS:** `brew uninstall --cask --zap ceibo-shot`, o mové `Ceibo Shot.app` a la papelera. Tus capturas no se tocan.
- **Linux y Windows:** desinstalá con el gestor de paquetes (`apt remove ceibo-shot`, `dnf remove ceibo-shot`), con **Aplicaciones instaladas** de Windows, o borrá el binario. Los ajustes quedan en la carpeta de configuración (ver [Cómo funciona](how-it-works.md#dónde-se-guardan-los-datos)).
- **GNOME:** la extensión del paquete se quita con el paquete. La instalada desde el zip: `gnome-extensions disable ceibo-shot@fcireza.github.io` y `gnome-extensions uninstall ceibo-shot@fcireza.github.io`.
