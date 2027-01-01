//! The elements of the Mueller (scattering) matrix of a sphere at a scattering angle.
//!
//! Status: implemented. Row `MUELLER-MATRIX-ELEMENTS` writes this module and its test file
//! `tests/mueller.rs`, and sets `status: implemented` in `spec/mueller.yaml`.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the
//! input rules, the citations and the routes):
//!
//! ```text
//! pub fn mueller_s11<T: Float>(x: T, m: Complex<T>, mu: T, work: &mut [Complex<T>]) -> Result<T, Error>
//! pub fn mueller_s12<T: Float>(x: T, m: Complex<T>, mu: T, work: &mut [Complex<T>]) -> Result<T, Error>
//! pub fn mueller_s33<T: Float>(x: T, m: Complex<T>, mu: T, work: &mut [Complex<T>]) -> Result<T, Error>
//! pub fn mueller_s34<T: Float>(x: T, m: Complex<T>, mu: T, work: &mut [Complex<T>]) -> Result<T, Error>
//! ```
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`, the functions of the same
//! names (`a1 = x`, `a2 = m_re`, `a3 = m_im`, `a4 = mu`).
//!
//! Inputs and errors: `let (s1, s2) = crate::amplitude::amplitudes(x, m, mu, work)?;` (it
//! checks `x`, `m`, `mu`, `work` in this order). Each result goes through
//! `crate::error::value`.
//!
//! Method (design point C8 of `PLAN.md`; `tools/oracle/mirror.py`, function `angle`), with
//! `i1 = s1.norm_sqr()` and `i2 = s2.norm_sqr()`:
//!
//! ```text
//! mueller_s11 = (i1 + i2) * T::HALF
//! mueller_s12 = (i2 - i1) * T::HALF
//! mueller_s33 = s2.re * s1.re + s2.im * s1.im        (Re(S2 S1*))
//! mueller_s34 = s2.im * s1.re - s2.re * s1.im        (Im(S2 S1*))
//! ```

use crate::complex::Complex;
use crate::error::{Error, value};
use crate::float::Float;

/// The Mueller element `S11 = (|S1|^2 + |S2|^2) / 2`.
/// It computes the Mueller matrix element S11 for one angle. Use it as the unpolarized intensity.
///
/// `x` is the size parameter, `m` the relative refractive index, and `mu` the cosine
/// of the scattering angle. `work` must contain at least
/// `crate::coefficients::work_len(x)` complex elements.
///
/// # Usage
///
/// Use for the Mueller element the intensity `(|S1|^2 + |S2|^2) / 2`; the other elements are [`mueller_s12`], [`mueller_s33`], [`mueller_s34`].
/// `x` is the size parameter `2 pi r / wavelength`, in `[2^-20, 1e4]`; `m` is the relative index, both parts finite and at least 0, `0 < |m| <= 1000`; `work` needs `work_len(x)` elements.
/// `mu` is the cosine of the scattering angle in `[-1, 1]` (not the angle in degrees or radians).
/// Use `f64` by default; `f32` is accepted but has lower accuracy.
/// Common mistake: using an angle in degrees as `mu`.
///
/// # Errors
///
/// [`Error::InvalidInput`] for `"x"` (not finite or outside `[2^-20, 1e4]`), `"m"`
/// (a part not finite or negative, or a modulus outside `(0, 1000]`), `"mu"` (not finite
/// or outside `[-1, 1]`), then `"work"` (too short), in that order.
/// [`Error::NoValue`] if an amplitude or the computed element is not finite.
///
/// # Precision
///
/// For `f32` every operation runs in `f32`: constants are rounded once to `f32`, sums run in ascending
/// term order, and each transcendental call is the `f32` function of `libm`. Nothing is promoted to `f64`.
/// For `f64` the same steps run in `f64`. Results are bit-identical on every platform.
///
/// # Examples
///
/// A small nonabsorbing sphere has an element with absolute value below `1e-16`.
///
/// ```
/// use ricemath_mie::{Complex, coefficients::work_len};
/// let x = 1e-3_f64;
/// let mut work = vec![Complex::default(); work_len(x).unwrap()];
/// let element = ricemath_mie::mueller::mueller_s11(
///     x, Complex::new(1.5, 0.0), 0.5, &mut work,
/// ).unwrap();
/// assert!(element.abs() < 1e-16);
/// ```
///
/// # See also
///
/// - [`mueller_s12`]: another Mueller element.
/// - [`mueller_s33`]: another Mueller element.
/// - [`mueller_s34`]: another Mueller element.
/// - [`amplitude_s1`](crate::amplitude::amplitude_s1): the amplitudes behind the elements.
/// - Reading: [Mueller calculus](https://en.wikipedia.org/wiki/Mueller_calculus) on English Wikipedia.
///
/// # References
///
/// - Method: docs/methods/mueller.md, section `mueller_s11` (kind: textbook).
/// - Bohren, C. F. (1998), formula; locator: missing; not read.
/// - Wiscombe, W. J. (1980), algorithm; locator: missing; not read.
/// - Gap: the specs name only a work that nobody read; the formula is not traced to a source that was read.
pub fn mueller_s11<T: Float>(
    x: T,
    m: Complex<T>,
    mu: T,
    work: &mut [Complex<T>],
) -> Result<T, Error> {
    let (s1, s2) = crate::amplitude::amplitudes(x, m, mu, work)?;
    value((s1.norm_sqr() + s2.norm_sqr()) * T::HALF)
}

