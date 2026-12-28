//! In-app updates as pure logic: where this copy was installed from, what to tell the person
//! about updating it, the version comparison, the update state the Settings pane draws and
//! the check that decides whether this build can update at all (a usable signing key).
//! No OS or network calls live here; the app crate owns them.

use serde::Serialize;

use crate::about::Link;
use crate::shortcut::Platform;

/// What the pane says while this build has no usable signing key (S1).
pub const DISABLED_MESSAGE: &str = "Las actualizaciones no están disponibles en esta compilación";

/// A Linux package format the app installs updates of.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum PackageKind {
    Deb,
    Rpm,
}

/// How this copy of the app was installed. Decided from the executable's real path only (no
/// `dpkg`, `rpm` or `brew` is run).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum InstallSource {
    /// Under a Homebrew prefix, Caskroom or Cellar. `cask` is true for a macOS cask.
    Homebrew { cask: bool },
    /// A binary in `/usr/bin` or `/usr/lib/ceibo-shot` without a package mark: the AUR package,
    /// or any other system wide copy that is not our `.deb` or `.rpm`.
    DistroPackage,
    /// Our `.deb` or `.rpm`: the app installs the update through the package manager.
    LinuxPackage(PackageKind),
    /// A macOS `.app` outside Homebrew, or Windows (installer or portable): the Tauri updater
    /// replaces it.
    SelfUpdating,
    /// A Linux tarball, or any place that is none of the above.
    Tarball,
}

/// What a package-managed or tarball install shows instead of an "Instalar" button.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Hint {
    pub text: String,
    /// Commands to run, one per line, to copy.
    pub commands: Vec<String>,
    /// The id of an `about::Link` to open (the Releases page), if the hint points there.
    pub link: Option<&'static str>,
}

impl InstallSource {
    /// The source for the executable at `exe` (its real path) on `os`.
    pub fn detect(exe: &str, os: Platform) -> InstallSource {
        let path = exe.replace('\\', "/");
        match os {
            Platform::Windows => InstallSource::SelfUpdating,
            Platform::MacOs | Platform::Linux => {
                if path.contains("/Caskroom/") {
                    InstallSource::Homebrew { cask: true }
                } else if path.contains("/Cellar/")
                    || path.starts_with("/opt/homebrew/")
                    || path.starts_with("/home/linuxbrew/.linuxbrew/")
                    || path.starts_with("/usr/local/Homebrew/")
                {
                    InstallSource::Homebrew { cask: false }
                } else if os == Platform::MacOs {
                    if path.contains(".app/Contents/") {
                        InstallSource::SelfUpdating
                    } else {
                        InstallSource::Tarball
                    }
                } else if path.starts_with("/usr/bin/") || path.starts_with("/usr/lib/ceibo-shot/")
                {
                    InstallSource::DistroPackage
                } else {
                    InstallSource::Tarball
                }
            }
        }
    }

    /// A cask copies the `.app` into /Applications, so its real path says nothing: when the
    /// Caskroom has an entry for the app (`caskroom_present`, a directory check by the app), a
    /// self-updating macOS copy belongs to Homebrew.
    pub fn with_caskroom(self, os: Platform, caskroom_present: bool) -> InstallSource {
        if os == Platform::MacOs && caskroom_present && self == InstallSource::SelfUpdating {
            InstallSource::Homebrew { cask: true }
        } else {
            self
        }
    }

    /// A stable name for the page.
    pub fn id(self) -> &'static str {
        match self {
            InstallSource::Homebrew { cask: true } => "homebrew-cask",
            InstallSource::Homebrew { cask: false } => "homebrew",
            InstallSource::DistroPackage => "distro",
            InstallSource::LinuxPackage(_) => "package",
            InstallSource::SelfUpdating => "self",
            InstallSource::Tarball => "tarball",
        }
    }

    /// Only these installs download and install an update themselves.
    pub fn self_updates(self) -> bool {
        matches!(
            self,
            InstallSource::SelfUpdating | InstallSource::LinuxPackage(_)
        )
    }

    /// Whether the app may ask the update endpoint for the latest version: every Linux copy, and
    /// on macOS and Windows the self-updating and Homebrew ones (not a bare binary).
    pub fn can_check(self, os: Platform) -> bool {
        os == Platform::Linux
            || matches!(
                self,
                InstallSource::SelfUpdating | InstallSource::Homebrew { .. }
            )
    }

    /// Only the `.deb` and `.rpm` builds carry a mark in the binary (the tarball, which Homebrew
    /// and the AUR install, is the unmarked one), so a system wide copy is a package only with
    /// its `mark`.
    pub fn with_package(self, os: Platform, mark: Option<PackageKind>) -> InstallSource {
        match mark {
            Some(kind) if os == Platform::Linux && self == InstallSource::DistroPackage => {
                InstallSource::LinuxPackage(kind)
            }
            _ => self,
        }
    }

    /// The `latest.json` entry to ask for, when the updater's own choice would find none: a Linux
    /// copy that is not our package reads the `.deb` one, only to learn the newest version.
    pub fn manifest_target(self, os: Platform) -> Option<&'static str> {
        (os == Platform::Linux && !self.self_updates()).then_some("linux-x86_64-deb")
    }

    /// What to tell the person about updating by hand; `latest` is the release the last check
    /// found, which the commands of a downloaded file need to work as pasted.
    pub fn hint(self, os: Platform, latest: Option<&str>) -> Option<Hint> {
        let releases = Some("releases");
        match self {
            InstallSource::SelfUpdating => None,
            InstallSource::Homebrew { cask } => Some(Hint {
                text: "Esta copia se instaló con Homebrew. Para actualizar, ejecutá:".into(),
                commands: vec![if cask {
                    "brew upgrade --cask ceibo-shot".into()
                } else {
                    "brew upgrade ceibo-shot".into()
                }],
                link: None,
            }),
            InstallSource::LinuxPackage(kind) => latest.map(|version| {
                let (extension, tool) = match kind {
                    PackageKind::Deb => ("deb", "apt"),
                    PackageKind::Rpm => ("rpm", "dnf"),
                };
                let file = release_file(version, extension);
                Hint {
                    text: "Para actualizar a mano, ejecutá en una terminal:".into(),
                    commands: vec![
                        download_command(version, &file),
                        format!("sudo {tool} install ./{file}"),
                    ],
                    link: releases,
                }
            }),
            InstallSource::DistroPackage => Some(Hint {
                text: "Esta copia no se actualiza sola. Si la instalaste desde el AUR (Arch), actualizala con:".into(),
                commands: vec![format!(
                    "cd \"$(mktemp -d)\" && git clone --depth 1 {} && cd ceibo-shot/packaging/aur && makepkg -si",
                    Link::Repository.url()
                )],
                link: releases,
            }),
            InstallSource::Tarball => Some(match latest {
                Some(version) if os == Platform::Linux => {
                    let file = release_file(version, "tar.gz");
                    Hint {
                        text: "Bajá y descomprimí la versión nueva, y reemplazá tu copia de ceibo-shot por la de esa carpeta:".into(),
                        commands: vec![download_command(version, &file), format!("tar -xzf {file}")],
                        link: releases,
                    }
                }
                _ => Hint {
                    text: "Bajá la versión nueva de Releases.".into(),
                    commands: Vec::new(),
                    link: releases,
                },
            }),
        }
    }
}

