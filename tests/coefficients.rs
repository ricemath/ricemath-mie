//! Tests of the seed functions `terms`, `work_len` and `coefficients`: the replay of every
//! fixture row with the routes O and X, and properties of the coefficients (route P).

mod common;

use ricemath_mie::coefficients::{coefficients, terms, work_len};
use ricemath_mie::{Complex, Error, Float};

fn counts(r: common::Report) -> (usize, usize) {
    (r.rows, r.error_rows)
}

/// The coefficient `a_n` or `b_n` of a row (`n >= 1`).
fn coefficient<T: Float>(args: &[T], n: usize, part: &str) -> Result<Complex<T>, Error> {
    let len = terms(args[0]).unwrap_or(0);
    let (mut a, mut b) = (vec![Complex::default(); len], vec![Complex::default(); len]);
    coefficients(args[0], common::m(args), &mut a, &mut b)?;
    Ok(if part == "a" { a[n - 1] } else { b[n - 1] })
}

fn replay_all<T: Float>() -> [(usize, usize); 3] {
    let as_t = |v: usize| common::re(T::from_f64(f64::from(u32::try_from(v).unwrap())));
    [
        counts(common::replay::<T, _>("terms", |a, _, _| {
            terms(a[0]).map(as_t)
        })),
        counts(common::replay::<T, _>("work_len", |a, _, _| {
            work_len(a[0]).map(as_t)
        })),
        counts(common::replay::<T, _>("coefficients", coefficient)),
    ]
}

#[test]
fn replay_f64() {
    assert_eq!(replay_all::<f64>(), [(20, 6), (20, 6), (1542, 12)]);
}

#[test]
fn replay_f32() {
    assert_eq!(replay_all::<f32>(), [(20, 6), (20, 6), (1275, 12)]);
}

fn all<T: Float>(x: T, m: Complex<T>) -> (Vec<Complex<T>>, Vec<Complex<T>>) {
    let n = terms(x).unwrap();
    let (mut a, mut b) = (vec![Complex::default(); n], vec![Complex::default(); n]);
    assert_eq!(coefficients(x, m, &mut a, &mut b), Ok(n));
    (a, b)
}

/// Route P: a sphere that does not absorb has `Re(a_n) = |a_n|^2` and `Re(b_n) = |b_n|^2`
/// (`|a_n - 1/2| = 1/2`), within 64 eps; an absorbing sphere has `Re(a_n) >= |a_n|^2`.
#[test]
fn energy_identity_of_each_coefficient() {
    for x in [1e-3, 0.7, 3.0, 25.0, 300.0] {
        for (re, im) in [
            (1.33, 0.0),
            (0.75, 0.0),
            (4.0, 0.0),
            (1.5, 0.01),
            (0.2, 3.0),
        ] {
            let (a, b) = all(x, Complex::new(re, im));
            for c in a.iter().chain(b.iter()) {
                let d = c.re - c.norm_sqr();
                if im == 0.0 {
                    assert!(d.abs() <= 64.0 * f64::EPSILON, "x={x} m={re}: {c:?}");
                } else {
                    assert!(d >= -64.0 * f64::EPSILON, "x={x} m={re}+{im}i: {c:?}");
                }
            }
        }
    }
}

/// Route P (limit): for a small sphere `a_1 = -i (2/3) x^3 (m^2 - 1) / (m^2 + 2)`
/// (`1 + O(x^2)`), and `b_1` is smaller by a factor of order `x^2`.
#[test]
fn small_sphere_limit_of_a1() {
    let x = 1e-5_f64;
    for (re, im) in [(1.5, 0.0), (1.33, 0.1), (0.2, 3.0), (10.0, 10.0)] {
        let m = Complex::new(re, im);
        let (a, b) = all(x, m);
        let m2 = m * m;
        let k = Complex::new(m2.re - 1.0, m2.im) / Complex::new(m2.re + 2.0, m2.im);
        let want = Complex::new(k.im, -k.re).scale(2.0 / 3.0 * x * x * x);
        let rel = (a[0] - want).abs() / want.abs();
        assert!(rel < 1e-6, "m={re}+{im}i: {:?} {want:?}", a[0]);
        assert!(b[0].abs() < 1e-6 * a[0].abs(), "m={re}+{im}i");
    }
}

