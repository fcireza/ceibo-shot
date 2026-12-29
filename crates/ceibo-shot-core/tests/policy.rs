//! Workspace rules the compiler cannot check on its own (AGENTS.md, "Unsafe code").
//!
//! 1. No `unsafe` and no `allow(unsafe_code)` in any Rust file of any crate: Ceibo Shot has no
//!    exceptions to `unsafe_code = "forbid"`.
//! 2. `[workspace.lints.rust] unsafe_code` is `"forbid"` and every crate inherits the workspace
//!    lints with `[lints] workspace = true`, so no crate can relax them.

use std::path::{Path, PathBuf};

fn workspace_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn crate_dirs() -> Vec<PathBuf> {
    let mut dirs: Vec<PathBuf> = std::fs::read_dir(workspace_dir().join("crates"))
        .expect("crates dir")
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.join("Cargo.toml").exists())
        .collect();
    dirs.sort();
    dirs
}

fn rust_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return; // optional folder (benches, examples) that does not exist
    };
    for e in entries.flatten() {
        let p = e.path();
        if p.is_dir() {
            if p.file_name().and_then(|n| n.to_str()) != Some("target") {
                rust_files(&p, out);
            }
        } else if p.extension().and_then(|x| x.to_str()) == Some("rs") {
            out.push(p);
        }
    }
}

/// If a raw string (`r"`, `r#"`, `br"`, `br#"`) starts at word start `i`, the index after the prefix.
fn raw_string_open(c: &[char], i: usize) -> Option<usize> {
    let prefix = match (c[i], c.get(i + 1)) {
        ('r', _) => 1,
        ('b', Some('r')) => 2,
        _ => return None,
    };
    let mut j = i + prefix;
    while c.get(j) == Some(&'#') {
        j += 1;
    }
    (c.get(j) == Some(&'"')).then_some(i + prefix)
}

/// Code identifiers, skipping comments (`//`, nested `/* */`), strings (plain, byte and raw)
/// and char literals.
fn identifiers(src: &str) -> Vec<String> {
    let c: Vec<char> = src.chars().collect();
    let mut out = Vec::new();
    let mut i = 0;
    let ident = |ch: char| ch.is_alphanumeric() || ch == '_';
    while i < c.len() {
        let next = c.get(i + 1).copied();
        let word_start = i == 0 || !ident(c[i - 1]);
        if c[i] == '/' && next == Some('/') {
            while i < c.len() && c[i] != '\n' {
                i += 1;
            }
        } else if c[i] == '/' && next == Some('*') {
            let mut depth = 1;
            i += 2;
            while i < c.len() && depth > 0 {
                if c[i] == '/' && c.get(i + 1) == Some(&'*') {
                    depth += 1;
                    i += 2;
                } else if c[i] == '*' && c.get(i + 1) == Some(&'/') {
                    depth -= 1;
                    i += 2;
                } else {
                    i += 1;
                }
            }
        } else if let Some(open) = word_start.then(|| raw_string_open(&c, i)).flatten() {
            let mut hashes = 0;
            i = open;
            while c[i] == '#' {
                hashes += 1;
                i += 1;
            }
            i += 1;
            while i < c.len() {
                if c[i] == '"' && (1..=hashes).all(|k| c.get(i + k) == Some(&'#')) {
                    i += 1 + hashes;
                    break;
                }
                i += 1;
            }
        } else if c[i] == '"' {
            i += 1;
            while i < c.len() && c[i] != '"' {
                i += if c[i] == '\\' { 2 } else { 1 };
            }
            i += 1;
        } else if c[i] == '\'' {
            // Char ('a', '\n', '\'') or lifetime ('a with no closing quote).
            if next == Some('\\') {
                // Skip the quote, the backslash and the escaped char (which may itself be a
                // quote), then run to the closing quote ('\u{..}' has more chars).
                i += 3;
                while i < c.len() && c[i] != '\'' {
                    i += 1;
                }
                i += 1;
            } else if c.get(i + 2) == Some(&'\'') {
                i += 3;
            } else {
                i += 1;
            }
        } else if ident(c[i]) {
            let start = i;
            while i < c.len() && ident(c[i]) {
                i += 1;
            }
            out.push(c[start..i].iter().collect());
        } else {
            i += 1;
        }
    }
    out
}

/// `unsafe` or the lint name (`#[allow(unsafe_code)]` counts even with no `unsafe` block).
fn has_unsafe(src: &str) -> bool {
    identifiers(src)
        .iter()
        .any(|t| t == "unsafe" || t == "unsafe_code")
}

/// Files that contain `unsafe` or the lint name.
fn unsafe_files(files: &[PathBuf]) -> Vec<String> {
    files
        .iter()
        .filter(|p| has_unsafe(&std::fs::read_to_string(p).expect("read")))
        .map(|p| p.display().to_string())
        .collect()
}

/// The `[lints]` table of a crate manifest, as trimmed `key = value` lines.
fn table_lines(toml: &str, table: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut inside = false;
    for line in toml.lines() {
        let line = line.split('#').next().unwrap_or("").trim();
        if line.starts_with('[') {
            inside = line == format!("[{table}]");
        } else if inside && !line.is_empty() {
            out.push(line.split_whitespace().collect::<Vec<_>>().join(" "));
        }
    }
    out
}

