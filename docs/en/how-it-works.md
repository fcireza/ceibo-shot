# How it works

## Pieces

```
crates/ceibo-shot-core/        pure, tested logic: shortcuts, settings, file names,
                               geometry (monitor choice, Wayland crop), CLI, requirements
crates/ceibo-shot-app/         Tauri 2 app: tray, capture, overlay, Settings, clipboard, notices
  src/                         Rust: capture.rs, overlay.rs, output.rs, tray.rs, shortcut.rs, ...
  ui/                          the overlay and Settings pages (plain HTML, CSS and JS)
gnome-extension/               GNOME Shell extension (panel button + shortcut, runs `ceibo-shot --capture-at=X,Y,W,H`)
```

One Rust + Tauri 2 stack on every system (no per-OS native split). Anything that only exists on one system is gated with `cfg`; platform-independent logic lives in `ceibo-shot-core` with unit tests ([Development](development.md)).

## What happens on a capture

1. The shortcut, the tray item or `ceibo-shot --capture` asks for a capture. Only one runs at a time: a second trigger while one is opening or open is ignored.
2. On macOS, the Screen Recording permission is checked first (it asks the first time).
3. The **whole monitor is captured first**, as a bitmap (a "frozen capture"), and the selection overlay is drawn over that image: no transparent window is needed.
4. The overlay is a borderless, always-on-top window created hidden at startup, so its webview is warm. It is moved over the monitor, the frame is handed to it through an internal URL scheme and the page reports when the image is painted. The design target is under 150 ms from shortcut to first painted frame; a spike measured a median of about 110 ms on a Mac (a cold first run was slower).
5. You select and annotate in the page. On **Copiar** or **Guardar**, the page asks Rust for the original pixels of the selection, draws the annotations over them at full resolution, encodes a PNG and sends it back; Rust copies it to the clipboard or writes the file (a JPG is re-encoded from it).
6. The overlay hides and the frame is forgotten.

### The overlay-ready gate

A capture right after launch (the GNOME extension starting the app with `--capture`, or the shortcut pressed at once) must not send its frame before the overlay page listens for it, or the overlay would stay blank. The page reports it is ready, and a capture waits for that (up to 3 seconds) before sending the frame.

### Single instance

Ceibo Shot allows one running instance. Starting it again hands its arguments to the first one and exits with code 0; with `--capture` or `--capture-at=X,Y,W,H[,NAME]` the running instance opens the overlay. That is what makes `ceibo-shot --capture` work from a launcher, a shortcut or the GNOME extension.

## Capture per system

