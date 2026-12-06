# Design

The designs behind Ceibo Shot. They are mockups and demos, **not screenshots of the running app**; since S11 of `odd/tasks/ci-settings-v2.md` the artboards mirror the app as shipped on main (Spanish texts, Settings v2, tray menu).

| File | What it is |
| --- | --- |
| `01-captura.html` | The capture overlay: frozen screen, selection with handles and size badge, annotation toolbar (pen, line, arrow, rectangle, text, marker, blur, colors, undo), Copy (primary) and Save. Drag on the screen to pick another area; Esc cancels. Captured content and sizes are simulated. |
| `02-logo-y-paleta.html` | Logo on dark, light and gray, app icon, menu-bar icons, banner, palette with usage, type. |
| `03-ajustes.html` | Settings v2 as shipped: collapsible cards (Atajo, Al capturar, Avisos, General), the "Faltan permisos" / "Faltan requisitos" block, Restablecer, Cambiar… and Predeterminada, Cancelar / Guardar. A demo toggle switches between missing permission (macOS), missing requirements (Linux Wayland), a distro without a known command, and all good. |
| `04-menu-barra.html` | The tray menu exactly as `tray.rs` builds it on macOS, Windows/Linux X11 and Wayland (with the disabled "Atajo no disponible" line), plus the GNOME Shell extension panel menu. |
| `06-ajustes-alternativa-barra-lateral.html` | The Settings alternative (sidebar) the user is iterating on after the v2 review; not implemented. General first (shortcut + open at login), Al capturar, Notificaciones (sound switch + system sound picker), Actualizaciones (badge, manual and at-startup check, states), Claro/Auto/Oscuro at the bottom, Permisos/Requisitos pinned on top when missing. The one-page alternative was removed (S12). |
| `design.json` | The manifest the gentle-design canvas reads (open this folder as a design). |

## Regenerate the brand

```sh
python3 brand/gen_assets.py     # SVG and PNG logo assets (needs Chrome for the PNGs)
```

The artboards inline the SVGs from `brand/svg/`; after changing the mark, re-inline it in `02`, `03` and `04`.

## Differences from Ceibo Cap

- Same palette, gradients, type stack and component look. The only brand change is the record dot, replaced by amber viewfinder corners (`#ffb04a`).
- The primary button uses `#c8261b` (white text passes AA); the gradient is decoration.
