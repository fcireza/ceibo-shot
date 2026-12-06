# Ceibo Shot design system

Synced from the project sources (read only). Sources: `crates/ceibo-shot-app/ui/settings.css`, `crates/ceibo-shot-app/ui/overlay.css`. Only values found there are recorded; the Settings window is `settings.html` + `settings.css`, the capture overlay is `overlay.css`. No Tailwind config or token file exists.

## Colors (light, default)

Defined on `:root` in `crates/ceibo-shot-app/ui/settings.css`. `color-scheme: light`.

| Token | Value | Usage | Source |
| --- | --- | --- | --- |
| `--ink` | `#1a1218` | Brand ink: dark surfaces, overlay toolbar and size badge | `crates/ceibo-shot-app/ui/settings.css` |
| `--text` | `#1d1d1f` | Primary text | `crates/ceibo-shot-app/ui/settings.css` |
| `--muted` | `#5c5c63` | Secondary text, help lines, section headings | `crates/ceibo-shot-app/ui/settings.css` |
| `--line` | `#cfcfd4` | Borders of window, buttons, inputs, shortcut cap | `crates/ceibo-shot-app/ui/settings.css` |
| `--card` | `#fff` | Window and control surface | `crates/ceibo-shot-app/ui/settings.css` |
| `--bg` | `#f3f1f2` | Page background | `crates/ceibo-shot-app/ui/settings.css` |
| `--soft` | `#ebe9ec` | Row dividers | `crates/ceibo-shot-app/ui/settings.css` |
| `--key` | `#f3f1f2` | Shortcut cap background | `crates/ceibo-shot-app/ui/settings.css` |
| `--foot` | `#faf9fa` | Footer background | `crates/ceibo-shot-app/ui/settings.css` |
| `--hover` | `#f3f1f2` | Button hover | `crates/ceibo-shot-app/ui/settings.css` |
| `--accent` | `#c8261b` | Primary action, selected tool | `crates/ceibo-shot-app/ui/settings.css` |
| `--accent-hover` | `#a81d14` | Primary action hover | `crates/ceibo-shot-app/ui/settings.css` |
| `--flame` | `#ff7a3a` | Focus ring, selection outline, recording border | `crates/ceibo-shot-app/ui/settings.css` |
| `--err` | `#b3261e` | Error text | `crates/ceibo-shot-app/ui/settings.css` |
| `--need-bg` | `#fff7ee` | Missing permissions/requirements block fill | `crates/ceibo-shot-app/ui/settings.css` |
| `--need-line` | `#f08a1c` | Missing permissions/requirements block border | `crates/ceibo-shot-app/ui/settings.css` |
| `--seg-on` | `#1a1218` | Selected segment fill | `crates/ceibo-shot-app/ui/settings.css` |
| `--seg-on-text` | `#fff` | Selected segment text | `crates/ceibo-shot-app/ui/settings.css` |

## Colors (dark overrides)

Applied with `:root[data-theme=dark]` and, unless `data-theme=light`, `@media (prefers-color-scheme:dark)` in `crates/ceibo-shot-app/ui/settings.css`. Tokens not listed here (`--ink`, `--accent`, `--accent-hover`, `--flame`, `--need-line`) keep the light value. `color-scheme: dark`.

