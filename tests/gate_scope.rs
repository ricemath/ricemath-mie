//! The review gate scope: `tools/gate_scope.py --self-test` must pass.
//!
//! The crate package has no `tools/` folder, so the test passes with a message when the script or
//! python3 is not there.

use std::path::Path;
use std::process::Command;

#[test]
fn gate_scope_self_test_passes() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let script = root.join("tools/gate_scope.py");
    if !script.is_file() {
        eprintln!("skipped: tools/gate_scope.py is not in this package");
        return;
    }
    let run = Command::new("python3")
        .arg("-I")
        .arg(&script)
        .arg("--self-test")
        .current_dir(root)
        .output();
    let Ok(out) = run else {
        assert_ne!(
            std::env::var("RICEMATH_REPO_TESTS").as_deref(),
            Ok("1"),
            "MISSING TOOL: python3"
        );
        eprintln!("skipped: python3 is not installed");
        return;
    };
    assert!(
        out.status.success(),
        "gate_scope self-test failed:\n{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
}
