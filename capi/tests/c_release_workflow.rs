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
