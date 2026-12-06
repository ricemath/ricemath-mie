//! Tests of `size_parameter`, `relative_index` and `cross_section`: replay of every fixture
//! row with the routes O and X, and properties of the physical helpers (route P).

mod common;

use ricemath_mie::physical::{cross_section, relative_index, size_parameter};
use ricemath_mie::{Complex, Error, Float};

fn replay_counts<T: Float>() {
    let r = common::replay::<T, _>("size_parameter", |a, _, _| {
        size_parameter(a[0], a[1], a[2]).map(common::re)
    });
    assert_eq!((r.rows, r.error_rows), (30, 6));
    let r = common::replay::<T, _>("relative_index", |a, _, _| {
        relative_index(Complex::new(a[0], a[1]), a[2])
    });
    assert_eq!((r.rows, r.error_rows), (14, 5));
    let r = common::replay::<T, _>("cross_section", |a, _, _| {
        cross_section(a[0], a[1]).map(common::re)
    });
    assert_eq!((r.rows, r.error_rows), (16, 4));
}

#[test]
fn replay_f64() {
    replay_counts::<f64>();
}

#[test]
fn replay_f32() {
    replay_counts::<f32>();
}

/// Route P: doubling `radius` and `wavelength` leaves every bit of the size parameter
/// unchanged. A factor of two only changes an exponent while the values stay normal.
fn scales<T: Float>() {
    let radii = [0.25, 0.5, 1.0, 2.0, 4.0];
    let indices = [0.5, 1.0, 1.5, 2.0];
    for &r64 in &radii {
        for &w64 in &radii {
            for &n64 in &indices {
                let (r, w, n) = (T::from_f64(r64), T::from_f64(w64), T::from_f64(n64));
                let once = size_parameter(r, w, n).unwrap();
                let twice = size_parameter(r * T::TWO, w * T::TWO, n).unwrap();
                assert_eq!(once, twice, "r={r} w={w} n={n}");
            }
        }
    }
}

#[test]
fn size_parameter_scales_with_radius_and_wavelength() {
    scales::<f64>();
    scales::<f32>();
}

/// Route P: an index relative to a medium of index 1 is the index itself.
fn medium_one<T: Float>() {
    for (re, im) in [
        (1.0, 0.0),
        (1.5, 0.1),
        (0.2, 3.0),
        (0.0, 1.0),
        (4.0, 0.0),
        (999.0, 1.0),
    ] {
        let m = Complex::new(T::from_f64(re), T::from_f64(im));
        assert_eq!(relative_index(m, T::ONE).unwrap(), m);
    }
}

#[test]
fn relative_index_of_medium_one_is_the_index() {
    medium_one::<f64>();
    medium_one::<f32>();
}

/// Route P: `cross_section(2, r)` is twice the geometric cross section, `2 pi r^2`,
/// within a relative `4 * eps`.
fn twice_geometric<T: Float>() {
    for &r64 in &[1e-6, 1e-3, 0.5, 1.0, 2.5, 10.0, 1e3] {
        let r = T::from_f64(r64);
        let got = cross_section(T::TWO, r).unwrap();
        let want = T::TWO * T::PI * r * r;
        assert!(common::close(got, want, 4.0), "r={r} got={got} want={want}");
    }
    assert_eq!(cross_section(T::ZERO, T::ONE).unwrap(), T::ZERO);
}

#[test]
fn cross_section_of_two_is_twice_the_geometric_cross_section() {
    twice_geometric::<f64>();
    twice_geometric::<f32>();
}

fn invalid(err: Result<impl core::fmt::Debug, Error>) -> &'static str {
    match err {
        Err(Error::InvalidInput { name, .. }) => name,
        other => panic!("expected InvalidInput, got {other:?}"),
    }
}

/// Route P: the first argument that fails is the name of the error.
fn error_order<T: Float>() {
    let (zero, one, neg, nan) = (T::ZERO, T::ONE, T::from_f64(-1.0), T::NAN);
    let inf = T::from_f64(f64::INFINITY);
    assert_eq!(invalid(size_parameter(zero, neg, nan)), "radius");
    assert_eq!(invalid(size_parameter(one, zero, nan)), "wavelength");
    assert_eq!(invalid(size_parameter(one, inf, neg)), "wavelength");
    assert_eq!(invalid(size_parameter(one, one, zero)), "n_medium");
    assert_eq!(invalid(size_parameter(one, one, nan)), "n_medium");

    let bad_m = Complex::new(neg, neg);
    assert_eq!(invalid(relative_index(bad_m, zero)), "m");
    assert_eq!(invalid(relative_index(Complex::new(zero, zero), neg)), "m");
    assert_eq!(invalid(relative_index(Complex::new(one, neg), one)), "m");
    assert_eq!(
        invalid(relative_index(Complex::new(T::from_f64(1000.0), one), neg)),
        "m"
    );
    assert_eq!(
        invalid(relative_index(Complex::new(one, zero), nan)),
        "n_medium"
    );
    assert_eq!(
        invalid(relative_index(Complex::new(one, zero), zero)),
        "n_medium"
    );

    assert_eq!(invalid(cross_section(neg, zero)), "q");
    assert_eq!(invalid(cross_section(nan, inf)), "q");
    assert_eq!(invalid(cross_section(zero, neg)), "radius");
    assert_eq!(invalid(cross_section(one, nan)), "radius");
    assert_eq!(invalid(cross_section(one, zero)), "radius");
}

#[test]
fn errors_follow_argument_order() {
    error_order::<f64>();
    error_order::<f32>();
}

/// A finite input whose formula overflows is [`Error::NoValue`], not a number.
#[test]
fn overflow_is_no_value() {
    assert!(matches!(
        size_parameter(f64::MAX, f64::MIN_POSITIVE, 1.0),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        size_parameter(f32::MAX, f32::MIN_POSITIVE, 1.0),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        cross_section(f64::MAX, 1.0),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        cross_section(f32::MAX, 1.0),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        relative_index(Complex::new(1.0_f64, 0.0), 1e-320),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        relative_index(Complex::new(1.0_f32, 0.0), 1e-40),
        Err(Error::NoValue { .. })
    ));
}

/// Shared Mie helpers preserve the index and allocate the caller's required workspace.
#[test]
fn replay_helpers_preserve_index_and_work_length() {
    assert_eq!(common::m(&[0.5_f64, 1.5, 0.01]), Complex::new(1.5, 0.01));
    assert_eq!(common::work(f64::NAN), []);
    assert_eq!(
        common::work(0.5_f64).len(),
        ricemath_mie::work_len(0.5).unwrap()
    );
}
