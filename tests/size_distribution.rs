//! Independent size-distribution oracle rows and conservation properties.
use ricemath_mie::{Complex, Error, Float, coefficients::work_len, efficiency::*};

fn evaluate<T: Float>(c: &[&str]) -> Result<T, Error> {
    let parse = |s: &str| T::from_f64(s.parse().unwrap());
    let xs: Vec<T> = c[1]
        .split(',')
        .filter(|s| !s.is_empty())
        .map(parse)
        .collect();
    let ws: Vec<T> = c[2]
        .split(',')
        .filter(|s| !s.is_empty())
        .map(parse)
        .collect();
    let m = Complex::new(parse(c[3]), parse(c[4]));
    let mut work = vec![Complex::default(); c[5].parse().unwrap()];
    match c[0] {
        "single_scattering_albedo" => single_scattering_albedo(xs[0], m, &mut work),
        "mean_q_ext" => mean_q_ext(&xs, &ws, m, &mut work),
        "mean_q_sca" => mean_q_sca(&xs, &ws, m, &mut work),
        "mean_q_abs" => mean_q_abs(&xs, &ws, m, &mut work),
        _ => panic!("unknown function"),
    }
}
fn replay<T: Float>(data: &str) {
    for line in data
        .lines()
        .filter(|s| !s.starts_with('#') && !s.is_empty())
    {
        let c: Vec<_> = line.split('\t').collect();
        let y = evaluate::<T>(&c);
        if c[10] != "-" {
            assert!(
                match y.unwrap_err() {
                    Error::InvalidInput { name, .. } => name == c[10],
                    Error::NoValue { .. } => c[10] == "NoValue",
                    _ => false,
                },
                "{line}"
            );
        } else {
            let o: f64 = c[6].parse().unwrap();
            let x: f64 = c[7].parse().unwrap();
            let scale: f64 = c[8].parse().unwrap();
            let k: f64 = c[9].parse().unwrap();
            assert!(
                (y.unwrap().to_f64() - o).abs() <= k * T::EPSILON.to_f64() * scale,
                "{line}"
            );
            assert!((x - o).abs() <= 1e-6 * scale, "route X: {line}");
        }
    }
}
#[test]
fn generated_f64() {
    replay::<f64>(include_str!("data/size_distribution.tsv"));
}
#[test]
fn generated_f32() {
    replay::<f32>(include_str!("data/size_distribution_f32.tsv"));
}
fn properties<T: Float>() {
    let xs = [0.5, 5.0, 50.0].map(T::from_f64);
    let ws = [1.0, 2.0, 0.5].map(T::from_f64);
    let mut work = vec![Complex::default(); work_len(50.0).unwrap()];
    for (re, im) in [(1.33, 0.0), (1.5, 0.01), (0.2, 3.0)] {
        let m = Complex::new(T::from_f64(re), T::from_f64(im));
        for x in xs {
            assert_eq!(
                mean_q_ext(&[x], &[T::ONE], m, &mut work)
                    .unwrap()
                    .to_f64()
                    .to_bits(),
                q_ext(x, m, &mut work).unwrap().to_f64().to_bits()
            );
            let a = single_scattering_albedo(x, m, &mut work).unwrap().to_f64();
            assert!((0.0..=1.0).contains(&a));
            if im == 0.0 {
                assert!((a - 1.0).abs() <= 16.0 * T::EPSILON.to_f64());
            }
        }
        let e = mean_q_ext(&xs, &ws, m, &mut work).unwrap();
        let s = mean_q_sca(&xs, &ws, m, &mut work).unwrap();
        let a = mean_q_abs(&xs, &ws, m, &mut work).unwrap();
        assert!((e - s - a).abs() <= T::from_f64(16.0) * T::EPSILON * e.abs().max(T::ONE));
        for k in [-16, 1, 16] {
            let scaled = ws.map(|w| w * T::from_f64(2.0_f64.powi(k)));
            assert_eq!(
                e.to_f64().to_bits(),
                mean_q_ext(&xs, &scaled, m, &mut work)
                    .unwrap()
                    .to_f64()
                    .to_bits()
            );
        }
    }
}
#[test]
fn conservation_and_scaling() {
    properties::<f64>();
    properties::<f32>();
}