/// The name of a Linux asset of release `version`.
fn release_file(version: &str, extension: &str) -> String {
    format!("ceibo-shot-{version}-linux-x86_64.{extension}")
}

fn download_command(version: &str, file: &str) -> String {
    format!("wget {}/download/v{version}/{file}", releases_url())
}

/// What `pkexec` runs as root with the package on its standard input. The package only ever
/// exists in a folder that root created (`umask 077`), so what was verified is what gets
/// installed: no process of the user can swap it while the dialog is open. `$1` is `deb` or
/// `rpm` and `$2` the SHA-256 of the verified bytes, checked on root's own copy: until then a
/// process of the same user could feed other bytes to the pipe. The package manager waits for
/// another one that holds the lock, and writes to a file: the app may quit in the middle. Its own failures never exit 126 or 127, which are
/// `pkexec`'s; otherwise it ends with the package manager's code.
const INSTALL_SCRIPT: &str = r#"
umask 077
export DEBIAN_FRONTEND=noninteractive
case $1 in
deb | rpm) ;;
*) exit 64 ;;
esac
directory=$(mktemp -d /tmp/ceibo-shot-update.XXXXXXXX) || exit 73
trap 'rm -rf "$directory"' EXIT
trap 'exit 75' HUP INT TERM
package=$directory/ceibo-shot.$1
cat > "$package" || { echo "no se pudo guardar el paquete" >&2; exit 74; }
echo "$2  $package" | /usr/bin/sha256sum --check --status || { echo "el paquete que llegó no es el verificado" >&2; exit 65; }
umask 022
case $1 in
deb) tool=/usr/bin/apt-get ;;
rpm) tool=/usr/bin/dnf ;;
esac
[ -x "$tool" ] || { echo "falta $tool" >&2; exit 69; }
case $1 in
deb) /usr/bin/apt-get -o DPkg::Lock::Timeout=120 install -y --no-remove "$package" ;;
rpm) /usr/bin/dnf install -y "$package" ;;
esac < /dev/null > "$directory/log" 2>&1
status=$?
cat "$directory/log" >&2
case $status in
126 | 127) exit 70 ;;
esac
exit "$status"
"#;

/// The arguments for `pkexec` that install the package with this `sha256` (hex), piped to it, with the
/// package manager, which resolves new dependencies. `--disable-internal-agent` keeps pkexec
/// from asking for the password on a terminal: without the system's dialog it just fails.
pub fn package_install_args(kind: PackageKind, sha256: &str) -> Vec<String> {
    let kind = match kind {
        PackageKind::Deb => "deb",
        PackageKind::Rpm => "rpm",
    };
    [
        "--disable-internal-agent",
        "/bin/sh",
        "-c",
        INSTALL_SCRIPT,
        // The script's `$0`.
        "ceibo-shot-install",
        kind,
        sha256,
    ]
    .map(str::to_string)
    .to_vec()
}

/// Why `pkexec` (or the script it ran) did not end well: `code` is its exit code,
/// `stderr` what it printed. 126 and 127 are pkexec's own.
pub fn package_install_failure(code: Option<i32>, stderr: &str) -> String {
    match code {
        Some(126) => "cancelaste el pedido de contraseña".into(),
        Some(127) => {
            "no hubo autorización: hace falta la ventana de contraseña del sistema (polkit)".into()
        }
        Some(code) => {
            let last = stderr.lines().map(str::trim).rfind(|l| !l.is_empty());
            let base = format!("la instalación terminó con código {code}");
            match last {
                Some(line) => format!("{base}: {line}"),
                None => base,
            }
        }
        None => "la instalación se interrumpió".into(),
    }
}

/// What the installed state adds: GNOME Shell on Wayland loads the package's new extension only
/// at the next login.
pub fn installed_note(source: InstallSource, wayland: bool, gnome: bool) -> Option<&'static str> {
    (matches!(source, InstallSource::LinuxPackage(_)) && wayland && gnome)
        .then_some("Cerrá sesión y volvé a entrar para cargar la extensión de GNOME nueva.")
}

/// Where Releases lives, for the docs and the tests: the same URL as `about::Link`.
pub fn releases_url() -> &'static str {
    Link::Releases.url()
}

