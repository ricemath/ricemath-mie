//! Static check: `release-ci.yml` tests the crate from its unpacked package in the jobs native, musl and emulated.
#![cfg(test)]
use std::fs;

fn read(path: &str) -> String {
    fs::read_to_string(format!("{}/../{path}", env!("CARGO_MANIFEST_DIR"))).unwrap_or_default()
}

/// The text of one job: from its header line to the next job header or the end of the file.
fn job<'a>(workflow: &'a str, name: &str) -> &'a str {
    let header = format!("\n  {name}:\n");
    let start = workflow.find(&header).unwrap_or(0);
    let rest = &workflow[start + 1..];
    let end = rest
        .match_indices("\n  ")
        .map(|(at, _)| at)
        .find(|&at| {
            let line = &rest[at + 1..];
            line.starts_with("  ")
                && !line.starts_with("   ")
                && line.contains(':')
                && at > 0
                && line
                    .lines()
                    .next()
                    .is_some_and(|l| l.trim_end().ends_with(':'))
        })
        .unwrap_or(rest.len());
    &rest[..end.max(1)]
}

fn common(text: &str, job_name: &str) {
    assert!(
        text.contains("cargo package --locked --no-verify --allow-dirty"),
        "{job_name}: cargo package"
    );
    assert!(text.contains("--config"), "{job_name}: patch config");
    assert!(
        text.contains("ricemath-mie-*.crate"),
        "{job_name}: crate file"
    );
    assert!(
        text.contains("-eq 1"),
        "{job_name}: exactly one .crate file"
    );
    assert!(
        text.contains("vendor/generated/num-core"),
        "{job_name}: core copy"
    );
    assert!(
        text.contains("--exclude ricemath-mie"),
        "{job_name}: other crates keep their tests"
    );
}

#[test]
fn given_release_ci_when_read_then_native_tests_the_unpacked_package() {
    let w = read(".github/workflows/release-ci.yml");
    let t = job(&w, "native");
    common(t, "native");
    assert!(
        t.contains("cygpath -u"),
        "Windows folder goes through cygpath -u"
    );
    assert!(
        t.contains("cargo test --release --config"),
        "package test uses --release"
    );
}

#[test]
fn given_release_ci_when_read_then_alpine_tests_the_unpacked_package() {
    let w = read(".github/workflows/release-ci.yml");
    let t = job(&w, "musl");
    common(t, "musl");
    assert!(
        t.contains("\"${CARGO_TARGET_DIR:-target}\"/package"),
        "Alpine package folder"
    );
    assert!(t.contains("sh -eu -c"), "Alpine runs sh");
}

#[test]
fn given_release_ci_when_read_then_emulated_tests_the_unpacked_package_with_cross() {
    let w = read(".github/workflows/release-ci.yml");
    let t = job(&w, "emulated");
    common(t, "emulated");
    assert!(t.contains("cross test --release --target ${{ matrix.target }} --config"));
    assert!(t.contains("CROSS_CONFIG: ${{ github.workspace }}/.github/cross.toml"));
    let cross = read(".github/cross.toml");
    for target in [
        "i686-unknown-linux-gnu",
        "armv7-unknown-linux-gnueabihf",
        "s390x-unknown-linux-gnu",
        "riscv64gc-unknown-linux-gnu",
        "powerpc64le-unknown-linux-gnu",
    ] {
        assert!(t.contains(&format!("- {target}")), "{target} in the matrix");
        assert!(
            cross.contains(&format!("[target.{target}]")),
            "{target} in cross.toml"
        );
    }
    for target in ["s390x-unknown-linux-gnu", "powerpc64le-unknown-linux-gnu"] {
        let at = cross.find(&format!("[target.{target}]")).unwrap_or(0);
        let table = cross[at..].lines().skip(1).take(1).collect::<String>();
        assert_eq!(table.trim(), "runner = \"native\"", "{target}");
    }
}
