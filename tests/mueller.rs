//! Mueller replay checks (routes O and X) and sphere identities (route P).
mod common;

use ricemath_mie::mueller::{mueller_s11, mueller_s12, mueller_s33, mueller_s34};
use ricemath_mie::{Complex, Error};

#[test]
fn replay_s11_f64() {
    let r = common::replay::<f64, _>("mueller_s11", |a, _, _| {
        mueller_s11(a[0], common::m(a), a[3], &mut common::work(a[0])).map(common::re)
    });
    assert_eq!((r.rows, r.error_rows), (699, 15));
}

#[test]
fn replay_s11_f32() {
    let r = common::replay::<f32, _>("mueller_s11", |a, _, _| {
        mueller_s11(a[0], common::m(a), a[3], &mut common::work(a[0])).map(common::re)
    });
    assert_eq!((r.rows, r.error_rows), (693, 15));
}

#[test]
fn replay_s12_f64() {
    let r = common::replay::<f64, _>("mueller_s12", |a, _, _| {
        mueller_s12(a[0], common::m(a), a[3], &mut common::work(a[0])).map(common::re)
    });
    assert_eq!((r.rows, r.error_rows), (699, 15));
}

#[test]
fn replay_s12_f32() {
    let r = common::replay::<f32, _>("mueller_s12", |a, _, _| {
        mueller_s12(a[0], common::m(a), a[3], &mut common::work(a[0])).map(common::re)
    });
    assert_eq!((r.rows, r.error_rows), (685, 15));
}

#[test]
fn replay_s33_f64() {
    let r = common::replay::<f64, _>("mueller_s33", |a, _, _| {
        mueller_s33(a[0], common::m(a), a[3], &mut common::work(a[0])).map(common::re)
    });
    assert_eq!((r.rows, r.error_rows), (699, 15));
}

#[test]
fn replay_s33_f32() {
    let r = common::replay::<f32, _>("mueller_s33", |a, _, _| {
        mueller_s33(a[0], common::m(a), a[3], &mut common::work(a[0])).map(common::re)
    });
    assert_eq!((r.rows, r.error_rows), (685, 15));
}

#[test]
fn replay_s34_f64() {
    let r = common::replay::<f64, _>("mueller_s34", |a, _, _| {
        mueller_s34(a[0], common::m(a), a[3], &mut common::work(a[0])).map(common::re)
    });
    assert_eq!((r.rows, r.error_rows), (699, 15));
}

#[test]
fn replay_s34_f32() {
    let r = common::replay::<f32, _>("mueller_s34", |a, _, _| {
        mueller_s34(a[0], common::m(a), a[3], &mut common::work(a[0])).map(common::re)
    });
    assert_eq!((r.rows, r.error_rows), (656, 15));
}

#[test]
fn pure_matrix_identity_and_positive_intensity() {
    for x in [0.5_f64, 5.0, 50.0] {
        for m in [
            Complex::new(1.33, 0.0),
            Complex::new(1.5, 0.01),
            Complex::new(0.2, 3.0),
        ] {
            for mu in [1.0, 0.5, 0.0, -0.5, -1.0] {
                let mut work = common::work(x);
                let s11 = mueller_s11(x, m, mu, &mut work).unwrap();
                let s12 = mueller_s12(x, m, mu, &mut work).unwrap();
                let s33 = mueller_s33(x, m, mu, &mut work).unwrap();
                let s34 = mueller_s34(x, m, mu, &mut work).unwrap();
                assert!(s11 > 0.0, "x={x} m={m:?} mu={mu}: S11={s11}");
                let square = s11 * s11;
                let sum = s12 * s12 + s33 * s33 + s34 * s34;
                assert!(
                    (square - sum).abs() <= 1e-12 * square,
                    "x={x} m={m:?} mu={mu}: {square} {sum}"
                );
                if mu.to_bits() == 1.0_f64.to_bits() || mu.to_bits() == (-1.0_f64).to_bits() {
                    assert!(s12.abs() <= 1e-13 * s11, "x={x} m={m:?}: S12={s12}");
                    assert!(s34.abs() <= 1e-13 * s11, "x={x} m={m:?}: S34={s34}");
                }
            }
        }
    }
}

#[test]
fn input_error_order() {
    for f in [
        mueller_s11::<f64>,
        mueller_s12::<f64>,
        mueller_s33::<f64>,
        mueller_s34::<f64>,
    ] {
        for (x, m, mu, want) in [
            (0.0, Complex::new(-1.0, 0.0), 1.5, "x"),
            (1.0, Complex::new(-1.0, 0.0), 1.5, "m"),
            (1.0, Complex::new(1.5, 0.0), 1.5, "mu"),
            (1.0, Complex::new(1.5, 0.0), 0.0, "work"),
        ] {
            assert!(matches!(
                f(x, m, mu, &mut []),
                Err(Error::InvalidInput { name, .. }) if name == want
            ));
        }
    }
}

/// Shared helpers are compiled separately for each integration test target.
#[test]
fn replay_helpers_check_bounds_and_work_lengths() {
    assert!(common::close(1.0_f64, 1.0, 0.0));
    assert!(!common::close(f64::NAN, 1.0, 4.0));
    assert!(!common::close(1.0_f64 + 8.0 * f64::EPSILON, 1.0, 4.0));
    assert_eq!(common::re(1.0_f64), Complex::new(1.0, 0.0));
    assert_eq!(common::work(f64::NAN), []);
    assert_eq!(
        common::work(1.0_f64).len(),
        ricemath_mie::work_len(1.0_f64).unwrap()
    );
}
