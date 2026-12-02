//! Lidar ratio fixture replay and physical properties.

use ricemath_mie::backscatter::{lidar_ratio, q_back};
use ricemath_mie::coefficients::{terms, work_len};
use ricemath_mie::efficiency::q_ext;
use ricemath_mie::{Complex, Error, Float};

fn replay<T: Float>(fixture: &str) {
    for line in fixture
        .lines()
        .filter(|line| !line.starts_with('#') && !line.is_empty())
    {
        let c: Vec<_> = line.split('\t').collect();
        let parse = |s: &str| s.parse::<f64>().unwrap();
        let (x, re, im) = (
            T::from_f64(parse(c[1])),
            T::from_f64(parse(c[2])),
            T::from_f64(parse(c[3])),
        );
        let result = if c[4] == "InvalidInput:work" {
            let mut short = vec![Complex::default(); work_len(x).unwrap() - 1];
            lidar_ratio(x, Complex::new(re, im), &mut short)
        } else if c[4] == "InvalidInput:x" {
            lidar_ratio(x, Complex::new(re, im), &mut [])
        } else {
            let mut work = vec![Complex::default(); work_len(x).unwrap()];
            lidar_ratio(x, Complex::new(re, im), &mut work)
        };
        if c[4] != "-" {
            assert!(
                matches!(
                    result,
                    Err(Error::InvalidInput { .. } | Error::NoValue { .. })
                ),
                "{line}"
            );
            continue;
        }
        let value = result.unwrap().to_f64();
        let oracle = parse(c[5]);
        let bound = parse(c[7]) * T::EPSILON.to_f64() * parse(c[6]);
        assert!(
            (value - oracle).abs() <= bound,
            "{line}: got {value}, bound {bound}"
        );
        if c[8] != "-" && T::MANTISSA_DIGITS == 53 && x.to_f64() <= 20.0 && im == T::ZERO {
            let mut work = vec![Complex::default(); work_len(x).unwrap()];
            let ext_value = q_ext(x, Complex::new(re, im), &mut work).unwrap();
            let back_value = q_back(x, Complex::new(re, im), &mut work).unwrap();
            let from_efficiencies =
                4.0 * core::f64::consts::PI * ext_value.to_f64() / back_value.to_f64();
            assert!(
                (value - from_efficiencies).abs() <= 64.0 * T::EPSILON.to_f64() * value.abs(),
                "{line}"
            );
        }
    }
}

#[test]
fn generated_routes_f64() {
    replay::<f64>(include_str!("data/lidar_ratio.tsv"));
}

#[test]
fn generated_routes_f32() {
    replay::<f32>(include_str!("data/lidar_ratio_f32.tsv"));
}

#[test]
fn small_sphere_and_efficiency_identity() {
    for x in [1e-3_f64, 0.1, 1.0, 5.0, 20.0] {
        let m = Complex::real(1.33);
        let mut work = vec![Complex::default(); work_len(x).unwrap()];
        let ratio = lidar_ratio(x, m, &mut work).unwrap();
        assert!(ratio > 0.0);
        let qext = q_ext(x, m, &mut work).unwrap();
        let qback = q_back(x, m, &mut work).unwrap();
        assert!(
            (ratio - 4.0 * core::f64::consts::PI * qext / qback).abs()
                <= 64.0 * f64::EPSILON * ratio
        );
        let n = terms(x).unwrap();
        let mut ext = 0.0;
        let mut back = Complex::real(0.0);
        for k in 1..=n {
            let c = f64::from(u32::try_from(2 * k + 1).unwrap());
            let a = work[k - 1];
            let b = work[n + k - 1];
            ext += c * (a.re + b.re);
            let sign = if k % 2 == 0 { 1.0 } else { -1.0 };
            back = back + (a - b).scale(c * sign);
        }
        let ext_efficiency = 2.0 * ext / (x * x);
        let back_efficiency = back.norm_sqr() / (x * x);
        assert!(
            (ratio - 4.0 * core::f64::consts::PI * ext_efficiency / back_efficiency).abs()
                <= 64.0 * f64::EPSILON * ratio
        );
        if x < 0.002 {
            assert!((ratio - 8.0 * core::f64::consts::PI / 3.0).abs() < 1e-5 * ratio);
        }
    }
}

#[test]
fn input_errors_and_zero_backscatter() {
    assert!(matches!(
        lidar_ratio(f64::NAN, Complex::real(1.5), &mut []),
        Err(Error::InvalidInput { name: "x", .. })
    ));
    assert!(matches!(
        lidar_ratio(1.0, Complex::new(1.5, -0.1), &mut []),
        Err(Error::InvalidInput { name: "m", .. })
    ));
    let mut short = vec![Complex::default(); work_len(1.0).unwrap() - 1];
    assert!(matches!(
        lidar_ratio(1.0, Complex::real(1.5), &mut short),
        Err(Error::InvalidInput { name: "work", .. })
    ));
    let mut work = vec![Complex::default(); work_len(1.0).unwrap()];
    assert!(matches!(
        lidar_ratio(1.0, Complex::real(1.0), &mut work),
        Err(Error::NoValue { .. })
    ));
}
