//! Efficiency fixture replays (routes O and X) and physical identities (route P).
mod common;

use ricemath_mie::efficiency::{q_abs, q_ext, q_sca};
use ricemath_mie::{Complex, Error, Float};

fn replay_all<T: Float>(abs_rows: usize) {
    let r = common::replay::<T, _>("q_ext", |a, _, _| {
        q_ext(a[0], common::m(a), &mut common::work(a[0])).map(common::re)
    });
    assert_eq!((r.rows, r.error_rows), (126, 12));
    let r = common::replay::<T, _>("q_sca", |a, _, _| {
        q_sca(a[0], common::m(a), &mut common::work(a[0])).map(common::re)
    });
    assert_eq!((r.rows, r.error_rows), (126, 12));
    let r = common::replay::<T, _>("q_abs", |a, _, _| {
        q_abs(a[0], common::m(a), &mut common::work(a[0])).map(common::re)
    });
    assert_eq!((r.rows, r.error_rows), (abs_rows, 12));
}

#[test]
fn replay_f64() {
    replay_all::<f64>(126);
}

#[test]
fn replay_f32() {
    replay_all::<f32>(103);
}

#[test]
fn real_index_does_not_absorb() {
    for x in [1.0_f64, 10.0, 100.0] {
        for re in [1.33, 1.5, 4.0, 0.75] {
            let m = Complex::new(re, 0.0);
            let mut work = common::work(x);
            let ext = q_ext(x, m, &mut work).unwrap();
            let abs = q_abs(x, m, &mut work).unwrap();
            assert!(abs.abs() <= 1e-12 * ext, "x={x} m={m:?}: {abs}");
        }
    }
}

#[test]
fn absorbing_index_conserves_energy() {
    for x in [1.0_f64, 10.0, 100.0] {
        for m in [Complex::new(1.5, 0.01), Complex::new(0.2, 3.0)] {
            let mut work = common::work(x);
            let ext = q_ext(x, m, &mut work).unwrap();
            let sca = q_sca(x, m, &mut work).unwrap();
            let abs = q_abs(x, m, &mut work).unwrap();
            assert!((ext - (sca + abs)).abs() <= 1e-13 * ext, "x={x} m={m:?}");
            assert!(abs > 0.0, "x={x} m={m:?}: {abs}");
        }
    }
}

#[test]
fn extinction_paradox() {
    let x = 1e4_f64;
    let ext = q_ext(x, Complex::new(1.33, 0.0), &mut common::work(x)).unwrap();
    assert!((ext - 2.0).abs() <= 0.01, "q_ext={ext}");
}

#[test]
fn small_sphere_scattering_limit() {
    let x = 1e-3_f64;
    let m = Complex::new(1.5, 0.0);
    let m2 = m * m;
    let k = (m2 - Complex::real(1.0)) / (m2 + Complex::real(2.0));
    let want = (8.0 / 3.0) * x.powi(4) * k.norm_sqr();
    let sca = q_sca(x, m, &mut common::work(x)).unwrap();
    assert!((sca - want).abs() <= 1e-5 * want, "{sca} vs {want}");
}

fn invalid_inputs<T: Float>() {
    for f in [q_ext::<T>, q_sca::<T>, q_abs::<T>] {
        let m = Complex::new(T::from_f64(1.5), T::ZERO);
        assert!(matches!(
            f(T::ZERO, m, &mut []),
            Err(Error::InvalidInput { name: "x", .. })
        ));
        let x = T::ONE;
        let mut work = common::work(x);
        work.pop();
        assert!(matches!(
            f(x, m, &mut work),
            Err(Error::InvalidInput { name: "work", .. })
        ));
    }
}

#[test]
fn invalid_inputs_f64_and_f32() {
    invalid_inputs::<f64>();
    invalid_inputs::<f32>();
}

#[test]
fn optical_theorem_from_forward_amplitude_fixtures() {
    let t = common::Table::read::<f64>();
    let (cf, ce) = (t.col("function"), t.col("error"));
    let (c_mu, c_re) = (t.col("a4"), t.col("o_re"));
    let (cs, ck) = (t.col("scale"), t.col("k"));
    let mut checked = 0;
    for row in t
        .rows
        .iter()
        .filter(|r| r[cf] == "amplitude_s1" && r[ce] == "-" && common::opt(&r[c_mu]) == Some(1.0))
    {
        let a = common::args::<f64>(&t, row);
        let x = a[0];
        let ext = q_ext(x, common::m(&a), &mut common::work(x)).unwrap();
        let want = 4.0 * common::num(&row[c_re]) / (x * x);
        let bound = 4.0 * common::num(&row[ck]) * f64::EPSILON * common::num(&row[cs]) / (x * x);
        assert!((ext - want).abs() <= bound, "args={a:?}: {ext} vs {want}");
        checked += 1;
    }
    assert!(checked > 0);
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
