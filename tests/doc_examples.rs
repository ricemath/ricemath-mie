//! Executable README examples and checks of its public function index.

#[test]
fn readme_block_1() {
    use ricemath_mie::{Complex, cross_section, q_ext, size_parameter, work_len};
    let radius = 100e-9_f64; // metres
    let wavelength = 550e-9; // vacuum wavelength, metres
    let x = size_parameter(radius, wavelength, 1.0).unwrap();
    let m = Complex::new(1.5, 0.0); // sphere index relative to the medium
    let mut work = vec![Complex::default(); work_len(x).unwrap()];
    let extinction = q_ext(x, m, &mut work).unwrap();
    let area = cross_section(extinction, radius).unwrap();
    assert!(extinction.is_finite() && area > 0.0);
    println!("Q_ext = {extinction}, extinction cross section = {area} m^2");
}

#[test]
fn readme_sections_and_complete_root_function_index() {
    // Given the root exports, when reading the README, then every function has one row.
    let readme = include_str!("../README.md");
    let mut remainder = readme;
    for heading in [
        "## What you can compute",
        "## Install and compute extinction",
        "## Function index",
        "## Errors and input rules",
        "## Accuracy and validation",
        "## Citations",
    ] {
        let (_, after) = remainder.split_once(heading).unwrap();
        remainder = after;
    }
    let root = include_str!("../src/lib.rs");
    for line in root
        .lines()
        .skip_while(|line| !line.contains("Root-level re-exports"))
        .filter(|line| line.starts_with("pub use "))
    {
        let (_, names) = line.split_once("::").unwrap();
        for name in names
            .split(['{', '}', ',', ';', ' '])
            .filter(|name| !name.is_empty())
        {
            assert_eq!(readme.matches(&format!("| `{name}` |")).count(), 1);
        }
    }
}