/// Route P: an index of exactly 1 scatters nothing (every coefficient is 0 within the
/// rounding of the two recurrences).
#[test]
fn index_one_gives_no_scattering() {
    for x in [0.01_f64, 1.0, 40.0] {
        let (a, b) = all(x, Complex::new(1.0, 0.0));
        for c in a.iter().chain(b.iter()) {
            assert!(c.abs() < 1e-13, "x={x}: {c:?}");
        }
    }
}

/// Route P: the f32 coefficients agree with the f64 coefficients at the same inputs.
#[test]
fn f32_agrees_with_f64() {
    for x in [0.1_f32, 2.0, 30.0] {
        let m = Complex::new(1.5_f32, 0.01);
        let (a32, _) = all(x, m);
        let (a64, _) = all(f64::from(x), Complex::new(f64::from(m.re), f64::from(m.im)));
        let floor = 1e-5 * a64[0].abs();
        for (p, q) in a32.iter().zip(a64.iter()) {
            let d = Complex::new(f64::from(p.re) - q.re, f64::from(p.im) - q.im).abs();
            assert!(d <= 1e-4 * q.abs() + floor, "x={x}: {p:?} {q:?}");
        }
    }
}

/// The input checks come first, in the order of the arguments; a slice of the right length
/// is enough, a longer one is not changed after `n_max`.
#[test]
fn input_rules() {
    let m = Complex::new(1.5_f64, 0.0);
    let mut a = vec![Complex::new(7.0, 7.0); 13];
    let mut b = vec![Complex::new(7.0, 7.0); 13];
    assert_eq!(coefficients(1.0, m, &mut a, &mut b), Ok(12));
    assert_eq!(a[12], Complex::new(7.0, 7.0));
    assert!(matches!(
        coefficients(2e4, m, &mut a, &mut b),
        Err(Error::InvalidInput { name: "x", .. })
    ));
    assert!(matches!(
        coefficients(1.0, Complex::new(1.5, -1e-9), &mut a, &mut b),
        Err(Error::InvalidInput { name: "m", .. })
    ));
    assert!(matches!(
        coefficients(1.0, m, &mut a[..11], &mut b),
        Err(Error::InvalidInput { name: "a", .. })
    ));
    assert_eq!(work_len(1e4_f64), Ok(2 * 10_175));
}

/// Shared helpers are compiled separately for each integration test target.
#[test]
fn replay_helpers_check_bounds_and_work_lengths() {
    assert!(common::close(1.0_f64, 1.0, 0.0));
    assert!(!common::close(f64::NAN, 1.0, 4.0));
    assert!(!common::close(1.0_f64 + 8.0 * f64::EPSILON, 1.0, 4.0));
    assert_eq!(common::re(1.0_f64), Complex::new(1.0, 0.0));
    assert_eq!(common::work(f64::NAN), []);
    assert_eq!(common::work(1.0_f64).len(), work_len(1.0_f64).unwrap());
}

/// Given tiny valid f32 indices and small sizes, successful results in both arrays
/// are finite; an unrepresentable computation must return `NoValue`.
#[test]
fn subnormal_f32_coefficients_are_finite_or_no_value() {
    let sentinel = Complex::new(7.0_f32, 7.0);
    for x in [1.0 / 1_048_576.0_f32, 1e-5, 0.1, 1.0] {
        for tiny in [
            f32::from_bits(1),
            f32::from_bits(0x007f_ffff),
            f32::MIN_POSITIVE,
        ] {
            for m in [
                Complex::real(tiny),
                Complex::new(0.0, tiny),
                Complex::new(tiny, tiny),
                Complex::new(1.5, tiny),
            ] {
                let n = terms(x).unwrap();
                let mut a = vec![sentinel; n + 1];
                let mut b = a.clone();
                match coefficients(x, m, &mut a, &mut b) {
                    Ok(count) => {
                        assert_eq!(count, n);
                        for c in a[..n].iter().chain(&b[..n]) {
                            assert!(c.is_finite(), "x={x} m={m:?}: {c:?}");
                        }
                    }
                    Err(error) => assert!(
                        matches!(error, Error::NoValue { .. }),
                        "x={x} m={m:?}: {error:?}"
                    ),
                }
                assert_eq!(a[n], sentinel);
                assert_eq!(b[n], sentinel);
            }
        }
    }
}
