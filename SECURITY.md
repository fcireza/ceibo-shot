# Security policy

Ceibo Shot is a personal open-source project. Report a vulnerability privately through [GitHub security advisories](https://github.com/fcireza/ceibo-shot/security/advisories/new) (Security → Report a vulnerability); do not open a public issue.

## Supported versions
Only the [latest release](https://github.com/fcireza/ceibo-shot/releases/latest) receives security fixes.

## What counts
Ceibo Shot captures your screen, so these are the areas where a report matters most:

- **No uploads:** the app never uploads anything and has no account or cloud. Anything that sends screenshots or data off the machine is a vulnerability.
- **Local files:** how captures are saved (folder, file names, overwriting, permissions) and how the clipboard and temporary files are handled; for example path traversal or reading or writing outside the chosen folder.
- **Update and release pipeline:** release artifacts ship with a SHA-256 checksum (`SHA256SUMS`); the release workflows, the Homebrew cask and formula, and the AUR package. Anything that lets someone ship or substitute a tampered build counts. The in-app updater installs only files signed with the key whose public half is in the app. On Linux it installs the `.deb` or `.rpm` as root through `pkexec` and `apt-get` or `dnf`, from a copy that only root can write (the verified bytes are piped to a fixed `/bin/sh` script that `pkexec` runs, which installs its own copy only if it has the SHA-256 of the verified bytes, so no process of the user can swap the package); the system's polkit dialog asks for the password and the app never sees it. Anything that lets another user or an unprivileged process swap that file or change what runs as root, installs an unverified one or gets the password counts.
- **GNOME extension:** on Wayland the extension spawns the app to capture. Anything that lets another process or user make it run something else, or capture without the user asking, counts. In a Wayland session the extension takes the picture of the monitor itself, without sound, flash or portal, and writes it to a temporary file in `$XDG_RUNTIME_DIR/ceibo-shot/` (directory 0700, file 0600); the app accepts only a file name, reads only a regular file directly in that directory and deletes it at once. Anything that lets another user read it, or makes the app read or delete a file elsewhere, counts.
- **Permissions:** the app asks the system only for what capture needs (Screen Recording on macOS, the desktop portal on Wayland). On GNOME Wayland the app grants itself the portal's screenshot permission for its own app id, because GNOME shows the permission dialog only to the focused app; it never overwrites a stored entry, a `no` included, and never stores one for the empty app id ([details and how to revoke it](docs/en/how-it-works.md#screenshot-permission-on-gnome-wayland)).

Out of scope: problems that need an already compromised account or machine, and unsupported (older) versions.
