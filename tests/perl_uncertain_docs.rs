//! Perl measured-input page: the plain call comes first, the uncertainty section states
//! independence beside its example and shows a gradient calculation with the full covariance
//! matrix. The scenarios `Perl documentation and gate pass` and `Plain Perl calls remain unchanged`.
use std::fs;

fn page() -> String {
    fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/docs/perl.md")).unwrap()
}

#[test]
fn plain_call_comes_before_the_measured_call() {
    let p = page();
    let section = p
        .find("## Measured inputs and uncertainty")
        .expect("section");
    let plain = p[section..]
        .find("size_parameter( 0.5, 0.55, 1.33 )")
        .unwrap();
    let measured = p[section..]
        .find("{ value => 0.5, std_dev => 0.01 }")
        .unwrap();
    assert!(plain < measured);
    assert!(p[section..].contains("A plain call is unchanged"));
}

#[test]
fn independence_sits_beside_the_example_and_gradient_uses_full_matrix() {
    let p = page();
    let start = p.find("## Measured inputs and uncertainty").unwrap();
    let end = p.find("\n## Functions").unwrap();
    let s = &p[start..end];
    let example = s.find("Side by side").unwrap();
    let independence = s.find("**Independence.**").unwrap();
    assert!(independence > example && independence - example < 900);
    assert!(s.contains("full covariance matrix"));
    assert!(s.contains("g' C g"));
    for name in [
        "BadStdDev",
        "near_limit",
        "unavailable",
        "correlations would be lost",
    ] {
        assert!(s.contains(name), "{name}");
    }
}

#[test]
fn perl_module_is_listed_in_the_manifest() {
    let m = fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/perl/MANIFEST")).unwrap();
    assert!(m.contains("lib/Math/RiceMath/Mie/Uncertain.pm"));
    assert!(m.contains("t/04-uncertain.t"));
}
