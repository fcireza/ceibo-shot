# Ceibo Shot for GNOME Shell

A GNOME Shell extension (GNOME 45 to 51; X11 sessions exist up to GNOME 49, GNOME 50 and newer are Wayland only) for [Ceibo Shot](../README.en.md):

- a panel button: click to capture, right click for a menu (**Capturar área**, **Ajustes del atajo…**; the extension's text is in Spanish like the app);
- a global shortcut, **Ctrl+Alt+S** by default, that works on Wayland too.

Both run `ceibo-shot --capture-at=X,Y,W,H[,NAME]` with the rectangle of the monitor under the pointer (plain `ceibo-shot --capture` if GNOME Shell reports none), which makes the running app open the capture overlay (or starts the app and captures). On Wayland the extension is the only way the app learns where the pointer is: without it or on other Wayland desktops it captures the primary or first monitor. The app must be installed, `ceibo-shot` must be in your `PATH` (otherwise the extension shows a notification asking you to install it), and new enough to know `--capture-at`: update the app and the extension together.

In a Wayland session the extension also takes the picture of that monitor itself (`Shell.Screenshot`, without the cursor): no sound, no flash, no portal. It writes a temporary PNG, readable only by you, in `$XDG_RUNTIME_DIR/ceibo-shot/` and passes its file name as `NAME`; the app deletes it as soon as it reads it, and the extension deletes it if the app cannot be started or exits with an error. If the picture cannot be taken, the app captures through the portal as usual. Without the extension GNOME plays its screenshot sound and flashes, which the app cannot turn off.

A capture started from the app itself (tray, `ceibo-shot --capture`) is just as silent: the app asks for the picture over D-Bus (`dev.fcireza.CeiboShot.Extension.TakePicture` at `/dev/fcireza/CeiboShot/Extension`, on `org.gnome.Shell`), exported only in a Wayland session while the extension is enabled. Only the process of the running app gets an answer; see [Security](../SECURITY.md) for the limit of that check. After updating the package (or the zip), GNOME Shell loads the new extension at the next login; until then those captures go through the portal.

GNOME only (Ubuntu, Fedora, Arch with GNOME). Installing the app: [Installation](../docs/en/install.md); problems: [Troubleshooting](../docs/en/troubleshooting.md#linux). macOS and Windows have no GNOME Shell; there the app's own menu bar / tray and global shortcut are used.

## With the packages

The `.deb`, the `.rpm` and the AUR package install the extension in `/usr/share/gnome-shell/extensions/ceibo-shot@fcireza.github.io`: nothing to install or run by hand. After installing, log out, log back in and open Ceibo Shot once. On GNOME Wayland the app enables it once, when GNOME Shell knows it; if you disable it later it stays disabled. It does not do so on X11 (see [two shortcuts](#x11-two-shortcuts)) or while user extensions are turned off.

A copy in `~/.local/share/gnome-shell/extensions` takes precedence over the packaged one and is not updated with the package. Remove it with `gnome-extensions uninstall ceibo-shot@fcireza.github.io`, then log out and back in.

The zip below is for the `.tar.gz` and Homebrew installs.

## Install from the release zip

```sh
gnome-extensions install --force ceibo-shot@fcireza.github.io.shell-extension.zip
```

On Wayland, log out and back in so GNOME Shell loads it (on X11 press `Alt+F2`, type `r`, Enter). Then:

```sh
gnome-extensions enable ceibo-shot@fcireza.github.io
```

## Install from source

```sh
gnome-extension/pack.sh /tmp/ceibo-shot-ext      # validates the schema, builds the zip
gnome-extensions install --force /tmp/ceibo-shot-ext/ceibo-shot@fcireza.github.io.shell-extension.zip
```

Then log out/in and enable it as above. `pack.sh` uses `gnome-extensions pack` when available and `zip` otherwise.

## Change the shortcut

Open the extension's preferences (the panel menu's **Ajustes del atajo…**, or `gnome-extensions prefs ceibo-shot@fcireza.github.io`) and type an accelerator such as `<Control><Alt>s`; press Apply. Or from a terminal:

With the packaged extension, the `--schemadir` below is `/usr/share/gnome-shell/extensions/ceibo-shot@fcireza.github.io/schemas`.

```sh
gsettings --schemadir ~/.local/share/gnome-shell/extensions/ceibo-shot@fcireza.github.io/schemas \
  set org.gnome.shell.extensions.ceibo-shot capture-shortcut "['<Super><Shift>s']"
# or: dconf write /org/gnome/shell/extensions/ceibo-shot/capture-shortcut "['<Super><Shift>s']"
```

An empty list (`[]`) disables the shortcut. This shortcut is independent of the one in the app's Settings.

## X11: two shortcuts

On X11 the app registers its own global shortcut (default Ctrl+Alt+S) and the extension registers one too, so both would fire. Disable one: change the extension's shortcut to `[]`, or change/disable the app's. If both fire anyway, the app ignores a second trigger while the overlay is open. On Wayland the app has no global shortcut, so only the extension's applies.

## Development

```sh
node --test gnome-extension/ceibo-shot@fcireza.github.io/capture.test.js
glib-compile-schemas --strict --dry-run gnome-extension/ceibo-shot@fcireza.github.io/schemas
```

Lint with the GNOME Shell ESLint rules (`eslint.config.mjs`; the tooling is pinned in `package.json` and `package-lock.json` and installed outside the checkout, like CI does):

```sh
export CEIBO_LINT_DEPS="$(mktemp -d)"
cp gnome-extension/package.json gnome-extension/package-lock.json "$CEIBO_LINT_DEPS/"
(cd "$CEIBO_LINT_DEPS" && npm ci --no-audit --no-fund)
(cd gnome-extension && "$CEIBO_LINT_DEPS/node_modules/.bin/eslint" --config eslint.config.mjs .)   # add --fix for the style findings
```

The pure logic (argv, the capture flow, error notices) is in `capture.js` and tested without GNOME; `extension.js` and `prefs.js` need a real GNOME Shell. The panel icon `icons/ceibo-shot.svg` is the color mark from `brand/svg/mark-color.svg` (the same color icon the app uses on every system).