| Token | Value | Usage | Source |
| --- | --- | --- | --- |
| `--text` | `#f1eff0` | Dark value of --text | `crates/ceibo-shot-app/ui/settings.css` |
| `--muted` | `#a9a7ae` | Dark value of --muted | `crates/ceibo-shot-app/ui/settings.css` |
| `--line` | `#3a3d4a` | Dark value of --line | `crates/ceibo-shot-app/ui/settings.css` |
| `--card` | `#1c1e27` | Dark value of --card | `crates/ceibo-shot-app/ui/settings.css` |
| `--bg` | `#14161d` | Dark value of --bg | `crates/ceibo-shot-app/ui/settings.css` |
| `--soft` | `#2c2f3b` | Dark value of --soft | `crates/ceibo-shot-app/ui/settings.css` |
| `--key` | `#14161d` | Dark value of --key | `crates/ceibo-shot-app/ui/settings.css` |
| `--foot` | `#171922` | Dark value of --foot | `crates/ceibo-shot-app/ui/settings.css` |
| `--hover` | `#2c2f3b` | Dark value of --hover | `crates/ceibo-shot-app/ui/settings.css` |
| `--err` | `#ff8a80` | Dark value of --err | `crates/ceibo-shot-app/ui/settings.css` |
| `--need-bg` | `#2a2016` | Dark value of --need-bg | `crates/ceibo-shot-app/ui/settings.css` |
| `--seg-on` | `#f1eff0` | Dark value of --seg-on | `crates/ceibo-shot-app/ui/settings.css` |
| `--seg-on-text` | `#14161d` | Dark value of --seg-on-text | `crates/ceibo-shot-app/ui/settings.css` |

## Overlay colors

`crates/ceibo-shot-app/ui/overlay.css` declares `--ink` `#1a1218`, `--accent` `#c8261b` and `--flame` `#ff7a3a` (same as light) and uses these literals:

