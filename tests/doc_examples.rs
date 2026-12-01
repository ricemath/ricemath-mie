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

#[test]
fn package_and_repository_metadata_fit_discovery_limits() {
    // Given discovery metadata, when checked, then descriptions and lists fit their limits.
    assert!(env!("CARGO_PKG_DESCRIPTION").len() <= 200);
    let manifest = include_str!("../Cargo.toml");
    let keywords = string_array(manifest, "keywords");
    assert!(!keywords.is_empty() && keywords.len() <= 5);
    for category in string_array(manifest, "categories") {
        assert!(["science", "mathematics", "no-std"].contains(&category));
    }
    let metadata = include_str!("../docs/metadata.toml");
    let description = metadata
        .strip_prefix("description = \"")
        .unwrap()
        .split('"')
        .next()
        .unwrap();
    assert!(!description.is_empty() && description.len() <= 350);
    for (field, minimum, maximum) in [("topics", 1, 20), ("search_phrases", 10, 20)] {
        let values = string_array(metadata, field);
        assert!((minimum..=maximum).contains(&values.len()), "{field}");
        for value in values {
            assert_ne!(value, "");
            if field == "topics" {
                assert!(
                    value
                        .bytes()
                        .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'-')
                );
            }
        }
    }
}

fn string_array<'a>(source: &'a str, field: &str) -> Vec<&'a str> {
    let marker = format!("{field} = [");
    let (_, rest) = source.split_once(&marker).unwrap();
    let (array, _) = rest.split_once(']').unwrap();
    array.split('"').skip(1).step_by(2).collect()
}
