//! The backscattering efficiency of a sphere.
//!
//! Status: implemented. Row `BACKSCATTERING-EFFICIENCY` writes this module and its test file
//! `tests/backscatter.rs`, and sets `status: implemented` in `spec/backscatter.yaml`.
//!
//! Function to write (keep the signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub fn q_back<T: Float>(x: T, m: Complex<T>, work: &mut [Complex<T>]) -> Result<T, Error>
//! ```
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`, function `q_back`
//! (`a1 = x`, `a2 = m_re`, `a3 = m_im`).
//!
//! Inputs and errors: `let n = crate::coefficients::fill_work(x, m, work)?;` (checks `x`, `m`,
//! `work` in this order; `a_n` is `work[n - 1]`, `b_n` is `work[n_max + n - 1]`). The result
//! goes through `crate::error::value`.
//!
//! Definition (design point C7 of `PLAN.md`): the backscattering cross section over the
//! geometric cross section, `q_back = |sum (2n + 1) (-1)^n (a_n - b_n)|^2 / x^2`, that is
//! `4 pi` times the differential scattering cross section at 180 degrees over `pi r^2`.
//!
//! Method (`tools/oracle/mirror.py`, function `sums`, measured the tolerance factors for
//! exactly these operations):
//!
//! ```text
//! back = Complex::real(T::ZERO); for n in 1..=n_max:
//!     c = T::from_f64((2 * n + 1) as f64); sign = -1 for odd n, +1 for even n (as T)
//!     back = back + (a_n - b_n).scale(c * sign)
//! q_back = back.norm_sqr() / (x * x)
//! ```

use crate::complex::Complex;
use crate::error::Error;
use crate::float::Float;

/// The backscattering efficiency of a homogeneous sphere:
/// `q_back = |sum (2n + 1) (-1)^n (a_n - b_n)|^2 / x^2`.
/// It computes the backscattering efficiency. Use it for radar and lidar returns.
///
/// This is `4 pi` times the differential scattering cross section at 180 degrees,
/// divided by the geometric cross section. `x` is the size parameter and `m` the
/// refractive index relative to the medium. The caller supplies at least
/// [`crate::coefficients::work_len`]`(x)` complex elements; their contents are overwritten.
///
/// # Usage
///
/// Use for the radar backscatter efficiency `|sum (2n+1)(-1)^n (a_n - b_n)|^2 / x^2`; use [`q_sca`](crate::efficiency::q_sca) for the total scattering.
/// `x` is the size parameter `2 pi r / wavelength`, in `[2^-20, 1e4]`; `m` is the relative index, both parts finite and at least 0, `0 < |m| <= 1000`; `work` needs `work_len(x)` elements.
/// Use `f64` by default; `f32` is accepted but has lower accuracy.
/// Common mistake: passing the radius instead of the size parameter `x`, or a negative imaginary part in `m`.
///
/// # Errors
///
/// [`Error::InvalidInput`] for `"x"` (not finite or outside `[2^-20, 1e4]`),
/// `"m"` (a part not finite or below zero, or a modulus outside `(0, 1000]`),
/// or `"work"` (shorter than `work_len(x)`), checked in this order.
/// [`Error::NoValue`] when the result is not finite.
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
/// let x = 1e-3_f64;
/// let mut work = vec![Complex::default(); ricemath_mie::coefficients::work_len(x).unwrap()];
/// let q = ricemath_mie::backscatter::q_back(x, Complex::real(1.5), &mut work).unwrap();
/// // A small dielectric sphere has a positive efficiency below 1e-12.
/// assert!(q > 0.0 && q < 1e-12);
/// ```
///
/// # See also
///
/// - [`q_sca`](crate::efficiency::q_sca): scattering into all directions.
/// - [`amplitude_s1`](crate::amplitude::amplitude_s1): the amplitude at `mu = -1` for one angle.
/// - [`phase_function`](crate::phase::phase_function): the normalized angular intensity.
/// - Reading: [Lidar](https://en.wikipedia.org/wiki/Lidar) on English Wikipedia.
///
/// # References
///
/// - Method: docs/methods/backscatter.md, section `q_back` (kind: textbook).
/// - Bohren, C. F. (1998), formula; locator: missing; not read.
/// - Wiscombe, W. J. (1980), algorithm; locator: missing; not read.
/// - Gap: the specs name only a work that nobody read; the formula is not traced to a source that was read.
pub fn q_back<T: Float>(x: T, m: Complex<T>, work: &mut [Complex<T>]) -> Result<T, Error> {
    let n_max = crate::coefficients::fill_work(x, m, work)?;
    let mut back = Complex::real(T::ZERO);
    for (n, order_index) in (1..=n_max).zip(1_u32..) {
        let c = T::from_f64(f64::from(2 * order_index + 1));
        let sign = if n % 2 == 0 { T::ONE } else { -T::ONE };
        back = back
            + ((*work.get(n - 1).ok_or(Error::InvalidInput {
                name: "work",
                reason: "is shorter than the stated rule (see work_len)",
            })?) - (*work.get(n_max + n - 1).ok_or(Error::InvalidInput {
                name: "work",
                reason: "is shorter than the stated rule (see work_len)",
            })?))
            .scale(c * sign);
    }
    crate::error::value(back.norm_sqr() / (x * x))
}

