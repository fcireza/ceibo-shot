# Ajustes

Una sola ventana, con las mismas secciones en todos los sistemas, en español. Se abre desde el ícono de la bandeja (o de la barra de menús), **Ajustes…** (⌘, en macOS, Ctrl+, en el resto). Una barra lateral a la izquierda lista las secciones y la elegida se muestra a la derecha: **Permisos** (macOS) o **Requisitos** (Linux), solo mientras falte algo y entonces viene elegida al abrir la ventana; **General**, **Al capturar**, **Notificaciones**, **Actualizaciones** y **Acerca de**. Abajo de la barra lateral, tres botones con ícono eligen el tema: sol (**Claro**), medio círculo (**Auto**, sigue al sistema) y luna (**Oscuro**). Detrás de la sección hay una marca de Ceibo Shot tenue, centrada.

La barra lateral se maneja con el teclado: Tab llega a la entrada elegida, ↑ y ↓ (o ← y →) pasan a la anterior o a la siguiente y la eligen, Inicio y Fin saltan a la primera y a la última. Cada control tiene nombre accesible; los íconos del tema se llaman *Claro*, *Auto: sigue al sistema* y *Oscuro*.

Los cambios no se aplican hasta que apretás **Guardar**. **Cancelar** vuelve a lo último guardado (también deshace la vista previa del tema). Los dos botones están desactivados mientras no haya nada que guardar, y la línea de estado junto a ellos dice *Sin cambios*, *Cambios sin guardar* o *Guardado*.

## Cada ajuste

| Sección | Ajuste | Valores | Por defecto |
| --- | --- | --- | --- |
| General | Capturar un área | atajo global editable. **Cambiar…**, presioná la combinación nueva (un modificador y una tecla; Esc cancela) y **Guardar**. **Restablecer** vuelve al valor por defecto (queda pendiente hasta **Guardar**). En macOS nunca ⇧⌘3, ⇧⌘4 ni ⇧⌘5: son del sistema | ⌥⌘S (macOS), Ctrl+Alt+S (Windows y Linux) |
| General | Abrir al iniciar sesión | sí / no. Inicia Ceibo Shot al entrar a tu sesión. macOS: un elemento de inicio (LaunchAgent); Windows: la clave de registro `Run` del usuario; Linux: una entrada en `~/.config/autostart/` | no |
| Al capturar | Guardar en | la ruta de la carpeta y **Cambiar…**, que abre el selector de carpetas del sistema (macOS, Windows y Linux). **Predeterminada** aparece cuando elegiste otra y vuelve a la de por defecto. La carpeta se crea si no existe | `Imágenes/Ceibo Shot` (`Pictures/Ceibo Shot`) |
| Al capturar | Formato | PNG, JPG | PNG |
| Al capturar | Mostrar la carpeta al guardar | sí / no. Al guardar una captura abre Finder con el archivo seleccionado (macOS), el Explorador con el archivo seleccionado (Windows) o tu gestor de archivos en la carpeta (Linux, que no tiene una forma estándar de seleccionar un archivo) | sí |
| Notificaciones | Captura guardada | sí / no. Una notificación del sistema con el nombre del archivo. Un clic en ella muestra el archivo (Finder lo selecciona en macOS, el Explorador en Windows; en Linux se abre la carpeta). En Windows el clic solo se detecta mientras el aviso está en pantalla, y en Linux depende de que el servidor de notificaciones informe el clic | sí |
| Notificaciones | Captura copiada | sí / no. Una notificación del sistema cuando la imagen va al portapapeles | no |
| Notificaciones | Fallos | siempre. Una captura, copia o guardado que falla (un permiso faltante incluido) se avisa siempre y no se puede apagar | siempre |
| Notificaciones | Sonido | sí / no. Si está activado, cada notificación que se muestra (guardada, copiada, fallo) también reproduce el sonido elegido | no |
| Notificaciones | Sonido del sistema | solo con **Sonido** activado: una lista de los sonidos que tiene el sistema, con **Probar**, que reproduce el elegido en la lista sin guardar. Si el guardado ya no existe se usa el predeterminado del sistema | macOS `Glass`, Windows `Windows Notify System Generic`, Linux `message` (o el primero que haya) |
| Actualizaciones | Buscar al iniciar la app | sí / no. Busca una versión nueva cada vez que se abre Ceibo Shot (una sola vez por arranque, en segundo plano, sin demorar el inicio); si hay una, lo indica en la sección y con una marca **Nueva** en la barra lateral. Con el interruptor apagado la app no consulta nada por su cuenta: solo busca cuando apretás **Buscar actualizaciones**. Se guarda con **Guardar** como los demás | sí |
| Barra lateral | Apariencia | los tres botones con ícono abajo de la barra lateral: Claro, Auto (el del sistema), Oscuro | Auto |

