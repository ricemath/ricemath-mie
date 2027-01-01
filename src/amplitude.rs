//! The amplitude functions `S1` and `S2` of a sphere at a scattering angle.
//!
//! Status: implemented. Row `AMPLITUDE-FUNCTIONS-S1-S2` writes this module and its test file
//! `tests/amplitude.rs`, and sets `status: implemented` in `spec/amplitude.yaml`.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the
//! input rules, the citations and the routes):
//!
//! ```text
//! pub fn amplitude_s1<T: Float>(x: T, m: Complex<T>, mu: T, work: &mut [Complex<T>]) -> Result<Complex<T>, Error>
//! pub fn amplitude_s2<T: Float>(x: T, m: Complex<T>, mu: T, work: &mut [Complex<T>]) -> Result<Complex<T>, Error>
//! pub(crate) fn amplitudes<T: Float>(x: T, m: Complex<T>, mu: T, work: &mut [Complex<T>]) -> Result<(Complex<T>, Complex<T>), Error>
//! ```
//!
//! `mu` is the cosine of the scattering angle (1: forward, -1: back). Fixture rows:
//! `tests/fixtures/values.tsv` and `values_f32.tsv`, the functions `amplitude_s1` and
//! `amplitude_s2` (`a1 = x`, `a2 = m_re`, `a3 = m_im`, `a4 = mu`).
//!
//! Inputs and errors, in this order: `crate::error::check_x(x)?`, `crate::error::check_m(m)?`,
//! `crate::error::check_mu(mu)?`, then `let n = crate::coefficients::fill_work(x, m, work)?;`
//! (`a_n` is `work[n - 1]`, `b_n` is `work[n_max + n - 1]`). Each part of a result goes
//! through `crate::error::complex_value`.
//!
//! Method (design point C8 of `PLAN.md`; `tools/oracle/mirror.py`, function `angle`, measured
//! the tolerance factors for exactly these operations). `amplitudes` computes both sums in one
//! loop over `n = 1..=n_max`, with `pi_0 = 0`, `pi_1 = 1`:
//!
//! ```text
//! if n >= 2: (pi_0, pi_1) = (pi_1, (T(2n - 1) * mu * pi_1 - T(n) * pi_0) / T(n - 1))
//! tau = T(n) * mu * pi_1 - T(n + 1) * pi_0
//! c = T::from_f64((2 * n + 1) as f64 / (n * (n + 1)) as f64)
//! s1 = s1 + (a_n.scale(pi_1) + b_n.scale(tau)).scale(c)
//! s2 = s2 + (a_n.scale(tau) + b_n.scale(pi_1)).scale(c)
//! ```
//!
//! (`T(k)` is `T::from_f64(k as f64)`.) `amplitudes` is crate-internal: the rows of the
//! Mueller elements and of the phase function call it.

use crate::coefficients::fill_work;
use crate::complex::Complex;
use crate::error::{Error, check_m, check_mu, check_x, complex_value};
use crate::float::Float;

/// The forward amplitude `S(0) = 1/2 sum (2n+1)(a_n + b_n)`.
/// It computes the scattering amplitude at angle zero. Use it to study forward scattering or to check extinction.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for invalid `x`, `m`, or short `work`, and
/// [`Error::NoValue`] when the result is not finite.
///
/// # Usage
///
/// Use this angle-free sum for the forward scattering amplitude. The caller supplies at least
/// [`crate::coefficients::work_len`]`(x)` complex elements; their contents are overwritten.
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
/// use ricemath_mie::{Complex, amplitude::forward_amplitude, coefficients::work_len};
/// let x = 1.0_f64;
/// let mut work = vec![Complex::default(); work_len(x).unwrap()];
/// let s = forward_amplitude(x, Complex::real(1.5), &mut work).unwrap();
/// assert!(s.re.is_finite() && s.im.is_finite());
/// ```
///
/// # See also
///
/// - [`back_amplitude`]: the amplitude in the backward direction.
/// - [`q_ext_optical_theorem`]: extinction from this forward amplitude.
/// - Reading: [Forward scatter](https://en.wikipedia.org/wiki/Forward_scatter) on English Wikipedia.
///
/// # References
///
/// - Method: docs/methods/amplitude.md, section `forward_amplitude` (kind: textbook).
/// - Bohren, C. F. (1998), formula; locator: missing; not read.
/// - Wiscombe, W. J. (1980), algorithm; locator: missing; not read.
/// - Gap: the specs name only a work that nobody read; the formula is not traced to a source that was read.
pub fn forward_amplitude<T: Float>(
    x: T,
    m: Complex<T>,
    work: &mut [Complex<T>],
) -> Result<Complex<T>, Error> {
    let n_max = fill_work(x, m, work)?;
    let mut sum = Complex::real(T::ZERO);
    for n in (1..=n_max).rev() {
        let order_index = u32::try_from(n).map_err(|_| Error::NoValue {
            reason: "series order exceeds u32",
        })?;
        let c = T::from_f64(f64::from(2 * order_index + 1)) * T::HALF;
        sum = sum
            + ((*work.get(n - 1).ok_or(Error::InvalidInput {
                name: "work",
                reason: "is shorter than the stated rule (see work_len)",
            })?) + (*work.get(n_max + n - 1).ok_or(Error::InvalidInput {
                name: "work",
                reason: "is shorter than the stated rule (see work_len)",
            })?))
            .scale(c);
    }
    complex_value(sum)
}

