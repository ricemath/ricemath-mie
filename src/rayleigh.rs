//! The efficiencies of a small sphere in the Rayleigh (dipole) limit.
//!
//! Status: implemented. Row `RAYLEIGH-SMALL-SPHERE-LIMIT` writes this module and its test file
//! `tests/rayleigh.rs`, and sets `status: implemented` in `spec/rayleigh.yaml`.
//!
//! Functions (the spec file holds the formula, the
//! input rules, the citations and the routes):
//!
//! ```text
//! pub fn rayleigh_q_sca<T: Float>(x: T, m: Complex<T>) -> Result<T, Error>
//! pub fn rayleigh_q_abs<T: Float>(x: T, m: Complex<T>) -> Result<T, Error>
//! pub fn rayleigh_q_ext<T: Float>(x: T, m: Complex<T>) -> Result<T, Error>
//! ```
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`, the functions of the same
//! names (`a1 = x`, `a2 = m_re`, `a3 = m_im`).
//!
//! Inputs and errors, in this order: `crate::error::check_positive("x", x)?` (any finite
//! `x > 0`: these are closed forms, valid for `x` much smaller than 1 and `|m| x` much
//! smaller than 1; the caller decides), then `crate::error::check_m(m)?`. Each result goes
//! through `crate::error::value` (`m^2 + 2 = 0` gives `Error::NoValue`).
//!
//! Method (design point C9 of `PLAN.md`; `tools/oracle/mirror.py`, function `rayleigh`):
//!
//! ```text
//! m2 = m * m
//! k = Complex::new(m2.re - T::ONE, m2.im) / Complex::new(m2.re + T::TWO, m2.im)    ((m^2 - 1) / (m^2 + 2))
//! rayleigh_q_sca = T::from_f64(8.0 / 3.0) * (x * x) * (x * x) * k.norm_sqr()
//! rayleigh_q_abs = T::from_f64(4.0) * x * k.im
//! rayleigh_q_ext = rayleigh_q_sca + rayleigh_q_abs
//! ```

use crate::complex::Complex;
use crate::error::{Error, check_m, check_positive, value};
use crate::float::Float;

/// Scattering efficiency `(8/3) x^4 |K|^2`, where `K = (m^2 - 1)/(m^2 + 2)`.
/// It computes the scattering efficiency in the small-particle limit. Use it when the size parameter is far below one.
///
/// # Usage
///
/// Use it for a sphere with `x` and `|m| x` much smaller than 1, for example below the smallest
/// `x` of [`q_sca`](crate::q_sca) (`2^-20`); otherwise use [`q_sca`](crate::q_sca).
/// `x = 2 pi r n_medium / wavelength` (no unit): finite and greater than 0. `m`: relative to
/// the medium, parts finite and at least 0, `0 < |m| <= 1000`. `f32` and `f64`.
/// A large `x` is accepted without an error, but the dipole approximation does not apply there.
/// Do not give the radius as `x`, or the index of the particle in vacuum as `m` in a medium.
///
/// # Errors
///
/// - [`Error::InvalidInput`] `"x"` when `x` is not finite or not greater than 0.
/// - Then [`Error::InvalidInput`] `"m"` when a part of `m` is not finite or is below 0, or its
///   modulus is 0 or above 1000.
/// - [`Error::NoValue`] when the result is not finite: a pole of `K` (`m^2 + 2 = 0`) or an
///   overflow.
///
/// # Precision
///
/// For `f32` every operation runs in `f32`: constants are rounded once to `f32`, sums run in ascending
/// term order, and each transcendental call is the `f32` function of `libm`. Nothing is promoted to `f64`.
/// For `f64` the same steps run in `f64`. Results are bit-identical on every platform.
///
/// # Examples
///
/// ```
/// use ricemath_mie::{Complex, rayleigh_q_sca};
///
/// let m = Complex::real(1.5_f64);
/// let q = rayleigh_q_sca(0.01, m)?;
/// assert!(q > 0.0);
/// // The x^4 law: twice the size gives 16 times the efficiency, exact in binary arithmetic.
/// assert_eq!(rayleigh_q_sca(0.02, m)?, 16.0 * q);
/// # Ok::<(), ricemath_mie::Error>(())
/// ```
///
/// # See also
///
/// - [`q_sca`](crate::q_sca): the full Mie series, with a work slice.
/// - [`rayleigh_q_abs`]: the absorption in the same limit.
/// - [`rayleigh_q_ext`]: scattering plus absorption.
/// - [`size_parameter`](crate::size_parameter): `x` from a radius and a wavelength.
/// - Reading: [Rayleigh scattering](https://en.wikipedia.org/wiki/Rayleigh_scattering) on English Wikipedia.
pub fn rayleigh_q_sca<T: Float>(x: T, m: Complex<T>) -> Result<T, Error> {
    check_positive("x", x)?;
    check_m(m)?;
    let m2 = m * m;
    let k = Complex::new(m2.re - T::ONE, m2.im) / Complex::new(m2.re + T::TWO, m2.im);
    value(T::from_f64(8.0 / 3.0) * (x * x) * (x * x) * k.norm_sqr())
}