fn manifest_problems(workspace: &str, crates: &[(String, String)]) -> Vec<String> {
    let mut problems = Vec::new();
    if table_lines(workspace, "workspace.lints.rust") != ["unsafe_code = \"forbid\""] {
        problems
            .push("workspace: [workspace.lints.rust] must be only unsafe_code = \"forbid\"".into());
    }
    for (name, toml) in crates {
        if table_lines(toml, "lints") != ["workspace = true"] {
            problems.push(format!("{name}: [lints] must be only workspace = true"));
        }
        if toml.lines().any(|l| l.trim().starts_with("[lints.")) {
            problems.push(format!("{name}: has its own [lints.*] table"));
        }
    }
    problems
}

#[test]
fn the_scanner_ignores_comments_strings_and_chars() {
    assert!(has_unsafe("fn f() { unsafe { g() } }"));
    assert!(has_unsafe("unsafe fn f() {}"));
    assert!(!has_unsafe(
        "// unsafe\n/* unsafe /* x */ unsafe */ let s = \"unsafe\";"
    ));
    assert!(!has_unsafe(
        "let s = r#\"a \"unsafe\" b\"#; let c = '\"'; let d = '\\'';"
    ));
    assert!(has_unsafe("let c = '\"'; unsafe {}"));
    assert!(has_unsafe("#[allow(unsafe_code)] fn f() {}"));
    assert!(has_unsafe("#![allow(unsafe_code)]"));
    assert!(!has_unsafe("fn unsafe_only() {}"));
    assert!(has_unsafe("fn f<'a>(x: &'a u8) { unsafe {} }"));
}

#[test]
fn the_scanner_handles_byte_strings_and_raw_prefixes() {
    assert!(!has_unsafe(
        "let a = b\"unsafe\"; let b = br\"unsafe\"; let c = br#\"unsafe\"#;"
    ));
    assert!(has_unsafe("let a = br#\"un\"safe\"#; unsafe { g() }"));
    assert!(has_unsafe("let a = b'\"'; unsafe {}"));
    assert!(!has_unsafe("let a = b'\\''; let s = \"unsafe\";"));
    // An identifier ending in `r` or `br` is not a raw-string prefix.
    assert!(has_unsafe("let abr = 1; let s = abr; unsafe {}"));
    assert!(has_unsafe("let r = 1; let s = \"x\"; unsafe {}"));
}

#[test]
fn the_scanner_closes_escaped_char_literals() {
    // The closing quote of '\'' must not open a new literal that swallows the code after it.
    assert!(has_unsafe("let q = '\\''; unsafe {}"));
    assert!(has_unsafe("let q = '\\''; let s = 'x'; unsafe {}"));
    assert!(!has_unsafe("let q = '\\''; let s = \"unsafe\";"));
    assert!(has_unsafe("let u = '\\u{1F600}'; unsafe {}"));
    // A leftover quote here used to pair with the next quote and open a string at '"'.
    assert!(has_unsafe("let a = ['\\'','\"']; unsafe {}"));
}

#[test]
fn no_unsafe_anywhere_in_the_workspace() {
    let mut files = Vec::new();
    for dir in crate_dirs() {
        rust_files(&dir, &mut files);
    }
    assert!(files.len() >= 4, "scanner found too few files: {files:?}");
    let bad = unsafe_files(&files);
    assert!(
        bad.is_empty(),
        "unsafe (or allow(unsafe_code)) found in {bad:?}"
    );
}

#[test]
fn every_crate_inherits_the_forbidding_workspace_lints() {
    let ws = std::fs::read_to_string(workspace_dir().join("Cargo.toml")).expect("workspace");
    let crates: Vec<(String, String)> = crate_dirs()
        .iter()
        .map(|d| {
            let toml = std::fs::read_to_string(d.join("Cargo.toml")).expect("crate manifest");
            (d.display().to_string(), toml)
        })
        .collect();
    assert_eq!(
        crates.len(),
        3,
        "expected ceibo-shot-core, ceibo-shot-app and ceibo-shot-installer"
    );
    let problems = manifest_problems(&ws, &crates);
    assert!(problems.is_empty(), "{problems:?}");
}

#[test]
fn the_manifest_check_detects_relaxed_lints() {
    let ws = "[workspace.lints.rust]\nunsafe_code = \"forbid\"\n";
    let ok = ("a".to_string(), "[lints]\nworkspace = true\n".to_string());
    assert!(manifest_problems(ws, std::slice::from_ref(&ok)).is_empty());
    let denied = ws.replace("forbid", "deny");
    assert_eq!(
        manifest_problems(&denied, std::slice::from_ref(&ok)).len(),
        1
    );
    let own = (
        "b".to_string(),
        "[lints.rust]\nunsafe_code = \"deny\"\n".to_string(),
    );
    assert_eq!(manifest_problems(ws, &[own]).len(), 2);
    let missing = ("c".to_string(), "[package]\nname = \"c\"\n".to_string());
    assert_eq!(manifest_problems(ws, &[missing]).len(), 1);
}

#[test]
fn the_unsafe_check_reports_offending_files() {
    let dir = std::env::temp_dir().join(format!("ceibo-shot-policy-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let clean = dir.join("clean.rs");
    let dirty = dir.join("dirty.rs");
    std::fs::write(&clean, "fn g() {}\n").expect("clean");
    std::fs::write(&dirty, "fn h() { unsafe {} }\n").expect("dirty");
    let bad = unsafe_files(&[clean, dirty]);
    std::fs::remove_dir_all(&dir).expect("cleanup");
    assert_eq!(bad.len(), 1);
    assert!(bad[0].ends_with("dirty.rs"));
}