/// The Mueller element `S12 = (|S2|^2 - |S1|^2) / 2`.
/// It computes the Mueller matrix element S12 for one angle. Use it for the polarization that unpolarized light gains.
///
/// `x` is the size parameter, `m` the relative refractive index, and `mu` the cosine
/// of the scattering angle. `work` must contain at least
/// `crate::coefficients::work_len(x)` complex elements.
///
/// # Usage
///
/// Use for the Mueller element the difference `(|S2|^2 - |S1|^2) / 2`; the other elements are [`mueller_s11`], [`mueller_s33`], [`mueller_s34`].
/// `x` is the size parameter `2 pi r / wavelength`, in `[2^-20, 1e4]`; `m` is the relative index, both parts finite and at least 0, `0 < |m| <= 1000`; `work` needs `work_len(x)` elements.
/// `mu` is the cosine of the scattering angle in `[-1, 1]` (not the angle in degrees or radians).
/// Use `f64` by default; `f32` is accepted but has lower accuracy.
/// Common mistake: using an angle in degrees as `mu`.
///
/// # Errors
///
/// [`Error::InvalidInput`] for `"x"` (not finite or outside `[2^-20, 1e4]`), `"m"`
/// (a part not finite or negative, or a modulus outside `(0, 1000]`), `"mu"` (not finite
/// or outside `[-1, 1]`), then `"work"` (too short), in that order.
/// [`Error::NoValue`] if an amplitude or the computed element is not finite.
///
/// # Precision
///
/// For `f32` every operation runs in `f32`: constants are rounded once to `f32`, sums run in ascending
/// term order, and each transcendental call is the `f32` function of `libm`. Nothing is promoted to `f64`.
/// For `f64` the same steps run in `f64`. Results are bit-identical on every platform.
///
/// # Examples
///
/// A small nonabsorbing sphere has an element with absolute value below `1e-16`.
///
/// ```
/// use ricemath_mie::{Complex, coefficients::work_len};
/// let x = 1e-3_f64;
/// let mut work = vec![Complex::default(); work_len(x).unwrap()];
/// let element = ricemath_mie::mueller::mueller_s12(
///     x, Complex::new(1.5, 0.0), 0.5, &mut work,
/// ).unwrap();
/// assert!(element.abs() < 1e-16);
/// ```
///
/// # See also
///
/// - [`mueller_s11`]: another Mueller element.
/// - [`mueller_s33`]: another Mueller element.
/// - [`mueller_s34`]: another Mueller element.
/// - [`amplitude_s1`](crate::amplitude::amplitude_s1): the amplitudes behind the elements.
/// - Reading: [Mueller calculus](https://en.wikipedia.org/wiki/Mueller_calculus) on English Wikipedia.
///
/// # References
///
/// - Method: docs/methods/mueller.md, section `mueller_s12` (kind: textbook).
/// - Bohren, C. F. (1998), formula; locator: missing; not read.
/// - Wiscombe, W. J. (1980), algorithm; locator: missing; not read.
/// - Gap: the specs name only a work that nobody read; the formula is not traced to a source that was read.
pub fn mueller_s12<T: Float>(
    x: T,
    m: Complex<T>,
    mu: T,
    work: &mut [Complex<T>],
) -> Result<T, Error> {
    let (s1, s2) = crate::amplitude::amplitudes(x, m, mu, work)?;
    value((s2.norm_sqr() - s1.norm_sqr()) * T::HALF)
}

