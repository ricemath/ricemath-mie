//! Rayleigh fixture replays (routes O and X) and small-sphere properties (route P).

mod common;

use ricemath_mie::coefficients::{coefficients, terms};
use ricemath_mie::rayleigh::{rayleigh_q_abs, rayleigh_q_ext, rayleigh_q_sca};
use ricemath_mie::{Complex, Error, Float};

fn replay_all<T: Float>() {
    let r = common::replay::<T, _>("rayleigh_q_sca", |a, _, _| {
        rayleigh_q_sca(a[0], common::m(a)).map(common::re)
    });
    assert_eq!((r.rows, r.error_rows), (80, 10));
    let r = common::replay::<T, _>("rayleigh_q_abs", |a, _, _| {
        rayleigh_q_abs(a[0], common::m(a)).map(common::re)
    });
    assert_eq!((r.rows, r.error_rows), (80, 10));
    let r = common::replay::<T, _>("rayleigh_q_ext", |a, _, _| {
        rayleigh_q_ext(a[0], common::m(a)).map(common::re)
    });
    assert_eq!((r.rows, r.error_rows), (80, 10));
}

#[test]
fn replay_f64() {
    replay_all::<f64>();
}

#[test]
fn replay_f32() {
    replay_all::<f32>();
}

fn real_index<T: Float>() {
    for re in [1.33, 1.5, 4.0, 0.75] {
        let m = Complex::real(T::from_f64(re));
        assert_eq!(rayleigh_q_abs(T::from_f64(0.01), m), Ok(T::ZERO));
    }
}

#[test]
fn real_index_has_zero_absorption() {
    real_index::<f64>();
    real_index::<f32>();
}

#[test]
fn small_sphere_matches_mie_series() {
    let x = 1e-4_f64;
    for (re, im) in [(1.5, 0.0), (1.5, 0.01), (0.2, 3.0)] {
        let m = Complex::new(re, im);
        let n = terms(x).unwrap();
        let mut a = vec![Complex::default(); n];
        let mut b = vec![Complex::default(); n];
        assert_eq!(coefficients(x, m, &mut a, &mut b), Ok(n));
        let (mut sca, mut ext) = (0.0, 0.0);
        for (i, (a, b)) in a.iter().zip(&b).enumerate() {
            let c = f64::from(u32::try_from(2 * (i + 1) + 1).expect("order fits u32"));
            sca += c * (a.norm_sqr() + b.norm_sqr());
            ext += c * (*a + *b).re;
        }
        sca *= 2.0 / (x * x);
        ext *= 2.0 / (x * x);
        let q_sca = rayleigh_q_sca(x, m).unwrap();
        assert!((q_sca - sca).abs() <= 1e-6 * sca.abs(), "m={m:?}");
        if im > 0.0 {
            let q_ext = rayleigh_q_ext(x, m).unwrap();
            assert!((q_ext - ext).abs() <= 1e-6 * ext.abs(), "m={m:?}");
        }
    }
}

fn input_rules<T: Float>() {
    for f in [
        rayleigh_q_sca::<T>,
        rayleigh_q_abs::<T>,
        rayleigh_q_ext::<T>,
    ] {
        let m = Complex::new(T::from_f64(1.5), T::from_f64(0.01));
        for x in [20.0, 20_000.0, 1e-10] {
            assert!(f(T::from_f64(x), m).unwrap().is_finite());
        }
        assert!(matches!(
            f(T::ZERO, m),
            Err(Error::InvalidInput { name: "x", .. })
        ));
        // Both arguments invalid: x must be checked first.
        assert!(matches!(
            f(T::ZERO, Complex::real(T::ZERO)),
            Err(Error::InvalidInput { name: "x", .. })
        ));
        assert!(matches!(
            f(T::ONE, Complex::real(T::ZERO)),
            Err(Error::InvalidInput { name: "m", .. })
        ));
    }
}

#[test]
fn closed_forms_accept_positive_sizes_and_check_inputs_in_order() {
    input_rules::<f64>();
    input_rules::<f32>();
}

#[test]
fn nonfinite_results_give_no_value() {
    let m = Complex::new(1.5_f64, 0.01);
    for f in [rayleigh_q_sca, rayleigh_q_abs, rayleigh_q_ext] {
        assert!(matches!(f(f64::MAX, m), Err(Error::NoValue { .. })));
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
