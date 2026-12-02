//! Independent size-distribution oracle rows and conservation properties.
use ricemath_mie::{Complex, Error, Float, coefficients::work_len, efficiency as e};
fn replay<T: Float>(data: &str) {
    for line in data.lines().filter(|s| !s.starts_with('#')) {
        let c: Vec<_> = line.split('\t').collect();
        let y = {
            let parse = |s: &str| T::from_f64(s.parse().unwrap());
            let list = |s: &str| s.split_terminator(',').map(parse).collect::<Vec<T>>();
            let (xs, ws) = (list(c[1]), list(c[2]));
            let m = Complex::new(parse(c[3]), parse(c[4]));
            let mut work = vec![Complex::default(); c[5].parse().unwrap()];
            match c[0] {
                "single_scattering_albedo" => e::single_scattering_albedo(xs[0], m, &mut work),
                "mean_q_ext" => e::mean_q_ext(&xs, &ws, m, &mut work),
                "mean_q_sca" => e::mean_q_sca(&xs, &ws, m, &mut work),
                "mean_q_abs" => e::mean_q_abs(&xs, &ws, m, &mut work),
                _ => panic!("unknown function"),
            }
        };
        if c[10] == "-" {
            let o: f64 = c[6].parse().unwrap();
            let x: f64 = c[7].parse().unwrap();
            let scale: f64 = c[8].parse().unwrap();
            let k: f64 = c[9].parse().unwrap();
            assert!(
                (y.unwrap().to_f64() - o).abs() <= k * T::EPSILON.to_f64() * scale,
                "{line}"
            );
            assert!((x - o).abs() <= 1e-6 * scale, "route X: {line}");
        } else {
            let error = y.unwrap_err();
            assert!(
                matches!(error, Error::InvalidInput { name, .. } if name == c[10])
                    || matches!(error, Error::NoValue { .. } if c[10] == "NoValue"),
                "{line}"
            );
        }
    }
}
#[test]
fn generated_rows() {
    replay::<f64>(include_str!("data/size_distribution.tsv"));
    replay::<f32>(include_str!("data/size_distribution_f32.tsv"));
}
fn properties<T: Float>() {
    let bits = |y: Result<T, Error>| y.unwrap().to_f64().to_bits();
    let xs = [0.5, 5.0, 50.0].map(T::from_f64);
    let ws = [1.0, 2.0, 0.5].map(T::from_f64);
    let mut work = vec![Complex::default(); work_len(50.0).unwrap()];
    for (re, im) in [(1.33, 0.0), (1.5, 0.01), (0.2, 3.0)] {
        let m = Complex::new(T::from_f64(re), T::from_f64(im));
        for x in xs {
            assert_eq!(
                bits(e::mean_q_ext(&[x], &[T::ONE], m, &mut work)),
                bits(e::q_ext(x, m, &mut work))
            );
            let a = e::single_scattering_albedo(x, m, &mut work)
                .unwrap()
                .to_f64();
            assert!((0.0..=1.0).contains(&a));
            if im == 0.0 {
                assert!((a - 1.0).abs() <= 16.0 * T::EPSILON.to_f64());
            }
        }
        let e = e::mean_q_ext(&xs, &ws, m, &mut work).unwrap();
        let s = e::mean_q_sca(&xs, &ws, m, &mut work).unwrap();
        let a = e::mean_q_abs(&xs, &ws, m, &mut work).unwrap();
        assert!((e - s - a).abs() <= T::from_f64(16.0) * T::EPSILON * e.abs().max(T::ONE));
        for k in [-16, 1, 16] {
            let scaled = ws.map(|w| w * T::from_f64(2.0_f64.powi(k)));
            assert_eq!(
                e.to_f64().to_bits(),
                bits(e::mean_q_ext(&xs, &scaled, m, &mut work))
            );
        }
    }
}
#[test]
fn conservation_and_scaling() {
    properties::<f64>();
    properties::<f32>();
}