/// The Mueller element `S33 = Re(S2 S1*)`.
/// It computes the Mueller matrix element S33 for one angle. Use it for the linear polarization at 45 degrees.
///
/// `x` is the size parameter, `m` the relative refractive index, and `mu` the cosine
/// of the scattering angle. `work` must contain at least
/// `crate::coefficients::work_len(x)` complex elements.
///
/// # Usage
///
/// Use for the Mueller element `Re(S2 S1*)`; the other elements are [`mueller_s11`], [`mueller_s12`], [`mueller_s34`].
/// `x` is the size parameter `2 pi r / wavelength`, in `[2^-20, 1e4]`; `m` is the relative index, both parts finite and at least 0, `0 < |m| <= 1000`; `work` needs `work_len(x)` elements.
/// `mu` is the cosine of the scattering angle in `[-1, 1]` (not the angle in degrees or radians).
/// Use `f64` by default; `f32` is accepted but has lower accuracy.
/// Common mistake: using an angle in degrees as `mu`.
///
/// # Errors
///
/// [`Error::InvalidInput`] for `"x"` (not finite or outside `[2^-20, 1e4]`), `"m"`
/// (a part not finite or negative, or a modulus outside `(0, 1000]`), `"mu"` (not finite
/// or outside `[-1, 1]`), then `"work"` (too short), in that order.
/// [`Error::NoValue`] if an amplitude or the computed element is not finite.
///
/// # Precision
///
/// For `f32` every operation runs in `f32`: constants are rounded once to `f32`, sums run in ascending
/// term order, and each transcendental call is the `f32` function of `libm`. Nothing is promoted to `f64`.
/// For `f64` the same steps run in `f64`. Results are bit-identical on every platform.
///
/// # Examples
///
/// A small nonabsorbing sphere has an element with absolute value below `1e-16`.
///
/// ```
/// use ricemath_mie::{Complex, coefficients::work_len};
/// let x = 1e-3_f64;
/// let mut work = vec![Complex::default(); work_len(x).unwrap()];
/// let element = ricemath_mie::mueller::mueller_s33(
///     x, Complex::new(1.5, 0.0), 0.5, &mut work,
/// ).unwrap();
/// assert!(element.abs() < 1e-16);
/// ```
///
/// # See also
///
/// - [`mueller_s11`]: another Mueller element.
/// - [`mueller_s12`]: another Mueller element.
/// - [`mueller_s34`]: another Mueller element.
/// - [`amplitude_s1`](crate::amplitude::amplitude_s1): the amplitudes behind the elements.
/// - Reading: [Mueller calculus](https://en.wikipedia.org/wiki/Mueller_calculus) on English Wikipedia.
///
/// # References
///
/// - Method: docs/methods/mueller.md, section `mueller_s33` (kind: textbook).
/// - Bohren, C. F. (1998), formula; locator: missing; not read.
/// - Wiscombe, W. J. (1980), algorithm; locator: missing; not read.
/// - Gap: the specs name only a work that nobody read; the formula is not traced to a source that was read.
pub fn mueller_s33<T: Float>(
    x: T,
    m: Complex<T>,
    mu: T,
    work: &mut [Complex<T>],
) -> Result<T, Error> {
    let (s1, s2) = crate::amplitude::amplitudes(x, m, mu, work)?;
    value(s2.re * s1.re + s2.im * s1.im)
}

