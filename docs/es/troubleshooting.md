# Solución de problemas

La app escribe sus mensajes de diagnóstico en la salida de error (stderr), con el prefijo `ceibo-shot:`, y **no guarda un archivo de registro**. Para verlos, abrila desde una terminal: `ceibo-shot` en Linux y Windows, o `"/Applications/Ceibo Shot.app/Contents/MacOS/ceibo-shot"` en macOS. Los fallos de una captura, una copia o un guardado además llegan siempre como notificación.

## macOS

| Síntoma | Causa probable | Solución |
| --- | --- | --- |
| Ajustes muestra **Faltan permisos → Grabación de pantalla**, o la captura dice «Ceibo Shot necesita el permiso de Grabación de pantalla…» | El permiso no está concedido | Botón **Abrir Ajustes** (o Ajustes del Sistema → Privacidad y seguridad → Grabación de pantalla): activá Ceibo Shot y volvé a abrir la app. La primera vez macOS muestra su propio diálogo y abre Ajustes del Sistema; la fila de Ajustes sigue ahí hasta que se concede. |
| macOS vuelve a pedir el permiso después de actualizar | La app va firmada ad hoc y macOS la toma por otra app en cada versión | Volvé a activarlo en Grabación de pantalla (si el interruptor ya figura activo, apagalo y encendelo, o quitá la entrada con **−** y agregala de nuevo). |
| La captura sale solo con el fondo de pantalla | Falta el permiso (sin él macOS solo entrega el fondo) | Lo mismo que arriba. |
| macOS no deja abrir la app («no se puede verificar…») | La app no está notarizada | [La primera vez que abrís la app desde el `.dmg`](install.md#la-primera-vez-que-abrís-la-app-desde-el-dmg), o instalá con Homebrew. |
| `brew install --cask ceibo-shot` falla con un aviso sobre el tap | Homebrew 7 o posterior pide confiar en los taps de terceros | `brew trust fcireza/ceibo-shot` y reintentá (ver [Instalación](install.md#con-homebrew)). Con una versión anterior de Homebrew ese comando no existe y no hace falta. |
| No aparece el ícono en la barra | La barra está llena (sobre todo con notch) | Cerrá alguna app de la barra o reordená los íconos con ⌘ + arrastrar. |

## Linux

| Síntoma | Causa probable | Solución |
| --- | --- | --- |
| La app no instala o no arranca en Ubuntu 22.04 | Los paquetes se arman con glibc 2.36; Ubuntu 22.04 no está soportado | Usá Debian 12+, Ubuntu 24.04+, Fedora o Arch actuales. |
| `ceibo-shot` no arranca: `error while loading shared libraries: …` | Falta una biblioteca del sistema (WebKitGTK, GTK 3, PipeWire) | Instalá `webkit2gtk-4.1`, `gtk3` y `libpipewire` (en Debian/Ubuntu: `sudo apt install libwebkit2gtk-4.1-0 libgtk-3-0 libpipewire-0.3-0`). |
| Ajustes muestra **Faltan requisitos → xdg-desktop-portal** (Wayland) | El portal no está corriendo ni se puede arrancar | `sudo apt install xdg-desktop-portal xdg-desktop-portal-gnome` (Fedora: `sudo dnf install …`; Arch: `sudo pacman -S …`; KDE: `xdg-desktop-portal-kde`). Al volver a Ajustes la fila se va. |
| En Wayland la captura falla o no aparece nada | El portal de capturas no responde o la captura fue denegada | Revisá que corra `xdg-desktop-portal` con el backend de tu escritorio. El primer uso puede abrir un diálogo de permiso del escritorio; aceptalo (en GNOME no aparece: la app [se concede el permiso sola](how-it-works.md#permiso-de-captura-en-gnome-wayland)). Sin portal, la app prueba las vías propias de xcap (GNOME Shell, wlroots) y, si fallan, el aviso dice los dos errores. |
| El atajo no hace nada en Wayland | Wayland no deja que las apps registren atajos globales | Usá la [extensión de GNOME](install.md#extensión-de-gnome) (viene en el `.deb`, el `.rpm` y el AUR; con el resto se instala a mano), **Capturar área** en la bandeja, o asigná `ceibo-shot --capture` a un atajo de tu escritorio. |
| Ajustes muestra **Faltan requisitos → Extensión de GNOME para el atajo** | GNOME Shell no informa la extensión como habilitada | Con el `.deb`, el `.rpm` o el AUR: cerrá sesión, volvé a entrar y abrí Ceibo Shot; si la desactivaste, `gnome-extensions enable ceibo-shot@fcireza.github.io`. Con el zip: `gnome-extensions install --force …zip`, `gnome-extensions enable ceibo-shot@fcireza.github.io` y cerrá sesión y volvé a entrar. Una extensión instalada después de iniciar sesión no se carga hasta entonces. Si actualizaste el paquete y sigue la versión vieja, quitá la copia de usuario con `gnome-extensions uninstall ceibo-shot@fcireza.github.io`. |
| Con la extensión en X11 se abre dos veces | La app y la extensión registran Ctrl+Alt+S | Dejá un solo atajo (ver el [README de la extensión](../../gnome-extension/README.md)). Si disparan los dos, la app ignora el segundo mientras el overlay está abierto. |
| En Wayland se abre la ventana de captura del escritorio | El portal rechazó la captura silenciosa: hay un «no» guardado, o no hay permiso guardado y el escritorio no mostró su diálogo (GNOME solo se lo muestra a la app con el foco) | Elegí ahí la pantalla completa, no un área ni una ventana; el área se marca después en Ceibo Shot. Permití las capturas en tu escritorio para saltear ese paso (en GNOME, ver [el permiso de captura](how-it-works.md#permiso-de-captura-en-gnome-wayland): un «no» guardado nunca se pisa). |
| En Wayland la captura sale en otro monitor | Wayland no le dice a la app dónde está el cursor: solo la extensión de GNOME lo sabe. Sin ella (o si sigue cargada la anterior) y en otros escritorios Wayland se captura el principal o el primero | En GNOME activá la [extensión de GNOME](install.md#extensión-de-gnome) y, después de actualizar el paquete, cerrá sesión y volvé a entrar. En otros escritorios, hacé principal el monitor que querés. |
| No se ve el ícono de la bandeja en Linux (el terminal dice «no tray icon») | El ícono es un StatusNotifierItem: necesita un escritorio que lo muestre. GNOME puro no lo hace | En GNOME usá el botón del panel de la [extensión de GNOME](install.md#extensión-de-gnome) (o la extensión «AppIndicator»). En otros escritorios, activá el área de notificación / bandeja del sistema. El ícono aparece solo cuando hay uno. |
| En Linux, **Instalar y reiniciar** falla con *no hubo autorización* | No hay un agente de polkit que muestre la ventana de contraseña (pasa en algunos gestores de ventanas), o no tenés permiso de administrador. La versión instalada queda como estaba | Ejecutá los comandos que muestra Ajustes, o iniciá un agente de polkit (`polkit-gnome`, `polkit-kde-agent`, `lxpolkit`) y apretá **Reintentar** y después **Instalar y reiniciar**. |

## Windows (experimental)

| Síntoma | Causa probable | Solución |
| --- | --- | --- |
| SmartScreen avisa al ejecutar el instalador | Los instaladores no están firmados | **Más información** y **Ejecutar de todas formas**. |
| El instalador pide descargar algo | Falta WebView2 | El instalador lo descarga; hace falta conexión. |
| El ícono no se ve en la bandeja | Windows lo esconde bajo la flecha de íconos ocultos | Arrastralo a la barra o fijalo desde la configuración de la barra de tareas. |
| La captura no sale como esperás o no funciona | Windows es experimental: no se probó en una PC real | Abrí un issue con la versión de Windows y lo que imprime la app al abrirla desde una terminal. |

## En cualquier sistema

| Síntoma | Causa probable | Solución |
| --- | --- | --- |
| **Atajo no disponible: …** en el menú, o «no se pudo usar ese atajo» | Otra app o el sistema ya tiene esa combinación (o, en Wayland, no se puede registrar) | Elegí otra en Ajustes → Atajo, o **Restablecer** para volver al valor por defecto. Un atajo que no se pudo registrar no se guarda al cambiarlo. |
| Un ajuste no se aplicó | Falta apretar **Guardar** | Los cambios valen solo después de guardar; **Cancelar** vuelve a lo último guardado. |
| «No se pudo guardar: …» en el overlay | La carpeta no se puede crear o no tiene permiso de escritura | Elegí otra en Ajustes → Al capturar → **Cambiar…**. |
| **Abrir al iniciar sesión** aparece apagado aunque lo guardaste | Quitaste el elemento de inicio desde el sistema | Ajustes muestra el estado real: volvé a activarlo y **Guardar**. |
| El archivo de ajustes se rompió | JSON inválido o un valor inválido | Se conserva al lado como `settings.json.bak`, la app carga los valores por defecto y Ajustes te dice dónde quedó el anterior (ver [Ajustes](settings.md#dónde-se-guardan)). |
| Al abrir la app una segunda vez no pasa nada | Solo corre una instancia | Es lo esperado: usá el ícono de la barra o `ceibo-shot --capture`. |

Si el problema no está acá, abrí un issue en [el repositorio](https://github.com/fcireza/ceibo-shot/issues) con el sistema operativo, el escritorio y la sesión (X11 o Wayland), la versión de Ceibo Shot (`ceibo-shot --version`) y lo que imprime la app al abrirla desde una terminal.
