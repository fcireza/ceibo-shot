# Uso

## Capturar

1. **Apretá el atajo**: **⌥⌘S** en macOS y **Ctrl+Alt+S** en Windows y Linux (se cambia en [Ajustes](settings.md)). La pantalla donde está el cursor se congela y se abre el overlay de captura. También podés usar el menú del ícono (**Capturar área**) o `ceibo-shot --capture`. En Wayland: en GNOME con la extensión es el monitor bajo el puntero, empiece donde empiece la captura; sin ella o en otros escritorios Wayland, el principal o el primero.
2. **Arrastrá** el área que querés. Una insignia muestra las medidas. Una selección más chica que 4 píxeles se descarta.
3. **Ajustá** la selección: arrastrala desde adentro para moverla, o tomá una de las ocho manijas (esquinas y lados) para cambiarle el tamaño. Si arrastrás desde afuera, empezás una selección nueva.
4. **Anotá** con la barra de herramientas (abajo).
5. **Copiá** o **guardá** (abajo). El overlay se cierra.

`Esc` cancela la captura y cierra el overlay. Si ya hay un overlay abierto, un segundo atajo se ignora.

## La barra de herramientas

Aparece junto a la selección. Elegir una herramienta de nuevo la apaga; sin herramienta, arrastrar dentro de la selección la mueve.

| Botón | Qué hace |
| --- | --- |
| **Lápiz** | Trazo libre. |
| **Línea** | Una línea recta. |
| **Flecha** | Una flecha. |
| **Rectángulo** | Un rectángulo. |
| **Texto** | Hacé clic dentro de la selección y escribí; `Enter` confirma el texto y `Esc` lo descarta. |
| **Marcador** | Un trazo ancho y translúcido, como un resaltador. |
| **Pixelar** | Pixela la región que arrastrás (para tapar datos sensibles). |
| Colores | Cinco: **Rojo**, **Ámbar**, **Verde**, **Azul** y **Blanco** (el primero, rojo, viene elegido). |
| **Deshacer** | Quita la última anotación (Ctrl/⌘+Z). |
| **Guardar** | Guarda la imagen en la carpeta de destino (Ctrl/⌘+S). |
| **Copiar** | Copia la imagen al portapapeles (`Enter`, Ctrl/⌘+C). Es la acción por defecto. |
| **Cancelar** (la ✕) | Cierra sin hacer nada (`Esc`). |

Las anotaciones se dibujan sobre los píxeles originales de la captura: la imagen sale a la resolución física de la pantalla, no a la escalada.

## Dónde queda lo que guardás

En la carpeta de **Guardar en** de [Ajustes](settings.md), por defecto `Ceibo Shot` dentro de Imágenes (`Pictures/Ceibo Shot`). El nombre es `Ceibo Shot 2026-12-04 at 21.03.15.png` (la fecha y la hora de la captura; con **JPG** cambia la extensión). Si ya existe, agrega ` (2)`, ` (3)`… antes de la extensión: nunca pisa un archivo. Si **Mostrar la carpeta al guardar** está activo, el sistema abre la carpeta después de guardar. Con **Captura guardada** o **Captura copiada** activados, llega una notificación; los fallos se avisan siempre (en el overlay también aparece el motivo, por ejemplo «No se pudo guardar: …»).

## El menú del ícono

**Clic izquierdo** en el ícono de la barra de menú (macOS) o de la bandeja (Windows y Linux) **captura** (igual que el atajo); **clic derecho** abre el menú. El ícono es siempre el de color, en todos los sistemas (en macOS no se tiñe con la barra). El menú es el mismo en todos los sistemas, salvo el primer ítem (solo macOS):

| Ítem | Qué hace |
| --- | --- |
| **Dar permiso de pantalla…** | Solo en macOS y solo mientras falta el permiso de Grabación de pantalla: arriba del menú, lo pide y abre Ajustes del Sistema en esa sección. Desaparece cuando se concede. |
| **Capturar área** | Abre el overlay. Muestra el atajo a la derecha mientras está registrado; si no pudo registrarse, aparece debajo una línea deshabilitada **Atajo no disponible: …** con el motivo. |
| **Abrir carpeta** | Abre la carpeta de destino de las capturas. |
| **Ajustes…** | Abre la ventana de [Ajustes](settings.md) (⌘, en macOS, Ctrl+, en el resto). |
| *Ceibo Shot X.Y.Z* | La versión, solo informativa (deshabilitada). |
| **Salir** | Cierra la app (⌘Q en macOS, Ctrl+Q en el resto). |

En Linux el ícono es un StatusNotifierItem propio de Ceibo Shot: necesita un escritorio que lo muestre (KDE Plasma, XFCE, Cinnamon, MATE, o GNOME con la extensión; ver [Problemas](troubleshooting.md)).

Cerrar la ventana de Ajustes no cierra la app: sigue en la barra o la bandeja. En macOS no hay ícono en el Dock.

## Desde la terminal

```sh
ceibo-shot --capture    # abre el overlay (si la app ya corre, en esa instancia; si no, la inicia y captura)
ceibo-shot --capture-at=1920,0,2560,1440   # como --capture, del monitor con ese rectángulo de GNOME Shell (solo Wayland lo usa)
ceibo-shot --help       # el uso, en inglés
ceibo-shot --version
```

Se acepta una sola opción a la vez. Es lo que usa la extensión de GNOME y lo que podés asignar a un atajo de tu escritorio (por ejemplo en Wayland). `ceibo-shot` sin argumentos inicia la app, y si ya hay una instancia corriendo no hace nada. La extensión de GNOME agrega a `--capture-at` el nombre de la [imagen que ya sacó](how-it-works.md#captura-silenciosa-con-la-extensión-de-gnome).

## En cada sistema

| | macOS | Windows | Linux X11 | Linux Wayland |
| --- | --- | --- | --- | --- |
| Atajo | ⌥⌘S | Ctrl+Alt+S | Ctrl+Alt+S | no hay atajo propio: la [extensión de GNOME](install.md#extensión-de-gnome), **Capturar área** o `ceibo-shot --capture` |
| Qué pantalla se captura | la del cursor | la del cursor | la del cursor | siempre la principal |
| Permiso | Grabación de pantalla | ninguno | ninguno | el portal puede pedir permiso una vez; en GNOME la app [se lo concede sola](how-it-works.md#permiso-de-captura-en-gnome-wayland) |

Windows y Wayland son experimentales (ver [Estado por sistema](../PLATFORMS.md)).

## La app en cada sistema

<p align="center"><img src="../images/design-macos.png" alt="Ceibo Shot en macOS: barra de menú con el ícono de color, menú con «Dar permiso de pantalla…» y Ajustes con «Faltan permisos»" width="860"><br><sub>macOS: el menú de la barra (con «Dar permiso de pantalla…» mientras falta el permiso de Grabación de pantalla) y Ajustes con el aviso «Faltan permisos».</sub></p>

<p align="center"><img src="../images/design-windows.png" alt="Ceibo Shot en Windows: bandeja con el ícono de color, menú y Ajustes" width="860"><br><sub>Windows (experimental): el menú de la bandeja y Ajustes con los atajos con Ctrl.</sub></p>

<p align="center"><img src="../images/design-linux.png" alt="Ceibo Shot en Linux: panel de GNOME con la extensión, su menú y Ajustes con «Faltan requisitos»" width="860"><br><sub>Linux (GNOME, Wayland): la extensión en el panel superior con su menú, y Ajustes con el aviso «Faltan requisitos» (xdg-desktop-portal y la extensión de GNOME).</sub></p>
