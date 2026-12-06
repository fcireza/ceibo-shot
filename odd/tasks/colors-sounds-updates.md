# colors-sounds-updates: custom colors, notification sounds, updates and the macOS permission menu item
Features the user picked from the design review of design/ceibo-shot (01 capture overlay, 06 Settings sidebar iteration): free colors with the last ones used, sounds for notifications, in-app updates, and a tray item to grant the macOS Screen Recording permission. Parity per AGENTS.md (features and fixes on macOS, Linux X11, Linux Wayland, Windows). Previous plan: odd/tasks/ci-settings-v2.md (S12, L10-L14).

## Specs
- S1: Canvas comment on 01-captura.html #palette: "Mue gustaria el cuadro RGB para yo poder elegir los colores, ademas de los ultimo tres usados y el actaul". Picked to implement: "Colores libres + últimos usados" — the overlay color group shows the current color, the five presets, the last three used colors (kept across captures) and "Más colores", which opens a picker (saturation/brightness square, hue slider, hex field) as in design/ceibo-shot/01-captura.html.
- S2: Canvas comment on the Settings notices: "Seria Notificaciones, y colocaria si hacer sonido o no, en caso de que si seleccionar un sonido del sistema (elegible)". Picked: "Sonido en las notificaciones" — a Sonido on/off switch and, when on, a selectable system sound with a Probar button, in the shipped Settings (the card layout; the sidebar layout of 06 is not being implemented).
- S3: Canvas comment: "Agrega una opcion de Actualizar, si hay disponible indica eso. Puede ser manual, o que corra cada ves que se inicie la app". Picked: "Actualizaciones" — Buscar actualizaciones (manual) and "Buscar al iniciar la app"; states available (version, Instalar) / up to date / checking / error; an indicator when an update is available. Signing: "Generala vos y cargala en GitHub" with the private key kept "Solo en GitHub". Package-managed installs: "Avisar y mostrar el comando" — Homebrew, .deb and .rpm installs only show the version and the command (brew upgrade --cask ceibo-shot, apt, dnf); the .dmg, AppImage and Windows installs update themselves.
- S4: "Sí, agregar ítem \"Dar permiso de pantalla…\"" (ci-settings-v2 L10): a macOS tray item, shown while Screen Recording is missing, that requests it / opens the right System Settings pane. Linux and Windows have no such permission: not applicable there.
- S5: Second round of canvas comments (verbatim): 03-ajustes "Borrala"; 01 palette "Colores predefinidos": "Borra esta seccion"; 01 #recent "Estos son los mas usados, pero por default: red, white, black"; 01 toolbar: "Que me permita moverlo a donde yo quiera"; 06 nav: "Agrega un about sobre el proyecto, repo, licencia, desarrollado por...,"; 06 theme switch: "Dejalos como iconos"; 06 "Ceibo Shot 0.1.0": "quitalo"; 04 every menu-bar icon: "Click Izq. captura. Click Der. menu". S1 changes accordingly: no presets; the color group shows the current color, the most used colors (default red, white, black) and the custom picker; the overlay toolbar can be dragged anywhere.

## Tasks
- [ ] T1 (S3 signing) Generate the updater key pair, store the private key and its password as repository secrets, the public key in tauri.conf.json (route: parent)
- [ ] T2 (S1) Custom colors and last used colors in the overlay (route: worker)
- [ ] T3 (S2) Notification sounds (route: worker)
- [ ] T4 (S3) Updates: Tauri updater, release artifacts (latest.json, signatures), install-source detection, Settings UI and tray indicator (route: worker, after T3: both touch Settings)
- [ ] T6 (S5) Apply the second round of canvas comments to the design (route: worker)
- [ ] T5 (S4) macOS tray item "Dar permiso de pantalla…" (route: worker or inline)

## Log
- L1: Answers in the design review: implement "Colores libres + últimos usados, Sonido en las notificaciones, Actualizaciones"; keep commenting the design ("Sigo comentando", the design branch stays open). Updater signing: "Generala vos y cargala en GitHub"; key copy: "Solo en GitHub". Homebrew/.deb/.rpm: "Avisar y mostrar el comando". Branch feat/colors-sounds-updates stacked on design/sync-implemented.
- L2: T1 blocked: the harness safety policy refuses to handle the private key file; the user chose "La genero yo con tus comandos" (the user runs the commands and gives back only the public key).
- L3: T2 and T3 workers stopped on a quota error with partial, uncommitted work (ui/colors.js, colors.test.js, overlay changes; core/src/sound.rs, settings.rs); their spec changed with S5 before they finished.

