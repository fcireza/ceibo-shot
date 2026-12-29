use std::io::Cursor;
use std::path::Path;

use base64::engine::general_purpose::STANDARD;
use base64::Engine;
use minisign::KeyPair;

use super::*;

const INSTALLED: &str = "0.6.1";
const PACKAGE: &[u8] = b"the bytes of a package";
const NOT_SIGNED: &str = "el paquete no está firmado por Ceibo Shot\n";

fn arch() -> &'static str {
    std::env::consts::ARCH
}

fn file_name(version: &str, kind: &str) -> String {
    format!("ceibo-shot-{version}-linux-{}.{kind}", arch())
}

/// The signature as the release publishes it, with the trusted comment `tauri signer` writes.
fn sign(keys: &KeyPair, bytes: &[u8], file: &str, version: &str) -> String {
    let comment = format!("timestamp:1798482934\tfile:{file}\tversion:{version}");
    let boxed = minisign::sign(
        Some(&keys.pk),
        &keys.sk,
        Cursor::new(bytes),
        Some(&comment),
        None,
    )
    .unwrap();
    STANDARD.encode(boxed.into_string())
}

/// A system whose package managers are scripts; `$out` is where they record.
struct Fixture {
    root: PathBuf,
    keys: KeyPair,
    system: System,
}

struct Outcome {
    code: u8,
    errors: String,
}

impl Fixture {
    fn new(name: &str) -> Fixture {
        let root = std::env::temp_dir().join(format!(
            "ceibo-shot-installer-test-{}-{name}",
            std::process::id()
        ));
        std::fs::create_dir(&root).unwrap();
        std::fs::create_dir(root.join("tmp")).unwrap();
        let keys = KeyPair::generate_unencrypted_keypair(minisign::KeyAlgorithm::Ed25519).unwrap();
        let pubkey = STANDARD.encode(keys.pk.to_box().unwrap().into_string());
        let system = System {
            pubkey,
            version: INSTALLED.into(),
            tmp: root.join("tmp"),
            apt_get: Tool(Vec::new()),
            dnf: Tool(Vec::new()),
            dpkg_deb: Tool(Vec::new()),
            rpm: Tool(Vec::new()),
            lock_wait: Duration::from_secs(20),
            max_bytes: 1024,
        };
        let mut fixture = Fixture { root, keys, system };
        let record = "printf '%s\\n' \"$@\" >> \"$out/args\"";
        fixture.system.apt_get = fixture.script("apt-get", record);
        fixture.system.dnf = fixture.script("dnf", record);
        fixture.system.dpkg_deb = fixture.script("dpkg-deb", "printf 'ceibo-shot\\n0.7.0'");
        fixture.system.rpm = fixture.script("rpm", "printf 'ceibo-shot\\n0.7.0'");
        fixture
    }

    fn script(&self, name: &str, body: &str) -> Tool {
        let out = self.root.to_str().unwrap();
        Tool(vec![
            "/bin/sh".into(),
            "-c".into(),
            format!("out='{out}'\n{body}").into(),
            name.into(),
        ])
    }

    fn record(&self, name: &str) -> String {
        std::fs::read_to_string(self.root.join(name)).unwrap_or_default()
    }

    /// The signature of `PACKAGE` as version 0.7.0 of `kind`.
    fn signature(&self, kind: &str) -> String {
        sign(&self.keys, PACKAGE, &file_name("0.7.0", kind), "0.7.0")
    }

    fn run(&self, args: &[&str], input: &[u8]) -> Outcome {
        let args: Vec<OsString> = args.iter().map(OsString::from).collect();
        let mut errors = Vec::new();
        let scratch = Scratch::default();
        let code = run(
            &self.system,
            &args,
            &mut Cursor::new(input),
            &mut errors,
            &scratch,
        );
        assert_eq!(*scratch.lock().unwrap(), None);
        assert_eq!(self.leftovers(), Vec::<PathBuf>::new(), "{args:?}");
        Outcome {
            code,
            errors: String::from_utf8(errors).unwrap(),
        }
    }