/// The backward amplitude `S1(pi) = 1/2 sum (2n+1)(-1)^(n+1)(a_n - b_n)`.
/// It computes the scattering amplitude at 180 degrees. Use it for backscatter work such as radar and lidar.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for invalid `x`, `m`, or short `work`, and
/// [`Error::NoValue`] when the result is not finite.
///
/// # Usage
///
/// Use this angle-free sum for the backward amplitude, with the same sign convention as
/// [`amplitude_s1`] at `mu = -1`.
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
/// use ricemath_mie::{Complex, amplitude::back_amplitude, coefficients::work_len};
/// let x = 1.0_f64;
/// let mut work = vec![Complex::default(); work_len(x).unwrap()];
/// let s = back_amplitude(x, Complex::real(1.5), &mut work).unwrap();
/// assert!(s.re.is_finite() && s.im.is_finite());
/// ```
///
/// # See also
///
/// - [`forward_amplitude`]: the amplitude in the forward direction.
/// - [`amplitude_s1`]: the angular form of the perpendicular amplitude.
/// - Reading: [Backscatter](https://en.wikipedia.org/wiki/Backscatter) on English Wikipedia.
///
/// # References
///
/// - Method: docs/methods/amplitude.md, section `back_amplitude` (kind: textbook).
/// - Bohren, C. F. (1998), formula; locator: missing; not read.
/// - Wiscombe, W. J. (1980), algorithm; locator: missing; not read.
/// - Gap: the specs name only a work that nobody read; the formula is not traced to a source that was read.
pub fn back_amplitude<T: Float>(
    x: T,
    m: Complex<T>,
    work: &mut [Complex<T>],
) -> Result<Complex<T>, Error> {
    let n_max = fill_work(x, m, work)?;
    let mut sum = Complex::real(T::ZERO);
    for n in (1..=n_max).rev() {
        let order_index = u32::try_from(n).map_err(|_| Error::NoValue {
            reason: "series order exceeds u32",
        })?;
        // `amplitude_s1` at mu = -1 uses (-1)^(n + 1) for this convention.
        let sign = if n % 2 == 0 { -T::ONE } else { T::ONE };
        let c = T::from_f64(f64::from(2 * order_index + 1)) * T::HALF * sign;
        sum = sum
            + ((*work.get(n - 1).ok_or(Error::InvalidInput {
                name: "work",
                reason: "is shorter than the stated rule (see work_len)",
            })?) - (*work.get(n_max + n - 1).ok_or(Error::InvalidInput {
                name: "work",
                reason: "is shorter than the stated rule (see work_len)",
            })?))
            .scale(c);
    }
    complex_value(sum)
}

