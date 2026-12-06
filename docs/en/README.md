# Ceibo Shot documentation

[Español](../es/README.md) | English

Ceibo Shot (Ceibo Screenshot) is a one-shortcut screenshot tool for the macOS menu bar and the Windows and Linux system tray: freeze the screen, drag an area, annotate it, copy or save it. This documentation covers how to install, use, configure and develop it. The app's interface is in Spanish; each page quotes the Spanish labels with their English meaning.

| Document | What it is for |
| --- | --- |
| [Installation](install.md) | Install on macOS, Linux, Windows and GNOME; update and remove. |
| [Usage](usage.md) | Day to day: the shortcut, the selection, annotating, copy and save, the tray menu. |
| [Settings](settings.md) | Every setting, its values and the defaults; missing permissions and requirements. |
| [How it works](how-it-works.md) | Architecture, capture per system, where data is stored and privacy. |
| [Troubleshooting](troubleshooting.md) | Symptoms, causes and fixes. |
| [Development](development.md) | Build, test, CI, releases and design. |

Other documents in the repository: [Releasing](../RELEASING.md), [State per system](../PLATFORMS.md), the [GNOME extension](../../gnome-extension/README.md) and [Packaging](../../packaging/README.md).

## Status in one line

macOS is the most complete platform. Linux X11 was run end to end in a virtual X server; **Linux Wayland and Windows are experimental**: they build and pass their tests in CI, but have not been tried on a real machine yet.