    fn leftovers(&self) -> Vec<PathBuf> {
        std::fs::read_dir(&self.system.tmp)
            .unwrap()
            .map(|entry| entry.unwrap().path())
            .collect()
    }

    /// Refused with this code and line, before any package manager ran.
    fn refuses(&self, args: &[&str], input: &[u8], code: u8, message: &str) {
        let outcome = self.run(args, input);
        assert_eq!((outcome.code, outcome.errors.as_str()), (code, message));
        assert_eq!(self.record("args"), "", "{args:?}");
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.root);
    }
}

#[test]
fn a_signed_newer_package_is_installed_from_the_private_copy() {
    for kind in ["deb", "rpm"] {
        let mut fixture = Fixture::new(&format!("accept-{kind}"));
        let body = "printf '%s\\n' \"$@\" > \"$out/args\"\n\
                    for last; do :; done\n\
                    cat \"$last\" > \"$out/package\"\n\
                    ls -ld \"$(dirname \"$last\")\" \"$last\" | cut -c1-10 > \"$out/modes\"\n\
                    env | cut -d= -f1 | grep -v -x -e PWD -e SHLVL -e _ -e OLDPWD | sort > \"$out/env\"\n\
                    echo \"$PATH $DEBIAN_FRONTEND\" > \"$out/values\"\n\
                    cat > \"$out/stdin\"\n\
                    echo unpacking; echo warning >&2";
        fixture.system.apt_get = fixture.script("apt-get", body);
        fixture.system.dnf = fixture.script("dnf", body);
        let outcome = fixture.run(&[kind, &fixture.signature(kind)], PACKAGE);
        assert_eq!(
            (outcome.code, outcome.errors.as_str()),
            (0, "unpacking\nwarning\n")
        );
        let args = fixture.record("args");
        let args: Vec<&str> = args.lines().collect();
        let (package, options) = args.split_last().unwrap();
        match kind {
            "deb" => assert_eq!(
                options,
                [
                    "-o",
                    "DPkg::Lock::Timeout=20",
                    "install",
                    "-y",
                    "--no-remove"
                ]
            ),
            _ => assert_eq!(options, ["install", "-y"]),
        }
        let package = Path::new(package);
        assert_eq!(package.file_name().unwrap(), &*format!("ceibo-shot.{kind}"));
        assert!(package.starts_with(&fixture.system.tmp));
        assert_eq!(fixture.record("package").as_bytes(), PACKAGE);
        assert_eq!(fixture.record("modes"), "drwx------\n-rw-------\n");
        assert_eq!(fixture.record("env"), "DEBIAN_FRONTEND\nHOME\nLANG\nPATH\n");
        assert_eq!(
            fixture.record("values"),
            "/usr/sbin:/usr/bin:/sbin:/bin noninteractive\n"
        );
        assert_eq!(fixture.record("stdin"), "");
    }
}

#[test]
fn a_package_that_the_key_did_not_sign_is_refused() {
    let fixture = Fixture::new("unsigned");
    let signature = fixture.signature("deb");
    let mut changed = PACKAGE.to_vec();
    changed[3] ^= 1;
    for input in [&PACKAGE[..PACKAGE.len() - 1], &changed, b""] {
        fixture.refuses(&["deb", &signature], input, 65, NOT_SIGNED);
    }
    // The signature of another package, another key, and a comment changed after signing.
    let other = sign(
        &fixture.keys,
        b"another",
        &file_name("0.7.0", "deb"),
        "0.7.0",
    );
    let stranger = sign(
        &KeyPair::generate_unencrypted_keypair(minisign::KeyAlgorithm::Ed25519).unwrap(),
        PACKAGE,
        &file_name("0.7.0", "deb"),
        "0.7.0",
    );
    let text = String::from_utf8(STANDARD.decode(&signature).unwrap()).unwrap();
    let edited = STANDARD.encode(text.replace("version:0.7.0", "version:9.9.9"));
    for signature in [&other, &stranger, &edited, "", "not base64!", "aGVsbG8="] {
        fixture.refuses(&["deb", signature], PACKAGE, 65, NOT_SIGNED);
    }
}

