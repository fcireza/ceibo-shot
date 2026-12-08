#!/usr/bin/env python3
"""Generates the README images from the design artboards (stdlib only, no network).

Usage: python3 design/ceibo-shot/gen_readme_images.py [out-dir]     (default: docs/images)

Writes, as 1920x1230 PNGs rendered with headless Chrome:
  design-macos.png    menu bar with the colour icon, its menu open, Settings with "Faltan permisos"
  design-windows.png  taskbar tray, its menu, Settings
  design-linux.png    GNOME top panel with the extension, its menu, Settings with "Faltan requisitos"
  capture.png         the capture overlay: selection, annotations and the toolbar
  settings.png        the Settings window alone (no permission notice), 1200x820

Sources: 04-menu-barra.html (icon and menu), 06-ajustes-alternativa-barra-lateral.html (Settings window,
its own CSS and script are reused as they are) and 01-captura.html (overlay). Each image is one
self-contained HTML written to a temporary directory that is deleted at the end.
Set CHROME to use another browser binary.
"""
import os, pathlib, re, shutil, subprocess, sys, tempfile

here = pathlib.Path(__file__).resolve().parent
root = here.parent.parent
out = pathlib.Path(sys.argv[1]) if len(sys.argv) > 1 else root / "docs" / "images"
CHROME = os.environ.get("CHROME", "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome")
W, H = 1920, 1230

menu_src = (here / "04-menu-barra.html").read_text()
settings_src = (here / "06-ajustes-alternativa-barra-lateral.html").read_text()
capture_src = (here / "01-captura.html").read_text()

ICON = re.search(r'<svg xmlns="http://www\.w3\.org/2000/svg" viewBox="-15\.42[^>]*>.*?</svg>', menu_src, re.S)
if ICON is None:
    raise SystemExit("04-menu-barra.html has no colour mark svg (viewBox -15.42 ...)")
ICON = ICON.group(0)
S_CSS = re.search(r"<style>(.*?)</style>", settings_src, re.S).group(1)
S_BODY = re.search(r"<body>(.*)</body>", settings_src, re.S).group(1)

FONT = {
    "macos": '-apple-system,"SF Pro Text",system-ui,sans-serif',
    "windows": '"Segoe UI Variable","Segoe UI",system-ui,sans-serif',
    "linux": 'Cantarell,"Adwaita Sans",system-ui,sans-serif',
}

CSS = r"""
/* Actualizaciones is designed but not shipped yet: keep it out of the README images. */
[data-pane="upd"]{display:none!important}
html,body{margin:0;padding:0;width:1920px;height:1230px;overflow:hidden}
body{font-family:@@FONT@@;position:relative}
.x-desk{position:absolute;inset:0;background:linear-gradient(150deg,#5f86c0,#26385e 70%)}
.os-windows .x-desk{background:linear-gradient(150deg,#3a78c9,#13294e 70%)}
.os-linux .x-desk{background:linear-gradient(150deg,#7a4a8e,#2a1a3f 70%)}
.x-bar{position:absolute;left:0;right:0;display:flex;align-items:center;gap:22px;padding:0 18px;font-size:15px;font-weight:500;user-select:none}
.os-macos .x-bar{top:0;height:34px;background:rgba(255,255,255,.55);color:#10131a}
.os-linux .x-bar{top:0;height:34px;background:#0e0e10;color:#fff;justify-content:space-between;font-size:15px;font-weight:600;padding:0 22px}
.os-windows .x-bar{bottom:0;height:56px;background:rgba(24,26,30,.94);color:#fff;justify-content:flex-end;padding:0 18px}
.x-bar .grow{flex:1}
.x-ic{display:inline-flex;align-items:center;padding:3px 7px;border-radius:7px}.x-ic svg{width:24px;height:24px;display:block}
.os-macos .x-ic{background:rgba(0,0,0,.2)}.os-windows .x-ic,.os-linux .x-ic{background:rgba(255,255,255,.16)}
.x-tile{width:30px;height:30px;border-radius:7px;background:rgba(255,255,255,.22);flex:none}
.x-dock{position:absolute;bottom:13px;left:50%;transform:translateX(-50%);display:flex;gap:14px}
.x-win{position:absolute;transform:scale(1.45);transform-origin:top left;width:780px;z-index:5}
.os-macos .x-win{left:280px;top:110px}.os-windows .x-win{left:280px;top:90px}.os-linux .x-win{left:280px;top:100px}
.win{box-shadow:0 24px 70px rgba(0,0,0,.5)}
.demo{display:none!important}
.x-win .win{margin:0}
.os-windows .win{border-radius:8px}
.tb .wctl{display:flex;gap:2px;margin:-6px -8px -6px 0}.tb .wctl span{width:40px;height:28px;display:grid;place-items:center;font-size:14px}
.tb .gx{width:24px;height:24px;border-radius:50%;background:var(--line);display:grid;place-items:center;font-size:12px;margin:-2px 0}
.os-windows .tb .ttl,.os-linux .tb .ttl{margin-right:0}.os-windows .tb .ttl{text-align:left}
.os-windows .mac{display:none!important}.os-windows .lin{display:inline!important}
.x-menu{position:absolute;z-index:30;transform:scale(1.3);width:288px;background:rgba(246,246,248,.97);color:#1d1d1f;border:1px solid #cfcfd4;border-radius:10px;box-shadow:0 14px 40px rgba(0,0,0,.4);padding:5px;list-style:none;margin:0}
.os-macos .x-menu{top:38px;right:112px;transform-origin:top right}
.os-windows .x-menu{bottom:66px;right:14px;transform-origin:bottom right;border-radius:8px}
.x-menu li{display:flex;align-items:center;gap:8px;padding:4px 10px 4px 22px;border-radius:5px;font-size:14px}
.x-menu li .k{margin-left:auto;color:#5c5c63}
.x-menu li.dis{color:#5c5c63}
.x-menu hr{border:0;border-top:1px solid #cfcfd4;margin:5px 4px}
.x-gm{position:absolute;z-index:30;top:40px;right:18px;transform:scale(1.3);transform-origin:top right;width:230px;background:#1c1e27;border-radius:14px;padding:6px;list-style:none;margin:0;color:#fff;box-shadow:0 14px 40px rgba(0,0,0,.5);font-size:14px}
.x-gm li{padding:8px 12px;border-radius:8px}.x-gm li:first-child{background:rgba(255,255,255,.14)}
"""

