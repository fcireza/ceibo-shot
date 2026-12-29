//! A signal while the package is still arriving leaves no files behind. Runs the real binary; it
//! never gets as far as a package manager.
#![cfg(unix)]
#![allow(clippy::unwrap_used)]

use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

/// The public signature of the v0.6.0 `.deb`: any decodable one gets the helper to read.
const SIGNATURE: &str = concat!(
    "dW50cnVzdGVkIGNvbW1lbnQ6IHNpZ25hdHVyZSBmcm9tIHRhdXJpIHNlY3JldCBrZXkKUlVUVHRoSjl4TFJTT0hGcmJISk1Q",
    "d0R4dThOQXhpQ2FGQVFDbTliQm9BUHJ4UWNVWkhQU2REaXhVaHg4M3BQZUpQYWFLQmVaTEZOSmpvUDluU1VKZmZ0aGxSbElZ",
    "RzlEU2d3PQp0cnVzdGVkIGNvbW1lbnQ6IHRpbWVzdGFtcDoxNzk4NDgyOTM0CWZpbGU6Y2VpYm8tc2hvdC0wLjYuMC1saW51",
    "eC14ODZfNjQuZGViCXZlcnNpb246MC42LjAKdlZ5aHp1WjZxcEtkdERENStHQXRUMXU4Y0JJaTFXWC9iais2MUVPdW9qenhU",
    "Vk51OUtpMTJLQUlPY0lCTkk5N09Feld5eFNsZTRjVFRwUU1PL2VsQ1E9PQo=",
);

/// The private folder that holds exactly `bytes`.
fn folder_with(bytes: &[u8]) -> Option<PathBuf> {
    std::fs::read_dir("/tmp")
        .unwrap()
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| {
            path.file_name()
                .is_some_and(|n| n.to_string_lossy().starts_with("ceibo-shot-update."))
        })
        .find(|path| std::fs::read(path.join("ceibo-shot.deb")).is_ok_and(|b| b == bytes))
}

#[test]
fn a_signal_ends_the_helper_and_removes_its_folder() {
    for signal in ["HUP", "INT", "TERM"] {
        let bytes = format!("half a package {} {signal}", std::process::id()).into_bytes();
        let mut child = Command::new(env!("CARGO_BIN_EXE_ceibo-shot-installer"))
            .args(["deb", SIGNATURE])
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .unwrap();
        // Kept open: the helper is still reading when the signal arrives.
        let mut stdin = child.stdin.take().unwrap();
        stdin.write_all(&bytes).unwrap();
        stdin.flush().unwrap();
        let deadline = Instant::now() + Duration::from_secs(20);
        let folder = loop {
            if let Some(folder) = folder_with(&bytes) {
                break folder;
            }
            assert!(Instant::now() < deadline, "no private folder");
            std::thread::sleep(Duration::from_millis(20));
        };
        let kill = format!("kill -{signal} {}", child.id());
        assert!(Command::new("/bin/sh")
            .args(["-c", &kill])
            .status()
            .unwrap()
            .success());
        let status = child.wait().unwrap();
        assert_eq!(status.code(), Some(75), "{signal}");
        assert!(!folder.exists(), "{signal}");
        drop(stdin);
    }
}
