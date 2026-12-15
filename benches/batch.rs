//! Dependency-free timings and checks for the published batch measurements.
use std::fs;

#[test]
fn benchmark_document_has_all_measurements() -> Result<(), Box<dyn core::error::Error>> {
    // Given the report, when parsed, then each function, type and size has three timings.
    let doc = fs::read_to_string("docs/benchmarks.md")?;
    assert!(doc.contains("cargo test --offline --locked -j 2 --release --features simd --bench batch"));
    assert!(doc.contains("Processor family:") && doc.contains("Compiler:"));
    assert!(doc.contains("| Function | Type | Elements | Scalar loop (ns/element) | Scalar batch (ns/element) | SIMD batch (ns/element) |"));
    let rows: Vec<_> = doc.lines().filter(|line| line.starts_with("| rayleigh_")).collect();
    assert_eq!(rows.len(), 18);
    for name in ["rayleigh_q_sca_batch", "rayleigh_q_abs_batch", "rayleigh_q_ext_batch"] {
        for kind in ["f32", "f64"] {
            for size in ["64", "1000", "100000"] {
                let prefix = format!("| {name} | {kind} | {size} |");
                let matching: Vec<_> = rows.iter().filter(|line| line.starts_with(&prefix)).collect();
                assert_eq!(matching.len(), 1, "{prefix}");
                let row = matching.first().ok_or("missing measurement")?;
                let cells: Vec<_> = row.split('|').map(str::trim).collect();
                assert_eq!(cells.len(), 8);
                for cell in cells.iter().skip(4).take(3) {
                    let value: f64 = cell.parse()?;
                    assert!(value.is_finite() && value > 0.0);
                }
            }
        }
    }
    Ok(())
}

#[test]
fn readme_explains_simd_and_bit_parity() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README, when read, then it shows feature selection and bit parity.
    let readme = fs::read_to_string("README.md")?;
    assert!(readme.contains("features = [\"simd\"]"));
    assert!(readme.contains("same bits as the scalar functions"));
    assert!(readme.contains("docs/benchmarks.md"));
    Ok(())
}