/// Extinction efficiency from the optical theorem: `4 Re(S(0)) / x^2`.
/// It computes extinction from the forward amplitude. Use it as an independent check of the series result.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for invalid `x`, `m`, or short `work`, and
/// [`Error::NoValue`] when the result is not finite.
///
/// # Usage
///
/// Use this as an alternate calculation of the extinction efficiency from the optical theorem.
/// The work slice must contain at least [`crate::coefficients::work_len`]`(x)` elements.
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
/// use ricemath_mie::{Complex, amplitude::q_ext_optical_theorem, coefficients::work_len};
/// let x = 1.0_f64;
/// let mut work = vec![Complex::default(); work_len(x).unwrap()];
/// let q = q_ext_optical_theorem(x, Complex::real(1.5), &mut work).unwrap();
/// assert!(q.is_finite() && q >= 0.0);
/// ```
///
/// # See also
///
/// - [`forward_amplitude`]: the forward amplitude used by this calculation.
/// - [`crate::efficiency::q_ext`]: the coefficient sum for extinction.
/// - Reading: [Optical theorem](https://en.wikipedia.org/wiki/Optical_theorem) on English Wikipedia.
///
/// # References
///
/// - Method: docs/methods/amplitude.md, section `q_ext_optical_theorem` (kind: textbook).
/// - Bohren, C. F. (1998), formula; locator: missing; not read.
/// - Wiscombe, W. J. (1980), algorithm; locator: missing; not read.
/// - Gap: the specs name only a work that nobody read; the formula is not traced to a source that was read.
pub fn q_ext_optical_theorem<T: Float>(
    x: T,
    m: Complex<T>,
    work: &mut [Complex<T>],
) -> Result<T, Error> {
    let s = forward_amplitude(x, m, work)?;
    crate::error::value(T::from_f64(4.0) * s.re / (x * x))
}

/// The perpendicular amplitude `S1 = sum (2n+1)/(n(n+1)) (a_n pi_n + b_n tau_n)`.
/// It computes the complex amplitude S1 for one angle. Use it when you need the perpendicular polarization part.
///
/// `x` is the size parameter, `m` the relative refractive index, and `mu` the cosine of
/// the scattering angle. The angular functions and summation method are in the module doc.
/// `work` must contain at least `crate::coefficients::work_len(x)` complex elements.
///
/// # Usage
///
/// Use for the complex perpendicular amplitude `S1`; use [`amplitude_s2`] for the parallel one, or [`mueller_s11`](crate::mueller::mueller_s11) for intensity.
/// `x` is the size parameter `2 pi r / wavelength`, in `[2^-20, 1e4]`; `m` is the relative index, both parts finite and at least 0, `0 < |m| <= 1000`; `work` needs `work_len(x)` elements.
/// `mu` is the cosine of the scattering angle in `[-1, 1]` (not the angle in degrees or radians).
/// Use `f64` by default; `f32` is accepted but has lower accuracy.
/// Common mistake: passing the radius instead of the size parameter `x`, or a negative imaginary part in `m`.
///
/// # Errors
///
/// [`Error::InvalidInput`] for `"x"` (not finite or outside `[2^-20, 1e4]`), `"m"`
/// (a part not finite or negative, or a modulus outside `(0, 1000]`), `"mu"` (not finite
/// or outside `[-1, 1]`), then `"work"` (too short), in that order.
/// [`Error::NoValue`] if either computed amplitude is not finite.
///
/// # Precision
///
/// For `f32` every operation runs in `f32`: constants are rounded once to `f32`, sums run in ascending
/// term order, and each transcendental call is the `f32` function of `libm`. Nothing is promoted to `f64`.
/// For `f64` the same steps run in `f64`. Results are bit-identical on every platform.
///
/// # Examples
///
/// A small nonabsorbing sphere has a perpendicular amplitude with modulus below `1e-8`.
///
/// ```
/// use ricemath_mie::{Complex, coefficients::work_len};
/// let x = 1e-3_f64;
/// let mut work = vec![Complex::default(); work_len(x).unwrap()];
/// let s1 = ricemath_mie::amplitude::amplitude_s1(
///     x, Complex::new(1.5, 0.0), 0.5, &mut work,
/// ).unwrap();
/// assert!(s1.abs() < 1e-8);
/// ```
///
/// # See also
///
/// - [`amplitude_s2`]: the parallel amplitude `S2`.
/// - [`mueller_s11`](crate::mueller::mueller_s11): the intensity built from both amplitudes.
/// - [`phase_function`](crate::phase::phase_function): the normalized intensity.
/// - Reading: [Scattering amplitude](https://en.wikipedia.org/wiki/Scattering_amplitude) on English Wikipedia.
///
/// # References
///
/// - Method: docs/methods/amplitude.md, section `amplitude_s1` (kind: textbook).
/// - Bohren, C. F. (1998), formula; locator: missing; not read.
/// - Wiscombe, W. J. (1980), algorithm; locator: missing; not read.
/// - Gap: the specs name only a work that nobody read; the formula is not traced to a source that was read.
pub fn amplitude_s1<T: Float>(
    x: T,
    m: Complex<T>,
    mu: T,
    work: &mut [Complex<T>],
) -> Result<Complex<T>, Error> {
    amplitudes(x, m, mu, work).map(|(s1, _)| s1)
}

