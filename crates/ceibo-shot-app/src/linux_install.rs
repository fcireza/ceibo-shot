//! Installs a downloaded, already verified `.deb` or `.rpm` with the system's package manager,
//! through `pkexec`. The updater plugin's own installer is not used: when `pkexec` fails it asks
//! for the password itself (zenity, kdialog, `sudo -S`). The package is never written where the
//! user can write: it is piped to the root helper of the package (see `package_install_args`).

use std::io::Write;
use std::process::{Command, Stdio};

use ceibo_shot_core::update::{package_install_args, package_install_failure, PackageKind};
use sha2::{Digest, Sha256};

/// A fixed path: `PATH` cannot swap in another program that asks for the password.
pub const PKEXEC: &str = "/usr/bin/pkexec";

/// Lowercase hex, as `sha256sum` prints it.
fn sha256(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

/// Runs `pkexec` (the system's dialog asks for the password) with `bytes`, which the caller
/// verified, on its standard input. Blocks until the dialog is answered and the install ends.
pub fn install(mut pkexec: Command, kind: PackageKind, bytes: &[u8]) -> Result<(), String> {
    let run = |e: std::io::Error| format!("no se pudo ejecutar pkexec: {e}");
    let mut child = pkexec
        .args(package_install_args(kind, &sha256(bytes)))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(run)?;
    let stdin = child.stdin.take();
    // Written while the output is drained, so neither side blocks on a full pipe.
    let output = std::thread::scope(|scope| {
        scope.spawn(move || {
            // A cancelled dialog closes the pipe unread: the exit code says what happened, and
            // the helper rejects anything but these exact bytes.
            if let Some(mut stdin) = stdin {
                let _ = stdin.write_all(bytes);
            }
        });
        child.wait_with_output()
    })
    .map_err(run)?;
    if output.status.success() {
        Ok(())
    } else {
        Err(package_install_failure(
            output.status.code(),
            &String::from_utf8_lossy(&output.stderr),
        ))
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use std::path::{Path, PathBuf};

    /// A folder for what the fake records, removed with it.
    struct Records(PathBuf);

    impl Records {
        fn new(name: &str) -> Records {
            let dir = std::env::temp_dir().join(format!(
                "ceibo-shot-install-test-{}-{name}",
                std::process::id()
            ));
            std::fs::create_dir(&dir).unwrap();
            Records(dir)
        }

        fn read(&self, name: &str) -> Vec<u8> {
            std::fs::read(self.0.join(name)).unwrap()
        }
    }

    impl Drop for Records {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    /// A stand-in for `pkexec` that runs `body` with its own arguments, `$out` being a folder.
    fn fake(out: &Path, body: &str) -> Command {
        let mut command = Command::new("/bin/sh");
        command
            .args(["-c", &format!("out=$1; shift\n{body}"), "pkexec"])
            .arg(out);
        command
    }

    /// Bigger than a pipe buffer.
    fn package() -> Vec<u8> {
        (0..1_000_000u32).map(|i| (i % 251) as u8).collect()
    }

    #[test]
    fn the_verified_bytes_reach_the_root_helper_through_its_standard_input_only() {
        for (kind, name) in [(PackageKind::Deb, "deb"), (PackageKind::Rpm, "rpm")] {
            let out = Records::new(name);
            let record = "printf '%s\\0' \"$@\" > \"$out/args\"\ncat > \"$out/stdin\"";
            assert_eq!(install(fake(&out.0, record), kind, &package()), Ok(()));
            let args: Vec<String> = out
                .read("args")
                .split(|b| *b == 0)
                .map(|a| String::from_utf8(a.to_vec()).unwrap())
                .collect();
            let mut want = package_install_args(kind, &sha256(&package()));
            want.push(String::new());
            assert_eq!(args, want);
            assert_eq!(out.read("stdin"), package());
        }
    }

    #[test]
    fn the_digest_is_the_one_sha256sum_prints() {
        assert_eq!(
            sha256(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }

    #[test]
    fn a_dialog_cancelled_before_the_package_is_read_is_still_a_cancel() {
        for code in [126, 127] {
            let out = Records::new(&format!("cancel-{code}"));
            assert_eq!(
                install(
                    fake(&out.0, &format!("exit {code}")),
                    PackageKind::Deb,
                    &package()
                ),
                Err(package_install_failure(Some(code), ""))
            );
        }
    }

    #[test]
    fn a_lot_of_output_does_not_block_the_install() {
        let out = Records::new("output");
        let noisy = "head -c 1000000 /dev/zero\nhead -c 1000000 /dev/zero >&2\n\
                     cat > /dev/null\nprintf '\\nE: broken\\n' >&2\nexit 100";
        assert_eq!(
            install(fake(&out.0, noisy), PackageKind::Deb, &package()),
            Err(package_install_failure(Some(100), "E: broken"))
        );
    }

    #[test]
    fn a_missing_pkexec_is_an_error() {
        let error = install(Command::new("/nonexistent/pkexec"), PackageKind::Deb, b"x");
        assert!(error.unwrap_err().contains("pkexec"));
    }
}