| System | How it captures |
| --- | --- |
| macOS | [xcap](https://crates.io/crates/xcap) (CoreGraphics); needs the Screen Recording permission. |
| Linux X11 | xcap over xcb. The geometry xcap reports is un-scaled to physical pixels so fractional DPI settings do not break the monitor match. |
| Linux Wayland | On GNOME with the extension, [the extension takes the picture itself](#silent-capture-with-the-gnome-extension), for the tray and `ceibo-shot --capture` too. Otherwise (no extension, other desktops, or if that fails): one non-interactive `xdg-desktop-portal` Screenshot request (30 s limit) of the whole desktop, cropped to the target monitor. On GNOME the app first [stores its own permission](#screenshot-permission-on-gnome-wayland). If the portal refuses it, one more request opens the desktop's own capture window (another 30 s), where you pick the full screen. The file the portal writes is deleted. Without a portal, xcap's own Wayland paths (GNOME Shell, wlroots) are tried. The app cannot register a global shortcut and does not know the cursor position: the GNOME extension gives the rectangle of the monitor under the pointer (`--capture-at=X,Y,W,H[,NAME]`, or its answer to the app), and the overlay is put fullscreen on the captured monitor through GTK. The crop follows the compositor's layout (logical, or pixels in mutter's physical mode), so monitors with different scales work. |
| Windows | xcap; physical pixels at each monitor's own scale; the overlay is borderless fullscreen (covers the taskbar). |

### Silent capture with the GNOME extension

With the extension enabled in a GNOME Wayland session, a capture makes no sound and no flash and does not use the portal: the extension takes the picture of the monitor under the pointer inside GNOME Shell and hands the app its file name. Without the extension the portal is used and GNOME plays its screenshot sound and flashes the screen; the app cannot turn that off.

- From the shortcut or the panel button, the extension takes the picture and runs the app.
- From the tray or `ceibo-shot --capture`, the app asks it for the picture over D-Bus (`dev.fcireza.CeiboShot.Extension.TakePicture`, on GNOME Shell's name). The extension answers only the process of the running app (the one holding the name `dev.fcireza.ceiboshot.SingleInstance`) and, before taking it, finishes closing the menu just used so that it is not in the picture. Without an answer in 5 seconds, or on an error, the capture goes through the portal.

After updating the package, GNOME Shell loads the new extension only at the next login; until then the tray and `--capture` use the portal.

The picture is a temporary PNG in `$XDG_RUNTIME_DIR/ceibo-shot/`, with a random name, readable only by you (directory 0700, file 0600). The app deletes it as soon as it reads it, also when it cannot use it or ignores the request (an overlay already open). The extension deletes it if the app cannot be started or exits with an error. If the picture cannot be taken or used, the capture goes on through the portal.

### Screenshot permission on GNOME Wayland

**On GNOME Wayland, Ceibo Shot grants itself the screenshot permission.** GNOME shows the portal's permission dialog only to the focused app, and a tray app never has the focus: the silent capture was refused without asking anything. So right before requesting it, the app stores `yes` for its own app id in the desktop's permission store (`org.freedesktop.impl.portal.PermissionStore`, table `screenshot`, entry `screenshot`).

- The app id is the one `xdg-desktop-portal` computes from the process's systemd unit: `Ceibo Shot` when opened from the app grid or at login (`ceibo-shot` with the tarball, the AUR package or Homebrew). Started from another program (for example, some built-in terminals), it can be that program's id: then nothing is stored.
- Without an app id nothing is stored: the empty id is shared by every unsandboxed app.
- An existing entry, a `no` included, is never overwritten, and a `no` for either of its two ids counts for both. If the store cannot be read or written, the capture goes on as before.

To revoke it, store a `no` (deleting the entry is not enough: the app creates it again on the next capture):

```sh
gdbus call --session --dest org.freedesktop.impl.portal.PermissionStore \
  --object-path /org/freedesktop/impl/portal/PermissionStore \
  --method org.freedesktop.impl.portal.PermissionStore.SetPermission \
  screenshot true screenshot 'Ceibo Shot' "['no']"
```

That `no` covers only captures through the portal: with it, GNOME's own capture window opens instead of the silent capture. Captures taken by the [extension](#silent-capture-with-the-gnome-extension) do not use this permission; disabling the extension is what stops them (`gnome-extensions disable ceibo-shot@fcireza.github.io`). With the tarball, the AUR package or Homebrew, use `ceibo-shot` instead of `Ceibo Shot`.

The monitor is the one under the cursor. On Wayland: on GNOME with the extension it is the monitor under the pointer; without it or on other Wayland desktops it is the primary or first one. The code never uses `unsafe` (the workspace forbids it); OS access goes through safe crates.

## Where data is stored

| What | macOS | Linux | Windows |
| --- | --- | --- | --- |
| Settings (`settings.json`) | `~/Library/Application Support/dev.fcireza.ceiboshot/` | `~/.config/dev.fcireza.ceiboshot/` (or `$XDG_CONFIG_HOME/…`) | `%APPDATA%\dev.fcireza.ceiboshot\` |
| Screenshots | `~/Pictures/Ceibo Shot` or the chosen folder | `Pictures/Ceibo Shot` (the XDG Pictures folder) or the chosen folder | `Pictures\Ceibo Shot` or the chosen folder |
| Open at login | a LaunchAgent | a `~/.config/autostart/` entry | the per-user `Run` registry key |

The keys of `settings.json` and what happens to an unreadable file are in [Settings](settings.md#where-they-are-stored). Open at login is stored by the system, not only in the file.

## Privacy

Everything happens on your machine. Ceibo Shot uploads nothing, asks for no account, has no telemetry and makes no link. The only network connection it makes is with GitHub, for updates (a check for a new version, only if **Buscar al iniciar la app** is on or when you press **Buscar actualizaciones**, and its download when you press **Instalar y reiniciar**; it sends nothing about you), see [Install](install.md#update). Captures live in memory until you copy or save them. The only permission it asks for is Screen Recording on macOS (and, on Wayland, whatever your desktop asks for the portal; on GNOME Wayland it [grants itself the screenshot permission](#screenshot-permission-on-gnome-wayland)); it also sends system notifications if you leave them on.

## Identifiers worth knowing

| What | Value |
| --- | --- |
| App identifier | `dev.fcireza.ceiboshot` |
| GNOME extension | `ceibo-shot@fcireza.github.io` |
| Binary | `ceibo-shot` |
| Homebrew | cask (macOS) and formula (Linux) `ceibo-shot`, tap `fcireza/ceibo-shot` |
| AUR package | `ceibo-shot-bin` |
