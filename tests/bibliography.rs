//! Tests of `tools/bibliography.py --check`. Unix only: they need `python3`, as the gate does.
#![cfg(unix)]

mod tool_present;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const SRC: &str = "/// # Usage\n/// # Examples\n/// # See also\npub fn alpha() {}\n\n/// # Usage\n/// # Examples\n/// # See also\npub fn beta() {}\n";
const WORKS: &str = "[smith2000]\nkind = \"paper\"\nauthors = [\"Smith, A.\"]\ntitle = \"A title\"\nyear = 2000\nchecked = \"no\"\n";
const FUNCTIONS: &str = "[\"alpha\"]\nkind = \"definition\"\nmethod = \"docs/methods/m.md#alpha\"\nrefs = []\n\n[\"beta\"]\nkind = \"textbook\"\nmethod = \"docs/methods/m.md#beta\"\nrefs = [{ work = \"smith2000\", locator = \"missing\", read = \"none\", role = \"formula\" }]\n";
const METHODS: &str = "# Methods: m\n\n## `alpha`\n\nText.\n\n## `beta`\n\nText.\n";

fn script() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tools/bibliography.py")
}

fn run(root: &Path, mode: &str) -> Output {
    Command::new("python3")
        .arg("-I")
        .arg(script())
        .arg(mode)
        .arg("--root")
        .arg(root)
        .arg("--modules")
        .arg("m")
        .output()
        .unwrap()
}

fn put(root: &Path, rel: &str, text: &str) {
    let path = root.join(rel);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

/// A consistent sample tree, already written by `--write`.
fn sample(name: &str) -> PathBuf {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("bib_{name}"));
    let _ = std::fs::remove_dir_all(&root);
    put(&root, "src/m.rs", SRC);
    put(&root, "docs/bibliography/works.toml", WORKS);
    put(&root, "docs/bibliography/functions.toml", FUNCTIONS);
    put(&root, "docs/bibliography/first-gaps.txt", "beta\n");
    put(&root, "docs/missing-citations.txt", "beta\tnot read\n");
    put(&root, "docs/methods/m.md", METHODS);
    assert!(run(&root, "--write").status.success());
    root
}

fn edit(root: &Path, rel: &str, from: &str, to: &str) {
    let path = root.join(rel);
    let text = std::fs::read_to_string(&path).unwrap();
    assert!(text.contains(from), "{rel} lacks {from}");
    std::fs::write(path, text.replace(from, to)).unwrap();
}

/// Run the check and require exit 1 with `needle` in the message.
fn fails_with(root: &Path, needle: &str) {
    let out = run(root, "--check");
    let text = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(1), "{text}");
    assert!(text.contains(needle), "wanted {needle:?} in {text}");
}

fn python_available() -> bool {
    tool_present::tool_present("python3", "--version")
}

