# Ajustes

Una sola ventana, con las mismas secciones en todos los sistemas, en español. Se abre desde el ícono de la bandeja (o de la barra de menús), **Ajustes…** (⌘, en macOS, Ctrl+, en el resto). Las secciones son tarjetas plegables: **Atajo** y **Al capturar** vienen abiertas; **Avisos** y **General** vienen cerradas y, mientras están cerradas, muestran a la derecha el valor que tienen (por ejemplo `PNG · carpeta Ceibo Shot`).

Los cambios no se aplican hasta que apretás **Guardar**. **Cancelar** vuelve a lo último guardado (también deshace la vista previa de **Apariencia**). Los dos botones están desactivados mientras no haya nada que guardar, y la línea de estado del pie dice *Sin cambios*, *Cambios sin guardar* o *Guardado*.

## Cada ajuste

| Sección | Ajuste | Valores | Por defecto |
| --- | --- | --- | --- |
| Atajo | Capturar un área | atajo global editable. **Cambiar…**, presioná la combinación nueva (un modificador y una tecla; Esc cancela) y **Guardar**. **Restablecer** vuelve al valor por defecto (queda pendiente hasta **Guardar**). En macOS nunca ⇧⌘3, ⇧⌘4 ni ⇧⌘5: son del sistema | ⌥⌘S (macOS), Ctrl+Alt+S (Windows y Linux) |
| Al capturar | Guardar en | la ruta de la carpeta y **Cambiar…**, que abre el selector de carpetas del sistema (macOS, Windows y Linux). **Predeterminada** aparece cuando elegiste otra y vuelve a la de por defecto. La carpeta se crea si no existe | `Imágenes/Ceibo Shot` (`Pictures/Ceibo Shot`) |
| Al capturar | Formato | PNG, JPG | PNG |
| Al capturar | Mostrar la carpeta al guardar | sí / no. Al guardar una captura abre Finder con el archivo seleccionado (macOS), el Explorador con el archivo seleccionado (Windows) o tu gestor de archivos en la carpeta (Linux, que no tiene una forma estándar de seleccionar un archivo) | sí |
| Avisos | Captura guardada | sí / no. Una notificación del sistema con el nombre del archivo | sí |
| Avisos | Captura copiada | sí / no. Una notificación del sistema cuando la imagen va al portapapeles | no |
| Avisos | Fallos | siempre. Una captura, copia o guardado que falla (un permiso faltante incluido) se avisa siempre y no se puede apagar | siempre |
| General | Apariencia | Claro, Auto (el del sistema), Oscuro | Auto |
| General | Abrir al iniciar sesión | sí / no. Inicia Ceibo Shot al entrar a tu sesión. macOS: un elemento de inicio (LaunchAgent); Windows: la clave de registro `Run` del usuario; Linux: una entrada en `~/.config/autostart/` | no |

**Abrir al iniciar sesión** muestra lo que el sistema tiene de verdad: si quitás el elemento de inicio en Ajustes del Sistema (o borrás la entrada de autostart), el interruptor aparece apagado la próxima vez que abrís Ajustes. Si el sistema rechaza el cambio, no se guarda nada y la ventana dice por qué.

Un atajo que no se puede registrar (otra app lo tiene, o el escritorio lo rechaza) no se guarda cuando lo cambiás; si deja de estar disponible más tarde, el menú de la bandeja y Ajustes muestran por qué y los demás ajustes se siguen guardando.

La app entera está en español: Ajustes, el menú de la bandeja (**Capturar área**, **Abrir carpeta**, **Ajustes…**, **Salir**), los avisos y la barra de herramientas de la captura. La ayuda de la línea de comandos (`ceibo-shot --help`) sigue en inglés.

## Faltan permisos (macOS)

Ceibo Shot no puede capturar sin **Grabación de pantalla**. Si falta, Ajustes muestra arriba un bloque **Faltan permisos** con una fila, **Grabación de pantalla**, y un botón **Abrir Ajustes** que abre Ajustes del Sistema en el panel de Grabación de pantalla. La comprobación (`CGPreflightScreenCaptureAccess`) nunca muestra un aviso.

