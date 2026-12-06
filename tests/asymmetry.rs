//! Replay routes O and X and route P properties for asymmetry and radiation pressure.
mod common;

use ricemath_mie::asymmetry::{asymmetry, q_pr};
use ricemath_mie::coefficients::{coefficients, terms};
use ricemath_mie::{Complex, Error, Float};

fn replay_all<T: Float>() {
    let r = common::replay::<T, _>("asymmetry", |a, _, _| {
        asymmetry(a[0], common::m(a), &mut common::work(a[0])).map(common::re)
    });
    assert_eq!((r.rows, r.error_rows), (126, 12));
    let r = common::replay::<T, _>("q_pr", |a, _, _| {
        q_pr(a[0], common::m(a), &mut common::work(a[0])).map(common::re)
    });
    assert_eq!((r.rows, r.error_rows), (126, 12));
}

#[test]
fn replay_f64() {
    replay_all::<f64>();
}

#[test]
fn replay_f32() {
    replay_all::<f32>();
}

fn physical_bounds<T: Float>() {
    for x in [1e-3, 0.5, 5.0, 50.0, 500.0] {
        let x = T::from_f64(x);
        for (re, im) in [(1.33, 0.0), (1.5, 0.01), (0.2, 3.0), (10.0, 10.0)] {
            let m = Complex::new(T::from_f64(re), T::from_f64(im));
            let g = asymmetry(x, m, &mut common::work(x)).unwrap();
            assert!(g >= -T::ONE && g <= T::ONE, "x={x:?} m={m:?} g={g:?}");
        }
    }
    let x = T::from_f64(1e-3);
    let m = Complex::real(T::from_f64(1.5));
    let g = asymmetry(x, m, &mut common::work(x)).unwrap();
    assert!(g.abs() < T::from_f64(1e-5));

    let x = T::from_f64(100.0);
    let m = Complex::real(T::from_f64(1.33));
    let g = asymmetry(x, m, &mut common::work(x)).unwrap();
    assert!(g > T::HALF && g < T::ONE);
}

#[test]
fn physical_bounds_f64() {
    physical_bounds::<f64>();
}

#[test]
fn physical_bounds_f32() {
    physical_bounds::<f32>();
}

#[test]
fn radiation_pressure_identity() {
    for x in [0.5_f64, 5.0, 50.0] {
        let m = Complex::new(1.5, 0.01);
        let n = terms(x).unwrap();
        let (mut a, mut b) = (vec![Complex::default(); n], vec![Complex::default(); n]);
        assert_eq!(coefficients(x, m, &mut a, &mut b), Ok(n));
        let (mut s_ext, mut s_sca) = (0.0, 0.0);
        for (i, (a, b)) in a.iter().zip(&b).enumerate() {
            let c = f64::from(u32::try_from(2 * (i + 1) + 1).expect("order fits u32"));
            s_ext += c * (a.re + b.re);
            s_sca += c * (a.norm_sqr() + b.norm_sqr());
        }
        let q_ext = 2.0 * s_ext / (x * x);
        let q_sca = 2.0 * s_sca / (x * x);
        let g = asymmetry(x, m, &mut common::work(x)).unwrap();
        let pressure = q_pr(x, m, &mut common::work(x)).unwrap();
        assert!((pressure - (q_ext - g * q_sca)).abs() <= 1e-12 * q_ext);
    }
}

#[test]
fn error_order() {
    for function in [asymmetry::<f64>, q_pr::<f64>] {
        let bad_m = Complex::new(-1.0, 0.0);
        assert!(matches!(
            function(0.0, bad_m, &mut []),
            Err(Error::InvalidInput { name: "x", .. })
        ));
        assert!(matches!(
            function(1.0, bad_m, &mut []),
            Err(Error::InvalidInput { name: "m", .. })
        ));
        let mut short = common::work(1.0);
        short.pop();
        assert!(matches!(
            function(1.0, Complex::real(1.5), &mut short),
            Err(Error::InvalidInput { name: "work", .. })
        ));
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