/// Absorption efficiency `4 x Im(K)`, where `K = (m^2 - 1)/(m^2 + 2)`.
/// It computes the absorption efficiency in the small-particle limit. Use it when the size parameter is far below one.
///
/// # Usage
///
/// Use it for a sphere with `x` and `|m| x` much smaller than 1, for example below the smallest
/// `x` of [`q_abs`](crate::q_abs) (`2^-20`); otherwise use [`q_abs`](crate::q_abs).
/// `x = 2 pi r n_medium / wavelength` (no unit): finite and greater than 0. `m`: relative to
/// the medium, parts finite and at least 0, `0 < |m| <= 1000`. `f32` and `f64`.
/// A large `x` is accepted without an error, but the dipole approximation does not apply there.
/// A real index gives no absorption; an absorbing sphere has `m.im > 0`, not a negative one.
///
/// # Errors
///
/// - [`Error::InvalidInput`] `"x"` when `x` is not finite or not greater than 0.
/// - Then [`Error::InvalidInput`] `"m"` when a part of `m` is not finite or is below 0, or its
///   modulus is 0 or above 1000.
/// - [`Error::NoValue`] when the result is not finite: a pole of `K` (`m^2 + 2 = 0`) or an
///   overflow.
///
/// # Precision
///
/// For `f32` every operation runs in `f32`: constants are rounded once to `f32`, sums run in ascending
/// term order, and each transcendental call is the `f32` function of `libm`. Nothing is promoted to `f64`.
/// For `f64` the same steps run in `f64`. Results are bit-identical on every platform.
///
/// # Examples
///
/// ```
/// use ricemath_mie::{Complex, rayleigh_q_abs};
///
/// let m = Complex::new(1.5_f64, 0.01);
/// let q = rayleigh_q_abs(0.01, m)?;
/// assert!(q > 0.0);
/// // Linear in x: twice the size gives twice the efficiency, exact in binary arithmetic.
/// assert_eq!(rayleigh_q_abs(0.02, m)?, 2.0 * q);
/// // A real index does not absorb.
/// assert_eq!(rayleigh_q_abs(0.01, Complex::real(1.5_f64))?, 0.0);
/// # Ok::<(), ricemath_mie::Error>(())
/// ```
///
/// # See also
///
/// - [`q_abs`](crate::q_abs): the full Mie series, with a work slice.
/// - [`rayleigh_q_sca`]: the scattering in the same limit.
/// - [`rayleigh_q_ext`]: scattering plus absorption.
/// - [`cross_section`](crate::cross_section): the area from this efficiency.
/// - Reading: [Rayleigh scattering](https://en.wikipedia.org/wiki/Rayleigh_scattering) on English Wikipedia.
pub fn rayleigh_q_abs<T: Float>(x: T, m: Complex<T>) -> Result<T, Error> {
    check_positive("x", x)?;
    check_m(m)?;
    let m2 = m * m;
    let k = Complex::new(m2.re - T::ONE, m2.im) / Complex::new(m2.re + T::TWO, m2.im);
    value(T::from_f64(4.0) * x * k.im)
}

