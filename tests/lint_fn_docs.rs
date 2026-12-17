//! Tests of `tools/lint/check_fn_docs.py`. Unix only: they need `python3`, as the gate does.
//! Without `python3` (an emulator container) each test skips and says why.
#![cfg(unix)]

use std::path::Path;
use std::process::{Command, Output};

/// Without `python3`, say why on stderr (the harness does not capture this) and return false.
fn has_python() -> bool {
    let found = Command::new("python3")
        .arg("--version")
        .output()
        .is_ok_and(|out| out.status.success());
    if !found {
        use std::io::Write;
        writeln!(std::io::stderr(), "SKIPPED: python3 is not available").unwrap();
    }
    found
}

fn check(root: &Path) -> Output {
    let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("tools/lint/check_fn_docs.py");
    Command::new("python3")
        .arg("-I")
        .arg(script)
        .arg(root)
        .output()
        .unwrap()
}

/// Check a tree that holds one source file, `src/nested/item.rs`.
fn check_source(name: &str, source: &str) -> Output {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    std::fs::create_dir_all(root.join("src/nested")).unwrap();
    std::fs::write(root.join("src/nested/item.rs"), source).unwrap();
    check(&root)
}

const SECTIONS: &str = "/// # Usage\n/// # Examples\n/// # See also\n";

#[test]
fn passes_on_the_crate() {
    // Given the crate, when the check runs, then it succeeds.
    if !has_python() {
        return;
    }
    let out = check(Path::new(env!("CARGO_MANIFEST_DIR")));
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn fails_on_a_function_without_sections() {
    // Given an undocumented public function, when the check runs, then it names all sections.
    if !has_python() {
        return;
    }
    let out = check_source("bare", "pub const fn bare() {}\n");
    assert_eq!(out.status.code(), Some(1));
    let text = String::from_utf8_lossy(&out.stderr);
    let want = "src/nested/item.rs:1: pub fn bare is missing # Usage, # Examples, # See also";
    assert!(text.contains(want), "{text}");
}

#[test]
fn needs_errors_only_for_a_result() {
    // Given a multi-line signature that returns Result, then `# Errors` is required.
    if !has_python() {
        return;
    }
    let source = format!(
        "{SECTIONS}#[must_use]\npub fn f<T>(\n    a: [T; 2],\n) -> Result<T, ()>\n{{\n}}\n"
    );
    let out = check_source("result", &source);
    assert_eq!(out.status.code(), Some(1));
    let text = String::from_utf8_lossy(&out.stderr);
    assert!(text.contains("pub fn f is missing # Errors\n"), "{text}");

    // Given a Result only in an argument, or a private function, then nothing is missing.
    let source = format!(
        "{SECTIONS}#[cfg_attr(\n    test,\n    inline\n)]\n\
         pub fn g(h: fn() -> Result<(), ()>) {{}}\npub(crate) fn p() {{}}\nfn q() {{}}\n"
    );
    let out = check_source("no_result", &source);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn ignores_a_heading_inside_a_code_block() {
    // Given `# Usage` only as a hidden doctest line, then the section is missing.
    if !has_python() {
        return;
    }
    let source = "/// ```\n/// # Usage\n/// ```\n/// # Examples\n/// # See also\npub fn f() {}\n";
    let out = check_source("fenced", source);
    assert_eq!(out.status.code(), Some(1));
    let text = String::from_utf8_lossy(&out.stderr);
    assert!(text.contains("pub fn f is missing # Usage\n"), "{text}");
}