El bloque se actualiza al abrir Ajustes y cada vez que la ventana recupera el foco, y desaparece cuando el permiso está concedido. macOS puede aplicar un permiso nuevo recién al reabrir la app. No oculta ningún ajuste. Windows y Linux no tienen un permiso del sistema que conceder.

## Faltan requisitos (Linux)

Ceibo Shot no puede instalar herramientas del sistema. Si falta alguna, Ajustes muestra arriba un bloque **Faltan requisitos** con una fila por requisito, el comando para instalarlo y un botón **Copiar** que lo pone en el portapapeles. En X11 no se lista nada, y en macOS y Windows este bloque nunca aparece.

| Fila | Cuándo aparece | Cómo se resuelve | Cómo se comprueba |
| --- | --- | --- | --- |
| **xdg-desktop-portal** | Sesión Wayland, cuando el nombre D-Bus `org.freedesktop.portal.Desktop` no tiene dueño y no se puede arrancar a demanda | la fila muestra el comando para tu sistema, con **Copiar**: Debian/Ubuntu `sudo apt install xdg-desktop-portal xdg-desktop-portal-gnome`, Fedora `sudo dnf install …`, Arch `sudo pacman -S …`, con `-kde` en vez de `-gnome` en KDE (según `/etc/os-release` y `XDG_CURRENT_DESKTOP`). En otra distribución o escritorio solo explica qué instalar, sin comando | `NameHasOwner` y `ListActivatableNames` en el bus de sesión (cada consulta se corta a los 2 s y entonces no muestra la fila) |
| **Extensión de GNOME para el atajo** | GNOME en Wayland (`XDG_CURRENT_DESKTOP` incluye `GNOME`), cuando GNOME Shell no informa la extensión como habilitada: sin instalar, deshabilitada, con error o instalada después de iniciar sesión. Es la que le da a Wayland su atajo global | `gnome-extensions install --force ceibo-shot-gnome-extension-<versión>.zip`, `gnome-extensions enable ceibo-shot@fcireza.github.io`, y cerrá sesión y volvé a entrar | `org.gnome.Shell.Extensions.GetExtensionInfo` con el uuid de la extensión, estado `1` (habilitada) |

Una comprobación que no puede correr (sin bus de sesión, GNOME Shell sin responder) queda como «desconocida» y no muestra fila: una prueba fallida nunca se informa como una herramienta faltante. El bloque se actualiza al abrir Ajustes y cada vez que la ventana recupera el foco (instalás el portal, volvés a la ventana y la fila se va) y desaparece cuando no falta nada. No oculta ningún ajuste.

## Dónde se guardan

En `settings.json`, dentro de la carpeta de configuración de la app:

| Sistema | Ruta |
| --- | --- |
| macOS | `~/Library/Application Support/dev.fcireza.ceiboshot/settings.json` |
| Linux | `~/.config/dev.fcireza.ceiboshot/settings.json` (o `$XDG_CONFIG_HOME/…`) |
| Windows | `%APPDATA%\dev.fcireza.ceiboshot\settings.json` |

Claves: `shortcut` (forma `Ctrl+Alt+S`), `save_folder` (`null` = la de por defecto), `format` (`png`/`jpg`), `appearance` (`system`/`light`/`dark`), `open_at_login`, `reveal_after_save`, `notify_saved`, `notify_copied` (booleanos). Un archivo de una versión anterior, sin las claves nuevas, mantiene el comportamiento de antes: `reveal_after_save`, `notify_saved` y `notify_copied` cargan apagados. Solo una instalación nueva (sin archivo de ajustes) arranca con los valores por defecto de la tabla. Un archivo que no se puede leer (JSON roto, un valor inválido) se conserva al lado como `settings.json.bak`, cargan los valores por defecto y Ajustes te dice dónde quedó el anterior. Abrir al iniciar sesión también lo guarda el sistema (ver arriba).

Ver también [Cómo funciona](how-it-works.md#dónde-se-guardan-los-datos) y [Solución de problemas](troubleshooting.md).