/// The parallel amplitude `S2 = sum (2n+1)/(n(n+1)) (a_n tau_n + b_n pi_n)`.
/// It computes the complex amplitude S2 for one angle. Use it when you need the parallel polarization part.
///
/// `x` is the size parameter, `m` the relative refractive index, and `mu` the cosine of
/// the scattering angle. The angular functions and summation method are in the module doc.
/// `work` must contain at least `crate::coefficients::work_len(x)` complex elements.
///
/// # Usage
///
/// Use for the complex parallel amplitude `S2`; use [`amplitude_s1`] for the perpendicular one.
/// `x` is the size parameter `2 pi r / wavelength`, in `[2^-20, 1e4]`; `m` is the relative index, both parts finite and at least 0, `0 < |m| <= 1000`; `work` needs `work_len(x)` elements.
/// `mu` is the cosine of the scattering angle in `[-1, 1]` (not the angle in degrees or radians).
/// Use `f64` by default; `f32` is accepted but has lower accuracy.
/// Common mistake: passing the radius instead of the size parameter `x`, or a negative imaginary part in `m`.
///
/// # Errors
///
/// [`Error::InvalidInput`] for `"x"` (not finite or outside `[2^-20, 1e4]`), `"m"`
/// (a part not finite or negative, or a modulus outside `(0, 1000]`), `"mu"` (not finite
/// or outside `[-1, 1]`), then `"work"` (too short), in that order.
/// [`Error::NoValue`] if either computed amplitude is not finite.
///
/// # Precision
///
/// For `f32` every operation runs in `f32`: constants are rounded once to `f32`, sums run in ascending
/// term order, and each transcendental call is the `f32` function of `libm`. Nothing is promoted to `f64`.
/// For `f64` the same steps run in `f64`. Results are bit-identical on every platform.
///
/// # Examples
///
/// A small nonabsorbing sphere has a parallel amplitude with modulus below `1e-8`.
///
/// ```
/// use ricemath_mie::{Complex, coefficients::work_len};
/// let x = 1e-3_f64;
/// let mut work = vec![Complex::default(); work_len(x).unwrap()];
/// let s2 = ricemath_mie::amplitude::amplitude_s2(
///     x, Complex::new(1.5, 0.0), 0.5, &mut work,
/// ).unwrap();
/// assert!(s2.abs() < 1e-8);
/// ```
///
/// # See also
///
/// - [`amplitude_s1`]: the perpendicular amplitude `S1`.
/// - [`mueller_s12`](crate::mueller::mueller_s12): the difference of the two intensities.
/// - [`linear_polarization`](crate::phase::linear_polarization): the polarization degree.
/// - Reading: [Scattering amplitude](https://en.wikipedia.org/wiki/Scattering_amplitude) on English Wikipedia.
///
/// # References
///
/// - Method: docs/methods/amplitude.md, section `amplitude_s2` (kind: textbook).
/// - Bohren, C. F. (1998), formula; locator: missing; not read.
/// - Wiscombe, W. J. (1980), algorithm; locator: missing; not read.
/// - Gap: the specs name only a work that nobody read; the formula is not traced to a source that was read.
pub fn amplitude_s2<T: Float>(
    x: T,
    m: Complex<T>,
    mu: T,
    work: &mut [Complex<T>],
) -> Result<Complex<T>, Error> {
    amplitudes(x, m, mu, work).map(|(_, s2)| s2)
}

