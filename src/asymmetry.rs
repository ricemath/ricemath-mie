//! The asymmetry parameter `g = <cos theta>` and the radiation pressure efficiency.
//!
//! Status: implemented. Row `ASYMMETRY-AND-RADIATION-PRESSURE` writes this module and its test
//! file `tests/asymmetry.rs`, and sets `status: implemented` in `spec/asymmetry.yaml`.
//!
//! Public functions (the spec file holds the formula, the
//! input rules, the citations and the routes):
//!
//! ```text
//! pub fn asymmetry<T: Float>(x: T, m: Complex<T>, work: &mut [Complex<T>]) -> Result<T, Error>
//! pub fn q_pr<T: Float>(x: T, m: Complex<T>, work: &mut [Complex<T>]) -> Result<T, Error>
//! ```
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`, the functions of the same
//! names (`a1 = x`, `a2 = m_re`, `a3 = m_im`).
//!
//! Inputs and errors: `let n = crate::coefficients::fill_work(x, m, work)?;` (checks `x`, `m`,
//! `work` in this order; `a_n` is `work[n - 1]`, `b_n` is `work[n_max + n - 1]`). Each result
//! goes through `crate::error::value`.
//!
//! Method (design point C7 of `PLAN.md`; `tools/oracle/mirror.py`, function `sums`, measured
//! the tolerance factors for exactly these operations, in one loop over `n = 1..=n_max`):
//!
//! ```text
//! c = T::from_f64((2 * n + 1) as f64)
//! s_ext = s_ext + c * (a_n.re + b_n.re)
//! s_sca = s_sca + c * (a_n.norm_sqr() + b_n.norm_sqr())
//! if n < n_max:
//!     w = T::from_f64((n * (n + 2)) as f64 / (n + 1) as f64)
//!     g = g + w * (a_n.re * a_(n+1).re + a_n.im * a_(n+1).im + b_n.re * b_(n+1).re + b_n.im * b_(n+1).im)
//! w = T::from_f64((2 * n + 1) as f64 / (n * (n + 1)) as f64)
//! g = g + w * (a_n.re * b_n.re + a_n.im * b_n.im)
//!
//! asymmetry = T::TWO * g / s_sca
//! q_pr      = T::TWO * (s_ext - T::TWO * g) / (x * x)
//! ```
//!
//! This is `g = (4 / (x^2 q_sca)) * S`, where `S` is that sum, and `q_pr = q_ext - g q_sca`.

use crate::complex::Complex;
use crate::error::{Error, value};
use crate::float::Float;

/// The asymmetry parameter `g = <cos theta>` of a homogeneous sphere.
/// It computes the mean cosine of the scattering angle. Use it to see whether light goes mostly forward or backward.
///
/// `g = 2 G / s_sca`, where `G` is the sum of adjacent-order and same-order
/// coefficient products in the module formula, and
/// `s_sca = sum (2n + 1) (|a_n|^2 + |b_n|^2)`.
/// `x` is the size parameter, `m` the relative refractive index, and `work` must
/// contain at least [`work_len(x)`](crate::coefficients::work_len) elements.
///
/// # Usage
///
/// Use for the mean cosine `g` of the scattering angle; use [`q_pr`] for the radiation pressure efficiency.
/// `x` is the size parameter `2 pi r / wavelength`, in `[2^-20, 1e4]`; `m` is the relative index, both parts finite and at least 0, `0 < |m| <= 1000`; `work` needs `work_len(x)` elements.
/// Use `f64` by default; `f32` is accepted but has lower accuracy.
/// Common mistake: passing the radius instead of the size parameter `x`, or a negative imaginary part in `m`.
/// Edge input: zero scattering gives [`Error::NoValue`].
///
/// # Errors
///
/// [`Error::InvalidInput`] for `x` (not finite or outside `[2^-20, 1e4]`),
/// `m` (either part not finite or below zero, or modulus outside `(0, 1000]`),
/// or `work` (too short), checked in this order. [`Error::NoValue`] when the
/// result is not finite, including a zero scattering sum.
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
/// use ricemath_mie::{Complex, coefficients::work_len};
/// let x = 1e-3_f64;
/// let mut work = vec![Complex::default(); work_len(x).unwrap()];
/// let g = ricemath_mie::asymmetry::asymmetry(x, Complex::real(1.5), &mut work).unwrap();
/// // The dipole limit has a vanishing asymmetry parameter.
/// assert!(g.abs() < 1e-5);
/// ```
///
/// # See also
///
/// - [`q_pr`]: the radiation pressure efficiency, which uses `g`.
/// - [`q_sca`](crate::efficiency::q_sca): the scattering efficiency that `g` weights.
/// - Reading: [Mie scattering](https://en.wikipedia.org/wiki/Mie_scattering) on English Wikipedia.
///
/// # References
///
/// - Method: docs/methods/asymmetry.md, section asymmetry (kind: textbook).
/// - Bohren, C. F. (1998), formula; locator: missing; not read.
/// - Wiscombe, W. J. (1980), algorithm; locator: missing; not read.
/// - Gap: the specs name only a work that nobody read; the formula is not traced to a source that was read.
pub fn asymmetry<T: Float>(x: T, m: Complex<T>, work: &mut [Complex<T>]) -> Result<T, Error> {
    let (_, s_sca, g) = sums(x, m, work)?;
    value(T::TWO * g / s_sca)
}

