# Platform status

Ceibo Shot is one Rust + Tauri 2 app on every system, with a GNOME Shell extension for the GNOME shortcut. See [How it works](es/how-it-works.md) for the architecture and [Troubleshooting](es/troubleshooting.md) for fixes (the interface and the user docs are in Spanish; `docs/en/` has the English pages).

| | macOS | Windows | Linux X11 | Linux Wayland | GNOME |
|---|---|---|---|---|---|
| App | Tauri 2, menu bar | Tauri 2, tray | Tauri 2, tray | Tauri 2, tray | Shell extension (panel button) |
| Capture | `xcap` (CoreGraphics), Screen Recording permission | `xcap` | `xcap` (xcb) | xdg-desktop-portal Screenshot, cropped to the monitor | same as the session it runs in (it runs `ceibo-shot --capture-at=X,Y,W,H[,NAME]`); on Wayland the extension takes the picture itself, silently and without the portal, also when the app asks for it |
| Global shortcut | yes, ⌥⌘S | yes, Ctrl+Alt+S | yes, Ctrl+Alt+S | no (Wayland forbids it); use the GNOME extension, the tray item or a desktop shortcut for `ceibo-shot --capture` | Ctrl+Alt+S, set in the extension preferences |
| Monitor captured | the one under the cursor | the one under the cursor | the one under the cursor | under the pointer on GNOME with the extension, else the primary or first one | follows the session |
| Selection, annotations, copy, save | yes | yes | yes | yes | n/a (opens the same overlay) |
| Settings window, tray menu | yes | yes | yes | yes | n/a |
| Missing permissions / requirements block | Screen Recording (`Faltan permisos`) | none | none | `xdg-desktop-portal`, GNOME extension on GNOME (`Faltan requisitos`) | n/a |
| In-app updates (Settings → Actualizaciones) | self-update outside Homebrew; Homebrew cask: shows `brew upgrade --cask ceibo-shot` | self-update (installer and portable) | checks; `.deb`/`.rpm` self-update through `pkexec` + their root helper (`/usr/lib/ceibo-shot/install-update`, with its own polkit action; it verifies the release signature and that the version is newer) + `apt-get`/`dnf`; Homebrew, AUR and tarball show the commands | same as X11 (on GNOME the new extension loads at the next login) | n/a |
| Open at login | LaunchAgent | `Run` registry key | `~/.config/autostart/` entry | `~/.config/autostart/` entry | n/a |
| Show the folder after saving | Finder, file selected | Explorer, file selected | file manager, folder | file manager, folder | n/a |
| Installers | `.dmg` and `.zip` (universal), Homebrew cask | NSIS `-setup.exe`, portable `.zip` | `.deb`, `.rpm`, `.tar.gz`, AUR, Homebrew formula | same as X11 | `.zip`; included in the `.deb`, `.rpm` and AUR packages and enabled once by the app on GNOME Wayland |
| Verified | tried by hand on a real Mac (v0.1.0, Homebrew install); built and tested in CI | built and tested in CI only | end to end under Xvfb (96 and 144 dpi); built and tested in CI; not tried on a real desktop | experimental: portal code covered by unit tests and real zbus errors in a container, never run in a real session | experimental: syntax, schema, lint and unit tests only; never loaded in a real GNOME Shell |

Linux baseline: glibc 2.36 or newer (Debian 12+, Ubuntu 24.04+, current Fedora and Arch). Ubuntu 22.04 is not supported: the release is built in `rust:1-bookworm` and `libspa` needs a newer PipeWire than 22.04 ships.

## Verified and experimental

- **Verified:** macOS (a real Mac, v0.1.0, installed with `brew install --cask ceibo-shot`; later changes such as Settings v2 were built and tested in CI, and checked in a running app only where noted in `odd/tasks/`).
- **Partly verified:** Linux X11, end to end in Xvfb only. Xvfb cannot emulate two RandR monitors, so multi-monitor X11 is covered by unit tests only.
- **Experimental, not verified on real machines** (built and tested in CI, in containers and with fakes; they may fail): **Wayland capture** (the portal), **Windows** (capture, shortcut, tray and the installers) and the **GNOME extension**. There is no switch to turn them on or off: they are part of the normal build and labelled experimental in the README, the install page and the release notes. If one fails, see [Troubleshooting](es/troubleshooting.md), or open an issue with your system, desktop, session and the version (`ceibo-shot --version`).

