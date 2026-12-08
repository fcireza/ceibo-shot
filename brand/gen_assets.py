#!/usr/bin/env python3
"""Single source of truth for the Ceibo Shot brand: builds every logo asset from one geometry.

Same family as Ceibo Cap: the bunch of C-shaped petals fading like shadows from one base point.
Ceibo Shot swaps the record dot for viewfinder corners (the capture frame) around the petals.

Usage: python3 brand/gen_assets.py          (writes brand/svg and brand/png)
Rasterizing needs Google Chrome (headless). Outputs are committed so the apps do not depend on it.
"""
import math, pathlib, subprocess, struct, tempfile

ROOT = pathlib.Path(__file__).resolve().parent
SVG, PNG = ROOT / "svg", ROOT / "png"
CHROME = "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome"
BLADE = "M0 0C-30 -16 -36 -52 -9 -76C-24 -50 -17 -22 0 0Z"
BASE = (50, 90)
FULL = [(44, .35, "g1"), (33, .5, "g1"), (22, .65, "g2"), (11, .8, "g1"), (0, 1, "g2")]
LITE = [(22, .55, "g1"), (11, .78, "g2"), (0, 1, "g1")]
SHIFT = 22
GRAD = ('<defs><linearGradient id="g1" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#ff7a3a"/><stop offset=".55" stop-color="#ec3a22"/><stop offset="1" stop-color="#b8161c"/></linearGradient>'
        '<linearGradient id="g2" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#ffb04a"/><stop offset=".6" stop-color="#ff6a2c"/><stop offset="1" stop-color="#e8351e"/></linearGradient></defs>')
GRAY, FRAME = "#8e8e93", "#ffb04a"
FONT_H = "ui-rounded,'SF Pro Rounded',Nunito,'Segoe UI',system-ui,sans-serif"
FONT_B = "-apple-system,'SF Pro Text','Segoe UI',system-ui,sans-serif"


def _pts(rot):
    segs = [((0, 0), (-30, -16), (-36, -52), (-9, -76)), ((-9, -76), (-24, -50), (-17, -22), (0, 0))]
    a, out = math.radians(rot), []
    for seg in segs:
        for i in range(21):
            t = i / 20
            w = ((1 - t) ** 3, 3 * t * (1 - t) ** 2, 3 * t * t * (1 - t), t ** 3)
            x, y = sum(p[0] * k for p, k in zip(seg, w)), sum(p[1] * k for p, k in zip(seg, w))
            out.append((BASE[0] + x * math.cos(a) - y * math.sin(a), BASE[1] + x * math.sin(a) + y * math.cos(a)))
    return out


def layout(layers):
    """Square box centred on the petals with room for the viewfinder corners: (x, y, side)."""
    pts = [p for rot, *_ in layers for p in _pts(rot - SHIFT)]
    xs, ys = [p[0] for p in pts], [p[1] for p in pts]
    x0, x1, y0, y1 = min(xs), max(xs), min(ys), max(ys)
    side = max(x1 - x0, y1 - y0) * 1.42
    return (x0 + x1) / 2 - side / 2, (y0 + y1) / 2 - side / 2, side


def mark(layers, mode):
    x, y, s = layout(layers)
    out = [f'<g transform="translate({BASE[0]} {BASE[1]})">']
    for rot, op, g in layers:
        out.append(f'<path d="{BLADE}" fill="{"url(#%s)" % g if mode == "color" else GRAY}" fill-opacity="{op}" transform="rotate({rot - SHIFT})"/>')
    out.append("</g>")
    col, sw, inset, arm = (FRAME if mode == "color" else GRAY), s * .05, s * .045, s * .2
    x0, y0, x1, y1 = x + inset, y + inset, x + s - inset, y + s - inset
    d = (f"M{x0:.2f} {y0 + arm:.2f}V{y0:.2f}H{x0 + arm:.2f} M{x1 - arm:.2f} {y0:.2f}H{x1:.2f}V{y0 + arm:.2f} "
         f"M{x1:.2f} {y1 - arm:.2f}V{y1:.2f}H{x1 - arm:.2f} M{x0 + arm:.2f} {y1:.2f}H{x0:.2f}V{y1 - arm:.2f}")
    out.append(f'<path d="{d}" fill="none" stroke="{col}" stroke-width="{sw:.2f}" stroke-linecap="round" stroke-linejoin="round"/>')
    return "".join(out)


def svg_icon(layers, mode):
    x, y, s = layout(layers)
    return f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="{x:.2f} {y:.2f} {s:.2f} {s:.2f}">{GRAD}{mark(layers, mode)}</svg>'


def placed(layers, cx, cy, size, extra=""):
    x, y, s = layout(layers)
    k = size / s
    return f'<g transform="translate({cx - (x + s / 2) * k:.1f} {cy - (y + s / 2) * k:.1f}) scale({k:.4f})"{extra}>{mark(layers, "color")}</g>'


def app_icon_svg():
    return ('<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1024 1024" width="1024" height="1024">' + GRAD
            + '<defs><linearGradient id="tile" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#2c2f3b"/><stop offset="1" stop-color="#12141a"/></linearGradient></defs>'
            + '<rect x="40" y="40" width="944" height="944" rx="212" fill="url(#tile)"/>' + placed(FULL, 512, 512, 640) + "</svg>")