/// Computes both amplitudes in one pass through the angular recurrence.
pub(crate) fn amplitudes<T: Float>(
    x: T,
    m: Complex<T>,
    mu: T,
    work: &mut [Complex<T>],
) -> Result<(Complex<T>, Complex<T>), Error> {
    check_x(x)?;
    check_m(m)?;
    check_mu(mu)?;
    let n_max = fill_work(x, m, work)?;
    let (mut pi_0, mut pi_1) = (T::ZERO, T::ONE);
    let (mut s1, mut s2) = (Complex::real(T::ZERO), Complex::real(T::ZERO));
    for (n, order_index) in (1..=n_max).zip(1_u32..) {
        let order = T::from_f64(f64::from(order_index));
        if n >= 2 {
            (pi_0, pi_1) = (
                pi_1,
                (T::from_f64(f64::from(2 * order_index - 1)) * mu * pi_1 - order * pi_0)
                    / T::from_f64(f64::from(order_index - 1)),
            );
        }
        let tau = order * mu * pi_1 - T::from_f64(f64::from(order_index + 1)) * pi_0;
        let c = T::from_f64(
            f64::from(2 * order_index + 1) / f64::from(order_index * (order_index + 1)),
        );
        let a = *work.get(n - 1).ok_or(Error::InvalidInput {
            name: "work",
            reason: "is shorter than the stated rule (see work_len)",
        })?;
        let b = *work.get(n_max + n - 1).ok_or(Error::InvalidInput {
            name: "work",
            reason: "is shorter than the stated rule (see work_len)",
        })?;
        s1 = s1 + (a.scale(pi_1) + b.scale(tau)).scale(c);
        s2 = s2 + (a.scale(tau) + b.scale(pi_1)).scale(c);
    }
    Ok((complex_value(s1)?, complex_value(s2)?))
}

#[rustfmt::skip]
#[path = "generated/amplitude.rs"]
mod forms;
pub use forms::*;

/// [`forward_amplitude`] with independent measured inputs and first-order standard deviations.
///
/// # Usage
///
/// Measure `x`, both parts of `m`, and keep the caller work buffer exact.
/// The work slice is scratch space, not a list of measured inputs.
/// Returns real and imaginary parts in that order; no output covariance is returned.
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
/// use ricemath_mie::{Complex, amplitude::forward_amplitude_u, uncertain::Measured};
/// let mut work = [Complex::real(0.0); 128];
/// let result = forward_amplitude_u(Measured::new(2.0, 0.001)?, Measured::new(1.5, 0.001)?, Measured::new(0.01, 0.0001)?, &mut work)?;
/// assert!(result[0].std_dev >= 0.0);
/// # Ok::<(), ricemath_mie::uncertain::UncertainError>(())
/// ```
///
/// # See also
///
/// - [`forward_amplitude`]: the plain function.
///
/// # References
///
/// - Same method as `forward_amplitude`; see its sources.
/// - Gap: Same method as `forward_amplitude`; its formula is not traced to a source that was read..
pub fn forward_amplitude_u(
    x: crate::uncertain::Measured<f64>,
    m_re: crate::uncertain::Measured<f64>,
    m_im: crate::uncertain::Measured<f64>,
    work: &mut [Complex<f64>],
) -> Result<[crate::uncertain::Uncertain<f64>; 2], crate::uncertain::UncertainError> {
    let value = forward_amplitude(x.value(), Complex::new(m_re.value(), m_im.value()), work)?;
    let work = core::cell::RefCell::new(work);
    let (sd, warning) = crate::numeric_slope::std_devs(
        |&[a, b, c]| {
            forward_amplitude(a, Complex::new(b, c), &mut work.borrow_mut())
                .ok()
                .map(|v| [v.re, v.im])
        },
        &["x", "m_re", "m_im"],
        &[x.value(), m_re.value(), m_im.value()],
        &[x.std_dev(), m_re.std_dev(), m_im.std_dev()],
    )?;
    Ok([
        crate::uncertain::Uncertain {
            value: value.re,
            std_dev: sd[0],
            warning,
        },
        crate::uncertain::Uncertain {
            value: value.im,
            std_dev: sd[1],
            warning,
        },
    ])
}