/// Extinction efficiency `(8/3) x^4 |K|^2 + 4 x Im(K)` for `K = (m^2 - 1)/(m^2 + 2)`.
/// It computes the extinction efficiency in the small-particle limit. Use it when the size parameter is far below one.
///
/// # Usage
///
/// Use it for a sphere with `x` and `|m| x` much smaller than 1, for example below the smallest
/// `x` of [`q_ext`](crate::q_ext) (`2^-20`); otherwise use [`q_ext`](crate::q_ext).
/// `x = 2 pi r n_medium / wavelength` (no unit): finite and greater than 0. `m`: relative to
/// the medium, parts finite and at least 0, `0 < |m| <= 1000`. `f32` and `f64`.
/// A large `x` is accepted without an error, but the dipole approximation does not apply there.
/// This is scattering plus absorption: do not add either one to it again.
///
/// # Errors
///
/// - [`Error::InvalidInput`] `"x"` when `x` is not finite or not greater than 0.
/// - Then [`Error::InvalidInput`] `"m"` when a part of `m` is not finite or is below 0, or its
///   modulus is 0 or above 1000.
/// - [`Error::NoValue`] when the result is not finite: a pole of `K` (`m^2 + 2 = 0`) or an
///   overflow.
///
/// # Precision
///
/// For `f32` every operation runs in `f32`: constants are rounded once to `f32`, sums run in ascending
/// term order, and each transcendental call is the `f32` function of `libm`. Nothing is promoted to `f64`.
/// For `f64` the same steps run in `f64`. Results are bit-identical on every platform.
///
/// # Examples
///
/// ```
/// use ricemath_mie::{Complex, rayleigh_q_abs, rayleigh_q_ext, rayleigh_q_sca};
///
/// let (x, m) = (0.01_f64, Complex::new(1.5, 0.01));
/// let q = rayleigh_q_ext(x, m)?;
/// assert_eq!(q, rayleigh_q_sca(x, m)? + rayleigh_q_abs(x, m)?);
/// # Ok::<(), ricemath_mie::Error>(())
/// ```
///
/// # See also
///
/// - [`q_ext`](crate::q_ext): the full Mie series, with a work slice.
/// - [`rayleigh_q_sca`]: the scattering part only.
/// - [`rayleigh_q_abs`]: the absorption part only.
/// - [`cross_section`](crate::cross_section): the area from this efficiency.
/// - Reading: [Rayleigh scattering](https://en.wikipedia.org/wiki/Rayleigh_scattering) on English Wikipedia.
pub fn rayleigh_q_ext<T: Float>(x: T, m: Complex<T>) -> Result<T, Error> {
    check_positive("x", x)?;
    check_m(m)?;
    let m2 = m * m;
    let k = Complex::new(m2.re - T::ONE, m2.im) / Complex::new(m2.re + T::TWO, m2.im);
    let sca = T::from_f64(8.0 / 3.0) * (x * x) * (x * x) * k.norm_sqr();
    let abs = T::from_f64(4.0) * x * k.im;
    value(sca + abs)
}

