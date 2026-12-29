# Cómo funciona

## Piezas

```
crates/ceibo-shot-core        lógica pura, con tests unitarios: geometría y monitores, nombres
                              de archivo, ajustes, atajos, requisitos, línea de comandos
crates/ceibo-shot-app         la app (Rust + Tauri 2): ventanas, captura, portapapeles, bandeja
  src/                          overlay, capture, output, settings, tray, shortcut, permission, requirements
  ui/                           las páginas web: el overlay (overlay.html) y Ajustes (settings.html)
gnome-extension/              extensión de GNOME Shell: botón y atajo que ejecutan `ceibo-shot --capture-at=X,Y,W,H`
```

Es un solo stack para todos los sistemas: Rust + Tauri 2. Lo que depende del sistema (captura, atajo, permisos, bandeja, inicio de sesión) vive en `ceibo-shot-app` y se compila solo donde existe; lo que no (geometría, anotaciones, nombres de archivo, ajustes) vive en `ceibo-shot-core`.

## Qué pasa al capturar

1. El atajo, **Capturar área** en el menú o `ceibo-shot --capture` piden una captura. En macOS se comprueba antes el permiso de **Grabación de pantalla**.
2. La app elige el monitor que está bajo el cursor (en Wayland, en GNOME con la extensión es el monitor bajo el puntero; sin ella o en otros escritorios Wayland, el principal o el primero) y **captura primero**: la pantalla se congela en una imagen.
3. La imagen se guarda en memoria (los píxeles originales, para el recorte final, y un BMP que el overlay muestra por un protocolo propio, `frame://`).
4. Recién entonces se mueve el overlay encima del monitor y se muestra. El overlay es una ventana sin bordes, siempre arriba, que se crea oculta al iniciar la app para que el webview ya esté cargado y la captura sea rápida. En macOS cubre la pantalla en modo de pantalla completa simple; en Linux y Windows, en pantalla completa sin bordes (así tapa también los paneles y la barra de tareas).
5. En el overlay elegís el área y anotás. Al **Copiar** o **Guardar**, la página recorta los píxeles originales a resolución completa, les dibuja encima las anotaciones y le manda el PNG a la app, que lo copia al portapapeles o lo guarda (en JPG si así lo configuraste, calidad 92).
6. El overlay se oculta y el cuadro de memoria se descarta.

Solo corre una captura a la vez: un segundo disparo mientras se abre el overlay, o con el overlay ya abierto, se ignora.

### La puerta de «overlay listo»

Si la captura llega justo después de iniciar la app (la extensión de GNOME arrancándola con `--capture`, o el atajo apretado enseguida), la página del overlay puede no estar escuchando todavía y el cuadro se perdería: el overlay quedaría en blanco. Por eso la página avisa cuando está lista (`overlay_ready`) y la captura espera hasta 3 segundos esa señal. Si no llega, lo anota en stderr y captura igual.

## Captura por sistema