#[test]
fn a_signed_file_of_another_kind_architecture_or_name_is_refused() {
    let fixture = Fixture::new("other-file");
    fixture.refuses(&["rpm", &fixture.signature("deb")], PACKAGE, 65, NOT_SIGNED);
    for file in [
        "ceibo-shot-0.7.0-linux-riscv64.deb".to_string(),
        "ceibo-shot-0.7.0-macos-universal.app.tar.gz".to_string(),
        format!("other-0.7.0-linux-{}.deb", arch()),
        // The name and the version of the comment disagree.
        file_name("0.8.0", "deb"),
    ] {
        let signature = sign(&fixture.keys, PACKAGE, &file, "0.7.0");
        fixture.refuses(&["deb", &signature], PACKAGE, 65, NOT_SIGNED);
    }
}

#[test]
fn a_signed_version_that_is_not_newer_is_refused() {
    let fixture = Fixture::new("old");
    for version in [INSTALLED, "0.6.0", "0.6.1-beta.1", "latest"] {
        let signature = sign(&fixture.keys, PACKAGE, &file_name(version, "deb"), version);
        fixture.refuses(
            &["deb", &signature],
            PACKAGE,
            66,
            "esa versión no es más nueva que la instalada\n",
        );
    }
}

#[test]
fn a_package_that_says_otherwise_than_its_signature_is_refused() {
    for (kind, said) in [("deb", "ceibo-shot\\n0.6.0"), ("rpm", "other\\n0.7.0")] {
        let mut fixture = Fixture::new(&format!("metadata-{kind}"));
        let body = format!("printf '{said}'");
        fixture.system.dpkg_deb = fixture.script("dpkg-deb", &body);
        fixture.system.rpm = fixture.script("rpm", &body);
        fixture.refuses(&[kind, &fixture.signature(kind)], PACKAGE, 65, NOT_SIGNED);
    }
}

#[test]
fn bad_arguments_are_refused_without_a_word() {
    let fixture = Fixture::new("arguments");
    let signature = fixture.signature("deb");
    for args in [
        &[][..],
        &["deb"],
        &["exe", &signature],
        &["deb", &signature, "extra"],
    ] {
        fixture.refuses(args, PACKAGE, 64, "");
    }
}

#[test]
fn a_build_without_a_key_refuses_everything() {
    let mut fixture = Fixture::new("no-key");
    let signature = fixture.signature("deb");
    fixture.system.pubkey = String::new();
    fixture.refuses(
        &["deb", &signature],
        PACKAGE,
        65,
        "esta compilación no trae la clave para verificar actualizaciones\n",
    );
}

#[test]
fn an_input_over_the_limit_is_refused() {
    let mut fixture = Fixture::new("large");
    fixture.system.max_bytes = PACKAGE.len() as u64 - 1;
    fixture.refuses(
        &["deb", &fixture.signature("deb")],
        PACKAGE,
        74,
        "el paquete es demasiado grande\n",
    );
}

#[test]
fn a_missing_tool_is_reported() {
    let mut fixture = Fixture::new("missing");
    fixture.system.apt_get = Tool::fixed("/nonexistent/apt-get");
    fixture.system.rpm = Tool::fixed("/nonexistent/rpm");
    fixture.refuses(
        &["deb", &fixture.signature("deb")],
        PACKAGE,
        69,
        "falta /nonexistent/apt-get\n",
    );
    fixture.refuses(
        &["rpm", &fixture.signature("rpm")],
        PACKAGE,
        69,
        "falta /nonexistent/rpm\n",
    );
}