/// Backscattering efficiency `4 x^4 |K|^2` in the Rayleigh limit.
/// It computes the backscattering efficiency in the small-particle limit. Use it for lidar with very small particles.
///
/// # Usage
///
/// Use it for a sphere with `x` and `|m| x` much smaller than 1, when you need the power
/// scattered straight back. `x = 2 pi r n_medium / wavelength` (no unit): finite and greater
/// than 0. `m`: relative to the medium, parts finite and at least 0, `0 < |m| <= 1000`.
/// `f32` and `f64`. It is 1.5 times [`rayleigh_q_sca`] in this limit.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for invalid `x` or `m`, and [`Error::NoValue`] when the
/// formula has a pole or produces a non-finite result.
///
/// # Precision
///
/// For `f32` every operation runs in `f32`: constants are rounded once to `f32`, sums run in ascending
/// term order, and each transcendental call is the `f32` function of `libm`. Nothing is promoted to `f64`.
/// For `f64` the same steps run in `f64`. Results are bit-identical on every platform.
///
/// # Examples
///
/// ```
/// use ricemath_mie::Complex;
/// use ricemath_mie::rayleigh::{rayleigh_q_back, rayleigh_q_sca};
///
/// let m = Complex::new(1.5_f64, 0.01);
/// let back = rayleigh_q_back(0.01, m)?;
/// let sca = rayleigh_q_sca(0.01, m)?;
/// assert!((back - 1.5 * sca).abs() <= 8.0 * f64::EPSILON * back);
/// # Ok::<(), ricemath_mie::Error>(())
/// ```
///
/// # See also
///
/// - [`rayleigh_q_sca`]: the scattering over all angles.
/// - [`rayleigh_q_ext`]: scattering plus absorption.
/// - Reading: [Rayleigh scattering](https://en.wikipedia.org/wiki/Rayleigh_scattering) on English Wikipedia.
pub fn rayleigh_q_back<T: Float>(x: T, m: Complex<T>) -> Result<T, Error> {
    check_positive("x", x)?;
    check_m(m)?;
    let m2 = m * m;
    let k = Complex::new(m2.re - T::ONE, m2.im) / Complex::new(m2.re + T::TWO, m2.im);
    let x2 = x * x;
    value(T::from_f64(4.0) * x2 * x2 * k.norm_sqr())
}

/// Extinction efficiency through second order in `x` for a small sphere.
/// It computes the extinction efficiency with a second-order correction. Use it when the plain Rayleigh value is too rough.
///
/// # Usage
///
/// Use it for a sphere with `x` small but not negligible, when the leading term of
/// [`rayleigh_q_ext`] is too coarse: it adds the first `x^2` correction to the absorption part.
/// `x = 2 pi r n_medium / wavelength` (no unit): finite and greater than 0. `m`: relative to
/// the medium, parts finite and at least 0, `0 < |m| <= 1000`. `f32` and `f64`.
/// For a large `x` use [`q_ext`](crate::q_ext).
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for invalid `x` or `m`, and [`Error::NoValue`] when the
/// formula has a pole or produces a non-finite result.
///
/// # Precision
///
/// For `f32` every operation runs in `f32`: constants are rounded once to `f32`, sums run in ascending
/// term order, and each transcendental call is the `f32` function of `libm`. Nothing is promoted to `f64`.
/// For `f64` the same steps run in `f64`. Results are bit-identical on every platform.
///
/// # Examples
///
/// ```
/// use ricemath_mie::Complex;
/// use ricemath_mie::rayleigh::{rayleigh_q_ext, rayleigh_q_ext_second_order};
///
/// // For a small x the correction is tiny, so both results agree to a relative 1e-3.
/// let m = Complex::new(1.5_f64, 0.01);
/// let leading = rayleigh_q_ext(0.01, m)?;
/// let second = rayleigh_q_ext_second_order(0.01, m)?;
/// assert!(((second - leading) / leading).abs() < 1.0e-3);
/// # Ok::<(), ricemath_mie::Error>(())
/// ```
///
/// # See also
///
/// - [`rayleigh_q_ext`]: the leading term only.
/// - [`q_ext`](crate::q_ext): the full Mie series, with a work slice.
/// - Reading: [Rayleigh scattering](https://en.wikipedia.org/wiki/Rayleigh_scattering) on English Wikipedia.
pub fn rayleigh_q_ext_second_order<T: Float>(x: T, m: Complex<T>) -> Result<T, Error> {
    check_positive("x", x)?;
    check_m(m)?;
    let m2 = m * m;
    let k = Complex::new(m2.re - T::ONE, m2.im) / Complex::new(m2.re + T::TWO, m2.im);
    let m4 = m2 * m2;
    let numerator = k * (m4 + m2.scale(T::from_f64(27.0)) + Complex::real(T::from_f64(38.0)));
    let denominator = Complex::new(T::TWO * m2.re + T::from_f64(3.0), T::TWO * m2.im);
    let correction =
        Complex::real(T::ONE) + (numerator / denominator).scale((x * x) / T::from_f64(15.0));
    let leading = (k * correction).im * (T::from_f64(4.0) * x);
    let scattering = (k * k).re * (T::from_f64(8.0 / 3.0) * (x * x) * (x * x));
    value(leading + scattering)
}