MAC_MENU = """<ul class="x-menu"><li>Dar permiso de pantalla…</li><hr><li>Capturar área<span class="k">⌥⌘S</span></li><hr>
<li>Abrir carpeta</li><li>Ajustes…<span class="k">⌘,</span></li><hr><li class="dis">Ceibo Shot 0.1.0</li><li>Salir<span class="k">⌘Q</span></li></ul>"""
WIN_MENU = """<ul class="x-menu"><li>Capturar área<span class="k">Ctrl+Alt+S</span></li><hr>
<li>Abrir carpeta</li><li>Ajustes…<span class="k">Ctrl+,</span></li><hr><li class="dis">Ceibo Shot 0.1.0</li><li>Salir<span class="k">Ctrl+Q</span></li></ul>"""
GNOME_MENU = """<ul class="x-gm"><li>Capturar área</li><li>Ajustes del atajo…</li></ul>"""

BARS = {
    "macos": '<div class="x-bar"><b>Ceibo Shot</b><span>Archivo</span><span>Editar</span><span>Ventana</span><span class="grow"></span>'
             '<span class="x-ic">' + ICON + '</span><span>vie 15:32</span></div>' + MAC_MENU,
    "windows": '<div class="x-dock"><i class="x-tile"></i><i class="x-tile"></i><i class="x-tile"></i><i class="x-tile"></i></div>'
               '<div class="x-bar"><span>⌃</span><span class="x-ic">' + ICON + '</span><span>🔊</span>'
               '<span style="text-align:right;font-size:13px;line-height:1.25">15:32<br>04/12/2026</span></div>' + WIN_MENU,
    "linux": '<div class="x-bar"><span>Actividades</span><span>vie 15:32</span><span style="display:flex;gap:16px;align-items:center">'
             '<span class="x-ic">' + ICON + '</span><span>⏻</span></span></div>' + GNOME_MENU,
}

# Settings title bar per system (06 draws the macOS one).
TITLEBAR = {
    "macos": None,
    "windows": '<div class="ttl">Ajustes</div><div class="wctl"><span>–</span><span>□</span><span>✕</span></div>',
    "linux": '<div class="ttl">Ajustes</div><div class="gx">✕</div>',
}
# Settings state: 06 data-set-state button to click (perm = macOS "Faltan permisos", way = Linux "Faltan requisitos").
STATE = {"macos": "perm", "windows": "ok", "linux": "way"}


def settings_body(os_id):
    body = S_BODY
    if TITLEBAR[os_id]:
        body, n = re.subn(r'<div class="tb">.*?</div></div>|<div class="tb"><div class="dots".*?<div class="ttl">Ajustes</div></div>',
                          '<div class="tb">' + TITLEBAR[os_id] + '</div>', body, count=1, flags=re.S)
        if n != 1:
            raise SystemExit("06 title bar not found")
    if os_id == "windows":
        for old, new in (
            ('<span class="lin">En GNOME Wayland lo registra la extensión.</span>', ''),
            ('<span class="lin">~/Imágenes/Ceibo Shot</span>', '<span class="lin">C:\\Users\\ana\\Pictures\\Ceibo Shot</span>'),
        ):
            if old not in body:
                raise SystemExit("06 text not found: " + old)
            body = body.replace(old, new)
    return body