**Abrir al iniciar sesión** muestra lo que el sistema tiene de verdad: si quitás el elemento de inicio en Ajustes del Sistema (o borrás la entrada de autostart), el interruptor aparece apagado la próxima vez que abrís Ajustes. Si el sistema rechaza el cambio, no se guarda nada y la ventana dice por qué.

Un atajo que no se puede registrar (otra app lo tiene, o el escritorio lo rechaza) no se guarda cuando lo cambiás; si deja de estar disponible más tarde, el menú de la bandeja y Ajustes muestran por qué y los demás ajustes se siguen guardando.

## Sonido

La lista sale del sistema real y se lee cada vez que se abre Ajustes:

| Sistema | Dónde | Archivos |
| --- | --- | --- |
| macOS | `/System/Library/Sounds` | `*.aiff` (Basso, Glass, Ping…) |
| Windows | `C:\Windows\Media` | `*.wav` |
| Linux (X11 y Wayland) | el tema de sonidos freedesktop, `/usr/share/sounds/freedesktop/stereo` (también `/usr/local/share/…`) | `*.oga`, `*.ogg`, `*.wav` |

Si la carpeta no tiene sonidos (en Linux, cuando no hay un tema de sonidos instalado, por ejemplo `sound-theme-freedesktop`) la fila avisa que no se encontró ninguno y no ofrece lista ni **Probar**. El nombre se valida al guardar: uno que el sistema no tiene pasa a ser el predeterminado de ese sistema.

Cómo suena: Ceibo Shot reproduce el archivo él mismo, justo después de mostrar la notificación, con el reproductor del sistema: `afplay` en macOS; en Linux el primero que exista entre `paplay`, `pw-play` y `canberra-gtk-play -f`; en Windows el `System.Media.SoundPlayer` de PowerShell (la ruta viaja en una variable de entorno, nunca en el texto del comando). La notificación en sí se envía sin sonido: en Windows una notificación solo acepta unos pocos sonidos propios, nunca un archivo, así que reproducir el archivo nosotros mantiene el mismo sonido en todos los sistemas y evita que suene dos veces. Si no hay ningún reproductor el sonido se omite (la notificación igual aparece) y **Probar** dice por qué.

## Actualizaciones

Muestra la versión instalada y un botón **Buscar actualizaciones** (búsqueda manual). Debajo, una tarjeta con el estado:

| Estado | Qué se ve |
| --- | --- |
| No disponible | *Las actualizaciones no están disponibles en esta compilación*: la compilación no trae la clave de firma de las actualizaciones. No hay botón de búsqueda y la app no contacta a nadie |
| Sin buscar | *Todavía no se buscaron actualizaciones*: no hubo ninguna búsqueda en este arranque (por ejemplo, con **Buscar al iniciar la app** apagado) |
| Buscando | *Buscando actualizaciones…*; el botón queda desactivado |
| Al día | *Ceibo Shot está al día* |
| Hay una versión nueva | el número de la versión y sus notas. En una copia que se actualiza sola, **Instalar y reiniciar**; en las demás, solo los pasos para actualizar (abajo) |
| Instalando | *Instalando la actualización…* |
| Instalada | *Versión X instalada* y **Reiniciar ahora**: la app nunca se reinicia sola |
| Falló la búsqueda | *No se pudo buscar actualizaciones*, con el detalle técnico y **Reintentar** |
| Falló la instalación | *No se pudo completar la actualización*, con el motivo y **Reintentar**. Los fallos solo se ven acá: no hay notificaciones ni diálogos |

