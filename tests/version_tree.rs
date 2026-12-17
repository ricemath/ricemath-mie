//! Every package of the repository states the version of the crate, and the gate check
//! `tools/check_versions.py` rejects a Python package with another version. Unix only: the
//! check needs `python3`, as the gate does. The packaged crate does not hold the other
//! packages, so each test returns early there.
#![cfg(unix)]

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const VERSION: &str = env!("CARGO_PKG_VERSION");

fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

fn in_repository() -> bool {
    root().join("python/pyproject.toml").exists()
}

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

fn read(path: &str) -> String {
    std::fs::read_to_string(root().join(path)).unwrap()
}

#[test]
fn every_manifest_states_the_crate_version() {
    // Given the head, when the manifests are read, then each states the crate version.
    if !in_repository() {
        return;
    }
    let line = format!("\nversion = \"{VERSION}\"\n");
    for path in [
        "capi/Cargo.toml",
        "wasm/Cargo.toml",
        "python/pyo3/Cargo.toml",
        "python/pyproject.toml",
    ] {
        assert!(read(path).contains(&line), "{path}");
    }
    assert!(read("CITATION.cff").contains(&format!("\nversion: {VERSION}\n")));
    assert!(read("Cargo.toml").contains("\npublish = false"));
}

#[test]
fn every_lock_file_states_the_crate_version_for_own_packages() {
    // Given the head, when each Cargo.lock is read, then the own packages state the version.
    if !in_repository() {
        return;
    }
    for path in ["Cargo.lock", "python/pyo3/Cargo.lock"] {
        let lock = read(path);
        let own: Vec<&str> = lock
            .split("[[package]]")
            .skip(1)
            .filter(|entry| !entry.contains("\nsource = "))
            .collect();
        assert!(!own.is_empty(), "{path}");
        for entry in own {
            assert!(
                entry.contains(&format!("\nversion = \"{VERSION}\"\n")),
                "{path}: {entry}"
            );
        }
    }
}

fn check(tree: &Path) -> Output {
    Command::new("python3")
        .arg("-I")
        .arg(root().join("tools/check_versions.py"))
        .arg(tree)
        .output()
        .unwrap()
}

/// A tree that holds the two manifests that the check reads.
fn tree(name: &str, python_version: &str) -> PathBuf {
    let tree = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    std::fs::create_dir_all(tree.join("python")).unwrap();
    std::fs::write(tree.join("Cargo.toml"), read("Cargo.toml")).unwrap();
    std::fs::write(
        tree.join("python/pyproject.toml"),
        format!("[project]\nversion = \"{python_version}\"\n"),
    )
    .unwrap();
    tree
}

#[test]
fn the_gate_check_rejects_another_python_version() {
    // Given a pyproject.toml with another version, when the check runs, then it fails.
    if !in_repository() || !has_python() {
        return;
    }
    let out = check(&tree("version_differs", "0.0.0"));
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("differs from Cargo.toml"));
    assert!(check(&tree("version_equal", VERSION)).status.success());
    let gate = read("tools/gate.sh");
    assert!(gate.contains("\npython3 -I tools/check_versions.py\n"));
}