/// The Mueller element `S34 = Im(S2 S1*)`.
/// It computes the Mueller matrix element S34 for one angle. Use it for circular polarization effects.
///
/// `x` is the size parameter, `m` the relative refractive index, and `mu` the cosine
/// of the scattering angle. `work` must contain at least
/// `crate::coefficients::work_len(x)` complex elements.
///
/// # Usage
///
/// Use for the Mueller element `Im(S2 S1*)`; the other elements are [`mueller_s11`], [`mueller_s12`], [`mueller_s33`].
/// `x` is the size parameter `2 pi r / wavelength`, in `[2^-20, 1e4]`; `m` is the relative index, both parts finite and at least 0, `0 < |m| <= 1000`; `work` needs `work_len(x)` elements.
/// `mu` is the cosine of the scattering angle in `[-1, 1]` (not the angle in degrees or radians).
/// Use `f64` by default; `f32` is accepted but has lower accuracy.
/// Common mistake: using an angle in degrees as `mu`.
///
/// # Errors
///
/// [`Error::InvalidInput`] for `"x"` (not finite or outside `[2^-20, 1e4]`), `"m"`
/// (a part not finite or negative, or a modulus outside `(0, 1000]`), `"mu"` (not finite
/// or outside `[-1, 1]`), then `"work"` (too short), in that order.
/// [`Error::NoValue`] if an amplitude or the computed element is not finite.
///
/// # Precision
///
/// For `f32` every operation runs in `f32`: constants are rounded once to `f32`, sums run in ascending
/// term order, and each transcendental call is the `f32` function of `libm`. Nothing is promoted to `f64`.
/// For `f64` the same steps run in `f64`. Results are bit-identical on every platform.
///
/// # Examples
///
/// A small nonabsorbing sphere has an element with absolute value below `1e-16`.
///
/// ```
/// use ricemath_mie::{Complex, coefficients::work_len};
/// let x = 1e-3_f64;
/// let mut work = vec![Complex::default(); work_len(x).unwrap()];
/// let element = ricemath_mie::mueller::mueller_s34(
///     x, Complex::new(1.5, 0.0), 0.5, &mut work,
/// ).unwrap();
/// assert!(element.abs() < 1e-16);
/// ```
///
/// # See also
///
/// - [`mueller_s11`]: another Mueller element.
/// - [`mueller_s12`]: another Mueller element.
/// - [`mueller_s33`]: another Mueller element.
/// - [`amplitude_s1`](crate::amplitude::amplitude_s1): the amplitudes behind the elements.
/// - Reading: [Mueller calculus](https://en.wikipedia.org/wiki/Mueller_calculus) on English Wikipedia.
///
/// # References
///
/// - Method: docs/methods/mueller.md, section `mueller_s34` (kind: textbook).
/// - Bohren, C. F. (1998), formula; locator: missing; not read.
/// - Wiscombe, W. J. (1980), algorithm; locator: missing; not read.
/// - Gap: the specs name only a work that nobody read; the formula is not traced to a source that was read.
pub fn mueller_s34<T: Float>(
    x: T,
    m: Complex<T>,
    mu: T,
    work: &mut [Complex<T>],
) -> Result<T, Error> {
    let (s1, s2) = crate::amplitude::amplitudes(x, m, mu, work)?;
    value(s2.im * s1.re - s2.re * s1.im)
}

#[rustfmt::skip]
#[path = "generated/mueller.rs"]
mod forms;
pub use forms::*;

/// [`mueller_s11`] with independent measured inputs and first-order standard deviations.
///
/// # Usage
///
/// Measure `x`, both parts of `m`, and `mu`.
/// The work slice is scratch space, not a list of measured inputs.
/// Returns the plain value and its standard deviation.
///
/// # Errors
///
/// Returns the plain error, or unavailable when a finite consistent slope cannot be found.
/// A warning names the first input whose two-standard-deviation interval leaves the domain.
/// Provision work for the perturbed sizes too; buffer limits also produce unavailable or a warning.
///
/// # Precision
///
/// Precision: values retain the plain `f64` bits. Slopes use checked central differences in `f64`.
/// This form uses `f64` measured inputs and caller work; it allocates nothing.
///
/// # Examples
///
/// ```
/// use ricemath_mie::{Complex, mueller::mueller_s11_u, uncertain::Measured};
/// let mut work = [Complex::real(0.0); 128];
/// let result = mueller_s11_u(Measured::new(2.0, 0.001)?, Measured::new(1.5, 0.001)?, Measured::new(0.01, 0.0001)?, Measured::new(0.5, 0.001)?, &mut work)?;
/// assert!(result.std_dev >= 0.0);
/// # Ok::<(), ricemath_mie::uncertain::UncertainError>(())
/// ```
///
/// # See also
///
/// - [`mueller_s11`]: the plain function.
///
/// # References
///
/// - Same method as `mueller_s11`; see its sources.
/// - Gap: Same method as `mueller_s11`; its formula is not traced to a source that was read..
pub fn mueller_s11_u(
    x: crate::uncertain::Measured<f64>,
    m_re: crate::uncertain::Measured<f64>,
    m_im: crate::uncertain::Measured<f64>,
    mu: crate::uncertain::Measured<f64>,
    work: &mut [Complex<f64>],
) -> Result<crate::uncertain::Uncertain<f64>, crate::uncertain::UncertainError> {
    let value = mueller_s11(
        x.value(),
        Complex::new(m_re.value(), m_im.value()),
        mu.value(),
        work,
    )?;
    let work = core::cell::RefCell::new(work);
    let (sd, warning) = crate::numeric_slope::std_devs(
        |&[a, b, c, d]| {
            mueller_s11(a, Complex::new(b, c), d, &mut work.borrow_mut())
                .ok()
                .map(|v| [v])
        },
        &["x", "m_re", "m_im", "mu"],
        &[x.value(), m_re.value(), m_im.value(), mu.value()],
        &[x.std_dev(), m_re.std_dev(), m_im.std_dev(), mu.std_dev()],
    )?;
    Ok(crate::uncertain::Uncertain {
        value,
        std_dev: sd[0],
        warning,
    })
}