def page(os_id):
    setter = "document.querySelector('[data-set-state=\"%s\"]').click();" % STATE[os_id]
    if os_id == "windows":
        setter += "document.getElementById('key').textContent='Ctrl+Alt+S';"
    return ('<!doctype html><html lang="es" data-theme="light"><head><meta charset="utf-8"><title>Ceibo Shot ' + os_id + '</title><style>' + S_CSS + CSS.replace("@@FONT@@", FONT[os_id]) +
            '</style></head><body class="os-' + os_id + '"><div class="x-desk"></div>' + BARS[os_id] +
            '<div class="x-win">' + settings_body(os_id) + '</div><script>' + setter + '</script></body></html>')


SETTINGS_SIZE = (1200, 820)  # settings.png; docs/{es,en}/development.md quote it


def settings_page():
    """The Settings window on its own, in its normal state, for the README's Ajustes section.

    The inline script drives mockup 06 through its own hooks: the button [data-set-state="ok"], the sidebar
    button [data-pane="gen"] and the element #key (the shortcut). If 06 renames one, the image comes out wrong
    without an error: look at settings.png after regenerating."""
    w, h = SETTINGS_SIZE
    css = ('[data-pane="upd"]{display:none!important}.demo{display:none!important}'
           f'html,body{{margin:0;padding:0;width:{w}px;height:{h}px;overflow:hidden}}'
           'body{font-family:' + FONT["macos"] + ';background:linear-gradient(150deg,#5f86c0,#26385e 70%);position:relative}'
           '.x-win{position:absolute;left:48px;top:44px;transform:scale(1.4);transform-origin:top left;width:780px}.win{box-shadow:0 24px 70px rgba(0,0,0,.5)}.x-win .win{margin:0}')
    return ('<!doctype html><html lang="es" data-theme="light"><head><meta charset="utf-8"><title>Ceibo Shot ajustes</title><style>' + S_CSS + css +
            '</style></head><body><div class="x-win">' + S_BODY + '</div><script>document.querySelector(\'[data-set-state="ok"]\').click();document.querySelector(\'nav button[data-pane="gen"]\').click();document.getElementById(\'key\').textContent=\'\u2325\u2318S\';</script></body></html>')


def capture_page():
    html = capture_src
    # Bigger selection and windows so the 1920x1230 frame is filled; annotations are fitted to the button at load.
    html = html.replace('style="left:150px;top:140px;width:640px;height:380px"', 'style="left:315px;top:140px;width:1040px;height:660px"')
    html = html.replace('place(150,140,640,380);', 'place(315,140,1040,660);')
    html = html.replace('viewBox="0 0 640 380"', 'viewBox="0 0 1040 660"')
    extra = """<style>.legend,#sysnote,#toast{display:none!important}.mbar{height:34px;font-size:15px}
.w1,.w2{transform:scale(1.5);transform-origin:top left}.w1{left:345px;top:165px}.w2{left:840px;top:430px}
#sel svg.ann text{font-size:34px}</style>
<script>(function(){var b=document.querySelector('.btn').getBoundingClientRect(),s=document.getElementById('sel').getBoundingClientRect(),
 svg=document.querySelector('svg.ann'),r=svg.querySelector('rect'),a=svg.querySelector('path[marker-end]'),t=svg.querySelector('text');
 var x=b.left-s.left-12,y=b.top-s.top-10,w=b.width+24,h=b.height+20;
 r.setAttribute('x',x);r.setAttribute('y',y);r.setAttribute('width',w);r.setAttribute('height',h);r.setAttribute('rx',8);r.setAttribute('stroke-width',4);
 a.setAttribute('d','M'+(x+70)+' '+(y+h+120)+' L'+(x+70)+' '+(y+h+10));a.setAttribute('stroke-width',6);
 t.setAttribute('x',x);t.setAttribute('y',y+h+165);})();</script>"""
    return html.replace("</body>", extra + "</body>")


def render(html, png, tmp, size=(W, H)):
    f = tmp / (png.stem + ".html")
    f.write_text(html)
    png.parent.mkdir(parents=True, exist_ok=True)
    cmd = [CHROME, "--headless=new", "--screenshot=" + str(png), "--window-size=%d,%d" % size, "--hide-scrollbars", "--disable-gpu",
           "--no-first-run", "--user-data-dir=" + str(tmp / ("profile-" + png.stem)), "file://" + str(f)]
    subprocess.run(cmd, check=True, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, timeout=120)
    print("wrote", png)


def main():
    if not pathlib.Path(CHROME).exists() and not shutil.which(CHROME):
        raise SystemExit("Chrome not found: set CHROME to the browser binary")
    tmp = pathlib.Path(tempfile.mkdtemp(prefix="ceibo-shot-readme-"))
    try:
        for os_id in ("macos", "windows", "linux"):
            render(page(os_id), out / ("design-%s.png" % os_id), tmp)
        render(capture_page(), out / "capture.png", tmp)
        render(settings_page(), out / "settings.png", tmp, SETTINGS_SIZE)
    finally:
        shutil.rmtree(tmp, ignore_errors=True)


main()
