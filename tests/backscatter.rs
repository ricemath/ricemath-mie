//! Fixture replay (routes O and X) and backscattering properties (route P).
mod common;

use ricemath_mie::backscatter::q_back;
use ricemath_mie::coefficients::{coefficients, terms};
use ricemath_mie::{Complex, Error, Float};

#[test]
fn replay_f64() {
    let r = common::replay::<f64, _>("q_back", |a, _, _| {
        q_back(a[0], common::m(a), &mut common::work(a[0])).map(common::re)
    });
    assert_eq!((r.rows, r.error_rows), (126, 12));
}

#[test]
fn replay_f32() {
    let r = common::replay::<f32, _>("q_back", |a, _, _| {
        q_back(a[0], common::m(a), &mut common::work(a[0])).map(common::re)
    });
    assert_eq!((r.rows, r.error_rows), (126, 12));
}

fn nonnegative<T: Float>() {
    for x in [1e-3, 0.5, 5.0, 50.0, 500.0] {
        let x = T::from_f64(x);
        for (re, im) in [(1.33, 0.0), (1.5, 0.01), (0.2, 3.0), (10.0, 10.0)] {
            let m = Complex::new(T::from_f64(re), T::from_f64(im));
            let q = q_back(x, m, &mut common::work(x)).unwrap();
            assert!(q >= T::ZERO, "x={x:?}, m={m:?}: {q:?}");
        }
    }
}

#[test]
fn backscattering_is_nonnegative() {
    nonnegative::<f64>();
    nonnegative::<f32>();
}

fn small_sphere<T: Float>() {
    let x = T::from_f64(1e-3);
    let m = Complex::real(T::from_f64(1.5));
    let n = terms(x).unwrap();
    let (mut a, mut b) = (vec![Complex::default(); n], vec![Complex::default(); n]);
    assert_eq!(coefficients(x, m, &mut a, &mut b), Ok(n));
    let mut sum = T::ZERO;
    for k in 1..=n {
        sum = sum
            + T::from_f64(f64::from(u32::try_from(2 * k + 1).expect("order fits u32")))
                * (a[k - 1].norm_sqr() + b[k - 1].norm_sqr());
    }
    let q_sca = (T::TWO / (x * x)) * sum;
    let q = q_back(x, m, &mut common::work(x)).unwrap();
    assert!(((q / q_sca).to_f64() - 1.5).abs() < 1e-4);
}

#[test]
fn small_sphere_backscatter_to_scattering_ratio() {
    small_sphere::<f64>();
    small_sphere::<f32>();
}

#[test]
fn back_direction_matches_fixture_amplitude() {
    let t = common::Table::read_file("values.tsv");
    let mut checked = 0;
    for row in &t.rows {
        if row[t.col("function")] != "amplitude_s1" || common::opt(&row[t.col("a4")]) != Some(-1.0)
        {
            continue;
        }
        let a = common::args::<f64>(&t, row);
        let x = a[0];
        if !(0.1..=10.0).contains(&x) {
            continue;
        }
        let s1 = Complex::new(
            common::num(&row[t.col("o_re")]),
            common::num(&row[t.col("o_im")]),
        );
        let want = 4.0 * s1.norm_sqr() / (x * x);
        let q = q_back(x, common::m(&a), &mut common::work(x)).unwrap();
        assert!(
            (q - want).abs() <= 1e-10 * want.abs(),
            "x={x}, m={:?}: {q} versus {want}",
            common::m(&a)
        );
        checked += 1;
    }
    assert!(checked > 0);
}

fn error_order<T: Float>() {
    let invalid_m = Complex::real(-T::ONE);
    let valid_m = Complex::real(T::from_f64(1.5));
    assert!(matches!(
        q_back(T::NAN, invalid_m, &mut []),
        Err(Error::InvalidInput { name: "x", .. })
    ));
    assert!(matches!(
        q_back(T::ONE, invalid_m, &mut []),
        Err(Error::InvalidInput { name: "m", .. })
    ));
    assert!(matches!(
        q_back(T::ONE, valid_m, &mut []),
        Err(Error::InvalidInput { name: "work", .. })
    ));
    let mut short = common::work(T::ONE);
    short.pop();
    assert!(matches!(
        q_back(T::ONE, valid_m, &mut short),
        Err(Error::InvalidInput { name: "work", .. })
    ));
}

#[test]
fn errors_follow_argument_order() {
    error_order::<f64>();
    error_order::<f32>();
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
