//! Verifies the release signature of a package on root's own copy of it, and only then hands it
//! to the package manager. Any local process can ask to run this, so no argument is trusted:
//! `<deb|rpm> <release signature>`, with the package on standard input.

use std::ffi::OsString;
use std::fs::{DirBuilder, File, OpenOptions};
use std::io::{Read, Write};
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt};
use std::os::unix::process::ExitStatusExt;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitStatus, Stdio};
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use ceibo_shot_core::update::{
    base64_decode, is_newer, release_file, PackageKind, EXIT_NOT_NEWER, EXIT_NOT_SIGNED,
};
use minisign_verify::{PublicKey, Signature};

const INTERRUPTED: u8 = 75;

/// A program and the arguments that always precede ours.
pub struct Tool(pub Vec<OsString>);

impl Tool {
    fn fixed(path: &str) -> Tool {
        Tool(vec![path.into()])
    }
}

/// What the helper takes from the system it runs on.
pub struct System {
    /// As `plugins.updater.pubkey` holds it; empty refuses everything.
    pub pubkey: String,
    /// The installed version: the helper comes in the same package as the app.
    pub version: String,
    pub tmp: PathBuf,
    pub apt_get: Tool,
    pub dnf: Tool,
    pub dpkg_deb: Tool,
    pub rpm: Tool,
    /// How long another package manager is waited for.
    pub lock_wait: Duration,
    pub max_bytes: u64,
}

impl System {
    pub fn installed() -> System {
        System {
            pubkey: env!("CEIBO_SHOT_PUBKEY").into(),
            version: env!("CARGO_PKG_VERSION").into(),
            tmp: "/tmp".into(),
            apt_get: Tool::fixed("/usr/bin/apt-get"),
            dnf: Tool::fixed("/usr/bin/dnf"),
            dpkg_deb: Tool::fixed("/usr/bin/dpkg-deb"),
            rpm: Tool::fixed("/usr/bin/rpm"),
            lock_wait: Duration::from_secs(120),
            max_bytes: 256 * 1024 * 1024,
        }
    }
}

/// The private folder of a running install. Holding the lock keeps it in place.
pub type Scratch = Mutex<Option<PathBuf>>;

fn lock(scratch: &Scratch) -> MutexGuard<'_, Option<PathBuf>> {
    scratch.lock().unwrap_or_else(PoisonError::into_inner)
}

fn remove(folder: &mut Option<PathBuf>) {
    if let Some(folder) = folder.take() {
        let _ = std::fs::remove_dir_all(folder);
    }
}

/// Ends the process after a signal. A running package manager holds the lock, so it is left to
/// finish first.
pub fn interrupt(scratch: &Scratch) -> ! {
    let mut folder = lock(scratch);
    remove(&mut folder);
    std::process::exit(INTERRUPTED.into())
}

struct Failure {
    code: u8,
    message: String,
}

fn fail(code: u8, message: impl Into<String>) -> Failure {
    Failure {
        code,
        message: message.into(),
    }
}

fn not_signed() -> Failure {
    fail(EXIT_NOT_SIGNED, "el paquete no está firmado por Ceibo Shot")
}

/// The exit code: the package manager's, or the reason nothing ran.
pub fn run(
    system: &System,
    args: &[OsString],
    input: &mut dyn Read,
    errors: &mut dyn Write,
    scratch: &Scratch,
) -> u8 {
    // The app may have quit: a failed write must not change what happens.
    install(system, args, input, errors, scratch).unwrap_or_else(|failure| {
        if !failure.message.is_empty() {
            let _ = writeln!(errors, "{}", failure.message);
        }
        failure.code
    })
}

/// The bytes of a base64 encoded minisign file, as the config and `latest.json` hold them.
fn minisign_text(encoded: &str) -> Option<String> {
    base64_decode(encoded).and_then(|bytes| String::from_utf8(bytes).ok())
}