| Sistema | Cómo captura |
| --- | --- |
| macOS | `xcap` (CoreGraphics), con el permiso de Grabación de pantalla. Sin el permiso macOS solo entrega el fondo de pantalla, por eso se comprueba antes de cada captura. |
| Windows | `xcap`. Cubre el monitor donde está el cursor, la barra de tareas incluida. Experimental. |
| Linux X11 | `xcap` (xcb). La geometría de X11 se desescala (`Xft.dpi / 96`) para trabajar en píxeles físicos. |
| Linux Wayland | En GNOME con la extensión, [la extensión saca la imagen ella misma](#captura-silenciosa-con-la-extensión-de-gnome), también para la bandeja y `ceibo-shot --capture`. Si no (sin la extensión, en otros escritorios, o si eso falla): el portal `xdg-desktop-portal` Screenshot, no interactivo (con un límite de 30 segundos, un diálogo de permiso incluido; en GNOME la app [guarda antes su propio permiso](#permiso-de-captura-en-gnome-wayland)): captura todo el escritorio de una vez y se recorta al monitor elegido. Si el portal la rechaza, se pide una vez más con la ventana de captura del escritorio (otros 30 segundos), donde hay que elegir la pantalla completa. La app borra el archivo que deja el portal. Si no hay portal, prueba las vías propias de `xcap` (GNOME Shell, wlroots). Experimental. |

### Captura silenciosa con la extensión de GNOME

Con la extensión activada en una sesión GNOME Wayland, una captura no hace ruido ni destello y no usa el portal: la extensión saca la imagen del monitor bajo el puntero dentro de GNOME Shell y le pasa a la app el nombre del archivo. Sin la extensión se usa el portal y GNOME hace su sonido de captura y el destello; la app no lo puede apagar.

- Desde el atajo o el botón del panel, la extensión saca la imagen y ejecuta la app.
- Desde la bandeja o `ceibo-shot --capture`, la app le pide la imagen por D-Bus (`dev.fcireza.CeiboShot.Extension.TakePicture`, en el nombre de GNOME Shell). La extensión solo le responde al proceso de la app en ejecución (el que tiene el nombre `dev.fcireza.ceiboshot.SingleInstance`) y, antes de sacarla, termina de cerrar el menú que se acaba de usar para que no salga. Si en 5 segundos no hay respuesta, o es un error, la captura sigue por el portal.

Después de actualizar el paquete, GNOME Shell carga la extensión nueva recién en el próximo inicio de sesión; hasta entonces la bandeja y `--capture` usan el portal.

La imagen es un PNG temporal en `$XDG_RUNTIME_DIR/ceibo-shot/`, con un nombre al azar y que solo vos podés leer (directorio 0700, archivo 0600). La app lo borra apenas lo lee, también si no lo puede usar o ignora el pedido (con un overlay ya abierto). La extensión lo borra si la app no se puede iniciar o termina con error. Si la imagen no se puede sacar o usar, la captura sigue por el portal.

### Permiso de captura en GNOME Wayland

**En GNOME Wayland, Ceibo Shot se concede a sí misma el permiso de capturas de pantalla.** GNOME solo muestra el diálogo de permiso del portal a la app que tiene el foco, y una app de bandeja nunca lo tiene: la captura silenciosa se rechazaba sin preguntar nada. Por eso, justo antes de pedirla, la app guarda `yes` para su propio identificador en el almacén de permisos del escritorio (`org.freedesktop.impl.portal.PermissionStore`, tabla `screenshot`, entrada `screenshot`).

- El identificador es el que calcula `xdg-desktop-portal` a partir de la unidad de systemd del proceso: `Ceibo Shot` al abrirla desde la grilla de aplicaciones o al iniciar sesión (`ceibo-shot` con el tarball, el AUR o Homebrew). Iniciada desde otro programa (por ejemplo, ciertas terminales integradas), puede ser el identificador de ese programa: en ese caso no guarda nada.
- Sin identificador no guarda nada: el identificador vacío lo comparten todas las apps sin sandbox.
- Nunca pisa una entrada que ya exista, un `no` incluido, y un `no` en cualquiera de sus dos identificadores vale para ambos. Si no puede leer o escribir el almacén, la captura sigue como antes.

Para revocarlo, guardá un `no` (borrar la entrada no alcanza: la app la vuelve a crear en la captura siguiente):

```sh
gdbus call --session --dest org.freedesktop.impl.portal.PermissionStore \
  --object-path /org/freedesktop/impl/portal/PermissionStore \
  --method org.freedesktop.impl.portal.PermissionStore.SetPermission \
  screenshot true screenshot 'Ceibo Shot' "['no']"
```

Ese `no` alcanza solo a las capturas por el portal: con él, en lugar de la captura silenciosa se abre la ventana de captura de GNOME. Las capturas que saca la [extensión](#captura-silenciosa-con-la-extensión-de-gnome) no usan este permiso; lo que las detiene es desactivar la extensión (`gnome-extensions disable ceibo-shot@fcireza.github.io`). Con el tarball, el AUR o Homebrew, poné `ceibo-shot` en lugar de `Ceibo Shot`.

Un monitor que no se puede identificar en la captura es un error, nunca otra pantalla. Wayland no le dice a las apps dónde está el cursor ni les deja registrar atajos globales ni ubicar ventanas: de ahí la extensión de GNOME, que da el rectángulo del monitor bajo el puntero (con `--capture-at=X,Y,W,H[,NAME]` o al responderle a la app) (sin ese dato, o si no coincide con ningún monitor, el principal o el primero), y la pantalla completa del overlay, que se pide a GTK en el mismo monitor capturado. El recorte de la captura del portal usa la disposición del compositor (lógica, o en píxeles con el modo físico de mutter), así que también vale con monitores de distinta escala.

## Una sola instancia

`tauri-plugin-single-instance` es el primer plugin: un segundo `ceibo-shot` le pasa sus argumentos a la instancia que corre y sale con código 0. Si el argumento es `--capture` o `--capture-at=X,Y,W,H[,NAME]`, la instancia en marcha abre el overlay. Es lo que hace funcionar la extensión de GNOME y un atajo del escritorio que ejecute `ceibo-shot --capture`.

## El atajo y los ajustes

El atajo global se registra al iniciar y se vuelve a registrar al guardar Ajustes. Un atajo que no se puede registrar no se guarda al cambiarlo; si más tarde deja de estar disponible, el menú de la bandeja y Ajustes muestran el motivo. En Wayland el registro «anda» pero solo dispara con una ventana de X11 enfocada, así que la app lo avisa en vez de anunciar un atajo que no funciona. Los permisos y requisitos que faltan (**Faltan permisos**, **Faltan requisitos**) se calculan en el núcleo como lógica pura y la app solo hace las comprobaciones del sistema (ver [Ajustes](settings.md)).

## Dónde se guardan los datos

| Qué | macOS | Linux | Windows |
| --- | --- | --- | --- |
| Ajustes (`settings.json`) | `~/Library/Application Support/dev.fcireza.ceiboshot/` | `~/.config/dev.fcireza.ceiboshot/` (o `$XDG_CONFIG_HOME/…`) | `%APPDATA%\dev.fcireza.ceiboshot\` |
| Capturas (por defecto) | `~/Pictures/Ceibo Shot` | `~/Pictures/Ceibo Shot` (o la carpeta Imágenes de XDG) | `Imágenes\Ceibo Shot` |
| Abrir al iniciar sesión | un LaunchAgent | una entrada en `~/.config/autostart/` | la clave `Run` del usuario en el registro |

Las claves de `settings.json` están en [Ajustes](settings.md#dónde-se-guardan). Las capturas se guardan como `Ceibo Shot AAAA-MM-DD at HH.MM.SS.png` (o `.jpg`), sin pisar nunca un archivo existente. La app no escribe ningún archivo de registro: sus mensajes van a stderr.

## Privacidad

Todo ocurre en tu equipo. Ceibo Shot no sube nada, no pide cuentas, no genera links y no tiene telemetría. La única conexión de red que hace es con GitHub, por las actualizaciones (buscar una versión nueva, solo si **Buscar al iniciar la app** está activado o si apretás **Buscar actualizaciones**, y bajarla cuando apretás **Instalar y reiniciar**; no envía nada tuyo), ver [Instalación](install.md#actualizar). La imagen vive en memoria hasta que la copiás o la guardás. Solo pide el permiso de Grabación de pantalla en macOS (en GNOME Wayland [se concede sola el de capturas](#permiso-de-captura-en-gnome-wayland)) y, si activás los avisos, enviar notificaciones.

## Identificadores que conviene conocer

| Qué | Valor |
| --- | --- |
| Identificador de la app | `dev.fcireza.ceiboshot` |
| Binario | `ceibo-shot` |
| Extensión de GNOME | `ceibo-shot@fcireza.github.io` |
| App de macOS | `Ceibo Shot.app` |