/// The lidar ratio `S = C_ext / (dC_sca/dOmega at 180 degrees)`, in steradians.
/// It computes the ratio of extinction to backscatter. Use it to turn lidar returns into extinction.
///
/// It evaluates the extinction and backscatter series in one pass. `x` and `m` follow
/// [`q_back`] input rules, and `work` must contain at least `work_len(x)` elements.
/// A zero backscatter gives [`Error::NoValue`]. For a small non-absorbing sphere,
/// the limit is `8 pi / 3`.
///
/// # Usage
///
/// Use when retrieval code needs extinction divided by differential backscatter per steradian.
/// Provide the workspace from [`crate::coefficients::work_len`].
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for invalid `x`, `m`, or `work`, in that order.
/// Returns [`Error::NoValue`] when backscatter is zero or the result is not finite.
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
/// use ricemath_mie::{Complex, backscatter::lidar_ratio, coefficients::work_len};
/// let x = 1e-3_f64;
/// let mut work = vec![Complex::default(); work_len(x).unwrap()];
/// let ratio = lidar_ratio(x, Complex::real(1.33), &mut work).unwrap();
/// assert!((ratio - 8.0 * core::f64::consts::PI / 3.0).abs() < 1e-5);
/// ```
///
/// # See also
///
/// [`q_back`], [`crate::efficiency::q_ext`].
/// - Reading: [Lidar](https://en.wikipedia.org/wiki/Lidar) on English Wikipedia.
///
/// # References
///
/// - Method: docs/methods/backscatter.md, section `lidar_ratio` (kind: derived).
pub fn lidar_ratio<T: Float>(x: T, m: Complex<T>, work: &mut [Complex<T>]) -> Result<T, Error> {
    let n_max = crate::coefficients::fill_work(x, m, work)?;
    let (mut s_ext, mut back) = (T::ZERO, Complex::real(T::ZERO));
    for (n, order_index) in (1..=n_max).zip(1_u32..) {
        let c = T::from_f64(f64::from(2 * order_index + 1));
        let a = *work.get(n - 1).ok_or(Error::InvalidInput {
            name: "work",
            reason: "is shorter than the stated rule (see work_len)",
        })?;
        let b = *work.get(n_max + n - 1).ok_or(Error::InvalidInput {
            name: "work",
            reason: "is shorter than the stated rule (see work_len)",
        })?;
        s_ext = s_ext + c * (a.re + b.re);
        let sign = if n % 2 == 0 { T::ONE } else { -T::ONE };
        back = back + (a - b).scale(c * sign);
    }
    crate::error::value(T::from_f64(8.0) * T::PI * s_ext / back.norm_sqr())
}

#[rustfmt::skip]
#[path = "generated/backscatter.rs"]
mod forms;
pub use forms::*;

/// [`q_back`] with independent measured inputs and first-order standard deviations.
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
/// use ricemath_mie::{Complex, backscatter::q_back_u, uncertain::Measured};
/// let mut work = [Complex::real(0.0); 128];
/// let result = q_back_u(Measured::new(2.0, 0.001)?, Measured::new(1.5, 0.001)?, Measured::new(0.01, 0.0001)?, &mut work)?;
/// assert!(result.std_dev >= 0.0);
/// # Ok::<(), ricemath_mie::uncertain::UncertainError>(())
/// ```
///
/// # See also
///
/// - [`q_back`]: the plain function.
///
/// # References
///
/// - Same method as `q_back`; see its sources.
/// - Gap: Same method as `q_back`; its formula is not traced to a source that was read..
pub fn q_back_u(
    x: crate::uncertain::Measured<f64>,
    m_re: crate::uncertain::Measured<f64>,
    m_im: crate::uncertain::Measured<f64>,
    work: &mut [Complex<f64>],
) -> Result<crate::uncertain::Uncertain<f64>, crate::uncertain::UncertainError> {
    let value = q_back(x.value(), Complex::new(m_re.value(), m_im.value()), work)?;
    let work = core::cell::RefCell::new(work);
    let (sd, warning) = crate::numeric_slope::std_devs(
        |&[a, b, c]| {
            q_back(a, Complex::new(b, c), &mut work.borrow_mut())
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

/// [`lidar_ratio`] with independent measured inputs and first-order standard deviations.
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
/// use ricemath_mie::{Complex, backscatter::lidar_ratio_u, uncertain::Measured};
/// let mut work = [Complex::real(0.0); 128];
/// let result = lidar_ratio_u(Measured::new(2.0, 0.001)?, Measured::new(1.5, 0.001)?, Measured::new(0.01, 0.0001)?, &mut work)?;
/// assert!(result.std_dev >= 0.0);
/// # Ok::<(), ricemath_mie::uncertain::UncertainError>(())
/// ```
///
/// # See also
///
/// - [`lidar_ratio`]: the plain function.
///
/// # References
///
/// - Same method as `lidar_ratio`; see its sources.
/// - Gap: Same method as `lidar_ratio`; its formula is not traced to a source that was read..
pub fn lidar_ratio_u(
    x: crate::uncertain::Measured<f64>,
    m_re: crate::uncertain::Measured<f64>,
    m_im: crate::uncertain::Measured<f64>,
    work: &mut [Complex<f64>],
) -> Result<crate::uncertain::Uncertain<f64>, crate::uncertain::UncertainError> {
    let value = lidar_ratio(x.value(), Complex::new(m_re.value(), m_im.value()), work)?;
    let work = core::cell::RefCell::new(work);
    let (sd, warning) = crate::numeric_slope::std_devs(
        |&[a, b, c]| {
            lidar_ratio(a, Complex::new(b, c), &mut work.borrow_mut())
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