/// `X.Y.Z` as numbers plus the `-pre` identifiers (empty for a release); a leading `v` is allowed
/// and `+build` metadata is dropped (semver: it never changes precedence). `None` for anything else.
fn parse_version(text: &str) -> Option<([u64; 3], Option<Vec<String>>)> {
    let t = text.trim();
    let t = t.strip_prefix('v').unwrap_or(t);
    let t = t.split('+').next().unwrap_or(t);
    let (core, pre) = match t.split_once('-') {
        Some((core, pre)) if !pre.is_empty() => {
            (core, Some(pre.split('.').map(str::to_string).collect()))
        }
        Some(_) => return None,
        None => (t, None),
    };
    let mut parts = core.split('.');
    let mut nums = [0u64; 3];
    for slot in &mut nums {
        let p = parts.next()?;
        if p.is_empty() || !p.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        *slot = p.parse().ok()?;
    }
    if parts.next().is_some() {
        return None;
    }
    Some((nums, pre))
}

/// Semver precedence of two prerelease identifier lists: numeric identifiers by value (and below
/// text ones), text ones as text, and the longer list wins when the common ones are equal.
fn pre_cmp(a: &[String], b: &[String]) -> std::cmp::Ordering {
    use std::cmp::Ordering;
    for (x, y) in a.iter().zip(b) {
        let ord = match (x.parse::<u64>(), y.parse::<u64>()) {
            (Ok(n), Ok(m)) => n.cmp(&m),
            (Ok(_), Err(_)) => Ordering::Less,
            (Err(_), Ok(_)) => Ordering::Greater,
            (Err(_), Err(_)) => x.cmp(y),
        };
        if ord != Ordering::Equal {
            return ord;
        }
    }
    a.len().cmp(&b.len())
}

/// Whether `candidate` is a newer version than `current` by semver precedence. Anything that
/// is not a version is never newer.
pub fn is_newer(current: &str, candidate: &str) -> bool {
    let (Some((c, c_pre)), Some((n, n_pre))) = (parse_version(current), parse_version(candidate))
    else {
        return false;
    };
    if n != c {
        return n > c;
    }
    match (c_pre, n_pre) {
        (None, _) => false,
        (Some(_), None) => true,
        (Some(a), Some(b)) => pre_cmp(&a, &b) == std::cmp::Ordering::Less,
    }
}

/// What the Updates pane shows.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "state", rename_all = "snake_case")]
pub enum UpdateState {
    /// This build cannot update (no usable signing key) or this install has no way to ask.
    Disabled,
    Checking,
    UpToDate,
    Available {
        version: String,
        notes: Option<String>,
    },
    /// Downloading and installing a self-updating install.
    Installing,
    /// Installed; the app has to restart to run it.
    Installed {
        version: String,
    },
    Error {
        message: String,
    },
}

impl UpdateState {
    /// Whether a check may start now: not while disabled, checking or installing.
    pub fn can_start_check(&self) -> bool {
        !matches!(
            self,
            UpdateState::Disabled
                | UpdateState::Checking
                | UpdateState::Installing
                // The restart prompt stays until the app restarts: a new check would replace it
                // and offer the same release again.
                | UpdateState::Installed { .. }
        )
    }

    /// Whether installing `release_version` is allowed now, running `current`: only from the
    /// Available state, and only for a release that is newer than the running version by semver
    /// precedence. The updater's signature check is the trust boundary; this is the second,
    /// independent check, so a replayed or rolled-back answer cannot downgrade the app.
    pub fn install_check(&self, current: &str, release_version: &str) -> Result<(), &'static str> {
        if !self.can_start_install() {
            return Err("No hay una actualización para instalar: buscá de nuevo.");
        }
        if !is_newer(current, release_version) {
            return Err("Esa versión no es más nueva que la instalada: no se instala.");
        }
        Ok(())
    }

    /// Whether "Instalar" may start now: only an available update.
    pub fn can_start_install(&self) -> bool {
        matches!(self, UpdateState::Available { .. })
    }

    /// The state after an install that never finished (the task was dropped or panicked), so
    /// the pane is not stuck on "Instalando" and a new check may start.
    pub fn interrupted() -> UpdateState {
        UpdateState::Error {
            message: "La instalación se interrumpió. Probá de nuevo.".into(),
        }
    }

    /// The state after a check of `current`: what the endpoint answered (`Ok(None)` when it
    /// has nothing newer, `Ok(Some((version, notes)))` for a release) or why it failed. A
    /// release that is not newer than `current` counts as up to date.
    pub fn from_check(
        current: &str,
        found: Result<Option<(String, Option<String>)>, String>,
    ) -> UpdateState {
        match found {
            Err(detail) => UpdateState::Error {
                message: format!(
                    "No se pudo buscar actualizaciones ({}). Probá de nuevo más tarde.",
                    detail.trim()
                ),
            },
            Ok(Some((version, notes))) if is_newer(current, &version) => UpdateState::Available {
                version,
                notes: notes
                    .map(|n| n.trim().to_string())
                    .filter(|n| !n.is_empty()),
            },
            Ok(_) => UpdateState::UpToDate,
        }
    }

    /// The state after downloading and installing `version`.
    pub fn from_install(version: &str, result: Result<(), String>) -> UpdateState {
        match result {
            Ok(()) => UpdateState::Installed {
                version: version.to_string(),
            },
            Err(detail) => UpdateState::Error {
                message: format!(
                    "No se pudo instalar la actualización ({}). Probá de nuevo más tarde.",
                    detail.trim()
                ),
            },
        }
    }

    /// The version of an available update (for the tray and the sidebar).
    pub fn available_version(&self) -> Option<&str> {
        match self {
            UpdateState::Available { version, .. } => Some(version),
            _ => None,
        }
    }
}

/// Everything the Updates pane needs.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Info {
    pub version: String,
    /// [`InstallSource::id`].
    pub source: &'static str,
    pub hint: Option<Hint>,
    /// [`installed_note`], set by the app.
    pub installed_note: Option<&'static str>,
    /// This build has a usable signing key.
    pub enabled: bool,
    /// "Buscar actualizaciones" works.
    pub can_check: bool,
    /// "Instalar" works.
    pub can_install: bool,
    pub disabled_message: &'static str,
    pub state: UpdateState,
}

