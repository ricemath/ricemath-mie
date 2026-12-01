//! Helpers between physical quantities and the inputs of the Mie functions.
//!
//! Status: implemented. Row `PHYSICAL-UNITS-HELPERS` writes this module and its test file
//! `tests/physical.rs`, and sets `status: implemented` in `spec/physical.yaml`.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the
//! input rules, the citations and the routes):
//!
//! ```text
//! pub fn size_parameter<T: Float>(radius: T, wavelength: T, n_medium: T) -> Result<T, Error>
//! pub fn relative_index<T: Float>(m_particle: Complex<T>, n_medium: T) -> Result<Complex<T>, Error>
//! pub fn cross_section<T: Float>(q: T, radius: T) -> Result<T, Error>
//! ```
//!
//! The crate has no unit: `radius` and `wavelength` are in one length unit of the caller (the
//! wavelength in vacuum), and `cross_section` is in that unit squared. Fixture rows:
//! `tests/fixtures/values.tsv` and `values_f32.tsv` (`size_parameter`: `a1 = radius`,
//! `a2 = wavelength`, `a3 = n_medium`; `relative_index`: `a1 = m_re`, `a2 = m_im`,
//! `a3 = n_medium`; `cross_section`: `a1 = q`, `a2 = radius`).
//!
//! Inputs and errors, in the order of the arguments (`crate::error`): `radius`, `wavelength`
//! and `n_medium` with `check_positive`; `m_particle` with `check_m` (name `"m"`); `q` with
//! `check_non_negative`. Each result goes through `crate::error::value` (both parts for the
//! index).
//!
//! Method (`tools/oracle/mirror.py`, function `physical`):
//!
//! ```text
//! size_parameter = T::TWO * T::PI * radius * n_medium / wavelength
//! relative_index = Complex::new(m_particle.re / n_medium, m_particle.im / n_medium)
//! cross_section  = q * T::PI * radius * radius
//! ```

use crate::complex::Complex;
use crate::error::{Error, check_m, check_non_negative, check_positive, value};
use crate::float::Float;

/// The size parameter `x = 2 * pi * radius * n_medium / wavelength`.
///
/// `radius` and `wavelength` are lengths in one unit of the caller, and `wavelength` is the
/// vacuum wavelength. The operations are `2 * pi * radius * n_medium / wavelength`, from
/// left to right. `radius`, `wavelength` and `n_medium` must each be finite and greater
/// than 0.
///
/// # Errors
///
/// [`Error::InvalidInput`] with the name of the first failing argument, in the order
/// `"radius"`, `"wavelength"`, `"n_medium"`. [`Error::NoValue`] when the result is not
/// finite.
///
/// # Example
///
/// ```
/// let x = ricemath_mie::physical::size_parameter(1.0_f64, 1.0, 1.0).unwrap();
/// // These inputs make the formula exactly `2 * pi`.
/// let two_pi = 2.0 * core::f64::consts::PI;
/// assert!((x - two_pi).abs() <= 4.0 * f64::EPSILON * two_pi);
/// ```
pub fn size_parameter<T: Float>(radius: T, wavelength: T, n_medium: T) -> Result<T, Error> {
    check_positive("radius", radius)?;
    check_positive("wavelength", wavelength)?;
    check_positive("n_medium", n_medium)?;
    value(T::TWO * T::PI * radius * n_medium / wavelength)
}

/// The refractive index of the sphere relative to the medium, `m_particle / n_medium`.
///
/// Each part is divided by `n_medium`:
/// `(m_particle.re / n_medium, m_particle.im / n_medium)`. `m_particle` follows the index
/// rule of the Mie functions (both parts finite and at least 0, modulus greater than 0 and
/// at most 1000). `n_medium` must be finite and greater than 0.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"m"` when the index fails its rule, then `"n_medium"` when the
/// medium index is not finite and greater than 0. [`Error::NoValue`] when a part of the
/// result is not finite.
///
/// # Example
///
/// ```
/// let m = ricemath_mie::Complex::new(3.0_f64, 1.5);
/// let rel = ricemath_mie::physical::relative_index(m, 1.5).unwrap();
/// // 3 / 1.5 = 2 and 1.5 / 1.5 = 1, both exact.
/// assert!((rel.re - 2.0).abs() <= 4.0 * f64::EPSILON);
/// assert!((rel.im - 1.0).abs() <= 4.0 * f64::EPSILON);
/// ```
pub fn relative_index<T: Float>(m_particle: Complex<T>, n_medium: T) -> Result<Complex<T>, Error> {
    check_m(m_particle)?;
    check_positive("n_medium", n_medium)?;
    Ok(Complex::new(
        value(m_particle.re / n_medium)?,
        value(m_particle.im / n_medium)?,
    ))
}

/// The cross section `q * pi * radius * radius`, in the length unit of `radius` squared.
///
/// An efficiency is a cross section over `pi * radius^2`, so `q = 2` is twice the geometric
/// cross section. The operations are `q * pi * radius * radius`, from left to right. `q`
/// must be finite and at least 0. `radius` must be finite and greater than 0.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"q"`, then `"radius"`. [`Error::NoValue`] when the result is not
/// finite.
///
/// # Example
///
/// ```
/// let c = ricemath_mie::physical::cross_section(2.0_f64, 1.0).unwrap();
/// // `q = 2` and `radius = 1` give `2 * pi`, within a relative 4 eps.
/// let two_pi = 2.0 * core::f64::consts::PI;
/// assert!((c - two_pi).abs() <= 4.0 * f64::EPSILON * two_pi);
/// ```
pub fn cross_section<T: Float>(q: T, radius: T) -> Result<T, Error> {
    check_non_negative("q", q)?;
    check_positive("radius", radius)?;
    value(q * T::PI * radius * radius)
}

/// Recover a radius from size parameter, vacuum wavelength, and medium index.
pub fn radius_from_size_parameter<T: Float>(x: T, wavelength: T, n_medium: T) -> Result<T, Error> {
    check_positive("x", x)?;
    check_positive("wavelength", wavelength)?;
    check_positive("n_medium", n_medium)?;
    value(x * wavelength / (T::TWO * T::PI * n_medium))
}

/// Recover vacuum wavelength from size parameter, radius, and medium index.
pub fn wavelength_from_size_parameter<T: Float>(x: T, radius: T, n_medium: T) -> Result<T, Error> {
    check_positive("x", x)?;
    check_positive("radius", radius)?;
    check_positive("n_medium", n_medium)?;
    value(T::TWO * T::PI * radius * n_medium / x)
}

/// Recover efficiency from cross section and radius.
pub fn efficiency_from_cross_section<T: Float>(c: T, radius: T) -> Result<T, Error> {
    check_non_negative("c", c)?;
    check_positive("radius", radius)?;
    value(c / (T::PI * radius * radius))
}

/// Mass extinction coefficient in inverse density-length units of the caller.
pub fn mass_extinction_coefficient<T: Float>(q_ext: T, radius: T, density: T) -> Result<T, Error> {
    check_non_negative("q_ext", q_ext)?;
    check_positive("radius", radius)?;
    check_positive("density", density)?;
    value(T::from_f64(3.0) * q_ext / (T::from_f64(4.0) * density * radius))
}
