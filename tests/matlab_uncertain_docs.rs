//! MATLAB measured-input page: plain call first, side-by-side example, independence beside it,
//! the full-covariance gradient calculation and the double-handle limitation.
//! Scenarios `Binding documentation meets the page standard` and `Plain MATLAB calls remain unchanged`.
use std::fs;

fn section() -> String {
    let p = fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/docs/matlab.md")).unwrap();
    let start = p.find("## Measured inputs and uncertainty").unwrap();
    let end = start + p[start..].find("\n## Release notes").unwrap();
    p[start..end].to_string()
}

#[test]
fn plain_call_comes_before_the_measured_call() {
    let s = section();
    let plain = s.find("size_parameter(0.5, 0.55, 1)").unwrap();
    let measured = s.find("struct('value', 0.5, 'std_dev', 0.01)").unwrap();
    assert!(plain < measured);
    assert!(s.contains("A plain call is unchanged"));
}

#[test]
fn independence_sits_beside_the_example_and_gradient_uses_full_matrix() {
    let s = section();
    let example = s.find("Side by side").unwrap();
    let independence = s.find("**Independence.**").unwrap();
    assert!(independence > example && independence - example < 900);
    assert!(s.contains("full covariance matrix"));
    assert!(s.contains("g' C g"));
    for name in [
        "bad_std_dev",
        "near_limit",
        "unavailable",
        "cannot tell a RiceMath `Uncertain` handle",
    ] {
        assert!(s.contains(name), "{name}");
    }
}

#[test]
fn generated_gateway_has_a_measured_entry_for_every_propagation_export() {
    let h = fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/capi/include/ricemath_mie_uncertain.h"
    ))
    .unwrap();
    let t = fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/matlab/generated/ricemath_mie_mex_table.h"
    ))
    .unwrap();
    let mut count = 0;
    for line in h
        .lines()
        .filter(|l| l.starts_with("/* ") && l.contains(" inputs, "))
    {
        let name = line[3..].split(':').next().unwrap();
        assert!(t.contains(&format!("{{\"{name}\", ")), "{name}");
        assert!(t.contains(&format!("rm_mie_{name}_propagate}}")), "{name}");
        count += 1;
    }
    assert_eq!(count, 18);
}
