# Documentación de Ceibo Shot

[Español](README.md) | [English](../en/README.md)

Ceibo Shot (Ceibo Screenshot) son capturas de pantalla de un atajo para la barra de menú de macOS y la bandeja de Windows y Linux: apretás el atajo, arrastrás un área, anotás y copiás o guardás. Esta documentación explica cómo instalarlo, usarlo, configurarlo y desarrollarlo.

| Documento | Para qué sirve |
| --- | --- |
| [Instalación](install.md) | Instalar en macOS, Linux, Windows y GNOME; actualizar y quitar. |
| [Uso](usage.md) | El día a día: el atajo, seleccionar, anotar, copiar o guardar, el menú y `ceibo-shot --capture`. |
| [Ajustes](settings.md) | Cada ajuste, los permisos y requisitos que faltan, y los valores por defecto. |
| [Cómo funciona](how-it-works.md) | Captura congelada y overlay, motores de captura por sistema, dónde se guardan los datos y privacidad. |
| [Solución de problemas](troubleshooting.md) | Síntomas, causas y soluciones. |
| [Desarrollo](development.md) | Compilar, probar, CI, marca y diseño. |

Otros documentos del repositorio: [Lanzar una versión](../RELEASING.md) y [Estado por sistema](../PLATFORMS.md) (en inglés), la [extensión de GNOME](../../gnome-extension/README.md) y los [paquetes de Fedora y Arch](../../packaging/README.md).

## Estado en una línea

macOS es el sistema más completo (verificado en una Mac real con la v0.1.0). Linux X11 se probó de punta a punta en Xvfb, pero no en un escritorio real. **Wayland** (captura por el portal) y **Windows** son **experimentales y no se probaron en máquinas reales**, y la extensión de GNOME tampoco se cargó en un GNOME Shell real. El detalle está en [Estado por sistema](../PLATFORMS.md).
