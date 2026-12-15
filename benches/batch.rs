//! Dependency-free timings and checks for the published batch measurements.
use std::fs;

#[test]
fn benchmark_document_has_all_measurements() -> Result<(), Box<dyn core::error::Error>> {
    // Given the report, when parsed, then each function, type and size has three timings.
    let doc = fs::read_to_string("docs/benchmarks.md")?;
    assert!(
        doc.contains("cargo test --offline --locked -j 2 --release --features simd --bench batch")
    );
    assert!(doc.contains("Processor family:") && doc.contains("Compiler:"));
    assert!(doc.contains("| Function | Type | Elements | Scalar loop (ns/element) | Scalar batch (ns/element) | SIMD batch (ns/element) |"));
    let rows: Vec<_> = doc
        .lines()
        .filter(|line| line.starts_with("| rayleigh_"))
        .collect();
    assert_eq!(rows.len(), 18);
    for name in [
        "rayleigh_q_sca_batch",
        "rayleigh_q_abs_batch",
        "rayleigh_q_ext_batch",
    ] {
        for kind in ["f32", "f64"] {
            for size in ["64", "1000", "100000"] {
                let prefix = format!("| {name} | {kind} | {size} |");
                let matching: Vec<_> = rows
                    .iter()
                    .filter(|line| line.starts_with(&prefix))
                    .collect();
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

#[cfg(feature = "simd")]
mod timing {
    use core::hint::black_box;
    use std::io::{self, Write};
    use std::time::Instant;

    use ricemath_mie::{
        BatchError, Complex, Error, Float, batch_kernel, rayleigh_q_abs, rayleigh_q_abs_batch,
        rayleigh_q_ext, rayleigh_q_ext_batch, rayleigh_q_sca, rayleigh_q_sca_batch,
    };

    type Scalar<T> = fn(T, Complex<T>) -> Result<T, Error>;
    type Batch<T> = fn(&[T], &[Complex<T>], &mut [Result<T, Error>]) -> Result<(), BatchError>;

    /// Median of seven samples, after one warm-up. Allocation is outside the timer.
    fn elapsed(mut run: impl FnMut(), elements: u32, repeats: u32) -> f64 {
        run();
        let mut samples = [0.0_f64; 7];
        for sample in &mut samples {
            let start = Instant::now();
            for _ in 0..repeats {
                run();
            }
            *sample =
                start.elapsed().as_secs_f64() * 1e9 / (f64::from(elements) * f64::from(repeats));
        }
        samples.sort_by(f64::total_cmp);
        samples.get(3).copied().unwrap_or(0.0)
    }

    /// Report scalar and batch times on the same varying, valid inputs.
    fn report<T: Float>(kind: &str, writer: &mut impl Write) -> io::Result<()> {
        let functions: [(&str, Scalar<T>, Batch<T>); 3] = [
            ("rayleigh_q_sca_batch", rayleigh_q_sca, rayleigh_q_sca_batch),
            ("rayleigh_q_abs_batch", rayleigh_q_abs, rayleigh_q_abs_batch),
            ("rayleigh_q_ext_batch", rayleigh_q_ext, rayleigh_q_ext_batch),
        ];
        for (name, scalar, batch) in functions {
            for len in [64_u32, 1000, 100_000] {
                let xs: Vec<T> = (0..len)
                    .map(|i| T::from_f64(0.001 + f64::from(i % 100) * 0.0001))
                    .collect();
                let ms: Vec<Complex<T>> = (0..len)
                    .map(|i| {
                        Complex::new(
                            T::from_f64(1.1 + f64::from(i % 17) * 0.1),
                            T::from_f64(0.01 + f64::from(i % 13) * 0.01),
                        )
                    })
                    .collect();
                let mut out = vec![Ok(T::ZERO); xs.len()];
                let repeats = (300_000 / len).max(1);
                let scalar_time = elapsed(
                    || {
                        for ((x, m), value) in
                            black_box(&xs).iter().zip(black_box(&ms)).zip(&mut out)
                        {
                            *value = scalar(*x, *m);
                        }
                        black_box(&out);
                    },
                    len,
                    repeats,
                );
                let mut times = [0.0; 2];
                for (force, time) in [true, false].into_iter().zip(&mut times) {
                    ricemath_mie::batch::test_hook::force_scalar_kernel(force);
                    *time = elapsed(
                        || {
                            assert_eq!(batch(black_box(&xs), black_box(&ms), &mut out), Ok(()));
                            black_box(&out);
                        },
                        len,
                        repeats,
                    );
                    for ((x, m), value) in xs.iter().zip(&ms).zip(&out) {
                        let bits = |v: T| v.to_f64().to_bits();
                        assert_eq!(value.map(bits), scalar(*x, *m).map(bits));
                        assert!(value.is_ok());
                    }
                }
                let mut times = times.into_iter();
                let scalar_batch = times.next().unwrap_or(0.0);
                let simd_batch = times.next().unwrap_or(0.0);
                writeln!(
                    writer,
                    "| {name} | {kind} | {len} | {scalar_time:.2} | {scalar_batch:.2} | {simd_batch:.2} |"
                )?;
            }
        }
        Ok(())
    }

    #[test]
    #[ignore = "Explicit release-mode measurement; normal checks validate the report only"]
    fn measurements() -> io::Result<()> {
        ricemath_mie::batch::test_hook::force_scalar_kernel(false);
        assert_ne!(batch_kernel(), "scalar", "a SIMD processor is required");
        let mut writer = io::stdout().lock();
        writeln!(writer, "Kernel: {}", batch_kernel())?;
        writeln!(
            writer,
            "| Function | Type | Elements | Scalar loop (ns/element) | Scalar batch (ns/element) | SIMD batch (ns/element) |"
        )?;
        writeln!(writer, "|---|---|---|---|---|---|")?;
        report::<f32>("f32", &mut writer)?;
        report::<f64>("f64", &mut writer)
    }
}