/// [`back_amplitude`] with independent measured inputs and first-order standard deviations.
///
/// # Usage
///
/// Measure `x`, both parts of `m`, and keep the caller work buffer exact.
/// The work slice is scratch space, not a list of measured inputs.
/// Returns real and imaginary parts in that order; no output covariance is returned.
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
/// use ricemath_mie::{Complex, amplitude::back_amplitude_u, uncertain::Measured};
/// let mut work = [Complex::real(0.0); 128];
/// let result = back_amplitude_u(Measured::new(2.0, 0.001)?, Measured::new(1.5, 0.001)?, Measured::new(0.01, 0.0001)?, &mut work)?;
/// assert!(result[0].std_dev >= 0.0);
/// # Ok::<(), ricemath_mie::uncertain::UncertainError>(())
/// ```
///
/// # See also
///
/// - [`back_amplitude`]: the plain function.
///
/// # References
///
/// - Same method as `back_amplitude`; see its sources.
/// - Gap: Same method as `back_amplitude`; its formula is not traced to a source that was read..
pub fn back_amplitude_u(
    x: crate::uncertain::Measured<f64>,
    m_re: crate::uncertain::Measured<f64>,
    m_im: crate::uncertain::Measured<f64>,
    work: &mut [Complex<f64>],
) -> Result<[crate::uncertain::Uncertain<f64>; 2], crate::uncertain::UncertainError> {
    let value = back_amplitude(x.value(), Complex::new(m_re.value(), m_im.value()), work)?;
    let work = core::cell::RefCell::new(work);
    let (sd, warning) = crate::numeric_slope::std_devs(
        |&[a, b, c]| {
            back_amplitude(a, Complex::new(b, c), &mut work.borrow_mut())
                .ok()
                .map(|v| [v.re, v.im])
        },
        &["x", "m_re", "m_im"],
        &[x.value(), m_re.value(), m_im.value()],
        &[x.std_dev(), m_re.std_dev(), m_im.std_dev()],
    )?;
    Ok([
        crate::uncertain::Uncertain {
            value: value.re,
            std_dev: sd[0],
            warning,
        },
        crate::uncertain::Uncertain {
            value: value.im,
            std_dev: sd[1],
            warning,
        },
    ])
}

/// [`q_ext_optical_theorem`] with independent measured inputs and first-order standard deviations.
///
/// # Usage
///
/// Measure `x`, both parts of `m`, and keep the caller work buffer exact.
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
/// use ricemath_mie::{Complex, amplitude::q_ext_optical_theorem_u, uncertain::Measured};
/// let mut work = [Complex::real(0.0); 128];
/// let result = q_ext_optical_theorem_u(Measured::new(2.0, 0.001)?, Measured::new(1.5, 0.001)?, Measured::new(0.01, 0.0001)?, &mut work)?;
/// assert!(result.std_dev >= 0.0);
/// # Ok::<(), ricemath_mie::uncertain::UncertainError>(())
/// ```
///
/// # See also
///
/// - [`q_ext_optical_theorem`]: the plain function.
///
/// # References
///
/// - Same method as `q_ext_optical_theorem`; see its sources.
/// - Gap: Same method as `q_ext_optical_theorem`; its formula is not traced to a source that was read..
pub fn q_ext_optical_theorem_u(
    x: crate::uncertain::Measured<f64>,
    m_re: crate::uncertain::Measured<f64>,
    m_im: crate::uncertain::Measured<f64>,
    work: &mut [Complex<f64>],
) -> Result<crate::uncertain::Uncertain<f64>, crate::uncertain::UncertainError> {
    let value = q_ext_optical_theorem(x.value(), Complex::new(m_re.value(), m_im.value()), work)?;
    let work = core::cell::RefCell::new(work);
    let (sd, warning) = crate::numeric_slope::std_devs(
        |&[a, b, c]| {
            q_ext_optical_theorem(a, Complex::new(b, c), &mut work.borrow_mut())
                .ok()
                .map(|v| [v])
        },
        &["x", "m_re", "m_im"],
        &[x.value(), m_re.value(), m_im.value()],
        &[x.std_dev(), m_re.std_dev(), m_im.std_dev()],
    )?;
    Ok(crate::uncertain::Uncertain {
        value,
        std_dev: sd[0],
        warning,
    })
}

