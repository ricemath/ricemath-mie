//! Static checks of the C release workflow and its documentation.
use std::fs;

fn read(path: &str) -> String {
    fs::read_to_string(format!("{}/../{path}", env!("CARGO_MANIFEST_DIR"))).unwrap_or_default()
}

fn check_workflow(w: &str) -> Result<(), String> {
    for t in ["'v*'", "'c-v*'", "workflow_dispatch:"] {
        if !w.contains(t) {
            return Err(format!("missing trigger {t}"));
        }
    }
    for line in w
        .lines()
        .filter(|l| l.trim_start().trim_start_matches("- ").starts_with("uses:"))
    {
        let rest = line.split('@').nth(1).ok_or("unpinned uses")?;
        let sha = &rest[..rest.len().min(40)];
        let ok = sha.len() == 40
            && sha
                .bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b));
        if !ok || !rest[40..].starts_with(" # ") {
            return Err(format!("not pinned to a 40-hex SHA: {line}"));
        }
    }
    for t in [
        "x86_64-unknown-linux-gnu",
        "aarch64-unknown-linux-gnu",
        "x86_64-apple-darwin",
        "aarch64-apple-darwin",
        "x86_64-pc-windows-msvc",
        "SHA256SUMS.txt",
    ] {
        if !w.contains(t) {
            return Err(format!("missing {t}"));
        }
    }
    let rel = w.split("\n  release:").nth(1).ok_or("no release job")?;
    let cond = rel
        .lines()
        .find(|l| l.trim_start().starts_with("if:"))
        .ok_or("release has no if")?;
    if !cond.contains("github.event_name == 'push'") {
        return Err("release job is not gated on push".into());
    }
    Ok(())
}

#[test]
fn workflow_passes() {
    check_workflow(&read(".github/workflows/c-release.yml")).unwrap();
}

#[test]
fn workflow_fails_without_push_gate() {
    let w = read(".github/workflows/c-release.yml").replace("github.event_name == 'push' && ", "");
    assert!(check_workflow(&w).is_err());
}

#[test]
fn workflow_fails_with_unpinned_action() {
    let w = read(".github/workflows/c-release.yml").replace(
        "actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1",
        "actions/checkout@v7",
    );
    assert!(check_workflow(&w).is_err());
}

#[test]
fn docs_have_prebuilt_section() {
    let d = read("docs/c-api.md");
    for t in [
        "## Prebuilt archives",
        "https://github.com/ricemath/ricemath-mie/releases",
        "ricemath-mie-capi-<version>-<target>",
        "sha256sum -c SHA256SUMS.txt",
    ] {
        assert!(d.contains(t), "{t}");
    }
}

#[test]
fn workflow_has_ten_archives_and_no_fma() {
    let w = read(".github/workflows/c-release.yml");
    let matrix = w
        .split("    runs-on:")
        .next()
        .unwrap()
        .split("include:")
        .nth(1)
        .unwrap();
    assert_eq!(matrix.matches("- target:").count(), 10);
    assert_eq!(matrix.matches("level: baseline").count(), 6);
    assert_eq!(matrix.matches("level: x86-64-v3").count(), 2);
    assert_eq!(matrix.matches("level: x86-64-v4").count(), 2);
    assert!(matrix.contains("target: aarch64-pc-windows-msvc\n            os: windows-11-arm"));
    assert!(w.contains("RUSTFLAGS=-C target-cpu=$LEVEL -C target-feature=-fma"));
    assert!(!w.contains("target-cpu=native"));
    assert!(w.contains("-arch=$arch -host_arch=$arch"));
    assert!(w.contains("VC.Tools.ARM64"));
    assert!(w.contains("-eq 10"));
    assert!(!w.contains("-eq 5"));
    assert!(w.contains("built and not run"));
    assert!(w.contains("RICEMATH_MIE_LIB") || w.contains("run_wheel_replay.py"));
}

#[test]
fn docs_have_archive_table_with_normal_first() {
    let d = read("docs/c-api.md");
    let table = d
        .split("## Prebuilt archives")
        .nth(1)
        .unwrap()
        .split("\n## ")
        .next()
        .unwrap();
    let base = table.find("| baseline").unwrap_or(usize::MAX);
    let v3 = table.find("| x86-64-v3").unwrap_or(usize::MAX);
    assert!(base < v3 && v3 != usize::MAX);
    assert!(table.contains("/lib64/ld-linux-x86-64.so.2 --help"));
    assert!(table.contains("aarch64-pc-windows-msvc"));
}
