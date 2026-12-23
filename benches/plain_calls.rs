//! Dependency-free timing of the three primary efficiency calls.
use core::hint::black_box;
use ricemath_mie::{Complex, Error, Float, q_abs, q_ext, q_sca, work_len};
use std::{
    io::{self, Write},
    time::Instant,
};

type Scalar<T> = fn(T, Complex<T>, &mut [Complex<T>]) -> Result<T, Error>;

fn report<T: Float>(kind: &str, out: &mut impl Write) -> Result<(), Box<dyn core::error::Error>> {
    let functions: [(&str, Scalar<T>); 3] = [("q_ext", q_ext), ("q_sca", q_sca), ("q_abs", q_abs)];
    let x = T::from_f64(1.0);
    let m = Complex::new(T::from_f64(1.5), T::from_f64(0.125));
    let mut work = vec![Complex::default(); work_len(x)?];
    for (name, function) in functions {
        black_box(function(black_box(x), black_box(m), &mut work)?);
        let mut samples = [0.0; 7];
        for sample in &mut samples {
            let start = Instant::now();
            for _ in 0..10_000 {
                black_box(function(black_box(x), black_box(m), black_box(&mut work))?);
            }
            *sample = start.elapsed().as_secs_f64() * 1e9 / 10_000.0;
        }
        samples.sort_by(f64::total_cmp);
        writeln!(
            out,
            "| {name} | {kind} | {:.2} |",
            samples.get(3).ok_or("median")?
        )?;
    }
    Ok(())
}

#[test]
#[ignore = "manual timing; no timing assertion in the gate"]
fn plain_calls() -> Result<(), Box<dyn core::error::Error>> {
    let mut out = io::stdout().lock();
    report::<f64>("f64", &mut out)?;
    report::<f32>("f32", &mut out)
}
