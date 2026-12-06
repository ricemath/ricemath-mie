//! Phase and polarization replay checks (routes O and X) and properties (route P).
mod common;

use ricemath_mie::phase::{linear_polarization, phase_function};
use ricemath_mie::{Complex, Error};

#[test]
fn replay_phase_function_f64() {
    let r = common::replay::<f64, _>("phase_function", |a, _, _| {
        phase_function(a[0], common::m(a), a[3], &mut common::work(a[0])).map(common::re)
    });
    assert_eq!((r.rows, r.error_rows), (699, 15));
}

#[test]
fn replay_phase_function_f32() {
    let r = common::replay::<f32, _>("phase_function", |a, _, _| {
        phase_function(a[0], common::m(a), a[3], &mut common::work(a[0])).map(common::re)
    });
    assert_eq!((r.rows, r.error_rows), (699, 15));
}

#[test]
fn replay_linear_polarization_f64() {
    let r = common::replay::<f64, _>("linear_polarization", |a, _, _| {
        linear_polarization(a[0], common::m(a), a[3], &mut common::work(a[0])).map(common::re)
    });
    assert_eq!((r.rows, r.error_rows), (699, 15));
}

#[test]
fn replay_linear_polarization_f32() {
    let r = common::replay::<f32, _>("linear_polarization", |a, _, _| {
        linear_polarization(a[0], common::m(a), a[3], &mut common::work(a[0])).map(common::re)
    });
    assert_eq!((r.rows, r.error_rows), (699, 15));
}

#[test]
fn phase_normalizes_over_sphere() {
    let x = 0.5;
    let intervals = 2000;
    let h = 2.0 / f64::from(intervals);
    for m in [Complex::new(1.5, 0.0), Complex::new(1.5, 0.01)] {
        let mut work = common::work(x);
        let mut sum = 0.0;
        for j in 0..=intervals {
            let mu = -1.0 + f64::from(j) * h;
            let weight = if j == 0 || j == intervals {
                1.0
            } else if j % 2 == 0 {
                2.0
            } else {
                4.0
            };
            sum += weight * phase_function(x, m, mu, &mut work).unwrap();
        }
        let integral = 2.0 * core::f64::consts::PI * h * sum / 3.0;
        assert!((integral - 1.0).abs() < 1e-6, "m={m:?}: {integral}");
    }
}

#[test]
fn polarization_endpoints_and_bounds() {
    for x in [0.5_f64, 5.0, 50.0] {
        for m in [Complex::new(1.5, 0.0), Complex::new(1.5, 0.01)] {
            let mut work = common::work(x);
            for mu in [1.0, -1.0] {
                let p = linear_polarization(x, m, mu, &mut work).unwrap();
                assert!(p.abs() < 1e-13, "x={x} m={m:?} mu={mu}: {p}");
            }
            for mu in [0.5, 0.0, -0.5] {
                let p = linear_polarization(x, m, mu, &mut work).unwrap();
                assert!((-1.0..=1.0).contains(&p), "x={x} m={m:?} mu={mu}: {p}");
            }
        }
    }
}

#[test]
fn polarization_rayleigh_limit() {
    let x = 1e-3_f64;
    let m = Complex::new(1.5, 0.0);
    let mut work = common::work(x);
    for mu in [0.5, 0.0, -0.5] {
        let p = linear_polarization(x, m, mu, &mut work).unwrap();
        let limit = (1.0 - mu * mu) / (1.0 + mu * mu);
        assert!((p - limit).abs() < 1e-5, "mu={mu}: {p} versus {limit}");
    }
}

#[test]
fn input_error_order() {
    for f in [phase_function::<f64>, linear_polarization::<f64>] {
        let invalid_m = Complex::new(-1.0, 0.0);
        let m = Complex::new(1.5, 0.0);
        for (x, index, mu, expected) in [
            (f64::NAN, invalid_m, f64::NAN, "x"),
            (0.5, invalid_m, f64::NAN, "m"),
            (0.5, m, f64::NAN, "mu"),
            (0.5, m, 0.0, "work"),
        ] {
            let result = f(x, index, mu, &mut []);
            assert!(
                matches!(result, Err(Error::InvalidInput { name, .. }) if name == expected),
                "expected {expected}, got {result:?}"
            );
        }
        let mut short = common::work(0.5);
        short.pop();
        assert!(matches!(
            f(0.5, m, 0.0, &mut short),
            Err(Error::InvalidInput { name: "work", .. })
        ));
    }
}

#[test]
fn zero_scattering_has_no_normalized_value() {
    for f in [phase_function::<f64>, linear_polarization::<f64>] {
        assert!(matches!(
            f(0.5, Complex::new(1.0, 0.0), 0.0, &mut common::work(0.5)),
            Err(Error::NoValue { .. })
        ));
    }
}

/// The replay bound helper accepts equality and rejects NaN and an exceeded bound.
#[test]
fn replay_bound_helper_checks_limits() {
    assert!(common::close(1.0_f64, 1.0, 0.0));
    assert!(!common::close(f64::NAN, 1.0, 4.0));
    assert!(!common::close(1.0_f64 + 8.0 * f64::EPSILON, 1.0, 4.0));
}
