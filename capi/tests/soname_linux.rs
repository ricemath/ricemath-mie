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

fn build_library() -> Result<(), String> {
    // The test builds the library itself: an old file in target/ may predate the change.
    run(Command::new(env!("CARGO")).args(["build", "--offline", "-p", CRATE]))?;
    Ok(())
}

/// Folders where cargo puts the shared library: the target folder with and without the folder
/// of the target triple, for debug and release.
fn candidate_paths() -> Vec<PathBuf> {
    let base = target_dir();
    let mut dirs = vec![base.clone()];
    if let Some(triple) = std::env::var_os("CARGO_BUILD_TARGET") {
        dirs.push(base.join(triple));
    }
    let mut out = Vec::new();
    for dir in &dirs {
        for profile in ["debug", "release"] {
            out.push(dir.join(profile).join(LIB));
        }
    }
    out
}

/// A build that cannot give a shared library: musl (Alpine) makes none with the usual
/// settings, and a cross build of another system is not the machine that runs the test.
fn cannot_make_shared_library() -> Option<&'static str> {
    if cfg!(target_env = "musl") {
        Some("target_env musl")
    } else if std::env::var_os("CARGO_BUILD_TARGET").is_some() {
        Some("cross build for another system")
    } else {
        None
    }
}

/// Returns the library, or None when the test ends early with a printed line (musl or cross
/// builds without a shared library). On the normal Linux jobs a missing library is an error.
fn locate_library() -> Result<Option<PathBuf>, String> {
    build_library()?;
    if let Some(lib) = candidate_paths().into_iter().find(|p| p.is_file()) {
        return Ok(Some(lib));
    }
    if let Some(why) = cannot_make_shared_library() {
        // Written straight to stderr: the print macros are denied by the project lint.
        let _ = std::io::Write::write_fmt(
            &mut std::io::stderr(),
            format_args!("soname test skipped: no {LIB} was built ({why})\n"),
        );
        return Ok(None);
    }
    Err(format!("missing {LIB} in {:?}", candidate_paths()))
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
    let Some(lib) = locate_library()? else {
        return Ok(());
    };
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
    let Some(lib) = locate_library()? else {
        return Ok(());
    };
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