impl Info {
    pub fn new(
        version: &str,
        source: InstallSource,
        os: Platform,
        enabled: bool,
        state: UpdateState,
        latest: Option<&str>,
    ) -> Info {
        // A package installs by itself: the manual commands are for when that failed.
        let manual = !matches!(source, InstallSource::LinuxPackage(_))
            || matches!(state, UpdateState::Error { .. });
        Info {
            version: version.to_string(),
            source: source.id(),
            hint: manual.then(|| source.hint(os, latest)).flatten(),
            installed_note: None,
            enabled,
            can_check: enabled && source.can_check(os),
            can_install: enabled && source.self_updates(),
            disabled_message: DISABLED_MESSAGE,
            state,
        }
    }
}

/// The state a launch starts in: disabled without a usable key or without a way to ask.
pub fn initial_state(enabled: bool, source: InstallSource, os: Platform) -> UpdateState {
    if enabled && source.can_check(os) {
        UpdateState::UpToDate
    } else {
        UpdateState::Disabled
    }
}

/// Whether the startup check runs: the setting is on, this build can update and the install
/// can ask, and no check ran yet in this launch.
pub fn startup_check_due(
    setting_on: bool,
    enabled: bool,
    source: InstallSource,
    os: Platform,
    already_ran: bool,
) -> bool {
    setting_on && enabled && source.can_check(os) && !already_ran
}

/// Standard base64 (padding optional) to bytes; `None` for anything else.
fn base64_decode(text: &str) -> Option<Vec<u8>> {
    let mut out = Vec::new();
    let (mut acc, mut bits) = (0u32, 0u32);
    for b in text.trim_end_matches('=').bytes() {
        let v = match b {
            b'A'..=b'Z' => b - b'A',
            b'a'..=b'z' => b - b'a' + 26,
            b'0'..=b'9' => b - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            _ => return None,
        };
        acc = (acc << 6) | u32::from(v);
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((acc >> bits) as u8);
            acc &= (1 << bits) - 1;
        }
    }
    Some(out)
}

