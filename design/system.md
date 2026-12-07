# Ceibo Shot design system

Synced from the project sources (read only), re-run after the sidebar Settings, theme icons, switches, sound row, overlay toolbar with grip, most-used swatches, picker and tooltips landed. Sources: `crates/ceibo-shot-app/ui/settings.css`, `crates/ceibo-shot-app/ui/overlay.css`. Only values found there are recorded; the Settings window is `settings.html` + `settings.css`, the capture overlay is `overlay.css`. No Tailwind config or token file exists.

## Colors (light, default)

Defined on `:root` in `crates/ceibo-shot-app/ui/settings.css`. `color-scheme: light`.

| Token | Value | Usage | Source |
| --- | --- | --- | --- |
| `--ink` | `#1a1218` | Brand ink: sidebar tooltip, badge text, overlay surfaces | `crates/ceibo-shot-app/ui/settings.css` |
| `--text` | `#1d1d1f` | Primary text | `crates/ceibo-shot-app/ui/settings.css` |
| `--muted` | `#5c5c63` | Secondary text, help lines, switch track off, theme/toggle hints | `crates/ceibo-shot-app/ui/settings.css` |
| `--line` | `#cfcfd4` | Borders: window, sidebar divider, buttons, inputs, select, key cap | `crates/ceibo-shot-app/ui/settings.css` |
| `--card` | `#fff` | Window and control surface, switch knob | `crates/ceibo-shot-app/ui/settings.css` |
| `--bg` | `#f3f1f2` | Page background | `crates/ceibo-shot-app/ui/settings.css` |
| `--soft` | `#ebe9ec` | Row dividers | `crates/ceibo-shot-app/ui/settings.css` |
| `--key` | `#f3f1f2` | Shortcut cap and inline code background | `crates/ceibo-shot-app/ui/settings.css` |
| `--foot` | `#faf9fa` | Sidebar and footer background | `crates/ceibo-shot-app/ui/settings.css` |
| `--hover` | `#f3f1f2` | Button and sidebar tab hover | `crates/ceibo-shot-app/ui/settings.css` |
| `--accent` | `#c8261b` | Primary action, switch track on | `crates/ceibo-shot-app/ui/settings.css` |
| `--accent-hover` | `#a81d14` | Primary action hover | `crates/ceibo-shot-app/ui/settings.css` |
| `--flame` | `#ff7a3a` | Focus ring, recording border | `crates/ceibo-shot-app/ui/settings.css` |
| `--err` | `#b3261e` | Error text | `crates/ceibo-shot-app/ui/settings.css` |
| `--need-bg` | `#fff7ee` | Missing permissions/requirements pane and note fill | `crates/ceibo-shot-app/ui/settings.css` |
| `--need-line` | `#f08a1c` | Missing block border, sidebar badge and warning icon, unsaved dot | `crates/ceibo-shot-app/ui/settings.css` |
| `--seg-on` | `#1a1218` | Selected sidebar tab and selected segment fill | `crates/ceibo-shot-app/ui/settings.css` |
| `--seg-on-text` | `#fff` | Selected tab/segment text | `crates/ceibo-shot-app/ui/settings.css` |

## Colors (dark overrides)

Applied with `:root[data-theme=dark]` and, unless `data-theme=light`, `@media (prefers-color-scheme:dark)` in `crates/ceibo-shot-app/ui/settings.css`. Tokens not listed (`--ink`, `--accent`, `--accent-hover`, `--flame`, `--need-line`) keep the light value. `color-scheme: dark`.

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

`crates/ceibo-shot-app/ui/overlay.css` declares `--ink` `#1a1218`, `--accent` `#c8261b` and `--flame` `#ff7a3a` (same as light), uses `#a81d14` for primary hover and these literals:

