//! Additional release verification; independent references are generated outside Rust.
mod common;
use ricemath_mie::*;

#[test]
fn fresh_points_are_generated() {
    let text = include_str!("sverif/generated/fresh_points.tsv");
    assert!(text.starts_with("# generator: tools/sverif/fresh_points.py"));
    assert!(text.contains("mpmath 1.3.0"));
    assert!(text.lines().filter(|l| !l.starts_with('#')).count() > 1);
}
