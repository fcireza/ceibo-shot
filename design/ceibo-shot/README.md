# Design

The designs behind Ceibo Shot. They are mockups and demos, **not screenshots of the running app**.

| File | What it is |
| --- | --- |
| `01-captura.html` | The capture overlay: frozen screen, selection with handles and size badge, annotation toolbar (pen, line, arrow, rectangle, text, marker, blur, colors, undo), Copy (primary) and Save. Drag on the screen to pick another area; Esc cancels. Captured content and sizes are simulated. |
| `02-logo-y-paleta.html` | Logo on dark, light and gray, app icon, menu-bar icons, banner, palette with usage, type. |
| `03-ajustes.html` | Settings: shortcut, copy, save folder and format, appearance, start at login; the permissions block is macOS only. |
| `04-menu-barra.html` | The bar menu on macOS (with and without the screen permission) and on Linux Wayland. |
| `design.json` | The manifest the gentle-design canvas reads (open this folder as a design). |

## Regenerate the brand

```sh
python3 brand/gen_assets.py     # SVG and PNG logo assets (needs Chrome for the PNGs)
```

The artboards inline the SVGs from `brand/svg/`; after changing the mark, re-inline it in `02`, `03` and `04`.

## Differences from Ceibo Cap

- Same palette, gradients, type stack and component look. The only brand change is the record dot, replaced by amber viewfinder corners (`#ffb04a`).
- The primary button uses `#c8261b` (white text passes AA); the gradient is decoration.
