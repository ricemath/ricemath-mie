//! Assistant descriptions cover the Python API, examples, search, and package data.

use std::path::Path;
use std::process::Command;

fn python(arguments: &[&str]) {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let library = root.join("target/release/libricemath_mie_capi.so");
    let result = Command::new("python3")
        .args(arguments)
        .current_dir(root)
        .env("PYTHONPATH", root.join("python"))
        .env("PYTHONDONTWRITEBYTECODE", "1")
        .env("RICEMATH_MIE_LIB", library)
        .output()
        .expect("start Python assistant check");
    assert!(
        result.status.success(),
        "{}{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
}

#[test]
fn missing_entry_wrong_example_and_unfindable_question_are_rejected() {
    python(&["tools/check_assistant.py", "pyrmathmie", "--self-test"]);
}

#[test]
fn examples_match_and_questions_find_their_functions() {
    python(&["tools/check_assistant.py", "pyrmathmie"]);
}

#[test]
fn package_resource_matches_documented_catalog() {
    python(&[
        "python/check_assistant_resource.py",
        "docs/assistant/functions.json",
    ]);
}
