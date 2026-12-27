//! Linux: the shared library has the SONAME lib<name>.so, and a program linked with its full path
//! records only the short name in NEEDED.
#![cfg(target_os = "linux")]
use std::path::{Path, PathBuf};
use std::process::Command;

const CRATE: &str = "ricemath-mie-capi";
const LIB: &str = "libricemath_mie_capi.so";

type TestResult = Result<(), String>;

fn target_dir() -> PathBuf {
    match std::env::var_os("CARGO_TARGET_DIR") {
        Some(d) => PathBuf::from(d),
        None => Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join("target"),
    }
}

fn run(cmd: &mut Command) -> Result<String, String> {
    let out = cmd
        .output()
        .map_err(|e| format!("{cmd:?} did not start: {e}"))?;
    if !out.status.success() {
        return Err(format!(
            "{cmd:?} failed: {}",
            String::from_utf8_lossy(&out.stderr)
        ));
    }
    Ok(String::from_utf8_lossy(&out.stdout).into_owned())
}

fn build_library() -> Result<PathBuf, String> {
    // The test builds the library itself: an old file in target/ may predate the change.
    run(Command::new(env!("CARGO")).args(["build", "--offline", "-p", CRATE]))?;
    let lib = target_dir().join("debug").join(LIB);
    if !lib.is_file() {
        return Err(format!("missing {}", lib.display()));
    }
    Ok(lib)
}

fn dynamic_section(path: &Path) -> Result<String, String> {
    run(Command::new("readelf").arg("-d").arg(path))
}

fn needed(section: &str) -> Vec<String> {
    section
        .lines()
        .filter(|l| l.contains("(NEEDED)"))
        .filter_map(|l| l.split('[').nth(1)?.split(']').next().map(str::to_string))
        .collect()
}

#[test]
fn shared_library_has_short_soname() -> TestResult {
    let lib = build_library()?;
    let section = dynamic_section(&lib)?;
    let soname = section
        .lines()
        .find(|l| l.contains("(SONAME)"))
        .and_then(|l| l.split('[').nth(1)?.split(']').next())
        .map(str::to_string);
    assert_eq!(soname.as_deref(), Some(LIB));
    Ok(())
}

#[test]
fn program_linked_by_full_path_needs_short_name_only() -> TestResult {
    let lib = build_library()?;
    let dir = target_dir().join("soname-test");
    std::fs::create_dir_all(&dir).map_err(|e| format!("test folder {}: {e}", dir.display()))?;
    let src = dir.join("empty.c");
    std::fs::write(&src, "int main(void) { return 0; }\n")
        .map_err(|e| format!("write source {}: {e}", src.display()))?;
    let exe = dir.join("needed-check");
    // The program uses no symbol of the library, so the linker must keep the link with it.
    run(Command::new("cc")
        .arg(&src)
        .arg("-Wl,--no-as-needed")
        .arg(&lib)
        .arg("-o")
        .arg(&exe))?;
    let names = needed(&dynamic_section(&exe)?);
    assert!(names.iter().any(|n| n == LIB), "NEEDED is {names:?}");
    assert!(
        names.iter().all(|n| !n.contains('/')),
        "NEEDED has a path: {names:?}"
    );
    Ok(())
}