| Name | Value | Usage | Source |
| --- | --- | --- | --- |
| overlay-dim | `rgba(12, 9, 14, .35)` | Dim layer over the frozen screen (#dim) | `crates/ceibo-shot-app/ui/overlay.css` |
| overlay-outside | `rgba(12, 9, 14, .58)` | Outside the selection (#sel box-shadow) | `crates/ceibo-shot-app/ui/overlay.css` |
| overlay-toolbar | `rgba(26, 18, 24, .96)` | Toolbar background (#tb); popover uses .98 (#pop) | `crates/ceibo-shot-app/ui/overlay.css` |
| overlay-border | `rgba(255, 255, 255, .14)` | Toolbar, popover and tooltip border | `crates/ceibo-shot-app/ui/overlay.css` |
| overlay-text-fill | `rgba(26, 18, 24, .55)` | Text annotation background (#text) | `crates/ceibo-shot-app/ui/overlay.css` |
| toolbar-icon | `#f2e9e6` | Tool icon and picker text color (.t, .a, #pop) | `crates/ceibo-shot-app/ui/overlay.css` |
| grip-icon | `#cdbfba` | Move grip icon (.gr); #fff on hover | `crates/ceibo-shot-app/ui/overlay.css` |
| overlay-hover | `rgba(255, 255, 255, .12)` | Tool, grip and picker button hover | `crates/ceibo-shot-app/ui/overlay.css` |
| overlay-sep | `rgba(255, 255, 255, .2)` | Toolbar separators (.sep) | `crates/ceibo-shot-app/ui/overlay.css` |
| swatch-border | `rgba(255, 255, 255, .35)` | Most-used swatch border (.sw.rc); #fff when pressed | `crates/ceibo-shot-app/ui/overlay.css` |
| cur-ring | `rgba(26, 18, 24, .96)` | 1px outer ring of the current color (#cur) | `crates/ceibo-shot-app/ui/overlay.css` |
| picker-button-border | `rgba(255, 255, 255, .3)` | Picker buttons, hex field, preview | `crates/ceibo-shot-app/ui/overlay.css` |
| picker-grip-border | `rgba(255, 255, 255, .7)` | More-colors button border (#pkb) | `crates/ceibo-shot-app/ui/overlay.css` |
| hex-invalid | `#ff8a80` | Invalid hex field border | `crates/ceibo-shot-app/ui/overlay.css` |
| rgb-readout | `#d6c9c5` | RGB readout text (#rgb) | `crates/ceibo-shot-app/ui/overlay.css` |
| notice-border | `#ec3a22` | Toast border (#notice) | `crates/ceibo-shot-app/ui/overlay.css` |
| hue-rainbow | `#f00, #ff0, #0f0, #0ff, #00f, #f0f, #f00` | Hue slider track (.hl input) | `crates/ceibo-shot-app/ui/overlay.css` |
| more-colors-conic | `#ec3a22, #ffb04a, #28c840, #0a84ff, #a050ff, #ec3a22` | More-colors button conic gradient (#pkb) | `crates/ceibo-shot-app/ui/overlay.css` |
| picker-gradient | `#000 to transparent; #fff to hsl(var(--h, 5), 100%, 50%)` | Saturation/brightness square (#sv) | `crates/ceibo-shot-app/ui/overlay.css` |

## Typography

| Role | Font stack | Size / weight | Source |
| --- | --- | --- | --- |
| Body | `-apple-system, "SF Pro Text", "Segoe UI", system-ui, sans-serif` | 14px/1.45; tooltips 600 12.5px/1.4 | `crates/ceibo-shot-app/ui/settings.css` |
| Headings (h1, h2, about h3) | `ui-rounded, "SF Pro Rounded", Nunito, "Segoe UI", system-ui, sans-serif` | sidebar logo h1 17px; pane title h2.ph 18px; need-pane h2 15px; about h3 20px | `crates/ceibo-shot-app/ui/settings.css` |
| Mono (key cap, path, code) | `ui-monospace, Menlo, monospace` | key 600 13px; path 12.5px; code 12px | `crates/ceibo-shot-app/ui/settings.css` |
| Overlay body | `-apple-system, "SF Pro Text", "Segoe UI", system-ui, sans-serif` | 14px/1.45; tooltips 600 12.5px/1.4; .go 600 13px; picker 12.5px / buttons 13px | `crates/ceibo-shot-app/ui/overlay.css` |
| Overlay mono (size badge, hex, rgb) | `ui-monospace, Menlo, Consolas, monospace` | badge 600 12px; hex 12.5px; rgb 12px | `crates/ceibo-shot-app/ui/overlay.css` |
| Overlay text annotation | `ui-rounded, "SF Pro Rounded", system-ui, sans-serif` | 800 | `crates/ceibo-shot-app/ui/overlay.css` |

## Spacing

| Use | Value | Source |
| --- | --- | --- |
| body padding | `20px` | `crates/ceibo-shot-app/ui/settings.css` |
| sidebar column / shell min-height | `200px` / `480px` | `crates/ceibo-shot-app/ui/settings.css` |
| sidebar padding / gap | `14px 10px` / `2px` | `crates/ceibo-shot-app/ui/settings.css` |
| sidebar tab padding / gap / min-height | `8px 10px` / `8px` / `36px` | `crates/ceibo-shot-app/ui/settings.css` |
| panes padding | `10px 24px 8px` | `crates/ceibo-shot-app/ui/settings.css` |
| row padding / gap / min-height | `11px 0` / `8px 16px` / `48px` | `crates/ceibo-shot-app/ui/settings.css` |
| control gap | `8px` | `crates/ceibo-shot-app/ui/settings.css` |
| button padding / min-height | `6px 12px` / `32px` | `crates/ceibo-shot-app/ui/settings.css` |
| key cap padding | `6px 10px` | `crates/ceibo-shot-app/ui/settings.css` |
| theme icon button | `36px` wide, `32px` tall, icon `18px` | `crates/ceibo-shot-app/ui/settings.css` |
| switch size / knob | `44px x 26px` / `20px`, inset `3px` | `crates/ceibo-shot-app/ui/settings.css` |
| select max-width / padding | `200px` / `4px 8px` | `crates/ceibo-shot-app/ui/settings.css` |
| need pane padding | `12px 14px 6px` | `crates/ceibo-shot-app/ui/settings.css` |
| need note margin / padding | `6px 0` / `10px 14px` | `crates/ceibo-shot-app/ui/settings.css` |
| about mark size / gap | `64px` / `14px` | `crates/ceibo-shot-app/ui/settings.css` |
| footer padding / gap | `14px 22px` / `10px` | `crates/ceibo-shot-app/ui/settings.css` |
| watermark size | `300px` | `crates/ceibo-shot-app/ui/settings.css` |
| toolbar padding / gap | `5px` / `2px` | `crates/ceibo-shot-app/ui/overlay.css` |
| tool button size | `34px` (icon `20px`) | `crates/ceibo-shot-app/ui/overlay.css` |
| grip size | `22px x 34px` (icon `14px x 20px`) | `crates/ceibo-shot-app/ui/overlay.css` |
| most-used swatch / margin | `16px` / `0 3px` | `crates/ceibo-shot-app/ui/overlay.css` |
| current color size | `22px` | `crates/ceibo-shot-app/ui/overlay.css` |
| more-colors button | `20px` | `crates/ceibo-shot-app/ui/overlay.css` |
| picker width / padding / gap | `224px` / `12px` / `10px` | `crates/ceibo-shot-app/ui/overlay.css` |
| saturation square height | `140px` | `crates/ceibo-shot-app/ui/overlay.css` |
| hue thumb | `18px` | `crates/ceibo-shot-app/ui/overlay.css` |
| tooltip padding / offset | `4px 10px` / `8px` above | `crates/ceibo-shot-app/ui/overlay.css` |

## Radius

| Use | Value | Source |
| --- | --- | --- |
| window | `12px` | `crates/ceibo-shot-app/ui/settings.css` |
| need pane, toolbar, picker popover | `12px` | `crates/ceibo-shot-app/ui/settings.css`, `crates/ceibo-shot-app/ui/overlay.css` |
| toast | `10px` | `crates/ceibo-shot-app/ui/overlay.css` |
| button, input, select, key cap, tab, tooltip, tool, grip, saturation square, preview | `8px` | `crates/ceibo-shot-app/ui/settings.css`, `crates/ceibo-shot-app/ui/overlay.css` |
| code, size badge | `6px` | `crates/ceibo-shot-app/ui/settings.css`, `crates/ceibo-shot-app/ui/overlay.css` |
| theme segment ends | `7px` | `crates/ceibo-shot-app/ui/settings.css` |
| handle | `2px` | `crates/ceibo-shot-app/ui/overlay.css` |
| switch track | `13px` | `crates/ceibo-shot-app/ui/settings.css` |
| sidebar badge | `10px` | `crates/ceibo-shot-app/ui/settings.css` |
| swatches, switch knob, current color, more-colors button | `50%` | `crates/ceibo-shot-app/ui/settings.css`, `crates/ceibo-shot-app/ui/overlay.css` |

## Shadows

| Use | Value | Source |
| --- | --- | --- |
| toolbar and picker popover | `0 12px 34px rgba(0, 0, 0, .5)` | `crates/ceibo-shot-app/ui/overlay.css` |
| selection mask | `0 0 0 100vmax rgba(12, 9, 14, .58)` | `crates/ceibo-shot-app/ui/overlay.css` |
| more-colors button expanded ring | `0 0 0 2px var(--flame)` | `crates/ceibo-shot-app/ui/overlay.css` |
| current color outer ring | `0 0 0 1px rgba(26, 18, 24, .96)` | `crates/ceibo-shot-app/ui/overlay.css` |

The Settings window declares no shadows (`crates/ceibo-shot-app/ui/settings.css`).

## Motion

The sources declare no durations, easing or stagger. The only motion rule is `@media (prefers-reduced-motion:reduce){*{transition:none!important;animation:none!important}}` (`crates/ceibo-shot-app/ui/settings.css`). State changes are instant: tooltips (`[data-tip]` on hover/focus-visible), the switch and tab selection use no transitions.

## Components

- **Window** (`.win`, `crates/ceibo-shot-app/ui/settings.css`): max-width 820px, `--card` fill, 1px `--line` border, 12px radius. Grid `.shell`: 200px sidebar + main pane. Collapses to one column at 620px or less.
- **Sidebar** (`nav`, `crates/ceibo-shot-app/ui/settings.css`): `--foot` fill, 1px `--line` right border; logo row (28px mark + h1 17px); tabs (`role=tab`) with a 16px icon, 8px radius, `--hover` on hover, selected is `--seg-on` / `--seg-on-text` weight 600. `.badge` on a tab: `--need-line` fill, `--ink` text, 700 12px, pill. A warning icon uses `--need-line`. The permissions/requirements entry is first when something is missing.
- **Pane** (`.panes`, `h2.ph`, `crates/ceibo-shot-app/ui/settings.css`): 18px title, rows `.r` (label 600 + `small` help in `--muted` on the left, controls on the right) separated by 1px `--soft`; the watermark `.wm` is the mark centered at 300px, `opacity:.09`, behind the content.
- **Theme icons** (`.theme`, `crates/ceibo-shot-app/ui/settings.css`): a `.seg` of three 36x32 icon-only buttons at the bottom of the sidebar, centered, `aria-pressed` pressed is `--seg-on`; each has a tooltip (`data-tip`): `--ink` fill, white 600 12.5px text, 1px `rgba(255,255,255,.14)` border, 8px radius, 8px above the button.
- **Switch** (`.sw` input checkbox, `crates/ceibo-shot-app/ui/settings.css`): 44x26, pill, track `--muted` off and `--accent` on, knob `--card` 20px moving from left 3px to 21px. Note: in `overlay.css` `.sw` is the color swatch instead; the two files are separate pages.
- **Sound row** (`crates/ceibo-shot-app/ui/settings.css`): a row with the Sonido switch and, when on, a `select` (max 200px, 8px radius, `--line` border, `--card` fill) plus a **Probar** button (`.pv` with a 14px icon).
- **Button**: 1px `--line`, 8px radius, `--card` fill, `--hover` on hover, 50% opacity when disabled. **Primary**: `--accent` fill, white 600 text, `--accent-hover` on hover. **Link** (`button.lnk`): underlined 600 `--text`, accent underline on hover.
- **Segmented control** (`.seg`): buttons with `aria-pressed`; pressed is `--seg-on` / `--seg-on-text`.
- **Shortcut cap** (`.key`): mono 600 13px, `--key` fill, 1px `--line`, 8px radius; recording state uses a `--flame` border.
- **Missing pane / note** (`.need-pane`, `.need.note`): 2px `--need-line` border, 12px radius, `--need-bg` fill; rows inside use `--need-line` dividers.
- **Error text**: `--err`, 600, `role=alert`. **Status dot** (`.st i`): 8px circle; unsaved is `--need-line`.
- **Focus**: `:focus-visible` 3px solid `--flame`, offset 2px (both files).
- **Overlay toolbar** (`#tb`, `crates/ceibo-shot-app/ui/overlay.css`): floating dark bar, 12px radius, grip `.gr` (22x34, grab cursor, `#cdbfba`) first, then 34px tool buttons; pressed tool is `--accent` fill with white icon; primary `.go.primary` on `--accent`; tooltips (`data-tip`) as in Settings, aligned to the grip's left edge for the grip.
- **Color group** (`#palette`, `crates/ceibo-shot-app/ui/overlay.css`): current color `#cur` (22px, 2px white border), most-used swatches `.sw.rc` (16px, border `rgba(255,255,255,.35)`, `#fff` pressed), separator, then **More colors** `#pkb` (20px conic gradient, 2px white-ish border).
- **Picker** (`#pop`, `crates/ceibo-shot-app/ui/overlay.css`): 224px popover above the toolbar (flips `left` / `below`), 12px radius, saturation/brightness square 140px with a 16px thumb, hue slider 14px high with an 18px thumb, hex field (mono 12.5px, `aria-invalid=true` uses `#ff8a80`) with a 32px preview, RGB readout, Cancel / primary buttons.
- **Toast** (`#notice`, `crates/ceibo-shot-app/ui/overlay.css`): `--ink` fill, white 600 text, 10px radius, 1px `#ec3a22` border, centered 44px from the top.