| Name | Value | Usage | Source |
| --- | --- | --- | --- |
| overlay-dim | `rgba(12, 9, 14, .35)` | Dim layer over the frozen screen (#dim) | `crates/ceibo-shot-app/ui/overlay.css` |
| overlay-outside | `rgba(12, 9, 14, .58)` | Outside the selection (#sel box-shadow) | `crates/ceibo-shot-app/ui/overlay.css` |
| overlay-toolbar | `rgba(26, 18, 24, .96)` | Floating toolbar background (#tb) | `crates/ceibo-shot-app/ui/overlay.css` |
| overlay-toolbar-border | `rgba(255, 255, 255, .14)` | Toolbar border | `crates/ceibo-shot-app/ui/overlay.css` |
| overlay-text-fill | `rgba(26, 18, 24, .55)` | Text annotation background (#text) | `crates/ceibo-shot-app/ui/overlay.css` |
| toolbar-icon | `#f2e9e6` | Toolbar icon color (.t, .a) | `crates/ceibo-shot-app/ui/overlay.css` |
| notice-border | `#ec3a22` | Toast border (#notice) | `crates/ceibo-shot-app/ui/overlay.css` |

## Typography

| Role | Font stack | Size / weight | Source |
| --- | --- | --- | --- |
| Body | `-apple-system, "SF Pro Text", "Segoe UI", system-ui, sans-serif` | 14px/1.45 | `crates/ceibo-shot-app/ui/settings.css` |
| Headings (h1, h2) | `ui-rounded, "SF Pro Rounded", Nunito, "Segoe UI", system-ui, sans-serif` | h1 20px; h2 13px uppercase, letter-spacing .06em | `crates/ceibo-shot-app/ui/settings.css` |
| Mono (shortcut cap, input) | `ui-monospace, Menlo, monospace` | cap 600 13px; input 12.5px | `crates/ceibo-shot-app/ui/settings.css` |
| Overlay mono (size badge) | `ui-monospace, Menlo, Consolas, monospace` | 600 12px | `crates/ceibo-shot-app/ui/overlay.css` |
| Overlay text annotation | `ui-rounded, "SF Pro Rounded", system-ui, sans-serif` | 800 | `crates/ceibo-shot-app/ui/overlay.css` |

## Spacing

| Use | Value | Source |
| --- | --- | --- |
| body padding | `20px` | `crates/ceibo-shot-app/ui/settings.css` |
| window header padding | `16px 22px` | `crates/ceibo-shot-app/ui/settings.css` |
| section padding | `6px 22px 4px` | `crates/ceibo-shot-app/ui/settings.css` |
| row padding | `11px 0` | `crates/ceibo-shot-app/ui/settings.css` |
| row gap | `16px` | `crates/ceibo-shot-app/ui/settings.css` |
| control gap | `8px` | `crates/ceibo-shot-app/ui/settings.css` |
| button padding | `6px 12px` | `crates/ceibo-shot-app/ui/settings.css` |
| shortcut cap padding | `6px 10px` | `crates/ceibo-shot-app/ui/settings.css` |
| missing block margin / padding | `16px 22px 0 / 12px 14px` | `crates/ceibo-shot-app/ui/settings.css` |
| footer padding / gap | `16px 22px / 10px` | `crates/ceibo-shot-app/ui/settings.css` |
| toolbar padding / gap | `5px / 2px` | `crates/ceibo-shot-app/ui/overlay.css` |
| tool button size | `34px` | `crates/ceibo-shot-app/ui/overlay.css` |

## Radius

| Use | Value | Source |
| --- | --- | --- |
| window | `14px` | `crates/ceibo-shot-app/ui/settings.css` |
| missing block, toolbar | `12px` | `crates/ceibo-shot-app/ui/settings.css, crates/ceibo-shot-app/ui/overlay.css` |
| toast | `10px` | `crates/ceibo-shot-app/ui/overlay.css` |
| button, input, cap, segment, tool | `8px` | `crates/ceibo-shot-app/ui/settings.css, crates/ceibo-shot-app/ui/overlay.css` |
| size badge | `6px` | `crates/ceibo-shot-app/ui/overlay.css` |
| handle | `2px` | `crates/ceibo-shot-app/ui/overlay.css` |
| color swatch | `50%` | `crates/ceibo-shot-app/ui/overlay.css` |

## Shadows

| Use | Value | Source |
| --- | --- | --- |
| toolbar | `0 12px 34px rgba(0, 0, 0, .5)` | `crates/ceibo-shot-app/ui/overlay.css` |
| selection mask | `0 0 0 100vmax rgba(12, 9, 14, .58)` | `crates/ceibo-shot-app/ui/overlay.css` |

## Motion

The sources declare no durations, easing or stagger. The only motion rule is `@media (prefers-reduced-motion:reduce){*{transition:none!important;animation:none!important}}` (`crates/ceibo-shot-app/ui/settings.css`). Designs add no transitions; state changes are instant.

## Components

- **Window** (`.win`, `crates/ceibo-shot-app/ui/settings.css`): max-width 640px, `--card` fill, 1px `--line` border, 14px radius. Header `.top` with the mark, `h1` and the version on the right; footer on `--foot` with a `role=status` line on the left, then a secondary and a primary button.
- **Section**: `h2` uppercase 13px `--muted`, then rows `.r` (label 600 + `small` help in `--muted` on the left, controls on the right), separated by 1px `--soft`.
- **Button**: 1px `--line`, 8px radius, `--card` fill, `--hover` on hover, 50% opacity when disabled. **Primary**: `--accent` fill, white 600 text, `--accent-hover` on hover.
- **Segmented control** (`.seg`): buttons with `aria-pressed`; pressed is `--seg-on` / `--seg-on-text`.
- **Shortcut cap**: mono 600 13px, `--key` fill, 1px `--line`, 8px radius; the recording state uses a `--flame` border.
- **Text input**: mono 12.5px, 8px radius, `--line` border; `aria-invalid=true` uses `--err`.
- **Missing block** (`.need`): 2px `--need-line` border, 12px radius, `--need-bg` fill.
- **Error text**: `--err`, 600, `role=alert`.
- **Focus**: `:focus-visible` 3px solid `--flame`, offset 2px.
- **Overlay toolbar** (`#tb`): dark floating bar, 34px tool buttons, pressed tool on `--accent`, primary `.go.primary` on `--accent`.
- **Not in the sources**: an on/off switch. The Ajustes v2 designs propose one (`--accent` track on, `--muted` off, `--card` knob, 44x26) built only from the tokens above.
