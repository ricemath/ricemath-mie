//! The extinction, scattering and absorption efficiencies of a sphere.
//!
//! Status: implemented. Row `EXTINCTION-SCATTERING-ABSORPTION-EFFICIENCIES` writes this module and
//! its test file `tests/efficiency.rs`, and sets `status: implemented` in
//! `spec/efficiency.yaml`.
//!
//! Function signatures (the spec file holds the formula, the
//! input rules, the citations and the routes):
//!
//! ```text
//! pub fn q_ext<T: Float>(x: T, m: Complex<T>, work: &mut [Complex<T>]) -> Result<T, Error>
//! pub fn q_sca<T: Float>(x: T, m: Complex<T>, work: &mut [Complex<T>]) -> Result<T, Error>
//! pub fn q_abs<T: Float>(x: T, m: Complex<T>, work: &mut [Complex<T>]) -> Result<T, Error>
//! pub(crate) fn sums<T: Float>(a: &[Complex<T>], b: &[Complex<T>]) -> (T, T)
//! ```
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`, the functions of the same
//! names (`a1 = x`, `a2 = m_re`, `a3 = m_im`).
//!
//! Inputs and errors: `let n = crate::coefficients::fill_work(x, m, work)?;` checks `x`, `m`
//! and `work` (at least `work_len(x)` elements) in this order and writes `a_n` to
//! `work[n - 1]` and `b_n` to `work[n_max + n - 1]`. Each result goes through
//! `crate::error::value`.
//!
//! Method (design point C7 of `PLAN.md`; `tools/oracle/mirror.py`, function `sums`, measured
//! the tolerance factors of the fixture rows for exactly these operations):
//!
//! ```text
//! sums(a, b): s_ext = 0, s_sca = 0; for n in 1..=a.len():
//!     c = T::from_f64((2 * n + 1) as f64)
//!     s_ext = s_ext + c * (a[n - 1].re + b[n - 1].re)
//!     s_sca = s_sca + c * (a[n - 1].norm_sqr() + b[n - 1].norm_sqr())
//!     returns (s_ext, s_sca)
//! q_ext = T::TWO * s_ext / (x * x)
//! q_sca = T::TWO * s_sca / (x * x)
//! q_abs = T::TWO * (s_ext - s_sca) / (x * x)
//! ```
//!
//! `sums` is crate-internal: the row of the phase function calls it.

#![expect(
    clippy::cast_precision_loss,
    clippy::indexing_slicing,
    reason = "lint standard v1 baseline: refactory clears it"
)]

use crate::complex::Complex;
use crate::error::{Error, value};
use crate::float::Float;

/// The extinction and scattering sums, in ascending coefficient order.
pub(crate) fn sums<T: Float>(a: &[Complex<T>], b: &[Complex<T>]) -> (T, T) {
    let (mut s_ext, mut s_sca) = (T::ZERO, T::ZERO);
    for n in 1..=a.len() {
        let c = T::from_f64((2 * n + 1) as f64);
        s_ext = s_ext + c * (a[n - 1].re + b[n - 1].re);
        s_sca = s_sca + c * (a[n - 1].norm_sqr() + b[n - 1].norm_sqr());
    }
    (s_ext, s_sca)
}

/// The extinction efficiency `Q_ext = (2/x^2) sum (2n+1) Re(a_n + b_n)`.
///
/// `x` is the size parameter and `m` the relative refractive index. Inputs are checked
/// in order: finite `x` in `[2^-20, 1e4]`; finite, nonnegative parts of `m` with
/// `0 < |m| <= 1000`; then at least `work_len(x)` complex elements in `work`.
///
/// # Usage
///
/// Use for extinction (scattering plus absorption); use [`q_sca`] or [`q_abs`] for one part.
/// `x` is the size parameter `2 pi r / wavelength`, in `[2^-20, 1e4]`; `m` is the relative index, both parts finite and at least 0, `0 < |m| <= 1000`; `work` needs `work_len(x)` elements.
/// Use `f64` by default; `f32` is accepted but has lower accuracy.
/// Common mistake: passing the radius instead of the size parameter `x`, or a negative imaginary part in `m`.
///
/// # Errors
///
/// [`Error::InvalidInput`] names `"x"`, `"m"` or `"work"` when its input rule fails.
/// [`Error::NoValue`] means that the computed result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_mie::{Complex, coefficients::work_len, efficiency::q_ext};
/// let x = 1e4_f64;
/// let mut work = vec![Complex::default(); work_len(x).unwrap()];
/// let q = q_ext(x, Complex::new(1.33, 0.0), &mut work).unwrap();
/// // The extinction paradox: a large sphere approaches efficiency 2.
/// assert!((q - 2.0).abs() < 0.01);
/// ```
///
/// # See also
///
/// - [`q_sca`]: the scattering part.
/// - [`q_abs`]: the absorption part, `q_ext - q_sca`.
/// - [`q_pr`](crate::asymmetry::q_pr): radiation pressure.
pub fn q_ext<T: Float>(x: T, m: Complex<T>, work: &mut [Complex<T>]) -> Result<T, Error> {
    let n = crate::coefficients::fill_work(x, m, work)?;
    let (s_ext, _) = sums(&work[..n], &work[n..2 * n]);
    value(T::TWO * s_ext / (x * x))
}