/// [`mueller_s12`] with independent measured inputs and first-order standard deviations.
///
/// # Usage
///
/// Measure `x`, both parts of `m`, and `mu`.
/// The work slice is scratch space, not a list of measured inputs.
/// Returns the plain value and its standard deviation.
///
/// # Errors
///
/// Returns the plain error, or unavailable when a finite consistent slope cannot be found.
/// A warning names the first input whose two-standard-deviation interval leaves the domain.
/// Provision work for the perturbed sizes too; buffer limits also produce unavailable or a warning.
///
/// # Precision
///
/// Precision: values retain the plain `f64` bits. Slopes use checked central differences in `f64`.
/// This form uses `f64` measured inputs and caller work; it allocates nothing.
///
/// # Examples
///
/// ```
/// use ricemath_mie::{Complex, mueller::mueller_s12_u, uncertain::Measured};
/// let mut work = [Complex::real(0.0); 128];
/// let result = mueller_s12_u(Measured::new(2.0, 0.001)?, Measured::new(1.5, 0.001)?, Measured::new(0.01, 0.0001)?, Measured::new(0.5, 0.001)?, &mut work)?;
/// assert!(result.std_dev >= 0.0);
/// # Ok::<(), ricemath_mie::uncertain::UncertainError>(())
/// ```
///
/// # See also
///
/// - [`mueller_s12`]: the plain function.
///
/// # References
///
/// - Same method as `mueller_s12`; see its sources.
/// - Gap: Same method as `mueller_s12`; its formula is not traced to a source that was read..
pub fn mueller_s12_u(
    x: crate::uncertain::Measured<f64>,
    m_re: crate::uncertain::Measured<f64>,
    m_im: crate::uncertain::Measured<f64>,
    mu: crate::uncertain::Measured<f64>,
    work: &mut [Complex<f64>],
) -> Result<crate::uncertain::Uncertain<f64>, crate::uncertain::UncertainError> {
    let value = mueller_s12(
        x.value(),
        Complex::new(m_re.value(), m_im.value()),
        mu.value(),
        work,
    )?;
    let work = core::cell::RefCell::new(work);
    let (sd, warning) = crate::numeric_slope::std_devs(
        |&[a, b, c, d]| {
            mueller_s12(a, Complex::new(b, c), d, &mut work.borrow_mut())
                .ok()
                .map(|v| [v])
        },
        &["x", "m_re", "m_im", "mu"],
        &[x.value(), m_re.value(), m_im.value(), mu.value()],
        &[x.std_dev(), m_re.std_dev(), m_im.std_dev(), mu.std_dev()],
    )?;
    Ok(crate::uncertain::Uncertain {
        value,
        std_dev: sd[0],
        warning,
    })
}