def banner_svg():
    ghost = mark(FULL, "gray").replace(GRAY, "#ffffff")
    x, y, s = layout(FULL)
    k = 380 / s
    return ('<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1280 320" width="1280" height="320" role="img" aria-label="Ceibo Shot, capturas de pantalla de un atajo">' + GRAD
            + '<defs><linearGradient id="bgb" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="#14161d"/><stop offset=".7" stop-color="#2a1514"/><stop offset="1" stop-color="#3a1b12"/></linearGradient></defs>'
            + '<rect width="1280" height="320" rx="28" fill="url(#bgb)"/>'
            + f'<g transform="translate({1090 - (x + s / 2) * k:.1f} {160 - (y + s / 2) * k:.1f}) scale({k:.4f})" opacity=".10">{ghost}</g>'
            + placed(FULL, 190, 160, 250)
            + f'<text x="330" y="168" fill="#fff" font-family="{FONT_H}" font-size="104" font-weight="800" letter-spacing="-2">Ceibo Shot</text>'
            + f'<text x="334" y="222" fill="#e9d6cf" font-family="{FONT_B}" font-size="32">Capturas de pantalla de un atajo</text>'
            + f'<text x="334" y="268" fill="#cdb5ac" font-family="{FONT_B}" font-size="22">macOS · Linux · Windows · sin cuentas, sin nube</text></svg>')


def social_svg():
    """1280x640 social preview, laid out like Ceibo Cap's: the banner on the ink background, two lines below."""
    root = '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1280 320" width="1280" height="320"'
    banner = banner_svg()
    if root not in banner:  # the banner's root tag changed: fail loudly instead of nesting a malformed svg
        raise SystemExit("social_svg: banner_svg() root tag changed; update social_svg()")
    inner = banner.replace(root, '<svg x="120" y="132" width="1040" height="260" viewBox="0 0 1280 320"', 1)
    return ('<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1280 640" width="1280" height="640" role="img" aria-label="Ceibo Shot, one-shortcut screenshot tool for macOS, Windows and Linux">'
            + '<defs><clipPath id="bn"><rect x="120" y="132" width="1040" height="260" rx="23"/></clipPath></defs>'
            + '<rect width="1280" height="640" fill="#1a1218"/>' + f'<g clip-path="url(#bn)">{inner}</g>'
            + f'<text x="640" y="460" text-anchor="middle" fill="#f3eeee" font-family="{FONT_B}" font-size="36" font-weight="700">One-shortcut screenshots for macOS, Windows &amp; Linux</text>'
            + f'<text x="640" y="505" text-anchor="middle" fill="#bdb3b3" font-family="{FONT_B}" font-size="26">Menu bar app · select, annotate, copy or save · no accounts, no cloud</text></svg>')


def raster(svg_text, w, h, out):
    with tempfile.TemporaryDirectory() as d:
        page = pathlib.Path(d) / "p.html"
        page.write_text('<!doctype html><meta charset="utf-8"><body style="margin:0;background:transparent">'
                        + svg_text.replace("<svg ", f'<svg style="display:block;width:{w}px;height:{h}px" ', 1) + "</body>")
        subprocess.run([CHROME, "--headless=new", "--disable-gpu", "--hide-scrollbars", "--force-device-scale-factor=1",
                        f"--window-size={w},{h}", "--default-background-color=00000000", f"--screenshot={out}", f"file://{page}"],
                       check=True, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)


def ico(pngs, out):
    data = [pathlib.Path(p).read_bytes() for p in pngs]
    sizes = [struct.unpack(">II", d[16:24])[0] for d in data]
    offset, entries = 6 + 16 * len(data), b""
    for d, sz in zip(data, sizes):
        entries += struct.pack("<BBBBHHII", sz % 256, sz % 256, 0, 0, 1, 32, len(d), offset)
        offset += len(d)
    pathlib.Path(out).write_bytes(struct.pack("<HHH", 0, 1, len(data)) + entries + b"".join(data))


def main():
    SVG.mkdir(exist_ok=True); PNG.mkdir(exist_ok=True)
    files = {"mark-color.svg": svg_icon(FULL, "color"), "mark-gray.svg": svg_icon(FULL, "gray"),
             "menubar-idle.svg": svg_icon(LITE, "gray"), "app-icon.svg": app_icon_svg(), "banner.svg": banner_svg()}
    for name, text in files.items():
        (SVG / name).write_text(text)
    if not pathlib.Path(CHROME).exists():
        print("Chrome not found: SVGs written, PNGs skipped"); return
    m = (SVG / "menubar-idle.svg").read_text()
    for n, (w, suffix) in {"menubar-idle": (18, ""), "menubar-idle@2x": (36, ""), "tray-idle": (32, ""), "tray-idle@2x": (64, "")}.items():
        raster(m, w, w, PNG / f"{n}.png")
    app = (SVG / "app-icon.svg").read_text()
    for n in (16, 32, 48, 64, 128, 256, 512, 1024):
        raster(app, n, n, PNG / f"app-icon-{n}.png")
    raster((SVG / "banner.svg").read_text(), 1280, 320, PNG / "banner.png")
    raster((SVG / "banner.svg").read_text(), 2560, 640, PNG / "banner@2x.png")
    raster(social_svg(), 1280, 640, PNG / "social-preview.png")
    ico([PNG / f"app-icon-{n}.png" for n in (16, 32, 48, 64, 128, 256)], PNG / "app-icon.ico")
    print("done:", ", ".join(sorted(p.name for p in PNG.iterdir())))


if __name__ == "__main__":
    main()