Qué muestra cada tipo de instalación (ver también [Instalación](install.md#actualizar)):

- **macOS fuera de Homebrew y Windows** (instalador o portable): se actualizan solas con **Instalar y reiniciar**.
- **Linux `.deb` / `.rpm`:** se actualizan solas con **Instalar y reiniciar**. La app baja el paquete, verifica su firma y lo instala con `apt-get` o `dnf`; la contraseña la pide la ventana del sistema (polkit), la app no la ve. El programa que instala como root vuelve a verificar la firma por su cuenta: rechaza un paquete que no esté firmado por Ceibo Shot o que no sea más nuevo que el instalado, aunque se ponga la contraseña, y Ajustes lo dice. La ventana dice *Ceibo Shot quiere instalar una actualización.* y pide la contraseña cada vez; al actualizar desde la 0.6.0 todavía se ve la ventana anterior, con el script, porque la abre la versión instalada. Si otro gestor de paquetes está trabajando, la instalación lo espera hasta 2 minutos. Si cancelás, si no hay esa ventana o si la instalación falla, se ve el motivo, **Reintentar** y los comandos para hacerlo a mano. Después, **Reiniciar ahora**; en GNOME Wayland avisa además que la extensión nueva se carga al volver a iniciar sesión.
- **Homebrew:** solo la versión y el comando, `brew upgrade --cask ceibo-shot` (cask) o `brew upgrade ceibo-shot`, con **Copiar**.
- **Linux `.tar.gz`** (o un binario suelto): la versión nueva y los comandos para bajarla y descomprimirla (`wget` y `tar`), y el enlace a Releases.
- **AUR** (o cualquier copia en `/usr/bin` que no sea el `.deb` ni el `.rpm`): el comando para volver a armar el paquete del AUR.

El enlace a Releases se abre en tu navegador (la app solo abre direcciones fijas). Cuando hay una versión nueva, la entrada **Actualizaciones** de la barra lateral lleva la marca **Nueva** y el menú de la bandeja muestra una fila que abre esta sección.

## Acerca de

La marca de Ceibo Shot, su versión y una línea que lo describe, y después: **Repositorio**, `github.com/fcireza/ceibo-shot`, que se abre en tu navegador; **Licencia**, MIT; y **Proyecto hermano**, `github.com/fcireza/ceibo-cap`, Ceibo Cap, el grabador de pantalla de un clic, que también se abre en el navegador. La app solo abre estas dos direcciones.

La app entera está en español: Ajustes, el menú de la bandeja (**Capturar área**, **Abrir carpeta**, **Ajustes…**, **Salir**), los avisos y la barra de herramientas de la captura. La ayuda de la línea de comandos (`ceibo-shot --help`) sigue en inglés.

## Faltan permisos (macOS)

Ceibo Shot no puede capturar sin **Grabación de pantalla**. Si falta, Ajustes muestra arriba de la barra lateral una entrada **Permisos**, elegida, con un bloque **Faltan permisos** con una fila, **Grabación de pantalla**, y un botón **Abrir Ajustes** que abre Ajustes del Sistema en el panel de Grabación de pantalla. La comprobación (`CGPreflightScreenCaptureAccess`) nunca muestra un aviso.

El bloque se actualiza al abrir Ajustes y cada vez que la ventana recupera el foco, y desaparece cuando el permiso está concedido. macOS puede aplicar un permiso nuevo recién al reabrir la app. Las demás secciones siguen a mano. Windows y Linux no tienen un permiso del sistema que conceder.

## Faltan requisitos (Linux)

Ceibo Shot no puede instalar herramientas del sistema. Si falta alguna, Ajustes muestra arriba de la barra lateral una entrada **Requisitos**, elegida, con un bloque **Faltan requisitos** con una fila por requisito, el comando para instalarlo y un botón **Copiar** que lo pone en el portapapeles. En X11 no se lista nada, y en macOS y Windows este bloque nunca aparece.

| Fila | Cuándo aparece | Cómo se resuelve | Cómo se comprueba |
| --- | --- | --- | --- |
| **xdg-desktop-portal** | Sesión Wayland, cuando el nombre D-Bus `org.freedesktop.portal.Desktop` no tiene dueño y no se puede arrancar a demanda | la fila muestra el comando para tu sistema, con **Copiar**: Debian/Ubuntu `sudo apt install xdg-desktop-portal xdg-desktop-portal-gnome`, Fedora `sudo dnf install …`, Arch `sudo pacman -S …`, con `-kde` en vez de `-gnome` en KDE (según `/etc/os-release` y `XDG_CURRENT_DESKTOP`). En otra distribución o escritorio solo explica qué instalar, sin comando | `NameHasOwner` y `ListActivatableNames` en el bus de sesión (cada consulta se corta a los 2 s y entonces no muestra la fila) |
| **Extensión de GNOME para el atajo** | GNOME en Wayland (`XDG_CURRENT_DESKTOP` incluye `GNOME`), cuando GNOME Shell no informa la extensión como habilitada: sin instalar, deshabilitada, con error o instalada después de iniciar sesión. Es la que le da a Wayland su atajo global | si vino con el paquete (está en `/usr/share/gnome-shell/extensions`): cerrá sesión, volvé a entrar y abrí Ceibo Shot; si la desactivaste, `gnome-extensions enable ceibo-shot@fcireza.github.io`. Si no: `gnome-extensions install --force ceibo-shot-gnome-extension-<versión>.zip`, `gnome-extensions enable ceibo-shot@fcireza.github.io`, y cerrá sesión y volvé a entrar | `org.gnome.Shell.Extensions.GetExtensionInfo` con el uuid de la extensión, estado `1` (habilitada) |

Una comprobación que no puede correr (sin bus de sesión, GNOME Shell sin responder) queda como «desconocida» y no muestra fila: una prueba fallida nunca se informa como una herramienta faltante. El bloque se actualiza al abrir Ajustes y cada vez que la ventana recupera el foco (instalás el portal, volvés a la ventana y la fila se va) y desaparece cuando no falta nada. Las demás secciones siguen a mano.

## Dónde se guardan

En `settings.json`, dentro de la carpeta de configuración de la app:

| Sistema | Ruta |
| --- | --- |
| macOS | `~/Library/Application Support/dev.fcireza.ceiboshot/settings.json` |
| Linux | `~/.config/dev.fcireza.ceiboshot/settings.json` (o `$XDG_CONFIG_HOME/…`) |
| Windows | `%APPDATA%\dev.fcireza.ceiboshot\settings.json` |

Claves: `shortcut` (forma `Ctrl+Alt+S`), `save_folder` (`null` = la de por defecto), `format` (`png`/`jpg`), `appearance` (`system`/`light`/`dark`), `open_at_login`, `reveal_after_save`, `notify_saved`, `notify_copied`, `sound_enabled`, `check_updates_on_start` (booleanos), `sound_name` (el nombre de un sonido del sistema, `null` hasta que elegís uno). Un archivo de una versión anterior, sin ninguna de las claves nuevas, mantiene el comportamiento de antes: `reveal_after_save`, `notify_saved`, `notify_copied` y `sound_enabled` cargan apagados y `check_updates_on_start` carga encendido. Un archivo que tiene algunas (por ejemplo, editado a mano) lee cada una que falta como el valor por defecto de la tabla. Solo una instalación nueva (sin archivo de ajustes) arranca con los valores por defecto de la tabla. Un archivo que no se puede leer (JSON roto, un valor inválido) se conserva al lado como `settings.json.bak`, cargan los valores por defecto y Ajustes te dice dónde quedó el anterior. Abrir al iniciar sesión también lo guarda el sistema (ver arriba).

Ver también [Cómo funciona](how-it-works.md#dónde-se-guardan-los-datos) y [Solución de problemas](troubleshooting.md).