/// The private folder of this run, removed when dropped.
struct Folder<'a>(&'a Scratch);

impl<'a> Folder<'a> {
    fn create(tmp: &Path, scratch: &'a Scratch) -> std::io::Result<(Folder<'a>, PathBuf)> {
        let mut random = [0u8; 8];
        File::open("/dev/urandom")?.read_exact(&mut random)?;
        let path = tmp.join(format!(
            "ceibo-shot-update.{:016x}",
            u64::from_ne_bytes(random)
        ));
        let mut folder = lock(scratch);
        // Fails if anything is already there, a link included.
        DirBuilder::new().mode(0o700).create(&path)?;
        *folder = Some(path.clone());
        Ok((Folder(scratch), path))
    }
}

impl Drop for Folder<'_> {
    fn drop(&mut self) {
        remove(&mut lock(self.0));
    }
}

fn install(
    system: &System,
    args: &[OsString],
    input: &mut dyn Read,
    errors: &mut dyn Write,
    scratch: &Scratch,
) -> Result<u8, Failure> {
    let usage = || fail(64, "");
    let [kind, signature] = args else {
        return Err(usage());
    };
    let kind = match kind.to_str() {
        Some("deb") => PackageKind::Deb,
        Some("rpm") => PackageKind::Rpm,
        _ => return Err(usage()),
    };
    let key = minisign_text(&system.pubkey)
        .and_then(|file| PublicKey::decode(&file).ok())
        .ok_or_else(|| {
            fail(
                EXIT_NOT_SIGNED,
                "esta compilación no trae la clave para verificar actualizaciones",
            )
        })?;
    let signature = signature
        .to_str()
        .and_then(minisign_text)
        .and_then(|file| Signature::decode(&file).ok())
        .ok_or_else(not_signed)?;

    let (_folder, folder) = Folder::create(&system.tmp, scratch)
        .map_err(|e| fail(73, format!("no se pudo crear la carpeta privada: {e}")))?;
    let package = folder.join(format!("ceibo-shot.{}", kind.extension()));
    let unsaved = |e| fail(74, format!("no se pudo guardar el paquete: {e}"));
    if save(&package, input, system.max_bytes, scratch).map_err(unsaved)? > system.max_bytes {
        return Err(fail(74, "el paquete es demasiado grande"));
    }

    // Everything from here on is about root's own copy. The signature also covers the trusted
    // comment, so it can be believed once this passes. Only prehashed signatures are accepted.
    let bytes = std::fs::read(&package).map_err(unsaved)?;
    key.verify(&bytes, &signature, false)
        .map_err(|_| not_signed())?;
    drop(bytes);
    let version = signed_version(kind, signature.trusted_comment()).ok_or_else(not_signed)?;
    if !is_newer(&system.version, version) {
        return Err(fail(
            EXIT_NOT_NEWER,
            "esa versión no es más nueva que la instalada",
        ));
    }
    check_metadata(system, kind, &package, version)?;

    let log = folder.join("log");
    let code = run_package_manager(system, kind, &package, &log, scratch)?;
    if let Ok(mut log) = File::open(&log) {
        let _ = std::io::copy(&mut log, errors);
    }
    Ok(code)
}

/// Writes `input` to a new file only root can read, up to one byte over `max_bytes`, and returns
/// how much it wrote.
fn save(
    package: &Path,
    input: &mut dyn Read,
    max_bytes: u64,
    scratch: &Scratch,
) -> std::io::Result<u64> {
    let folder = lock(scratch);
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(package)?;
    // Not held while reading: a signal must be able to end a stalled input.
    drop(folder);
    std::io::copy(&mut input.take(max_bytes + 1), &mut file)
}

/// The version the trusted comment names, when it also names our package of this kind and
/// architecture: `tauri signer` writes tab separated `file:` and `version:` fields.
fn signed_version(kind: PackageKind, comment: &str) -> Option<&str> {
    let field = |name| comment.split('\t').find_map(|f| f.strip_prefix(name));
    let version = field("version:")?;
    let file = release_file(version, std::env::consts::ARCH, kind.extension());
    (field("file:")? == file).then_some(version)
}