/// [`amplitude_s1`] with independent measured inputs and first-order standard deviations.
///
/// # Usage
///
/// Measure `x`, both parts of `m`, and `mu`.
/// The work slice is scratch space, not a list of measured inputs.
/// Returns real and imaginary parts in that order; no output covariance is returned.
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
/// use ricemath_mie::{Complex, amplitude::amplitude_s1_u, uncertain::Measured};
/// let mut work = [Complex::real(0.0); 128];
/// let result = amplitude_s1_u(Measured::new(2.0, 0.001)?, Measured::new(1.5, 0.001)?, Measured::new(0.01, 0.0001)?, Measured::new(0.5, 0.001)?, &mut work)?;
/// assert!(result[0].std_dev >= 0.0);
/// # Ok::<(), ricemath_mie::uncertain::UncertainError>(())
/// ```
///
/// # See also
///
/// - [`amplitude_s1`]: the plain function.
///
/// # References
///
/// - Same method as `amplitude_s1`; see its sources.
/// - Gap: Same method as `amplitude_s1`; its formula is not traced to a source that was read..
pub fn amplitude_s1_u(
    x: crate::uncertain::Measured<f64>,
    m_re: crate::uncertain::Measured<f64>,
    m_im: crate::uncertain::Measured<f64>,
    mu: crate::uncertain::Measured<f64>,
    work: &mut [Complex<f64>],
) -> Result<[crate::uncertain::Uncertain<f64>; 2], crate::uncertain::UncertainError> {
    let value = amplitude_s1(
        x.value(),
        Complex::new(m_re.value(), m_im.value()),
        mu.value(),
        work,
    )?;
    let work = core::cell::RefCell::new(work);
    let (sd, warning) = crate::numeric_slope::std_devs(
        |&[a, b, c, d]| {
            amplitude_s1(a, Complex::new(b, c), d, &mut work.borrow_mut())
                .ok()
                .map(|v| [v.re, v.im])
        },
        &["x", "m_re", "m_im", "mu"],
        &[x.value(), m_re.value(), m_im.value(), mu.value()],
        &[x.std_dev(), m_re.std_dev(), m_im.std_dev(), mu.std_dev()],
    )?;
    Ok([
        crate::uncertain::Uncertain {
            value: value.re,
            std_dev: sd[0],
            warning,
        },
        crate::uncertain::Uncertain {
            value: value.im,
            std_dev: sd[1],
            warning,
        },
    ])
}

/// [`amplitude_s2`] with independent measured inputs and first-order standard deviations.
///
/// # Usage
///
/// Measure `x`, both parts of `m`, and `mu`.
/// The work slice is scratch space, not a list of measured inputs.
/// Returns real and imaginary parts in that order; no output covariance is returned.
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
/// use ricemath_mie::{Complex, amplitude::amplitude_s2_u, uncertain::Measured};
/// let mut work = [Complex::real(0.0); 128];
/// let result = amplitude_s2_u(Measured::new(2.0, 0.001)?, Measured::new(1.5, 0.001)?, Measured::new(0.01, 0.0001)?, Measured::new(0.5, 0.001)?, &mut work)?;
/// assert!(result[0].std_dev >= 0.0);
/// # Ok::<(), ricemath_mie::uncertain::UncertainError>(())
/// ```
///
/// # See also
///
/// - [`amplitude_s2`]: the plain function.
///
/// # References
///
/// - Same method as `amplitude_s2`; see its sources.
/// - Gap: Same method as `amplitude_s2`; its formula is not traced to a source that was read..
pub fn amplitude_s2_u(
    x: crate::uncertain::Measured<f64>,
    m_re: crate::uncertain::Measured<f64>,
    m_im: crate::uncertain::Measured<f64>,
    mu: crate::uncertain::Measured<f64>,
    work: &mut [Complex<f64>],
) -> Result<[crate::uncertain::Uncertain<f64>; 2], crate::uncertain::UncertainError> {
    let value = amplitude_s2(
        x.value(),
        Complex::new(m_re.value(), m_im.value()),
        mu.value(),
        work,
    )?;
    let work = core::cell::RefCell::new(work);
    let (sd, warning) = crate::numeric_slope::std_devs(
        |&[a, b, c, d]| {
            amplitude_s2(a, Complex::new(b, c), d, &mut work.borrow_mut())
                .ok()
                .map(|v| [v.re, v.im])
        },
        &["x", "m_re", "m_im", "mu"],
        &[x.value(), m_re.value(), m_im.value(), mu.value()],
        &[x.std_dev(), m_re.std_dev(), m_im.std_dev(), mu.std_dev()],
    )?;
    Ok([
        crate::uncertain::Uncertain {
            value: value.re,
            std_dev: sd[0],
            warning,
        },
        crate::uncertain::Uncertain {
            value: value.im,
            std_dev: sd[1],
            warning,
        },
    ])
}
