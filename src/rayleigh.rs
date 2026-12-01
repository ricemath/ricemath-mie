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
///
/// Requires finite `x > 0` and finite, nonnegative parts of `m` with `0 < |m| <= 1000`.
/// The dipole approximation applies when `x` and `|m| x` are much smaller than 1;
/// larger positive sizes are accepted.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for invalid `x`, then invalid `m`, in that order.
/// Returns [`Error::NoValue`] if the result is not finite, including a pole of `K`.
///
/// # Example
///
/// ```
/// use ricemath_mie::Complex;
/// let q = ricemath_mie::rayleigh::rayleigh_q_sca(0.01_f64, Complex::real(1.5))?;
/// // At this size the scattering efficiency is between 2e-9 and 3e-9.
/// assert!(q > 2e-9 && q < 3e-9);
/// # Ok::<(), ricemath_mie::Error>(())
/// ```
pub fn rayleigh_q_sca<T: Float>(x: T, m: Complex<T>) -> Result<T, Error> {
    check_positive("x", x)?;
    check_m(m)?;
    let m2 = m * m;
    let k = Complex::new(m2.re - T::ONE, m2.im) / Complex::new(m2.re + T::TWO, m2.im);
    value(T::from_f64(8.0 / 3.0) * (x * x) * (x * x) * k.norm_sqr())
}

/// Absorption efficiency `4 x Im(K)`, where `K = (m^2 - 1)/(m^2 + 2)`.
///
/// Requires finite `x > 0` and finite, nonnegative parts of `m` with `0 < |m| <= 1000`.
/// The dipole approximation applies when `x` and `|m| x` are much smaller than 1;
/// larger positive sizes are accepted.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for invalid `x`, then invalid `m`, in that order.
/// Returns [`Error::NoValue`] if the result is not finite, including a pole of `K`.
///
/// # Example
///
/// ```
/// use ricemath_mie::Complex;
/// let q = ricemath_mie::rayleigh::rayleigh_q_abs(0.01_f64, Complex::new(1.5, 0.01))?;
/// // At this size the absorption efficiency is between 1e-4 and 3e-4.
/// assert!(q > 1e-4 && q < 3e-4);
/// # Ok::<(), ricemath_mie::Error>(())
/// ```
pub fn rayleigh_q_abs<T: Float>(x: T, m: Complex<T>) -> Result<T, Error> {
    check_positive("x", x)?;
    check_m(m)?;
    let m2 = m * m;
    let k = Complex::new(m2.re - T::ONE, m2.im) / Complex::new(m2.re + T::TWO, m2.im);
    value(T::from_f64(4.0) * x * k.im)
}

/// Extinction efficiency `(8/3) x^4 |K|^2 + 4 x Im(K)` for `K = (m^2 - 1)/(m^2 + 2)`.
///
/// Requires finite `x > 0` and finite, nonnegative parts of `m` with `0 < |m| <= 1000`.
/// The dipole approximation applies when `x` and `|m| x` are much smaller than 1;
/// larger positive sizes are accepted.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for invalid `x`, then invalid `m`, in that order.
/// Returns [`Error::NoValue`] if the result is not finite, including a pole of `K`.
///
/// # Example
///
/// ```
/// use ricemath_mie::Complex;
/// let q = ricemath_mie::rayleigh::rayleigh_q_ext(0.01_f64, Complex::new(1.5, 0.01))?;
/// // At this size the extinction efficiency is between 1e-4 and 3e-4.
/// assert!(q > 1e-4 && q < 3e-4);
/// # Ok::<(), ricemath_mie::Error>(())
/// ```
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
pub fn rayleigh_q_back<T: Float>(x: T, m: Complex<T>) -> Result<T, Error> {
    check_positive("x", x)?;
    check_m(m)?;
    let m2 = m * m;
    let k = Complex::new(m2.re - T::ONE, m2.im) / Complex::new(m2.re + T::TWO, m2.im);
    let x2 = x * x;
    value(T::from_f64(4.0) * x2 * x2 * k.norm_sqr())
}

/// Extinction efficiency through second order in `x` for a small sphere.
pub fn rayleigh_q_ext_second_order<T: Float>(x: T, m: Complex<T>) -> Result<T, Error> {
    check_positive("x", x)?;
    check_m(m)?;
    let m2 = m * m;
    let k = Complex::new(m2.re - T::ONE, m2.im) / Complex::new(m2.re + T::TWO, m2.im);
    let m4 = m2 * m2;
    let numerator = k * (m4 + m2.scale(T::from_f64(27.0)) + Complex::real(T::from_f64(38.0)));
    let denominator = Complex::new(T::TWO * m2.re + T::from_f64(3.0), T::TWO * m2.im);
    let correction = Complex::real(T::ONE)
        + (numerator / denominator).scale((x * x) / T::from_f64(15.0));
    let leading = (k * correction).im * (T::from_f64(4.0) * x);
    let scattering = (k * k).re * (T::from_f64(8.0 / 3.0) * (x * x) * (x * x));
    value(leading + scattering)
}