#[test]
fn passes_on_the_sample() {
    if !python_available() {
        return;
    }
    // Given a consistent sample, when the check runs, then it succeeds.
    let root = sample("ok");
    let out = run(&root, "--check");
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn passes_on_the_crate() {
    if !python_available() {
        return;
    }
    // Given the crate with its joined files written, when the check runs, then it succeeds.
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let parts = Command::new("python3")
        .arg("-I")
        .arg(root.join("tools/parts.py"))
        .arg("--write")
        .current_dir(root)
        .output()
        .unwrap();
    assert!(parts.status.success());
    let out = Command::new("python3")
        .arg("-I")
        .arg(script())
        .arg("--check")
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn fails_on_a_new_function_with_no_entry() {
    if !python_available() {
        return;
    }
    // Given a new public function with no entry, when the check runs, then it fails and names it.
    let root = sample("new_fn");
    edit(
        &root,
        "src/m.rs",
        "pub fn beta() {}\n",
        "pub fn beta() {}\n\npub fn gamma() {}\n",
    );
    fails_with(&root, "gamma: no entry");
}

#[test]
fn fails_on_an_incomplete_function_not_in_the_gap_list() {
    if !python_available() {
        return;
    }
    // Given a function whose only ref has read none, when it is not in the gap list, then it fails.
    let root = sample("not_listed");
    put(&root, "docs/missing-citations.txt", "");
    fails_with(&root, "beta: incomplete");
}

#[test]
fn fails_on_a_gap_name_that_is_not_in_first_gaps() {
    if !python_available() {
        return;
    }
    // Given a gap name that first-gaps.txt lacks, when the check runs, then it fails.
    let root = sample("first_gaps");
    put(&root, "docs/bibliography/first-gaps.txt", "");
    fails_with(&root, "beta: not in docs/bibliography/first-gaps.txt");
}

#[test]
fn fails_on_a_complete_function_in_the_gap_list() {
    if !python_available() {
        return;
    }
    // Given a complete function in the gap list, when the check runs, then it fails.
    let root = sample("complete_listed");
    put(
        &root,
        "docs/missing-citations.txt",
        "beta\tnot read\nalpha\twrong\n",
    );
    put(&root, "docs/bibliography/first-gaps.txt", "beta\nalpha\n");
    fails_with(&root, "alpha: complete but in docs/missing-citations.txt");
}

#[test]
fn fails_on_a_name_that_is_not_in_src() {
    if !python_available() {
        return;
    }
    // Given an entry for a function that src/ lacks, when the check runs, then it fails.
    let root = sample("no_such_fn");
    let extra = format!(
        "{FUNCTIONS}\n[\"ghost\"]\nkind = \"definition\"\nmethod = \"docs/methods/m.md#alpha\"\n"
    );
    put(&root, "docs/bibliography/functions.toml", &extra);
    fails_with(&root, "ghost: entry for a function that does not exist");
}

#[test]
fn fails_on_a_ref_with_no_work() {
    if !python_available() {
        return;
    }
    // Given a ref that names no work, when the check runs, then it fails.
    let root = sample("no_work");
    edit(
        &root,
        "docs/bibliography/functions.toml",
        "work = \"smith2000\"",
        "work = \"nobody1999\"",
    );
    fails_with(&root, "ref names no work");
}

#[test]
fn fails_on_a_via_ref_without_via_and_a_direct_ref_without_locator() {
    if !python_available() {
        return;
    }
    // Given a via ref with no via key, when the check runs, then it fails.
    let root = sample("via");
    edit(
        &root,
        "docs/bibliography/functions.toml",
        "read = \"none\"",
        "read = \"via\", locator = \"p. 1\"",
    );
    edit(
        &root,
        "docs/bibliography/functions.toml",
        "locator = \"missing\", ",
        "",
    );
    fails_with(&root, "beta: a via ref needs `via`");
    // Given a direct ref with locator missing, when the check runs, then it fails.
    let root = sample("direct");
    edit(
        &root,
        "docs/bibliography/functions.toml",
        "read = \"none\"",
        "read = \"direct\"",
    );
    fails_with(&root, "beta: a direct or via ref needs a locator");
}

#[test]
fn fails_on_a_missing_heading() {
    if !python_available() {
        return;
    }
    // Given a method heading that is missing, when the check runs, then it fails.
    let root = sample("heading");
    edit(&root, "docs/methods/m.md", "## `beta`", "## `other`");
    fails_with(&root, "heading #beta is missing");
}

#[test]
fn check_writes_the_made_files_and_does_not_compare_them() {
    if !python_available() {
        return;
    }
    // Given a stale works.bib, when the check runs, then it passes and writes the file again.
    let root = sample("differs");
    put(&root, "docs/bibliography/works.bib", "stale\n");
    assert!(run(&root, "--check").status.success());
    let text = std::fs::read_to_string(root.join("docs/bibliography/works.bib")).unwrap();
    assert!(text.contains("smith2000"));
}

#[test]
fn fails_when_a_rustdoc_differs() {
    if !python_available() {
        return;
    }
    // Given a source file that differs from what --write gives, when the check runs, then it fails.
    let root = sample("rustdoc");
    edit(&root, "src/m.rs", "pub fn beta", "/// extra\npub fn beta");
    let out = run(&root, "--check");
    assert_eq!(out.status.code(), Some(1));
}

#[test]
fn fails_when_a_spec_reads_more_than_the_register() {
    if !python_available() {
        return;
    }
    // Given a spec citation with read direct of a work that the register has as none, then it fails.
    let root = sample("spec");
    put(
        &root,
        "spec/m.yaml",
        "citations:\n  - source: \"Smith (2000)\"\n    work: smith2000\n    locator: \"p. 1\"\n    read: direct\n",
    );
    fails_with(&root, "says more than the register");
}