#[test]
fn the_package_managers_code_never_looks_like_pkexec_or_a_refusal() {
    for (body, want) in [
        ("exit 1", 1),
        ("exit 100", 100),
        ("exit 65", 70),
        ("exit 66", 70),
        ("exit 126", 70),
        ("exit 127", 70),
        ("kill -9 $$", 137),
    ] {
        let mut fixture = Fixture::new(&format!("code-{}", body.replace([' ', '$', '-'], "")));
        fixture.system.dnf = fixture.script("dnf", &format!("echo 'E: broken'\n{body}"));
        let outcome = fixture.run(&["rpm", &fixture.signature("rpm")], PACKAGE);
        assert_eq!(
            (outcome.code, outcome.errors.as_str()),
            (want, "E: broken\n"),
            "{body}"
        );
    }
}

const BUSY: &str = "E: Could not get lock /var/cache/apt/archives/lock";

#[test]
fn apts_download_lock_is_waited_for() {
    let mut fixture = Fixture::new("busy");
    let body = format!(
        "echo \"$2\" >> \"$out/args\"\n\
         [ \"$(wc -l < \"$out/args\")\" -ge 3 ] && {{ echo done; exit 0; }}\n\
         echo '{BUSY}' >&2; exit 100"
    );
    fixture.system.apt_get = fixture.script("apt-get", &body);
    let outcome = fixture.run(&["deb", &fixture.signature("deb")], PACKAGE);
    assert_eq!((outcome.code, outcome.errors.as_str()), (0, "done\n"));
    let waits: Vec<u64> = fixture
        .record("args")
        .lines()
        .map(|l| {
            l.strip_prefix("DPkg::Lock::Timeout=")
                .unwrap()
                .parse()
                .unwrap()
        })
        .collect();
    assert_eq!(waits.len(), 3);
    assert_eq!(waits[0], 20);
    assert!(waits[1] < 20 && waits[2] < waits[1], "{waits:?}");
}

#[test]
fn the_wait_for_a_busy_apt_ends() {
    let mut fixture = Fixture::new("gives-up");
    fixture.system.lock_wait = Duration::from_secs(2);
    let body = format!("echo \"$2\" >> \"$out/args\"\necho '{BUSY}'; exit 100");
    fixture.system.apt_get = fixture.script("apt-get", &body);
    let outcome = fixture.run(&["deb", &fixture.signature("deb")], PACKAGE);
    assert_eq!((outcome.code, outcome.errors), (100, format!("{BUSY}\n")));
    assert!(fixture.record("args").ends_with("DPkg::Lock::Timeout=0\n"));
}

#[test]
fn only_apts_download_lock_is_retried() {
    for (kind, said) in [("deb", "E: broken"), ("rpm", BUSY)] {
        let mut fixture = Fixture::new(&format!("once-{kind}"));
        let body = format!("echo run >> \"$out/args\"\necho '{said}'; exit 100");
        fixture.system.apt_get = fixture.script("apt-get", &body);
        fixture.system.dnf = fixture.script("dnf", &body);
        let outcome = fixture.run(&[kind, &fixture.signature(kind)], PACKAGE);
        assert_eq!(outcome.code, 100);
        assert_eq!(fixture.record("args"), "run\n");
    }
}

#[test]
fn the_installed_helper_uses_the_repository_key_its_own_version_and_fixed_programs() {
    let conf: &str = include_str!("../../../ceibo-shot-app/tauri.conf.json");
    let system = System::installed();
    assert!(!system.pubkey.is_empty());
    assert!(conf.contains(&format!("\"pubkey\": \"{}\"", system.pubkey)));
    assert_eq!(system.version, env!("CARGO_PKG_VERSION"));
    assert_eq!(system.tmp, Path::new("/tmp"));
    for (tool, path) in [
        (system.apt_get, "/usr/bin/apt-get"),
        (system.dnf, "/usr/bin/dnf"),
        (system.dpkg_deb, "/usr/bin/dpkg-deb"),
        (system.rpm, "/usr/bin/rpm"),
    ] {
        assert_eq!(tool.0, [OsString::from(path)]);
    }
}