/// The radiation pressure efficiency `q_pr = q_ext - g q_sca` of a sphere.
/// It computes the radiation pressure efficiency. Use it to find the push of light on a particle.
///
/// Computes `2 (s_ext - 2 G) / x^2` using the module formula for `G` and
/// `s_ext = sum (2n + 1) Re(a_n + b_n)`. `x` is the size parameter and `m`
/// the relative refractive index. The caller provides at least
/// [`work_len(x)`](crate::coefficients::work_len) complex elements in `work`.
///
/// # Usage
///
/// Use for the radiation pressure efficiency `q_ext - g q_sca`; use [`asymmetry`] for `g` alone.
/// `x` is the size parameter `2 pi r / wavelength`, in `[2^-20, 1e4]`; `m` is the relative index, both parts finite and at least 0, `0 < |m| <= 1000`; `work` needs `work_len(x)` elements.
/// Use `f64` by default; `f32` is accepted but has lower accuracy.
/// Common mistake: passing the radius instead of the size parameter `x`, or a negative imaginary part in `m`.
///
/// # Errors
///
/// [`Error::InvalidInput`] for `x` (not finite or outside `[2^-20, 1e4]`),
/// `m` (either part not finite or below zero, or modulus outside `(0, 1000]`),
/// or `work` (too short), checked in this order. [`Error::NoValue`] when the
/// result is not finite.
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
/// use ricemath_mie::{Complex, coefficients::work_len};
/// let x = 1e-3_f64;
/// let mut work = vec![Complex::default(); work_len(x).unwrap()];
/// let q = ricemath_mie::asymmetry::q_pr(x, Complex::real(1.5), &mut work).unwrap();
/// // Radiation pressure tends to zero for a small transparent sphere.
/// assert!(q > 0.0 && q < 1e-10);
/// ```
///
/// # See also
///
/// - [`asymmetry`]: the asymmetry parameter `g`.
/// - [`q_ext`](crate::efficiency::q_ext): the extinction efficiency.
/// - [`q_sca`](crate::efficiency::q_sca): the scattering efficiency.
/// - Reading: [Radiation pressure](https://en.wikipedia.org/wiki/Radiation_pressure) on English Wikipedia.
///
/// # References
///
/// - Method: docs/methods/asymmetry.md, section `q_pr` (kind: textbook).
/// - Bohren, C. F. (1998), formula; locator: missing; not read.
/// - Wiscombe, W. J. (1980), algorithm; locator: missing; not read.
/// - Gap: the specs name only a work that nobody read; the formula is not traced to a source that was read.
pub fn q_pr<T: Float>(x: T, m: Complex<T>, work: &mut [Complex<T>]) -> Result<T, Error> {
    let (s_ext, _, g) = sums(x, m, work)?;
    value(T::TWO * (s_ext - T::TWO * g) / (x * x))
}

