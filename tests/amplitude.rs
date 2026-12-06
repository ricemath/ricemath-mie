//! Amplitude replay checks (routes O and X) and angular identities (route P).
mod common;

use ricemath_mie::amplitude::{amplitude_s1, amplitude_s2};
use ricemath_mie::coefficients::{coefficients, terms};
use ricemath_mie::{Complex, Error};

#[test]
fn replay_s1_f64() {
    let r = common::replay::<f64, _>("amplitude_s1", |a, _, _| {
        amplitude_s1(a[0], common::m(a), a[3], &mut common::work(a[0]))
    });
    assert_eq!((r.rows, r.error_rows), (699, 15));
}

#[test]
fn replay_s1_f32() {
    let r = common::replay::<f32, _>("amplitude_s1", |a, _, _| {
        amplitude_s1(a[0], common::m(a), a[3], &mut common::work(a[0]))
    });
    assert_eq!((r.rows, r.error_rows), (693, 15));
}

#[test]
fn replay_s2_f64() {
    let r = common::replay::<f64, _>("amplitude_s2", |a, _, _| {
        amplitude_s2(a[0], common::m(a), a[3], &mut common::work(a[0]))
    });
    assert_eq!((r.rows, r.error_rows), (699, 15));
}

#[test]
fn replay_s2_f32() {
    let r = common::replay::<f32, _>("amplitude_s2", |a, _, _| {
        amplitude_s2(a[0], common::m(a), a[3], &mut common::work(a[0]))
    });
    assert_eq!((r.rows, r.error_rows), (687, 15));
}

#[test]
fn forward_and_back_identities() {
    for x in [0.5, 5.0, 50.0] {
        for m in [Complex::new(1.33, 0.0), Complex::new(0.2, 3.0)] {
            for mu in [1.0, -1.0] {
                let mut work = common::work(x);
                let s1 = amplitude_s1(x, m, mu, &mut work).unwrap();
                let s2 = amplitude_s2(x, m, mu, &mut work).unwrap();
                assert!(
                    (s1 - s2.scale(mu)).abs() <= 4.0 * f64::EPSILON * s1.abs(),
                    "x={x} m={m:?} mu={mu}: {s1:?} {s2:?}"
                );
            }
        }
    }
}

#[test]
fn optical_theorem_against_extinction_fixtures() {
    let table = common::Table::read_file("values.tsv");
    let mut checked = 0;
    for row in &table.rows {
        if row[table.col("function")] != "q_ext" || row[table.col("error")] != "-" {
            continue;
        }
        let a = common::args::<f64>(&table, row);
        let x = a[0];
        if !(0.5..=100.0).contains(&x) {
            continue;
        }
        let s1 = amplitude_s1(x, common::m(&a), 1.0, &mut common::work(x)).unwrap();
        let want = common::num(&row[table.col("o_re")]);
        let got = 4.0 * s1.re / (x * x);
        assert!(
            (got - want).abs() <= 1e-10 * want.abs(),
            "{a:?}: {got} {want}"
        );
        checked += 1;
    }
    assert!(checked > 0);
}

#[test]
fn small_sphere_dipole_limit() {
    let x = 1e-3;
    let m = Complex::new(1.5, 0.0);
    let n = terms(x).unwrap();
    let (mut a, mut b) = (vec![Complex::default(); n], vec![Complex::default(); n]);
    coefficients(x, m, &mut a, &mut b).unwrap();
    let dipole = a[0].scale(1.5);
    for mu in [0.5, 0.0, -0.5] {
        let mut work = common::work(x);
        let s1 = amplitude_s1(x, m, mu, &mut work).unwrap();
        let s2 = amplitude_s2(x, m, mu, &mut work).unwrap();
        assert!((s1 - dipole).abs() <= 1e-5 * dipole.abs());
        // At mu = 0 the dipole S2 vanishes; measure its residual against |(3/2) a1|.
        let scale = if mu == 0.0 {
            dipole.abs()
        } else {
            dipole.scale(mu).abs()
        };
        assert!((s2 - dipole.scale(mu)).abs() <= 1e-5 * scale);
    }
}

#[test]
fn input_error_order() {
    for f in [amplitude_s1::<f64>, amplitude_s2::<f64>] {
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