/// Whether `configured` (the `plugins.updater.pubkey` of `tauri.conf.json`: the base64 of a
/// minisign public key file) is a real key and not empty or a placeholder. The updater is only
/// started with one, so a build without the key still starts and works.
pub fn pubkey_usable(configured: &str) -> bool {
    let Some(file) = base64_decode(configured.trim()).and_then(|b| String::from_utf8(b).ok())
    else {
        return false;
    };
    // The key line is the second line: "Ed", an 8-byte key id and the 32-byte key.
    let Some(line) = file.lines().map(str::trim).filter(|l| !l.is_empty()).nth(1) else {
        return false;
    };
    matches!(base64_decode(line), Some(k) if k.len() == 42 && k.starts_with(b"Ed"))
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use Platform::{Linux, MacOs, Windows};

    /// A throwaway minisign public key file (from the updater crate's own tests), base64 of
    /// the file as `tauri signer generate` prints it.
    const KEY_FILE: &str = "untrusted comment: minisign public key: A49EF4746FA6E6D7\nRWTX5qZvdPSepDGWg2bz8n6ArQnBMwgQK1geVosorcbLzcunD+KJ+cYe";

    fn b64(bytes: &[u8]) -> String {
        const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
        let mut s = String::new();
        for chunk in bytes.chunks(3) {
            let n =
                chunk.iter().fold(0u32, |a, b| a << 8 | u32::from(*b)) << (8 * (3 - chunk.len()));
            for i in 0..=chunk.len() {
                s.push(T[((n >> (18 - 6 * i)) & 63) as usize] as char);
            }
            for _ in chunk.len()..3 {
                s.push('=');
            }
        }
        s
    }

    #[test]
    fn homebrew_paths_are_detected_with_their_kind() {
        let cask = InstallSource::Homebrew { cask: true };
        let formula = InstallSource::Homebrew { cask: false };
        for (path, os, want) in [
            (
                "/opt/homebrew/Caskroom/ceibo-shot/0.2.0/Ceibo Shot.app/Contents/MacOS/ceibo-shot",
                MacOs,
                cask,
            ),
            (
                "/usr/local/Caskroom/ceibo-shot/0.2.0/Ceibo Shot.app/Contents/MacOS/ceibo-shot",
                MacOs,
                cask,
            ),
            (
                "/opt/homebrew/Cellar/ceibo-shot/0.2.0/bin/ceibo-shot",
                MacOs,
                formula,
            ),
            (
                "/usr/local/Cellar/ceibo-shot/0.2.0/bin/ceibo-shot",
                MacOs,
                formula,
            ),
            (
                "/home/linuxbrew/.linuxbrew/Cellar/ceibo-shot/0.2.0/bin/ceibo-shot",
                Linux,
                formula,
            ),
            ("/home/linuxbrew/.linuxbrew/bin/ceibo-shot", Linux, formula),
        ] {
            assert_eq!(InstallSource::detect(path, os), want, "{path}");
        }
    }

    #[test]
    fn distro_packages_live_in_usr_bin_or_usr_lib() {
        for path in ["/usr/bin/ceibo-shot", "/usr/lib/ceibo-shot/ceibo-shot"] {
            assert_eq!(
                InstallSource::detect(path, Linux),
                InstallSource::DistroPackage,
                "{path}"
            );
        }
        // The same paths are not a distro package elsewhere.
        assert_eq!(
            InstallSource::detect("/usr/bin/ceibo-shot", MacOs),
            InstallSource::Tarball
        );
    }

    #[test]
    fn a_tarball_or_an_unknown_place_is_the_tarball_source() {
        for path in [
            "/home/ana/ceibo-shot/ceibo-shot",
            "/opt/ceibo-shot/ceibo-shot",
            "/usr/local/bin/ceibo-shot",
            "/usr/binary/ceibo-shot",
            "",
        ] {
            assert_eq!(
                InstallSource::detect(path, Linux),
                InstallSource::Tarball,
                "{path}"
            );
        }
        assert_eq!(
            InstallSource::detect("/Users/a/target/debug/ceibo-shot", MacOs),
            InstallSource::Tarball
        );
    }

    #[test]
    fn a_macos_app_outside_homebrew_and_windows_update_themselves() {
        assert_eq!(
            InstallSource::detect(
                "/Applications/Ceibo Shot.app/Contents/MacOS/ceibo-shot",
                MacOs
            ),
            InstallSource::SelfUpdating
        );
        for path in [
            r"C:\Users\Ana\AppData\Local\Ceibo Shot\ceibo-shot.exe",
            r"C:\Program Files\Ceibo Shot\ceibo-shot.exe",
            r"D:\portable\ceibo-shot.exe",
        ] {
            assert_eq!(
                InstallSource::detect(path, Windows),
                InstallSource::SelfUpdating,
                "{path}"
            );
        }
    }

    #[test]
    fn a_caskroom_entry_makes_a_macos_app_a_cask_install() {
        let s = InstallSource::SelfUpdating;
        assert_eq!(
            s.with_caskroom(MacOs, true),
            InstallSource::Homebrew { cask: true }
        );
        assert_eq!(s.with_caskroom(MacOs, false), s);
        assert_eq!(s.with_caskroom(Windows, true), s);
        assert_eq!(
            InstallSource::Tarball.with_caskroom(MacOs, true),
            InstallSource::Tarball
        );
    }

    const DEB: InstallSource = InstallSource::LinuxPackage(PackageKind::Deb);
    const RPM: InstallSource = InstallSource::LinuxPackage(PackageKind::Rpm);
    const ALL: [InstallSource; 7] = [
        InstallSource::Homebrew { cask: true },
        InstallSource::Homebrew { cask: false },
        InstallSource::DistroPackage,
        DEB,
        RPM,
        InstallSource::SelfUpdating,
        InstallSource::Tarball,
    ];

    #[test]
    fn only_a_marked_binary_in_the_system_folders_is_a_deb_or_rpm_install() {
        let system = InstallSource::DistroPackage;
        assert_eq!(system.with_package(Linux, Some(PackageKind::Deb)), DEB);
        assert_eq!(system.with_package(Linux, Some(PackageKind::Rpm)), RPM);
        // An AUR copy lives in /usr/bin too, with the unmarked binary of the tarball.
        assert_eq!(system.with_package(Linux, None), system);
        // A marked binary anywhere else (or in Homebrew) is not the installed package.
        for s in ALL.into_iter().filter(|s| *s != system) {
            assert_eq!(s.with_package(Linux, Some(PackageKind::Deb)), s, "{s:?}");
        }
        assert_eq!(system.with_package(Windows, Some(PackageKind::Deb)), system);
        assert_eq!(system.with_package(MacOs, Some(PackageKind::Deb)), system);
    }

    #[test]
    fn packages_and_self_updating_installs_install_and_every_linux_copy_checks() {
        for s in ALL {
            assert_eq!(
                s.self_updates(),
                [InstallSource::SelfUpdating, DEB, RPM].contains(&s),
                "{s:?}"
            );
            assert!(s.can_check(Linux), "{s:?}");
        }
        for os in [MacOs, Windows] {
            assert!(InstallSource::SelfUpdating.can_check(os));
            assert!(InstallSource::Homebrew { cask: true }.can_check(os));
            assert!(!InstallSource::Tarball.can_check(os));
            assert!(!InstallSource::DistroPackage.can_check(os));
        }
    }

    #[test]
    fn linux_copies_without_their_own_package_read_the_deb_entry_to_learn_the_version() {
        for s in ALL {
            let want = (!s.self_updates()).then_some("linux-x86_64-deb");
            assert_eq!(s.manifest_target(Linux), want, "{s:?}");
            // macOS and Windows keep the updater's own lookup.
            assert_eq!(s.manifest_target(MacOs), None, "{s:?}");
            assert_eq!(s.manifest_target(Windows), None, "{s:?}");
        }
    }

    const DL: &str = "https://github.com/fcireza/ceibo-shot/releases/download/v0.6.0";

    #[test]
    fn a_deb_or_rpm_hint_downloads_the_real_file_and_installs_it() {
        for (s, ext, tool) in [(DEB, "deb", "apt"), (RPM, "rpm", "dnf")] {
            let hint = s.hint(Linux, Some("0.6.0")).unwrap();
            let file = format!("ceibo-shot-0.6.0-linux-x86_64.{ext}");
            assert_eq!(
                hint.commands,
                [
                    format!("wget {DL}/{file}"),
                    format!("sudo {tool} install ./{file}")
                ]
            );
            assert_eq!(hint.link, Some("releases"));
            // Without a known version there is nothing that would work as pasted.
            assert_eq!(s.hint(Linux, None), None);
        }
    }

    #[test]
    fn a_linux_tarball_hint_downloads_and_unpacks_the_real_file() {
        let hint = InstallSource::Tarball.hint(Linux, Some("0.6.0")).unwrap();
        assert_eq!(
            hint.commands,
            [
                format!("wget {DL}/ceibo-shot-0.6.0-linux-x86_64.tar.gz"),
                "tar -xzf ceibo-shot-0.6.0-linux-x86_64.tar.gz".to_string()
            ]
        );
        assert_eq!(hint.link, Some("releases"));
        let unknown = InstallSource::Tarball.hint(Linux, None).unwrap();
        assert!(unknown.commands.is_empty());
        assert_eq!(unknown.link, Some("releases"));
    }

    #[test]
    fn a_system_copy_without_a_package_mark_is_told_how_to_rebuild_the_aur_package() {
        for latest in [None, Some("0.6.0")] {
            let hint = InstallSource::DistroPackage.hint(Linux, latest).unwrap();
            assert_eq!(
                hint.commands,
                ["cd \"$(mktemp -d)\" && git clone --depth 1 https://github.com/fcireza/ceibo-shot && cd ceibo-shot/packaging/aur && makepkg -si"]
            );
            assert!(hint.text.contains("AUR"));
            assert_eq!(hint.link, Some("releases"));
        }
    }

    #[test]
    fn the_homebrew_and_macos_hints_stay_as_they_were() {
        for os in [MacOs, Linux] {
            assert_eq!(InstallSource::SelfUpdating.hint(os, Some("0.6.0")), None);
            let cask = InstallSource::Homebrew { cask: true }
                .hint(os, Some("0.6.0"))
                .unwrap();
            assert_eq!(cask.commands, ["brew upgrade --cask ceibo-shot"]);
            assert_eq!(cask.link, None);
            let formula = InstallSource::Homebrew { cask: false }
                .hint(os, None)
                .unwrap();
            assert_eq!(formula.commands, ["brew upgrade ceibo-shot"]);
        }
        let tar = InstallSource::Tarball.hint(MacOs, Some("0.6.0")).unwrap();
        assert_eq!(tar.text, "Bajá la versión nueva de Releases.");
        assert!(tar.commands.is_empty());
        // The link id is one the app can open.
        assert_eq!(Link::from_id("releases"), Some(Link::Releases));
        assert_eq!(
            releases_url(),
            "https://github.com/fcireza/ceibo-shot/releases"
        );
    }

    #[test]
    fn a_package_is_piped_to_a_fixed_root_script_through_polkit_only() {
        let scripts: Vec<String> = [(PackageKind::Deb, "deb"), (PackageKind::Rpm, "rpm")]
            .into_iter()
            .map(|(kind, name)| {
                let mut args = package_install_args(kind, "digest");
                let script = args.remove(3);
                assert_eq!(
                    args,
                    [
                        "--disable-internal-agent",
                        "/bin/sh",
                        "-c",
                        "ceibo-shot-install",
                        name,
                        "digest"
                    ]
                );
                script
            })
            .collect();
        // One constant: only the two arguments change.
        assert_eq!(scripts[0], scripts[1]);
        for part in [
            "umask 077",
            "umask 022",
            "mktemp -d",
            "/usr/bin/sha256sum --check",
            "DEBIAN_FRONTEND=noninteractive",
            "/usr/bin/apt-get -o DPkg::Lock::Timeout=120 install -y --no-remove \"$package\"",
            "> \"$directory/log\" 2>&1",
            "/usr/bin/dnf install -y \"$package\"",
        ] {
            assert!(scripts[0].contains(part), "{part}");
        }
    }

    /// Only input the script must reject: it ends before any package manager runs.
    #[cfg(target_os = "linux")]
    #[test]
    fn the_root_script_installs_only_the_verified_bytes_of_a_known_kind() {
        use std::io::Write;
        use std::process::{Command, Stdio};
        let run = |args: &[String], input: &[u8]| {
            let mut child = Command::new(&args[1])
                .args(&args[2..])
                .stdin(Stdio::piped())
                .stdout(Stdio::piped())
                .stderr(Stdio::piped())
                .spawn()
                .unwrap();
            // An unknown kind ends without reading.
            let _ = child.stdin.take().unwrap().write_all(input);
            child.wait_with_output().unwrap()
        };
        /// SHA-256 of `verified`.
        const VERIFIED: &str = "1c34f88707b55e6104c4eb20e71ffa3d33e414b71ef689a15fad0640d0ac58cb";
        for kind in [PackageKind::Deb, PackageKind::Rpm] {
            // Cut short, and swapped by other bytes of the same length.
            for input in [b"verif".as_slice(), b"swapped!"] {
                let output = run(&package_install_args(kind, VERIFIED), input);
                assert_eq!(output.status.code(), Some(65));
                assert_eq!(
                    String::from_utf8_lossy(&output.stderr),
                    "el paquete que llegó no es el verificado\n"
                );
            }
        }
        let mut args = package_install_args(PackageKind::Deb, VERIFIED);
        args[5] = "exe".into();
        assert_eq!(run(&args, b"short").status.code(), Some(64));
    }

    #[test]
    fn a_failed_package_install_says_what_happened() {
        assert_eq!(
            package_install_failure(Some(126), ""),
            "cancelaste el pedido de contraseña"
        );
        assert_eq!(
            package_install_failure(Some(127), "Error getting authority"),
            "no hubo autorización: hace falta la ventana de contraseña del sistema (polkit)"
        );
        assert_eq!(
            package_install_failure(Some(100), "Reading...\nE: Could not get lock\n\n"),
            "la instalación terminó con código 100: E: Could not get lock"
        );
        assert_eq!(
            package_install_failure(Some(1), ""),
            "la instalación terminó con código 1"
        );
        assert_eq!(
            package_install_failure(None, ""),
            "la instalación se interrumpió"
        );
    }

    #[test]
    fn only_a_package_update_on_gnome_wayland_asks_to_log_in_again() {
        for s in ALL {
            let want = [DEB, RPM].contains(&s).then_some(
                "Cerrá sesión y volvé a entrar para cargar la extensión de GNOME nueva.",
            );
            assert_eq!(installed_note(s, true, true), want, "{s:?}");
            assert_eq!(installed_note(s, false, true), None, "{s:?}");
            assert_eq!(installed_note(s, true, false), None, "{s:?}");
        }
    }

    #[test]
    fn a_package_shows_the_manual_commands_only_after_an_error() {
        let info = |state| Info::new("0.5.0", DEB, Linux, true, state, Some("0.6.0"));
        let available = info(UpdateState::Available {
            version: "0.6.0".into(),
            notes: None,
        });
        assert!(available.can_check && available.can_install);
        assert_eq!(available.hint, None);
        for state in [
            UpdateState::UpToDate,
            UpdateState::Checking,
            UpdateState::Installing,
            UpdateState::Installed {
                version: "0.6.0".into(),
            },
        ] {
            assert_eq!(info(state).hint, None);
        }
        let failed = info(UpdateState::Error {
            message: "x".into(),
        });
        assert_eq!(failed.hint, DEB.hint(Linux, Some("0.6.0")));
    }

    #[test]
    fn build_metadata_is_ignored_and_prereleases_are_ordered() {
        // Semver: +build does not change precedence.
        assert!(!is_newer("0.3.0", "0.3.0+5"));
        assert!(!is_newer("0.3.0+5", "0.3.0"));
        assert!(is_newer("0.3.0+5", "0.3.1"));
        // A release is newer than its prereleases, never the other way round.
        assert!(is_newer("0.3.0-beta.1", "0.3.0"));
        assert!(!is_newer("0.3.0", "0.3.0-beta.2"));
        // Prereleases of the same version: numeric identifiers by value, others as text.
        assert!(is_newer("0.3.0-beta.1", "0.3.0-beta.2"));
        assert!(is_newer("0.3.0-beta.2", "0.3.0-beta.10"));
        assert!(is_newer("0.3.0-alpha", "0.3.0-beta"));
        assert!(!is_newer("0.3.0-beta.2", "0.3.0-beta.1"));
        assert!(!is_newer("0.3.0-beta.1", "0.3.0-beta.1"));
        // More identifiers win over fewer when the common ones are equal.
        assert!(is_newer("0.3.0-beta", "0.3.0-beta.1"));
    }

    #[test]
    fn a_finished_install_keeps_its_restart_prompt_until_the_app_restarts() {
        let installed = UpdateState::Installed {
            version: "1.0.0".into(),
        };
        assert!(!installed.can_start_check());
    }

    #[test]
    fn an_interrupted_install_ends_in_an_error_and_allows_a_new_check() {
        let s = UpdateState::interrupted();
        assert!(matches!(s, UpdateState::Error { .. }));
        assert!(s.can_start_check());
    }

    #[test]
    fn an_install_rechecks_that_the_release_is_newer_than_the_running_version() {
        let available = UpdateState::Available {
            version: "0.5.0".into(),
            notes: None,
        };
        assert_eq!(available.install_check("0.4.0", "0.5.0"), Ok(()));
        // The signature is the trust boundary, but the version is checked again at install time:
        // an equal or older release (a replayed or rolled-back answer) is refused.
        assert!(available.install_check("0.5.0", "0.5.0").is_err());
        assert!(available.install_check("0.5.0", "0.4.9").is_err());
        assert!(available.install_check("0.5.0", "not a version").is_err());
        // And only from the Available state.
        for s in [
            UpdateState::Disabled,
            UpdateState::Checking,
            UpdateState::UpToDate,
            UpdateState::Installing,
            UpdateState::Error {
                message: "x".into(),
            },
        ] {
            assert!(s.install_check("0.4.0", "0.5.0").is_err(), "{s:?}");
        }
    }

    #[test]
    fn only_an_available_update_may_start_an_install() {
        let available = UpdateState::Available {
            version: "1.0.0".into(),
            notes: None,
        };
        assert!(available.can_start_install());
        for s in [
            UpdateState::Disabled,
            UpdateState::Checking,
            UpdateState::UpToDate,
            UpdateState::Installing,
            UpdateState::Installed {
                version: "1.0.0".into(),
            },
            UpdateState::Error {
                message: "x".into(),
            },
        ] {
            assert!(!s.can_start_install(), "{s:?}");
        }
    }

    #[test]
    fn versions_compare_numerically() {
        assert!(is_newer("0.2.0", "0.10.0"));
        assert!(is_newer("0.2.9", "0.3.0"));
        assert!(is_newer("1.9.9", "2.0.0"));
        assert!(is_newer("0.2.0", "v0.2.1"));
        assert!(!is_newer("0.2.0", "0.2.0"));
        assert!(!is_newer("0.3.0", "0.2.9"));
        assert!(!is_newer("0.10.0", "0.9.0"));
        // A pre-release is older than its release.
        assert!(is_newer("0.3.0-beta.1", "0.3.0"));
        assert!(!is_newer("0.3.0", "0.3.0-beta.1"));
        // Not versions: never newer.
        for bad in ["", "latest", "1.2", "1.2.3.4", "1..3", "a.b.c", "-1.0.0"] {
            assert!(!is_newer("0.2.0", bad), "{bad:?}");
            assert!(!is_newer(bad, "9.9.9"), "{bad:?}");
        }
    }

    #[test]
    fn a_check_ends_in_available_up_to_date_or_error() {
        let found = |v: &str, n: Option<&str>| Ok(Some((v.to_string(), n.map(str::to_string))));
        assert_eq!(
            UpdateState::from_check("0.2.0", found("0.3.0", Some("  Novedades \n"))),
            UpdateState::Available {
                version: "0.3.0".into(),
                notes: Some("Novedades".into())
            }
        );
        assert_eq!(
            UpdateState::from_check("0.2.0", found("0.3.0", Some("  "))),
            UpdateState::Available {
                version: "0.3.0".into(),
                notes: None
            }
        );
        assert_eq!(
            UpdateState::from_check("0.2.0", Ok(None)),
            UpdateState::UpToDate
        );
        // An endpoint that offers the same or an older version is up to date, never "available".
        assert_eq!(
            UpdateState::from_check("0.2.0", found("0.2.0", None)),
            UpdateState::UpToDate
        );
        assert_eq!(
            UpdateState::from_check("0.2.0", found("0.1.0", None)),
            UpdateState::UpToDate
        );
        assert_eq!(
            UpdateState::from_check("0.2.0", Err("sin conexión".into())),
            UpdateState::Error {
                message:
                    "No se pudo buscar actualizaciones (sin conexión). Probá de nuevo más tarde."
                        .into()
            }
        );
    }

    #[test]
    fn an_install_ends_installed_or_in_an_error() {
        assert_eq!(
            UpdateState::from_install("0.3.0", Ok(())),
            UpdateState::Installed {
                version: "0.3.0".into()
            }
        );
        assert_eq!(
            UpdateState::from_install("0.3.0", Err(" firma inválida ".into())),
            UpdateState::Error {
                message: "No se pudo instalar la actualización (firma inválida). Probá de nuevo más tarde.".into()
            }
        );
    }

    #[test]
    fn a_check_does_not_start_while_disabled_checking_or_installing() {
        assert!(!UpdateState::Disabled.can_start_check());
        assert!(!UpdateState::Checking.can_start_check());
        assert!(!UpdateState::Installing.can_start_check());
        assert!(UpdateState::UpToDate.can_start_check());
        assert!(UpdateState::Error {
            message: "x".into()
        }
        .can_start_check());
        assert!(UpdateState::Available {
            version: "1.0.0".into(),
            notes: None
        }
        .can_start_check());
    }

    #[test]
    fn the_available_version_is_only_there_when_available() {
        let a = UpdateState::Available {
            version: "0.3.0".into(),
            notes: None,
        };
        assert_eq!(a.available_version(), Some("0.3.0"));
        for s in [
            UpdateState::Disabled,
            UpdateState::Checking,
            UpdateState::UpToDate,
            UpdateState::Installing,
            UpdateState::Installed {
                version: "0.3.0".into(),
            },
        ] {
            assert_eq!(s.available_version(), None, "{s:?}");
        }
    }

    #[test]
    fn the_state_serialises_tagged_for_the_page() {
        let v = |s: &UpdateState| serde_json::to_value(s).unwrap();
        assert_eq!(
            v(&UpdateState::Disabled),
            serde_json::json!({"state": "disabled"})
        );
        assert_eq!(
            v(&UpdateState::UpToDate),
            serde_json::json!({"state": "up_to_date"})
        );
        assert_eq!(
            v(&UpdateState::Available {
                version: "0.3.0".into(),
                notes: None
            }),
            serde_json::json!({"state": "available", "version": "0.3.0", "notes": null})
        );
        assert_eq!(
            v(&UpdateState::Error {
                message: "x".into()
            }),
            serde_json::json!({"state": "error", "message": "x"})
        );
        assert_eq!(
            v(&UpdateState::Installed {
                version: "0.3.0".into()
            }),
            serde_json::json!({"state": "installed", "version": "0.3.0"})
        );
    }

    #[test]
    fn a_build_without_a_key_reports_disabled_and_never_checks() {
        let s = InstallSource::SelfUpdating;
        assert_eq!(initial_state(false, s, MacOs), UpdateState::Disabled);
        assert_eq!(initial_state(true, s, MacOs), UpdateState::UpToDate);
        for linux in ALL {
            assert_eq!(initial_state(true, linux, Linux), UpdateState::UpToDate);
            assert_eq!(initial_state(false, linux, Linux), UpdateState::Disabled);
        }
        let info = Info::new("0.2.0", s, MacOs, false, UpdateState::Disabled, None);
        assert!(!info.enabled && !info.can_check && !info.can_install);
        assert_eq!(
            info.disabled_message,
            "Las actualizaciones no están disponibles en esta compilación"
        );
        assert_eq!(info.state, UpdateState::Disabled);
    }

    #[test]
    fn info_says_what_each_install_can_do() {
        let up = UpdateState::UpToDate;
        let app = Info::new(
            "0.2.0",
            InstallSource::SelfUpdating,
            MacOs,
            true,
            up.clone(),
            None,
        );
        assert!(app.can_check && app.can_install);
        assert_eq!((app.source, app.hint), ("self", None));
        let brew = Info::new(
            "0.2.0",
            InstallSource::Homebrew { cask: true },
            MacOs,
            true,
            up.clone(),
            None,
        );
        assert!(brew.can_check && !brew.can_install);
        assert_eq!(brew.source, "homebrew-cask");
        assert!(brew.hint.is_some());
        let deb = Info::new("0.2.0", InstallSource::DistroPackage, Linux, true, up, None);
        assert!(deb.can_check && !deb.can_install);
        assert_eq!(deb.version, "0.2.0");
    }

    #[test]
    fn the_startup_check_runs_once_when_everything_allows_it() {
        let s = InstallSource::SelfUpdating;
        assert!(startup_check_due(true, true, s, MacOs, false));
        assert!(startup_check_due(
            true,
            true,
            InstallSource::Homebrew { cask: true },
            MacOs,
            false
        ));
        assert!(!startup_check_due(false, true, s, MacOs, false));
        assert!(!startup_check_due(true, false, s, MacOs, false));
        assert!(!startup_check_due(true, true, s, MacOs, true));
        for linux in ALL {
            assert!(
                startup_check_due(true, true, linux, Linux, false),
                "{linux:?}"
            );
            assert!(
                !startup_check_due(false, true, linux, Linux, false),
                "{linux:?}"
            );
        }
    }

    #[test]
    fn only_a_real_minisign_key_is_usable() {
        assert!(pubkey_usable(&b64(KEY_FILE.as_bytes())));
        assert!(pubkey_usable(&format!("  {}\n", b64(KEY_FILE.as_bytes()))));
        // Empty, blank, placeholders, a raw (not base64) key file and a short key.
        for bad in [
            "",
            "   ",
            "REPLACE_WITH_PUBLIC_KEY",
            "TODO",
            "<pubkey>",
            "placeholder",
            KEY_FILE,
            "RWTX5qZvdPSepDGWg2bz8n6ArQnBMwgQK1geVosorcbLzcunD+KJ+cYe",
        ] {
            assert!(!pubkey_usable(bad), "{bad:?}");
        }
        assert!(!pubkey_usable(&b64(b"untrusted comment: x\nRWTX5qZv")));
        assert!(!pubkey_usable(&b64(b"untrusted comment: only a comment")));
        // 42 bytes that do not start with "Ed".
        let wrong = b64(&[b'X'; 42]);
        assert!(!pubkey_usable(&b64(format!(
            "untrusted comment: x\n{wrong}"
        )
        .as_bytes())));
    }
}