## Known gaps and technical debt

- **Wayland picks the monitor under the pointer only with the GNOME extension.** Wayland does not tell apps where the cursor is (tao reports 0,0), so the extension gives the GNOME Shell rectangle of that monitor (`--capture-at=X,Y,W,H[,NAME]`, or its answer to the app) and GTK puts the overlay fullscreen on it. Without the extension or on other Wayland desktops it is the primary or first monitor. The portal returns the whole desktop and the app crops it. Not verified in a real Wayland session.
- **Wayland capture is silent only with the GNOME extension.** The extension takes the picture inside GNOME Shell (temporary file in `$XDG_RUNTIME_DIR/ceibo-shot/`, deleted when read), for its own shortcut and button and for the app (tray, `--capture`). Without the extension the portal is used, and GNOME plays its sound and flashes, which the app cannot turn off. After a package update the new extension loads at the next login. Verified in a headless GNOME Shell 46 (aarch64 container), not on real hardware.
- **Wayland has no global shortcut of its own.** Registration "succeeds" but only fires while an X11 window has focus, so the app reports it as unavailable. GNOME has the extension; other desktops need a custom shortcut that runs `ceibo-shot --capture` (or the tray item).
- **The Wayland portal was never run in a real session.** On GNOME the app stores its own screenshot permission (see [How it works](en/how-it-works.md#screenshot-permission-on-gnome-wayland)). That grant, the first-use permission dialog on other desktops, the 30 s portal timeout and the fallback to `xcap`'s GNOME Shell / wlroots paths are untested for real. The portal writes the screenshot to a file (often in Pictures) that the app removes after reading it.
- **Windows was never run on a real PC.** The overlay uses borderless fullscreen on the monitor it was moved to (it covers the taskbar); the fullscreen runs while the window is hidden, so check on a real machine that it lands on the target monitor. The installer and the portable `.exe` are not code-signed (SmartScreen warns) and the WebView2 bootstrapper is downloaded at install time; NSIS is downloaded at build time (the build is retried up to 3 times).
- **GNOME extension:** never loaded in a real GNOME Shell, and the packaged install and the one-time enable by the app were never tried in one either. It targets GNOME 45 to 51 (X11 sessions exist up to GNOME 49; GNOME 50 and newer are Wayland only). On X11 both the app and the extension register Ctrl+Alt+S, so one of them has to be left off.
- **macOS signing:** the app is signed ad hoc and not notarized; macOS may ask for Screen Recording again after an update, and a `.dmg` needs the first-open approval (the Homebrew cask removes the quarantine flag).
- **Linux is x86_64 only:** the Linux packages and the Homebrew formula are x86_64; there is no aarch64 build. The macOS `.dmg` is universal (arm64 + x86_64).
- **Linux self-update not tried on a real desktop:** the polkit dialog, a real update of an installed `.deb` and the whole `.rpm` path are untested on real machines; openSUSE and other systems without `dnf` can only update the `.rpm` by hand.
- **Not tried on real machines:** a real Fedora install of the `.rpm` and a real Arch install of the AUR package.
- **Multi-monitor and mixed DPI** are covered by unit tests of the monitor matching (`ceibo-shot-core`); on X11, `xcap`'s global scale is undone to recover physical pixels, which is unverified on a real multi-monitor setup.

## Where each piece lives

| Piece | Path |
|---|---|
| Shared core (geometry, monitors, file names, settings, shortcuts, requirements, CLI) | `crates/ceibo-shot-core/src` |
| The app: overlay, capture backends, output, settings window, tray, shortcut, permission | `crates/ceibo-shot-app/src` |
| Overlay and Settings pages (HTML/CSS/JS, with Node tests) | `crates/ceibo-shot-app/ui` |
| GNOME Shell extension | `gnome-extension/` |
| Packaging and release scripts | `scripts/release/`, `packaging/`, `Formula/`, `Casks/` |
| Workflows | `.github/workflows/` |

Releases are described in [Releasing](RELEASING.md).
