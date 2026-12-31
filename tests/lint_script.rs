//! Isolated checks for language selection and lint failure reporting.
#![cfg(unix)]

use core::sync::atomic::{AtomicUsize, Ordering};
use std::fs;
use std::os::unix::fs::{PermissionsExt, symlink};
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

static NEXT: AtomicUsize = AtomicUsize::new(0);

struct Repository(PathBuf);

impl Repository {
    fn new() -> Option<Self> {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        if !root.join("tools").is_dir() {
            eprintln!("lint script: repository tools are absent from the package");
            return None;
        }
        let script = root.join("tools/lint.sh");
        assert!(script.is_file(), "tools/lint.sh is missing");
        let dir = std::env::temp_dir().join(format!(
            "mie-lint-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(dir.join("tools")).unwrap();
        fs::create_dir(dir.join("wasm")).unwrap();
        fs::create_dir(dir.join("java")).unwrap();
        fs::create_dir(dir.join("bin")).unwrap();
        fs::create_dir(dir.join("home")).unwrap();
        fs::copy(script, dir.join("tools/lint.sh")).unwrap();
        for tool in [
            "git", "dirname", "mktemp", "sort", "cut", "grep", "cat", "touch", "rm", "find", "sed",
            "mkdir", "tr",
        ] {
            let system = Path::new("/usr/bin").join(tool);
            assert!(system.is_file(), "test utility {tool} is missing");
            symlink(system, dir.join("bin").join(tool)).unwrap();
        }
        for tool in ["node", "tsc", "javac", "javadoc"] {
            let path = dir.join("bin").join(tool);
            fs::write(
                &path,
                "#!/bin/sh\necho fake-linter \"$@\" >> \"$LINT_TEST_RECORD\"\nexit \"${LINT_TEST_EXIT:-0}\"\n",
            )
            .unwrap();
            fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
        }
        fs::write(dir.join("wasm/tracked.js"), "// tracked\n").unwrap();
        fs::write(dir.join("java/Tracked.java"), "// tracked\n").unwrap();
        let repo = Self(dir);
        repo.git(&["init", "-q"]);
        repo.git(&["add", "."]);
        repo.git(&[
            "-c",
            "user.name=Test",
            "-c",
            "user.email=test@example.invalid",
            "-c",
            "commit.gpgsign=false",
            "commit",
            "-qm",
            "initial",
        ]);
        repo.git(&["update-ref", "refs/remotes/origin/main", "HEAD"]);
        Some(repo)
    }

    fn git(&self, args: &[&str]) {
        let output = Command::new("git")
            .args(args)
            .current_dir(&self.0)
            .env("HOME", self.0.join("home"))
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .output()
            .unwrap();
        assert!(output.status.success(), "git failed: {output:?}");
    }

    fn run(&self, args: &[&str], failure: bool) -> Output {
        Command::new("/bin/sh")
            .arg("tools/lint.sh")
            .args(args)
            .current_dir(&self.0)
            .env("HOME", self.0.join("home"))
            .env("PATH", self.0.join("bin"))
            .env("LINT_TEST_RECORD", self.0.join("home/invocations"))
            .env("LINT_TEST_EXIT", if failure { "1" } else { "0" })
            .output()
            .unwrap()
    }
}

impl Drop for Repository {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}

#[test]
fn clean_untracked_and_committed_language_selection() {
    let Some(repo) = Repository::new() else {
        return;
    };
    // Given a clean shared head, when lint runs, then no language is named.
    let clean = repo.run(&[], false);
    assert!(clean.status.success(), "{clean:?}");
    assert!(clean.stdout.is_empty(), "{clean:?}");
    // Given an untracked source, when lint runs, then only its language is checked.
    fs::write(repo.0.join("wasm/new.js"), "// new\n").unwrap();
    let changed = repo.run(&[], false);
    assert!(changed.status.success(), "{changed:?}");
    let text = String::from_utf8(changed.stdout).unwrap();
    assert!(text.contains("lint: wasm is done"), "{text}");
    assert!(!text.contains("java"), "{text}");
    let invoked = fs::read_to_string(repo.0.join("home/invocations")).unwrap();
    assert!(invoked.contains("wasm/new.js"), "{invoked}");
    repo.git(&["add", "wasm/new.js"]);
    repo.git(&[
        "-c",
        "user.name=Test",
        "-c",
        "user.email=test@example.invalid",
        "-c",
        "commit.gpgsign=false",
        "commit",
        "-qm",
        "source",
    ]);
    let committed = repo.run(&[], false);
    assert!(committed.status.success(), "{committed:?}");
    assert!(
        String::from_utf8(committed.stdout)
            .unwrap()
            .contains("lint: wasm is done")
    );
}

#[test]
fn finding_names_language_and_returns_one() {
    let Some(repo) = Repository::new() else {
        return;
    };
    // Given a finding, when lint runs, then it exits one and names the language.
    let output = repo.run(&["wasm"], true);
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    assert!(
        String::from_utf8(output.stdout)
            .unwrap()
            .contains("lint: wasm has findings")
    );
}

#[test]
fn gate_keeps_excel_eslint_config_and_propagates_findings() {
    let Some(repo) = Repository::new() else {
        return;
    };
    // Given the Excel config, when the gate lints Excel, then it uses that config and fails on findings.
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    assert!(root.join("excel/eslint.config.mjs").is_file());
    let gate = fs::read_to_string(root.join("tools/gate.sh")).unwrap();
    let command = "eslint --config excel/eslint.config.mjs --max-warnings 0 excel/src excel/tests";
    assert!(
        gate.lines().any(|line| line.trim() == command),
        "gate must retain the explicit Excel ESLint configuration command"
    );
    symlink(repo.0.join("bin/node"), repo.0.join("bin/eslint")).unwrap();
    for (finding, expected) in [("0", 0), ("1", 1)] {
        let output = Command::new("/bin/sh")
            .args(["-ec", command])
            .current_dir(&repo.0)
            .env("PATH", repo.0.join("bin"))
            .env("LINT_TEST_RECORD", repo.0.join("home/invocations"))
            .env("LINT_TEST_EXIT", finding)
            .output()
            .unwrap();
        assert_eq!(output.status.code(), Some(expected), "{output:?}");
    }
    let invoked = fs::read_to_string(repo.0.join("home/invocations")).unwrap();
    assert!(
        invoked.lines().all(|line| line
            == "fake-linter --config excel/eslint.config.mjs --max-warnings 0 excel/src excel/tests"),
        "{invoked}"
    );
}

#[test]
fn absent_tool_fails_and_all_and_list_cover_present_folders() {
    let Some(repo) = Repository::new() else {
        return;
    };
    let listed = repo.run(&["--list"], false);
    assert!(listed.status.success(), "{listed:?}");
    assert_eq!(String::from_utf8(listed.stdout).unwrap(), "wasm\njava\n");
    assert!(repo.run(&["--all"], false).status.success());
    // Given a missing linter, when selected, then lint fails instead of skipping.
    fs::remove_file(repo.0.join("bin/node")).unwrap();
    let output = repo.run(&["wasm"], false);
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    assert!(
        String::from_utf8(output.stdout)
            .unwrap()
            .contains("lint: wasm has findings")
    );
}