/// [`mueller_s33`] with independent measured inputs and first-order standard deviations.
///
/// # Usage
///
/// Measure `x`, both parts of `m`, and `mu`.
/// The work slice is scratch space, not a list of measured inputs.
/// Returns the plain value and its standard deviation.
///
/// # Errors
///
/// Returns the plain error, or unavailable when a finite consistent slope cannot be found.
/// A warning names the first input whose two-standard-deviation interval leaves the domain.
/// Provision work for the perturbed sizes too; buffer limits also produce unavailable or a warning.
///
/// # Precision
///
/// Precision: values retain the plain `f64` bits. Slopes use checked central differences in `f64`.
/// This form uses `f64` measured inputs and caller work; it allocates nothing.
///
/// # Examples
///
/// ```
/// use ricemath_mie::{Complex, mueller::mueller_s33_u, uncertain::Measured};
/// let mut work = [Complex::real(0.0); 128];
/// let result = mueller_s33_u(Measured::new(2.0, 0.001)?, Measured::new(1.5, 0.001)?, Measured::new(0.01, 0.0001)?, Measured::new(0.5, 0.001)?, &mut work)?;
/// assert!(result.std_dev >= 0.0);
/// # Ok::<(), ricemath_mie::uncertain::UncertainError>(())
/// ```
///
/// # See also
///
/// - [`mueller_s33`]: the plain function.
///
/// # References
///
/// - Same method as `mueller_s33`; see its sources.
/// - Gap: Same method as `mueller_s33`; its formula is not traced to a source that was read..
pub fn mueller_s33_u(
    x: crate::uncertain::Measured<f64>,
    m_re: crate::uncertain::Measured<f64>,
    m_im: crate::uncertain::Measured<f64>,
    mu: crate::uncertain::Measured<f64>,
    work: &mut [Complex<f64>],
) -> Result<crate::uncertain::Uncertain<f64>, crate::uncertain::UncertainError> {
    let value = mueller_s33(
        x.value(),
        Complex::new(m_re.value(), m_im.value()),
        mu.value(),
        work,
    )?;
    let work = core::cell::RefCell::new(work);
    let (sd, warning) = crate::numeric_slope::std_devs(
        |&[a, b, c, d]| {
            mueller_s33(a, Complex::new(b, c), d, &mut work.borrow_mut())
                .ok()
                .map(|v| [v])
        },
        &["x", "m_re", "m_im", "mu"],
        &[x.value(), m_re.value(), m_im.value(), mu.value()],
        &[x.std_dev(), m_re.std_dev(), m_im.std_dev(), mu.std_dev()],
    )?;
    Ok(crate::uncertain::Uncertain {
        value,
        std_dev: sd[0],
        warning,
    })
}

/// [`mueller_s34`] with independent measured inputs and first-order standard deviations.
///
/// # Usage
///
/// Measure `x`, both parts of `m`, and `mu`.
/// The work slice is scratch space, not a list of measured inputs.
/// Returns the plain value and its standard deviation.
///
/// # Errors
///
/// Returns the plain error, or unavailable when a finite consistent slope cannot be found.
/// A warning names the first input whose two-standard-deviation interval leaves the domain.
/// Provision work for the perturbed sizes too; buffer limits also produce unavailable or a warning.
///
/// # Precision
///
/// Precision: values retain the plain `f64` bits. Slopes use checked central differences in `f64`.
/// This form uses `f64` measured inputs and caller work; it allocates nothing.
///
/// # Examples
///
/// ```
/// use ricemath_mie::{Complex, mueller::mueller_s34_u, uncertain::Measured};
/// let mut work = [Complex::real(0.0); 128];
/// let result = mueller_s34_u(Measured::new(2.0, 0.001)?, Measured::new(1.5, 0.001)?, Measured::new(0.01, 0.0001)?, Measured::new(0.5, 0.001)?, &mut work)?;
/// assert!(result.std_dev >= 0.0);
/// # Ok::<(), ricemath_mie::uncertain::UncertainError>(())
/// ```
///
/// # See also
///
/// - [`mueller_s34`]: the plain function.
///
/// # References
///
/// - Same method as `mueller_s34`; see its sources.
/// - Gap: Same method as `mueller_s34`; its formula is not traced to a source that was read..
pub fn mueller_s34_u(
    x: crate::uncertain::Measured<f64>,
    m_re: crate::uncertain::Measured<f64>,
    m_im: crate::uncertain::Measured<f64>,
    mu: crate::uncertain::Measured<f64>,
    work: &mut [Complex<f64>],
) -> Result<crate::uncertain::Uncertain<f64>, crate::uncertain::UncertainError> {
    let value = mueller_s34(
        x.value(),
        Complex::new(m_re.value(), m_im.value()),
        mu.value(),
        work,
    )?;
    let work = core::cell::RefCell::new(work);
    let (sd, warning) = crate::numeric_slope::std_devs(
        |&[a, b, c, d]| {
            mueller_s34(a, Complex::new(b, c), d, &mut work.borrow_mut())
                .ok()
                .map(|v| [v])
        },
        &["x", "m_re", "m_im", "mu"],
        &[x.value(), m_re.value(), m_im.value(), mu.value()],
        &[x.std_dev(), m_re.std_dev(), m_im.std_dev(), mu.std_dev()],
    )?;
    Ok(crate::uncertain::Uncertain {
        value,
        std_dev: sd[0],
        warning,
    })
}