/// The scattering efficiency `Q_sca = (2/x^2) sum (2n+1) (|a_n|^2 + |b_n|^2)`.
///
/// `x` is the size parameter and `m` the relative refractive index. Inputs are checked
/// in order: finite `x` in `[2^-20, 1e4]`; finite, nonnegative parts of `m` with
/// `0 < |m| <= 1000`; then at least `work_len(x)` complex elements in `work`.
///
/// # Usage
///
/// Use for scattering only; use [`q_ext`] for extinction or [`q_abs`] for absorption.
/// `x` is the size parameter `2 pi r / wavelength`, in `[2^-20, 1e4]`; `m` is the relative index, both parts finite and at least 0, `0 < |m| <= 1000`; `work` needs `work_len(x)` elements.
/// Use `f64` by default; `f32` is accepted but has lower accuracy.
/// Common mistake: passing the radius instead of the size parameter `x`, or a negative imaginary part in `m`.
///
/// # Errors
///
/// [`Error::InvalidInput`] names `"x"`, `"m"` or `"work"` when its input rule fails.
/// [`Error::NoValue`] means that the computed result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_mie::{Complex, coefficients::work_len, efficiency::q_sca};
/// let x = 1e-3_f64;
/// let mut work = vec![Complex::default(); work_len(x).unwrap()];
/// let q = q_sca(x, Complex::new(1.5, 0.0), &mut work).unwrap();
/// // The Rayleigh limit for a small sphere.
/// let k = (1.5_f64.powi(2) - 1.0) / (1.5_f64.powi(2) + 2.0);
/// let limit = (8.0 / 3.0) * x.powi(4) * k * k;
/// assert!((q - limit).abs() < 1e-5 * limit);
/// ```
///
/// # See also
///
/// - [`q_ext`]: the extinction efficiency.
/// - [`q_abs`]: the absorption efficiency.
/// - [`asymmetry`](crate::asymmetry::asymmetry): the mean scattering cosine.
pub fn q_sca<T: Float>(x: T, m: Complex<T>, work: &mut [Complex<T>]) -> Result<T, Error> {
    let n = crate::coefficients::fill_work(x, m, work)?;
    let (_, s_sca) = sums(&work[..n], &work[n..2 * n]);
    value(T::TWO * s_sca / (x * x))
}

/// The absorption efficiency `Q_abs = (2/x^2) (s_ext - s_sca)`, with the sums of
/// [`q_ext`] and [`q_sca`]. Cancellation can give a small negative value for a real index.
///
/// `x` is the size parameter and `m` the relative refractive index. Inputs are checked
/// in order: finite `x` in `[2^-20, 1e4]`; finite, nonnegative parts of `m` with
/// `0 < |m| <= 1000`; then at least `work_len(x)` complex elements in `work`.
///
/// # Usage
///
/// Use for absorption; for a real index it is zero up to rounding and can come out slightly negative.
/// `x` is the size parameter `2 pi r / wavelength`, in `[2^-20, 1e4]`; `m` is the relative index, both parts finite and at least 0, `0 < |m| <= 1000`; `work` needs `work_len(x)` elements.
/// Use `f64` by default; `f32` is accepted but has lower accuracy.
/// Common mistake: passing the radius instead of the size parameter `x`, or a negative imaginary part in `m`.
///
/// # Errors
///
/// [`Error::InvalidInput`] names `"x"`, `"m"` or `"work"` when its input rule fails.
/// [`Error::NoValue`] means that the computed result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_mie::{Complex, coefficients::work_len, efficiency::q_abs};
/// let x = 1.0_f64;
/// let mut work = vec![Complex::default(); work_len(x).unwrap()];
/// let q = q_abs(x, Complex::new(1.5, 0.0), &mut work).unwrap();
/// // A real refractive index gives no absorption, up to rounding.
/// assert!(q.abs() < 1e-12);
/// ```
///
/// # See also
///
/// - [`q_ext`]: the extinction efficiency.
/// - [`q_sca`]: the scattering efficiency.
pub fn q_abs<T: Float>(x: T, m: Complex<T>, work: &mut [Complex<T>]) -> Result<T, Error> {
    let n = crate::coefficients::fill_work(x, m, work)?;
    let (s_ext, s_sca) = sums(&work[..n], &work[n..2 * n]);
    value(T::TWO * (s_ext - s_sca) / (x * x))
}
