# Design

The designs behind Ceibo Shot. They are mockups and demos, **not screenshots of the running app**; since S11 of `odd/tasks/ci-settings-v2.md` the artboards mirror the app as shipped on main (Spanish texts, Settings v2, tray menu).

| File | What it is |
| --- | --- |
| `01-captura.html` | The capture overlay: frozen screen, selection with handles and size badge, annotation toolbar (drag handle to move it anywhere, pen, line, arrow, rectangle, text, marker, blur, current color, three most used colors and a custom picker, undo), Copy (primary) and Save. Drag on the screen to pick another area; Esc cancels. Captured content and sizes are simulated. |
| `02-logo-y-paleta.html` | Logo on dark, light and gray, app icon, menu-bar icons, banner, palette with usage, type. |
| `04-menu-barra.html` | The tray menu exactly as `tray.rs` builds it on macOS, Windows/Linux X11 and Wayland (with the disabled "Atajo no disponible" line), plus the GNOME Shell extension panel menu. Each figure states that a left click on the icon captures and a right click opens the menu. |
| `06-ajustes-alternativa-barra-lateral.html` | The Settings design (sidebar); the shipped app still uses the card layout until it is implemented. General first (shortcut + open at login), Al capturar, Notificaciones (sound switch + system sound picker), Actualizaciones (badge, manual and at-startup check, states), Acerca de (version, repository, MIT license, developer, Ceibo Cap), Claro/Auto/Oscuro as icon buttons at the bottom, Permisos/Requisitos pinned on top when missing. |
| `design.json` | The manifest the gentle-design canvas reads (open this folder as a design). |

## Regenerate the brand

```sh
python3 brand/gen_assets.py     # SVG and PNG logo assets (needs Chrome for the PNGs)
```

The artboards inline the SVGs from `brand/svg/`; after changing the mark, re-inline it in `02`, `04` and `06`.

## Differences from Ceibo Cap

- Same palette, gradients, type stack and component look. The only brand change is the record dot, replaced by amber viewfinder corners (`#ffb04a`).
- The primary button uses `#c8261b` (white text passes AA); the gradient is decoration.