fn command(tool: &Tool) -> Command {
    let mut command = Command::new(&tool.0[0]);
    command
        .args(&tool.0[1..])
        .env_clear()
        .env("PATH", "/usr/sbin:/usr/bin:/sbin:/bin")
        .env("HOME", "/root")
        .env("LANG", "C.UTF-8")
        .env("DEBIAN_FRONTEND", "noninteractive")
        .stdin(Stdio::null());
    command
}

fn missing(tool: &Tool) -> Failure {
    fail(69, format!("falta {}", tool.0[0].to_string_lossy()))
}

/// The package itself must say the name and version its signature says.
fn check_metadata(
    system: &System,
    kind: PackageKind,
    package: &Path,
    version: &str,
) -> Result<(), Failure> {
    let (tool, args): (_, &[&str]) = match kind {
        PackageKind::Deb => (
            &system.dpkg_deb,
            &["--show", "--showformat=${Package}\\n${Version}"],
        ),
        PackageKind::Rpm => (
            &system.rpm,
            &["-qp", "--queryformat", "%{NAME}\\n%{VERSION}"],
        ),
    };
    let output = command(tool)
        .args(args)
        .arg(package)
        .output()
        .map_err(|_| missing(tool))?;
    if output.status.success() && output.stdout == format!("ceibo-shot\n{version}").into_bytes() {
        Ok(())
    } else {
        Err(not_signed())
    }
}

/// Runs `apt-get` or `dnf`, writing to `log`: the app may quit in the middle. Another package
/// manager is waited for up to `lock_wait` in all: apt waits for the dpkg lock by itself, but
/// fails at once on the lock of its download folder, so that one is retried.
fn run_package_manager(
    system: &System,
    kind: PackageKind,
    package: &Path,
    log: &Path,
    scratch: &Scratch,
) -> Result<u8, Failure> {
    let deadline = Instant::now() + system.lock_wait;
    loop {
        // Rounded up, so that the first attempt waits the whole time.
        let left = deadline
            .saturating_duration_since(Instant::now())
            .as_millis()
            .div_ceil(1000);
        let tool = match kind {
            PackageKind::Deb => &system.apt_get,
            PackageKind::Rpm => &system.dnf,
        };
        let mut command = command(tool);
        match kind {
            PackageKind::Deb => command
                .arg("-o")
                .arg(format!("DPkg::Lock::Timeout={left}"))
                .args(["install", "-y", "--no-remove"]),
            PackageKind::Rpm => command.args(["install", "-y"]),
        };
        let status = {
            let _folder = lock(scratch);
            let file = File::create(log)
                .and_then(|file| Ok((file.try_clone()?, file)))
                .map_err(|e| fail(74, format!("no se pudo guardar la salida: {e}")))?;
            command
                .arg(package)
                .stdout(file.0)
                .stderr(file.1)
                .status()
                .map_err(|_| missing(tool))?
        };
        let busy = !status.success()
            && kind == PackageKind::Deb
            && left > 0
            && std::fs::read(log).is_ok_and(|out| {
                String::from_utf8_lossy(&out).contains("/var/cache/apt/archives/lock")
            });
        if !busy {
            return Ok(exit_code(status));
        }
        std::thread::sleep(Duration::from_secs(1));
    }
}

/// The package manager's code, except the ones that mean something else to the app: pkexec's own
/// and the helper's refusals.
fn exit_code(status: ExitStatus) -> u8 {
    let code = status
        .code()
        .unwrap_or_else(|| 128 + status.signal().unwrap_or(0));
    match u8::try_from(code) {
        Ok(EXIT_NOT_SIGNED | EXIT_NOT_NEWER | 126 | 127) | Err(_) => 70,
        Ok(code) => code,
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests;