/// Extinction, scattering and angular sums, in the order of the module method.
fn sums<T: Float>(x: T, m: Complex<T>, work: &mut [Complex<T>]) -> Result<(T, T, T), Error> {
    let n_max = crate::coefficients::fill_work(x, m, work)?;
    let (mut s_ext, mut s_sca, mut g) = (T::ZERO, T::ZERO, T::ZERO);
    for (n, order_index) in (1..=n_max).zip(1_u32..) {
        let a = *work.get(n - 1).ok_or(Error::InvalidInput {
            name: "work",
            reason: "is shorter than the stated rule (see work_len)",
        })?;
        let b = *work.get(n_max + n - 1).ok_or(Error::InvalidInput {
            name: "work",
            reason: "is shorter than the stated rule (see work_len)",
        })?;
        let c = T::from_f64(f64::from(2 * order_index + 1));
        s_ext = s_ext + c * (a.re + b.re);
        s_sca = s_sca + c * (a.norm_sqr() + b.norm_sqr());
        if n < n_max {
            let next_a = *work.get(n).ok_or(Error::InvalidInput {
                name: "work",
                reason: "is shorter than the stated rule (see work_len)",
            })?;
            let next_b = *work.get(n_max + n).ok_or(Error::InvalidInput {
                name: "work",
                reason: "is shorter than the stated rule (see work_len)",
            })?;
            let w = T::from_f64(
                f64::from(order_index * (order_index + 2)) / f64::from(order_index + 1),
            );
            g = g + w * (a.re * next_a.re + a.im * next_a.im + b.re * next_b.re + b.im * next_b.im);
        }
        let w = T::from_f64(
            f64::from(2 * order_index + 1) / f64::from(order_index * (order_index + 1)),
        );
        g = g + w * (a.re * b.re + a.im * b.im);
    }
    Ok((s_ext, s_sca, g))
}

#[rustfmt::skip]
#[path = "generated/asymmetry.rs"]
mod forms;
pub use forms::*;

/// [`asymmetry`] with independent measured inputs and first-order standard deviations.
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
/// use ricemath_mie::{Complex, asymmetry::asymmetry_u, uncertain::Measured};
/// let mut work = [Complex::real(0.0); 128];
/// let result = asymmetry_u(Measured::new(2.0, 0.001)?, Measured::new(1.5, 0.001)?, Measured::new(0.01, 0.0001)?, &mut work)?;
/// assert!(result.std_dev >= 0.0);
/// # Ok::<(), ricemath_mie::uncertain::UncertainError>(())
/// ```
///
/// # See also
///
/// - [`asymmetry`]: the plain function.
///
/// # References
///
/// - Same method as asymmetry; see its sources.
/// - Gap: Same method as asymmetry; its formula is not traced to a source that was read..
pub fn asymmetry_u(
    x: crate::uncertain::Measured<f64>,
    m_re: crate::uncertain::Measured<f64>,
    m_im: crate::uncertain::Measured<f64>,
    work: &mut [Complex<f64>],
) -> Result<crate::uncertain::Uncertain<f64>, crate::uncertain::UncertainError> {
    let value = asymmetry(x.value(), Complex::new(m_re.value(), m_im.value()), work)?;
    let work = core::cell::RefCell::new(work);
    let (sd, warning) = crate::numeric_slope::std_devs(
        |&[a, b, c]| {
            asymmetry(a, Complex::new(b, c), &mut work.borrow_mut())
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

/// [`q_pr`] with independent measured inputs and first-order standard deviations.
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
/// use ricemath_mie::{Complex, asymmetry::q_pr_u, uncertain::Measured};
/// let mut work = [Complex::real(0.0); 128];
/// let result = q_pr_u(Measured::new(2.0, 0.001)?, Measured::new(1.5, 0.001)?, Measured::new(0.01, 0.0001)?, &mut work)?;
/// assert!(result.std_dev >= 0.0);
/// # Ok::<(), ricemath_mie::uncertain::UncertainError>(())
/// ```
///
/// # See also
///
/// - [`q_pr`]: the plain function.
///
/// # References
///
/// - Same method as `q_pr`; see its sources.
/// - Gap: Same method as `q_pr`; its formula is not traced to a source that was read..
pub fn q_pr_u(
    x: crate::uncertain::Measured<f64>,
    m_re: crate::uncertain::Measured<f64>,
    m_im: crate::uncertain::Measured<f64>,
    work: &mut [Complex<f64>],
) -> Result<crate::uncertain::Uncertain<f64>, crate::uncertain::UncertainError> {
    let value = q_pr(x.value(), Complex::new(m_re.value(), m_im.value()), work)?;
    let work = core::cell::RefCell::new(work);
    let (sd, warning) = crate::numeric_slope::std_devs(
        |&[a, b, c]| {
            q_pr(a, Complex::new(b, c), &mut work.borrow_mut())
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
