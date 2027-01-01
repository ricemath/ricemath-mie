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

use crate::complex::Complex;
use crate::error::{Error, check_m, check_positive, value};
use crate::float::Float;
use crate::uncertain::UncertainError;

/// The extinction and scattering sums, in ascending coefficient order.
pub(crate) fn sums<T: Float>(a: &[Complex<T>], b: &[Complex<T>]) -> (T, T) {
    let (mut s_ext, mut s_sca) = (T::ZERO, T::ZERO);
    for (n, (a, b)) in (1_u32..).zip(a.iter().zip(b)) {
        let c = T::from_f64(f64::from(2 * n + 1));
        s_ext = s_ext + c * (a.re + b.re);
        s_sca = s_sca + c * (a.norm_sqr() + b.norm_sqr());
    }
    (s_ext, s_sca)
}

/// The extinction efficiency `Q_ext = (2/x^2) sum (2n+1) Re(a_n + b_n)`.
/// It computes how much light the sphere removes from a beam. Use it for the total loss, scattering plus absorption.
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
/// # Precision
///
/// For `f32` every operation runs in `f32`: constants are rounded once to `f32`, sums run in ascending
/// term order, and each transcendental call is the `f32` function of `libm`. Nothing is promoted to `f64`.
/// For `f64` the same steps run in `f64`. Results are bit-identical on every platform.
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
/// - Reading: [Extinction (astronomy)](https://en.wikipedia.org/wiki/Extinction_(astronomy)) on English Wikipedia.
///
/// # References
///
/// - Method: docs/methods/efficiency.md, section `q_ext` (kind: textbook).
/// - Bohren, C. F. (1998), formula; locator: missing; not read.
/// - Wiscombe, W. J. (1980), algorithm; locator: missing; not read.
/// - Gap: the specs name only a work that nobody read; the formula is not traced to a source that was read.
pub fn q_ext<T: Float>(x: T, m: Complex<T>, work: &mut [Complex<T>]) -> Result<T, Error> {
    let n = crate::coefficients::fill_work(x, m, work)?;
    let (s_ext, _) = sums(
        work.get(..n).ok_or(Error::InvalidInput {
            name: "work",
            reason: "is shorter than the stated rule (see work_len)",
        })?,
        work.get(n..2 * n).ok_or(Error::InvalidInput {
            name: "work",
            reason: "is shorter than the stated rule (see work_len)",
        })?,
    );
    value(T::TWO * s_ext / (x * x))
}

/// The scattering efficiency `Q_sca = (2/x^2) sum (2n+1) (|a_n|^2 + |b_n|^2)`.
/// It computes how much light the sphere scatters. Use it when absorption does not matter.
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
/// # Precision
///
/// For `f32` every operation runs in `f32`: constants are rounded once to `f32`, sums run in ascending
/// term order, and each transcendental call is the `f32` function of `libm`. Nothing is promoted to `f64`.
/// For `f64` the same steps run in `f64`. Results are bit-identical on every platform.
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
/// - Reading: [Scattering](https://en.wikipedia.org/wiki/Scattering) on English Wikipedia.
///
/// # References
///
/// - Method: docs/methods/efficiency.md, section `q_sca` (kind: textbook).
/// - Bohren, C. F. (1998), formula; locator: missing; not read.
/// - Wiscombe, W. J. (1980), algorithm; locator: missing; not read.
/// - Gap: the specs name only a work that nobody read; the formula is not traced to a source that was read.
pub fn q_sca<T: Float>(x: T, m: Complex<T>, work: &mut [Complex<T>]) -> Result<T, Error> {
    let n = crate::coefficients::fill_work(x, m, work)?;
    let (_, s_sca) = sums(
        work.get(..n).ok_or(Error::InvalidInput {
            name: "work",
            reason: "is shorter than the stated rule (see work_len)",
        })?,
        work.get(n..2 * n).ok_or(Error::InvalidInput {
            name: "work",
            reason: "is shorter than the stated rule (see work_len)",
        })?,
    );
    value(T::TWO * s_sca / (x * x))
}

/// The absorption efficiency `Q_abs = (2/x^2) (s_ext - s_sca)`, with the sums of
/// [`q_ext`] and [`q_sca`]. Cancellation can give a small negative value for a real index.
/// It computes how much light the sphere absorbs. Use it for heating and absorption studies.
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
/// # Precision
///
/// For `f32` every operation runs in `f32`: constants are rounded once to `f32`, sums run in ascending
/// term order, and each transcendental call is the `f32` function of `libm`. Nothing is promoted to `f64`.
/// For `f64` the same steps run in `f64`. Results are bit-identical on every platform.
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
/// - Reading: [Absorption (electromagnetic radiation)](https://en.wikipedia.org/wiki/Absorption_(electromagnetic_radiation)) on English Wikipedia.
///
/// # References
///
/// - Method: docs/methods/efficiency.md, section `q_abs` (kind: definition).
pub fn q_abs<T: Float>(x: T, m: Complex<T>, work: &mut [Complex<T>]) -> Result<T, Error> {
    let n = crate::coefficients::fill_work(x, m, work)?;
    let (s_ext, s_sca) = sums(
        work.get(..n).ok_or(Error::InvalidInput {
            name: "work",
            reason: "is shorter than the stated rule (see work_len)",
        })?,
        work.get(n..2 * n).ok_or(Error::InvalidInput {
            name: "work",
            reason: "is shorter than the stated rule (see work_len)",
        })?,
    );
    value(T::TWO * (s_ext - s_sca) / (x * x))
}

/// The single-scattering albedo, `Q_sca / Q_ext`, bounded to `[0, 1]` for rounding.
/// # Usage
/// Inputs and workspace follow [`q_ext`]. Use either supported float type.
/// # Errors
/// Input errors follow [`q_ext`]; zero extinction gives [`Error::NoValue`].
/// # Precision
/// It computes the share of lost light that is scattered. Use it to tell bright particles from dark ones.
///
/// For `f32` every operation runs in `f32`: constants are rounded once to `f32`, sums run in ascending
/// term order, and each transcendental call is the `f32` function of `libm`. Nothing is promoted to `f64`.
/// For `f64` the same steps run in `f64`. Results are bit-identical on every platform.
///
/// # Examples
/// ```
/// use ricemath_mie::{Complex, coefficients::work_len, efficiency::*};
/// let x = 1.0_f64;
/// let m = Complex::new(1.5, 0.1);
/// let mut work = vec![Complex::default(); work_len(x).unwrap()];
/// let w = single_scattering_albedo(x, m, &mut work).unwrap();
/// assert!((0.0..=1.0).contains(&w));
/// ```
/// A real refractive index gives albedo one, within rounding.
/// # See also
/// [`q_ext`], [`q_sca`].
/// - Reading: [Single-scattering albedo](https://en.wikipedia.org/wiki/Single-scattering_albedo) on English Wikipedia.
///
/// # References
///
/// - Method: docs/methods/efficiency.md, section `single_scattering_albedo` (kind: definition).
pub fn single_scattering_albedo<T: Float>(
    x: T,
    m: Complex<T>,
    work: &mut [Complex<T>],
) -> Result<T, Error> {
    let n = crate::coefficients::fill_work(x, m, work)?;
    if m.re == T::ONE && m.im == T::ZERO {
        return value(T::NAN);
    }
    let (ext, sca) = sums(
        work.get(..n).ok_or(Error::InvalidInput {
            name: "work",
            reason: "is shorter than the stated rule (see work_len)",
        })?,
        work.get(n..2 * n).ok_or(Error::InvalidInput {
            name: "work",
            reason: "is shorter than the stated rule (see work_len)",
        })?,
    );
    value(sca / ext).map(|a| a.max(T::ZERO).min(T::ONE))
}
type Efficiency<T> = fn(T, Complex<T>, &mut [Complex<T>]) -> Result<T, Error>;
fn mean<T: Float>(
    xs: &[T],
    weights: &[T],
    m: Complex<T>,
    work: &mut [Complex<T>],
    q: Efficiency<T>,
) -> Result<T, Error> {
    use crate::error::{check_len, check_m, check_non_negative, check_x};
    check_len("xs", xs.len(), 1)?;
    if xs.len() != weights.len() {
        return Err(Error::InvalidInput {
            name: "weights",
            reason: "must have the same length as xs",
        });
    }
    let mut max_x = T::ZERO;
    for &x in xs {
        check_x(x)?;
        max_x = max_x.max(x);
    }
    let mut max_w = T::ZERO;
    for &w in weights {
        check_non_negative("weights", w)?;
        max_w = max_w.max(w);
    }
    check_m(m)?;
    check_len("work", work.len(), crate::coefficients::work_len(max_x)?)?;
    if max_w == T::ZERO {
        return Err(Error::NoValue {
            reason: "all weights are zero",
        });
    }
    let (mut numerator, mut denominator) = (T::ZERO, T::ZERO);
    for (&x, &w) in xs.iter().zip(weights) {
        if w == T::ZERO {
            continue;
        }
        let q = q(x, m, work)?;
        if xs.len() == 1 {
            return value(q);
        }
        let area = (w / max_w) * x * x;
        numerator = numerator + area * q;
        denominator = denominator + area;
    }
    value(numerator / denominator)
}
/// The area-weighted extinction efficiency, `sum(w x² Q_ext) / sum(w x²)`.
/// # Usage
/// Give nonempty equal-length nodes and finite nonnegative number weights; nodes and
/// index follow [`q_ext`]. Work needs `work_len(max(xs))` elements. No allocation occurs.
/// # Errors
/// Invalid slices name `xs` or `weights`; node, index and work errors follow [`q_ext`].
/// All-zero weights or a nonfinite result give [`Error::NoValue`].
/// # Precision
/// It averages the extinction efficiency over a size distribution. Use it for clouds and aerosols with many sizes.
///
/// For `f32` every operation runs in `f32`: constants are rounded once to `f32`, sums run in ascending
/// term order, and each transcendental call is the `f32` function of `libm`. Nothing is promoted to `f64`.
/// For `f64` the same steps run in `f64`. Results are bit-identical on every platform.
///
/// # Examples
/// ```
/// use ricemath_mie::{Complex, coefficients::work_len, efficiency::*};
/// let x = 1.0_f64;
/// let m = Complex::new(1.5, 0.1);
/// let mut work = vec![Complex::default(); work_len(x).unwrap()];
/// let one = mean_q_ext(&[x], &[1.0], m, &mut work).unwrap();
/// let single = q_ext(x, m, &mut work).unwrap();
/// assert_eq!(one.to_bits(), single.to_bits());
/// ```
/// A single node returns its sphere efficiency.
/// # See also
/// [`mean_q_sca`], [`mean_q_abs`].
/// - Reading: [Particle-size distribution](https://en.wikipedia.org/wiki/Particle-size_distribution) on English Wikipedia.
///
/// # References
///
/// - Method: docs/methods/efficiency.md, section `mean_q_ext` (kind: definition).
pub fn mean_q_ext<T: Float>(
    xs: &[T],
    weights: &[T],
    m: Complex<T>,
    work: &mut [Complex<T>],
) -> Result<T, Error> {
    mean(xs, weights, m, work, q_ext)
}
/// The area-weighted scattering efficiency; inputs and weighting follow [`mean_q_ext`].
/// # Usage
/// Supply number weights and size nodes, using either supported float type.
/// # Errors
/// The input and result errors are those of [`mean_q_ext`].
/// # Precision
/// It averages the scattering efficiency over a size distribution. Use it for clouds and aerosols with many sizes.
///
/// For `f32` every operation runs in `f32`: constants are rounded once to `f32`, sums run in ascending
/// term order, and each transcendental call is the `f32` function of `libm`. Nothing is promoted to `f64`.
/// For `f64` the same steps run in `f64`. Results are bit-identical on every platform.
///
/// # Examples
/// ```
/// use ricemath_mie::{Complex, coefficients::work_len, efficiency::*};
/// let x = 1.0_f64;
/// let m = Complex::new(1.5, 0.1);
/// let mut work = vec![Complex::default(); work_len(x).unwrap()];
/// let one = mean_q_sca(&[x], &[1.0], m, &mut work).unwrap();
/// let single = q_sca(x, m, &mut work).unwrap();
/// assert_eq!(one.to_bits(), single.to_bits());
/// ```
/// A single node returns its sphere efficiency.
/// # See also
/// [`mean_q_ext`], [`mean_q_abs`].
/// - Reading: [Particle-size distribution](https://en.wikipedia.org/wiki/Particle-size_distribution) on English Wikipedia.
///
/// # References
///
/// - Method: docs/methods/efficiency.md, section `mean_q_sca` (kind: definition).
pub fn mean_q_sca<T: Float>(
    xs: &[T],
    weights: &[T],
    m: Complex<T>,
    work: &mut [Complex<T>],
) -> Result<T, Error> {
    mean(xs, weights, m, work, q_sca)
}
/// The area-weighted absorption efficiency; inputs and weighting follow [`mean_q_ext`].
/// # Usage
/// Supply number weights and size nodes. Real indices can give small negative roundoff.
/// # Errors
/// The input and result errors are those of [`mean_q_ext`].
/// # Precision
/// It averages the absorption efficiency over a size distribution. Use it for clouds and aerosols with many sizes.
///
/// For `f32` every operation runs in `f32`: constants are rounded once to `f32`, sums run in ascending
/// term order, and each transcendental call is the `f32` function of `libm`. Nothing is promoted to `f64`.
/// For `f64` the same steps run in `f64`. Results are bit-identical on every platform.
///
/// # Examples
/// ```
/// use ricemath_mie::{Complex, coefficients::work_len, efficiency::*};
/// let x = 1.0_f64;
/// let m = Complex::new(1.5, 0.1);
/// let mut work = vec![Complex::default(); work_len(x).unwrap()];
/// let one = mean_q_abs(&[x], &[1.0], m, &mut work).unwrap();
/// let single = q_abs(x, m, &mut work).unwrap();
/// assert_eq!(one.to_bits(), single.to_bits());
/// ```
/// A single node returns its sphere efficiency.
/// # See also
/// [`mean_q_ext`], [`mean_q_sca`].
/// - Reading: [Particle-size distribution](https://en.wikipedia.org/wiki/Particle-size_distribution) on English Wikipedia.
///
/// # References
///
/// - Method: docs/methods/efficiency.md, section `mean_q_abs` (kind: definition).
pub fn mean_q_abs<T: Float>(
    xs: &[T],
    weights: &[T],
    m: Complex<T>,
    work: &mut [Complex<T>],
) -> Result<T, Error> {
    mean(xs, weights, m, work, q_abs)
}

/// The van de Hulst function `K(w) = 1/2 + e^-w/w + (e^-w - 1)/w^2`, `Re w >= 0`.
fn ada_k<T: Float>(w: Complex<T>) -> Complex<T> {
    if w.norm_sqr() < T::from_f64(0.25) {
        // Series sum_{j>=1} (-1)^(j+1) (j+1) w^j / (j+2)!, to EPSILON.
        let mut term = Complex::new(w.re / T::from_f64(3.0), w.im / T::from_f64(3.0));
        let mut sum = term;
        for j in 1..60_u32 {
            let f = T::from_f64(-f64::from(j + 2) / (f64::from(j + 1) * f64::from(j + 3)));
            term = term * w;
            term = Complex::new(term.re * f, term.im * f);
            sum = sum + term;
            if term.norm_sqr() <= T::EPSILON * T::EPSILON * sum.norm_sqr() {
                break;
            }
        }
        return sum;
    }
    let mag = T::from_f64(libm::exp(-w.re.to_f64()));
    let e = Complex::new(mag * w.im.cos(), -(mag * w.im.sin()));
    let one = Complex::real(T::ONE);
    Complex::real(T::HALF) + e / w + (e - one) / (w * w)
}

/// Extinction efficiency `4 Re K(w)`, `w = 2x(m.im - i(m.re - 1))`, in the anomalous diffraction limit.
/// It estimates the extinction efficiency with a fast closed form. Use it for large, soft particles when speed matters.
///
/// # Usage
///
/// Use for a large soft sphere: `x` much greater than 1 and `|m - 1|` much less than 1.
/// `x` is the size parameter, finite and greater than 0; `m` the relative index, both parts
/// finite and at least 0, `0 < |m| <= 1000`. The approximation is not checked for validity.
/// Do not use it for a hard sphere or a small `x`; use [`q_ext`] there.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"x"`, then `"m"`, when the input rule fails.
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
/// use ricemath_mie::{Complex, efficiency::anomalous_diffraction_q_ext};
/// let q = anomalous_diffraction_q_ext(1e4_f64, Complex::new(1.05, 0.01)).unwrap();
/// // A large absorbing sphere approaches efficiency 2.
/// assert!((q - 2.0).abs() < 1e-3);
/// ```
///
/// # See also
///
/// - [`anomalous_diffraction_q_abs`]: the absorption in the same limit.
/// - [`q_ext`]: the full Mie series.
/// - Reading: [Anomalous diffraction theory](https://en.wikipedia.org/wiki/Anomalous_diffraction_theory) on English Wikipedia.
///
/// # References
///
/// - Method: docs/methods/efficiency.md, section `anomalous_diffraction_q_ext` (kind: textbook).
/// - van de Hulst, H. C. (1957), formula; locator: missing; not read.
/// - Gap: the specs name only a work that nobody read; the formula is not traced to a source that was read.
pub fn anomalous_diffraction_q_ext<T: Float>(x: T, m: Complex<T>) -> Result<T, Error> {
    check_positive("x", x)?;
    check_m(m)?;
    let s = T::TWO * x;
    let w = Complex::new(s * m.im, -(s * (m.re - T::ONE)));
    value(T::from_f64(4.0) * ada_k(w).re)
}

/// Absorption efficiency `2 K(4 x m.im)` in the anomalous diffraction limit; 0 for a real `m`.
/// It estimates the absorption efficiency with a fast closed form. Use it for large, soft particles when speed matters.
///
/// # Usage
///
/// Use for a large soft sphere: `x` much greater than 1 and `|m - 1|` much less than 1.
/// `x` is the size parameter, finite and greater than 0; `m` the relative index, both parts
/// finite and at least 0, `0 < |m| <= 1000`. The approximation is not checked for validity.
/// Do not use it for a hard sphere or a small `x`; use [`q_abs`] there.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"x"`, then `"m"`, when the input rule fails.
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
/// use ricemath_mie::{Complex, efficiency::anomalous_diffraction_q_abs};
/// let q = anomalous_diffraction_q_abs(100.0_f64, Complex::real(1.05)).unwrap();
/// assert_eq!(q, 0.0);
/// ```
///
/// # See also
///
/// - [`anomalous_diffraction_q_ext`]: the extinction in the same limit.
/// - [`q_abs`]: the full Mie series.
/// - Reading: [Anomalous diffraction theory](https://en.wikipedia.org/wiki/Anomalous_diffraction_theory) on English Wikipedia.
///
/// # References
///
/// - Method: docs/methods/efficiency.md, section `anomalous_diffraction_q_abs` (kind: textbook).
/// - van de Hulst, H. C. (1957), formula; locator: missing; not read.
/// - Gap: the specs name only a work that nobody read; the formula is not traced to a source that was read.
pub fn anomalous_diffraction_q_abs<T: Float>(x: T, m: Complex<T>) -> Result<T, Error> {
    check_positive("x", x)?;
    check_m(m)?;
    let w = T::from_f64(4.0) * x * m.im;
    value(T::TWO * ada_k(Complex::real(w)).re)
}

/// Derivative `K'(w)` of the van de Hulst function, in `f64` (series near 0, closed form elsewhere).
fn ada_k_prime(w: Complex<f64>) -> Complex<f64> {
    if w.norm_sqr() < 0.25 {
        // Series sum_{j>=1} (-1)^(j+1) (j+1) j w^(j-1) / (j+2)!.
        let mut term = Complex::new(1.0 / 3.0, 0.0);
        let mut sum = term;
        for j in 1..60_u32 {
            let f = -f64::from(j + 2) / (f64::from(j) * f64::from(j + 3));
            term = term * w;
            term = Complex::new(term.re * f, term.im * f);
            sum = sum + term;
            if term.norm_sqr() <= 1e-34 * sum.norm_sqr() {
                break;
            }
        }
        return sum;
    }
    let mag = libm::exp(-w.re);
    let e = Complex::new(mag * libm::cos(w.im), -(mag * libm::sin(w.im)));
    let one = Complex::real(1.0);
    let w2 = w * w;
    let a = e / w;
    let b = e / w2;
    let c = (e - one) / (w2 * w);
    Complex::new(
        -(a.re + 2.0 * b.re + 2.0 * c.re),
        -(a.im + 2.0 * b.im + 2.0 * c.im),
    )
}

fn ada_near(x: f64, m_re: f64, m_im: f64, u: &[f64; 3]) -> Option<crate::uncertain::Warning> {
    use crate::uncertain::{near_limit, warn};
    if near_limit(x, u[0], Some(0.0), None, true) {
        Some(warn("x"))
    } else if near_limit(m_re, u[1], Some(0.0), None, false) {
        Some(warn("m_re"))
    } else if near_limit(m_im, u[2], Some(0.0), None, false) {
        Some(warn("m_im"))
    } else {
        None
    }
}

/// `anomalous_diffraction_q_ext` with standard deviations. The inputs are `x`, `m.re` and `m.im`.
///
/// # Usage
///
/// Use it when the inputs are measured numbers with a standard deviation; the plain call needs none.
/// The Smith division seams of the closed form have a value step of 0, so no output is unavailable.
///
/// # Errors
///
/// [`UncertainError::Plain`] with the error of [`anomalous_diffraction_q_ext`].
///
/// # Precision
///
/// For `f32` the value is the plain result, bit for bit; the derivatives run in `f64` and are rounded once to `f32`.
///
/// # Examples
///
/// ```
/// use ricemath_mie::efficiency::anomalous_diffraction_q_ext_u;
/// use ricemath_mie::uncertain::Measured;
///
/// let q = anomalous_diffraction_q_ext_u(
///     Measured::new(100.0_f64, 1.0)?,
///     Measured::exact(1.05),
///     Measured::exact(0.01),
/// )?;
/// assert!(q.std_dev > 0.0);
/// # Ok::<(), ricemath_mie::uncertain::UncertainError>(())
/// ```
///
/// # See also
///
/// - [`anomalous_diffraction_q_ext`]: the plain call.
///
/// # References
///
/// - Same method as `anomalous_diffraction_q_ext`; see its sources.
/// - Gap: same as `anomalous_diffraction_q_ext`, which is in the gap list.
pub fn anomalous_diffraction_q_ext_u<T: Float>(
    x: crate::uncertain::Measured<T>,
    m_re: crate::uncertain::Measured<T>,
    m_im: crate::uncertain::Measured<T>,
) -> Result<crate::uncertain::Uncertain<T>, UncertainError> {
    Ok(anomalous_diffraction_q_ext_propagate(
        [x.value(), m_re.value(), m_im.value()],
        [x.std_dev(), m_re.std_dev(), m_im.std_dev()],
        None,
    )?
    .output)
}

/// `anomalous_diffraction_q_ext` with arrays of values and standard deviations (`x`, `m.re`, `m.im`),
/// an optional correlation matrix, and the full gradient.
///
/// # Usage
///
/// Use it when you need the full gradient or a correlation matrix; use the `_u` form for one result.
///
/// # Errors
///
/// [`UncertainError::BadStdDev`], [`UncertainError::BadCorrelation`] or the plain error.
///
/// # Precision
///
/// For `f32` the value is the plain result, bit for bit; the derivatives run in `f64` and are rounded once to `f32`.
///
/// # Examples
///
/// ```
/// use ricemath_mie::efficiency::anomalous_diffraction_q_ext_propagate;
///
/// let p = anomalous_diffraction_q_ext_propagate([100.0_f64, 1.05, 0.01], [0.0; 3], None)?;
/// assert_eq!(p.output.std_dev, 0.0);
/// # Ok::<(), ricemath_mie::uncertain::UncertainError>(())
/// ```
///
/// # See also
///
/// - [`anomalous_diffraction_q_ext`]: the plain call.
///
/// # References
///
/// - Same method as `anomalous_diffraction_q_ext`; see its sources.
/// - Gap: same as `anomalous_diffraction_q_ext`, which is in the gap list.
pub fn anomalous_diffraction_q_ext_propagate<T: Float>(
    values: [T; 3],
    std_devs: [T; 3],
    correlation: Option<&[[T; 3]; 3]>,
) -> Result<crate::uncertain::Propagated<T, 3>, UncertainError> {
    use crate::uncertain::{check_std_devs, make, read_corr, to_f64s};
    const NAMES: [&str; 3] = ["x", "m_re", "m_im"];
    check_std_devs(&std_devs, &NAMES)?;
    let r = read_corr(correlation)?;
    let q = anomalous_diffraction_q_ext(values[0], Complex::new(values[1], values[2]))?;
    let [x, re, im] = to_f64s(&values);
    let u = to_f64s(&std_devs);
    let w = Complex::new(2.0 * x * im, -(2.0 * x * (re - 1.0)));
    let k = ada_k_prime(w);
    let grad = [
        4.0 * (k.re * w.re - k.im * w.im) / x,
        8.0 * x * k.im,
        8.0 * x * k.re,
    ];
    make(q, grad, &std_devs, &r, ada_near(x, re, im, &u))
}

/// `anomalous_diffraction_q_abs` with standard deviations. The inputs are `x`, `m.re` and `m.im`.
///
/// # Usage
///
/// Use it when the inputs are measured numbers with a standard deviation; the plain call needs none.
/// The result does not depend on `m.re`; its derivative is 0.
///
/// # Errors
///
/// [`UncertainError::Plain`] with the error of [`anomalous_diffraction_q_abs`].
///
/// # Precision
///
/// For `f32` the value is the plain result, bit for bit; the derivatives run in `f64` and are rounded once to `f32`.
///
/// # Examples
///
/// ```
/// use ricemath_mie::efficiency::anomalous_diffraction_q_abs_u;
/// use ricemath_mie::uncertain::Measured;
///
/// let q = anomalous_diffraction_q_abs_u(
///     Measured::new(100.0_f64, 1.0)?,
///     Measured::exact(1.05),
///     Measured::new(0.01, 0.001)?,
/// )?;
/// assert!(q.std_dev > 0.0);
/// # Ok::<(), ricemath_mie::uncertain::UncertainError>(())
/// ```
///
/// # See also
///
/// - [`anomalous_diffraction_q_abs`]: the plain call.
///
/// # References
///
/// - Same method as `anomalous_diffraction_q_abs`; see its sources.
/// - Gap: same as `anomalous_diffraction_q_abs`, which is in the gap list.
pub fn anomalous_diffraction_q_abs_u<T: Float>(
    x: crate::uncertain::Measured<T>,
    m_re: crate::uncertain::Measured<T>,
    m_im: crate::uncertain::Measured<T>,
) -> Result<crate::uncertain::Uncertain<T>, UncertainError> {
    Ok(anomalous_diffraction_q_abs_propagate(
        [x.value(), m_re.value(), m_im.value()],
        [x.std_dev(), m_re.std_dev(), m_im.std_dev()],
        None,
    )?
    .output)
}

/// `anomalous_diffraction_q_abs` with arrays of values and standard deviations (`x`, `m.re`, `m.im`),
/// an optional correlation matrix, and the full gradient.
///
/// # Usage
///
/// Use it when you need the full gradient or a correlation matrix; use the `_u` form for one result.
///
/// # Errors
///
/// [`UncertainError::BadStdDev`], [`UncertainError::BadCorrelation`] or the plain error.
///
/// # Precision
///
/// For `f32` the value is the plain result, bit for bit; the derivatives run in `f64` and are rounded once to `f32`.
///
/// # Examples
///
/// ```
/// use ricemath_mie::efficiency::anomalous_diffraction_q_abs_propagate;
///
/// let p = anomalous_diffraction_q_abs_propagate([100.0_f64, 1.05, 0.01], [0.0; 3], None)?;
/// assert_eq!(p.gradient[1], 0.0);
/// # Ok::<(), ricemath_mie::uncertain::UncertainError>(())
/// ```
///
/// # See also
///
/// - [`anomalous_diffraction_q_abs`]: the plain call.
///
/// # References
///
/// - Same method as `anomalous_diffraction_q_abs`; see its sources.
/// - Gap: same as `anomalous_diffraction_q_abs`, which is in the gap list.
pub fn anomalous_diffraction_q_abs_propagate<T: Float>(
    values: [T; 3],
    std_devs: [T; 3],
    correlation: Option<&[[T; 3]; 3]>,
) -> Result<crate::uncertain::Propagated<T, 3>, UncertainError> {
    use crate::uncertain::{check_std_devs, make, read_corr, to_f64s};
    const NAMES: [&str; 3] = ["x", "m_re", "m_im"];
    check_std_devs(&std_devs, &NAMES)?;
    let r = read_corr(correlation)?;
    let q = anomalous_diffraction_q_abs(values[0], Complex::new(values[1], values[2]))?;
    let [x, re, im] = to_f64s(&values);
    let u = to_f64s(&std_devs);
    let k = ada_k_prime(Complex::real(4.0 * x * im));
    let grad = [8.0 * im * k.re, 0.0, 8.0 * x * k.re];
    make(q, grad, &std_devs, &r, ada_near(x, re, im, &u))
}

#[rustfmt::skip]
#[path = "generated/efficiency.rs"]
mod forms;
pub use forms::*;

/// [`q_ext`] with independent measured inputs and first-order standard deviations.
///
/// # Usage
///
/// Measure `x`, both parts of `m`, and keep the caller work buffer exact.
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
/// Convert measured `f32` inputs to `f64` before calling this form.
///
/// # Examples
///
/// ```
/// use ricemath_mie::{Complex, efficiency::q_ext_u, uncertain::Measured};
/// let mut work = [Complex::real(0.0); 128];
/// let result = q_ext_u(Measured::new(2.0, 0.001)?, Measured::new(1.5, 0.001)?, Measured::new(0.01, 0.0001)?, &mut work)?;
/// assert!(result.std_dev >= 0.0);
/// # Ok::<(), ricemath_mie::uncertain::UncertainError>(())
/// ```
///
/// # See also
///
/// - [`q_ext`]: the plain function.
///
/// # References
///
/// - Method: docs/methods/uncertain-rest.md, section `q_ext_u` (kind: derived).
pub fn q_ext_u(
    x: crate::uncertain::Measured<f64>,
    m_re: crate::uncertain::Measured<f64>,
    m_im: crate::uncertain::Measured<f64>,
    work: &mut [Complex<f64>],
) -> Result<crate::uncertain::Uncertain<f64>, UncertainError> {
    let value = q_ext(x.value(), Complex::new(m_re.value(), m_im.value()), work)?;
    let work = core::cell::RefCell::new(work);
    let (sd, warning) = crate::numeric_slope::std_devs(
        |&[a, b, c]| {
            q_ext(a, Complex::new(b, c), &mut work.borrow_mut())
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

/// [`q_sca`] with independent measured inputs and first-order standard deviations.
///
/// # Usage
///
/// Measure `x`, both parts of `m`, and keep the caller work buffer exact.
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
/// Convert measured `f32` inputs to `f64` before calling this form.
///
/// # Examples
///
/// ```
/// use ricemath_mie::{Complex, efficiency::q_sca_u, uncertain::Measured};
/// let mut work = [Complex::real(0.0); 128];
/// let result = q_sca_u(Measured::new(2.0, 0.001)?, Measured::new(1.5, 0.001)?, Measured::new(0.01, 0.0001)?, &mut work)?;
/// assert!(result.std_dev >= 0.0);
/// # Ok::<(), ricemath_mie::uncertain::UncertainError>(())
/// ```
///
/// # See also
///
/// - [`q_sca`]: the plain function.
///
/// # References
///
/// - Method: docs/methods/uncertain-rest.md, section `q_sca_u` (kind: derived).
pub fn q_sca_u(
    x: crate::uncertain::Measured<f64>,
    m_re: crate::uncertain::Measured<f64>,
    m_im: crate::uncertain::Measured<f64>,
    work: &mut [Complex<f64>],
) -> Result<crate::uncertain::Uncertain<f64>, UncertainError> {
    let value = q_sca(x.value(), Complex::new(m_re.value(), m_im.value()), work)?;
    let work = core::cell::RefCell::new(work);
    let (sd, warning) = crate::numeric_slope::std_devs(
        |&[a, b, c]| {
            q_sca(a, Complex::new(b, c), &mut work.borrow_mut())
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

/// [`q_abs`] with independent measured inputs and first-order standard deviations.
///
/// # Usage
///
/// Measure `x`, both parts of `m`, and keep the caller work buffer exact.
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
/// Convert measured `f32` inputs to `f64` before calling this form.
///
/// # Examples
///
/// ```
/// use ricemath_mie::{Complex, efficiency::q_abs_u, uncertain::Measured};
/// let mut work = [Complex::real(0.0); 128];
/// let result = q_abs_u(Measured::new(2.0, 0.001)?, Measured::new(1.5, 0.001)?, Measured::new(0.01, 0.0001)?, &mut work)?;
/// assert!(result.std_dev >= 0.0);
/// # Ok::<(), ricemath_mie::uncertain::UncertainError>(())
/// ```
///
/// # See also
///
/// - [`q_abs`]: the plain function.
///
/// # References
///
/// - Method: docs/methods/uncertain-rest.md, section `q_abs_u` (kind: derived).
pub fn q_abs_u(
    x: crate::uncertain::Measured<f64>,
    m_re: crate::uncertain::Measured<f64>,
    m_im: crate::uncertain::Measured<f64>,
    work: &mut [Complex<f64>],
) -> Result<crate::uncertain::Uncertain<f64>, UncertainError> {
    let value = q_abs(x.value(), Complex::new(m_re.value(), m_im.value()), work)?;
    let work = core::cell::RefCell::new(work);
    let (sd, warning) = crate::numeric_slope::std_devs(
        |&[a, b, c]| {
            q_abs(a, Complex::new(b, c), &mut work.borrow_mut())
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

/// [`single_scattering_albedo`] with independent measured inputs and first-order standard deviations.
///
/// # Usage
///
/// Measure `x`, both parts of `m`, and keep the caller work buffer exact.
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
/// Convert measured `f32` inputs to `f64` before calling this form.
///
/// # Examples
///
/// ```
/// use ricemath_mie::{Complex, efficiency::single_scattering_albedo_u, uncertain::Measured};
/// let mut work = [Complex::real(0.0); 128];
/// let result = single_scattering_albedo_u(Measured::new(2.0, 0.001)?, Measured::new(1.5, 0.001)?, Measured::new(0.01, 0.0001)?, &mut work)?;
/// assert!(result.std_dev >= 0.0);
/// # Ok::<(), ricemath_mie::uncertain::UncertainError>(())
/// ```
///
/// # See also
///
/// - [`single_scattering_albedo`]: the plain function.
///
/// # References
///
/// - Method: docs/methods/uncertain-rest.md, section `single_scattering_albedo_u` (kind: derived).
pub fn single_scattering_albedo_u(
    x: crate::uncertain::Measured<f64>,
    m_re: crate::uncertain::Measured<f64>,
    m_im: crate::uncertain::Measured<f64>,
    work: &mut [Complex<f64>],
) -> Result<crate::uncertain::Uncertain<f64>, UncertainError> {
    let value =
        single_scattering_albedo(x.value(), Complex::new(m_re.value(), m_im.value()), work)?;
    let work = core::cell::RefCell::new(work);
    let (sd, warning) = crate::numeric_slope::std_devs(
        |&[a, b, c]| {
            single_scattering_albedo(a, Complex::new(b, c), &mut work.borrow_mut())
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

// Differentiate one node's normalized contribution, keeping the nominal mean
// and common weight scale fixed. Their omitted derivatives cancel in the ratio.
fn mean_node_u(
    x: crate::uncertain::Measured<f64>,
    w: crate::uncertain::Measured<f64>,
    index: Complex<f64>,
    [value, max_w, denominator]: [f64; 3],
    work: &mut [Complex<f64>],
    q: Efficiency<f64>,
) -> Result<(f64, Option<crate::uncertain::Warning>), UncertainError> {
    use crate::uncertain::{Warning, WarningKind};
    let work = core::cell::RefCell::new(work);
    let (mut std_dev, mut warning) = (0.0, None);
    if w.value() > 0.0 && x.std_dev() > 0.0 {
        let (sd, near) = crate::numeric_slope::std_devs(
            |&[v]| {
                q(v, index, &mut work.borrow_mut())
                    .ok()
                    .map(|qi| [(w.value() / max_w) * v * v * (qi - value) / denominator])
            },
            &["xs"],
            &[x.value()],
            &[x.std_dev()],
        )?;
        std_dev = sd[0];
        warning = near;
    } else if x.std_dev() > 0.0
        && (crate::error::check_x(x.value() - 2.0 * x.std_dev()).is_err()
            || crate::error::check_x(x.value() + 2.0 * x.std_dev()).is_err())
    {
        warning = Some(Warning {
            kind: WarningKind::NearLimit,
            input: "xs",
        });
    }
    if w.std_dev() > 0.0 {
        let delta = q(x.value(), index, &mut work.borrow_mut())? - value;
        // An invariant singleton has derivative zero even if u_w / max_w overflows.
        if delta.abs() > 0.0 {
            let part = (w.std_dev() / max_w) * x.value() * x.value() * delta / denominator;
            std_dev = libm::hypot(std_dev, part);
        }
        let edge = w.value() - 2.0 * w.std_dev();
        let only_weight = weights_without_node(denominator, w.value() / max_w, x.value());
        if warning.is_none() && (edge < 0.0 || (edge <= 0.0 && only_weight)) {
            warning = Some(Warning {
                kind: WarningKind::NearLimit,
                input: "weights",
            });
        }
    }
    Ok((std_dev, warning))
}

fn weights_without_node(denominator: f64, weight: f64, x: f64) -> bool {
    denominator <= weight * x * x
}

// The caller scratch holds the plain nodes and weights, so the value uses the
// existing mean in exactly its original operation order.
fn mean_u(
    xs: &[crate::uncertain::Measured<f64>],
    weights: &[crate::uncertain::Measured<f64>],
    m: [crate::uncertain::Measured<f64>; 2],
    inputs: &mut [f64],
    work: &mut [Complex<f64>],
    q: Efficiency<f64>,
) -> Result<crate::uncertain::Uncertain<f64>, UncertainError> {
    use crate::uncertain::Uncertain;
    crate::error::check_len("xs", xs.len(), 1)?;
    if xs.len() != weights.len() {
        return Err(Error::InvalidInput {
            name: "weights",
            reason: "must have the same length as xs",
        }
        .into());
    }
    crate::error::check_len("inputs", inputs.len(), xs.len().saturating_mul(2))?;
    let (plain_xs, rest) = inputs.split_at_mut(xs.len());
    let (plain_weights, _) = rest.split_at_mut(weights.len());
    for (out, x) in plain_xs.iter_mut().zip(xs) {
        *out = x.value();
    }
    for (out, w) in plain_weights.iter_mut().zip(weights) {
        *out = w.value();
    }
    let index = Complex::new(m[0].value(), m[1].value());
    let value = mean(plain_xs, plain_weights, index, work, q)?;
    let max_w = plain_weights.iter().copied().fold(0.0_f64, f64::max);
    let denominator = plain_xs
        .iter()
        .zip(plain_weights.iter())
        .fold(0.0, |sum, (&x, &w)| sum + (w / max_w) * x * x);
    let mut std_dev = 0.0;
    let mut warning = None;
    for (&x, &w) in xs.iter().zip(weights) {
        let (sd, near) = mean_node_u(x, w, index, [value, max_w, denominator], work, q)?;
        std_dev = libm::hypot(std_dev, sd);
        warning = warning.or(near);
    }
    let work = core::cell::RefCell::new(work);
    // Both index components are shared by every node, so differentiate the
    // whole mean before squaring rather than treating node responses as independent.
    let (sd, near) = crate::numeric_slope::std_devs(
        |&[re, im]| {
            mean(
                plain_xs,
                plain_weights,
                Complex::new(re, im),
                &mut work.borrow_mut(),
                q,
            )
            .ok()
            .map(|v| [v])
        },
        &["m_re", "m_im"],
        &[m[0].value(), m[1].value()],
        &[m[0].std_dev(), m[1].std_dev()],
    )?;
    std_dev = libm::hypot(std_dev, sd[0]);
    if !std_dev.is_finite() {
        return Err(UncertainError::Unavailable(crate::uncertain::Unavailable {
            reason: "no single finite slope at this input",
        }));
    }
    Ok(Uncertain {
        value,
        std_dev,
        warning: warning.or(near),
    })
}

/// [`mean_q_ext`] with independent measured nodes, number weights and index components.
///
/// # Usage
///
/// Supply equal nonempty measured slices. `inputs` is caller scratch with at least
/// twice the node count; `work` follows [`crate::coefficients::work_len`] and must
/// also fit perturbed sizes. All quantities and standard deviations are dimensionless.
/// The two index measurements are shared by all nodes; all inputs are independent.
///
/// # Errors
///
/// Returns plain input errors (including short `inputs`), or unavailable when a
/// finite consistent slope cannot be found. A warning names the first input group
/// whose two-standard-deviation interval leaves the domain. Zero weights with
/// nonzero uncertainty use the right-hand analytic weight derivative.
///
/// # Precision
///
/// Precision: the value has the plain `f64` bits. Weight derivatives are analytic;
/// node and shared-index derivatives use checked differences in `f64`. This is
/// first-order propagation and does not estimate quadrature error or correlations.
/// Convert measured `f32` inputs to `f64` before calling this form.
///
/// # Examples
///
/// ```
/// use ricemath_mie::{Complex, efficiency::mean_q_ext_u, uncertain::Measured};
/// let xs = [Measured::new(1.0, 0.001)?, Measured::new(2.0, 0.001)?];
/// let weights = [Measured::exact(1.0); 2];
/// let result = mean_q_ext_u(&xs, &weights, Measured::exact(1.5),
///     Measured::exact(0.01), &mut [0.0; 4], &mut [Complex::real(0.0); 128])?;
/// assert!(result.std_dev > 0.0);
/// # Ok::<(), ricemath_mie::uncertain::UncertainError>(())
/// ```
///
/// # See also
///
/// - [`mean_q_ext`]: the plain area-weighted mean.
///
/// # References
///
/// - Method: docs/methods/uncertain-rest-2.md, section `mean_q_ext_u` (kind: derived).
pub fn mean_q_ext_u(
    xs: &[crate::uncertain::Measured<f64>],
    weights: &[crate::uncertain::Measured<f64>],
    m_re: crate::uncertain::Measured<f64>,
    m_im: crate::uncertain::Measured<f64>,
    inputs: &mut [f64],
    work: &mut [Complex<f64>],
) -> Result<crate::uncertain::Uncertain<f64>, UncertainError> {
    mean_u(xs, weights, [m_re, m_im], inputs, work, q_ext)
}

/// [`mean_q_sca`] with independent measured nodes, number weights and index components.
///
/// # Usage
///
/// Supply equal nonempty measured slices. `inputs` is caller scratch with at least
/// twice the node count; `work` follows [`crate::coefficients::work_len`] and must
/// also fit perturbed sizes. All quantities and standard deviations are dimensionless.
/// The two index measurements are shared by all nodes; all inputs are independent.
///
/// # Errors
///
/// Returns plain input errors (including short `inputs`), or unavailable when a
/// finite consistent slope cannot be found. A warning names the first input group
/// whose two-standard-deviation interval leaves the domain. Zero weights with
/// nonzero uncertainty use the right-hand analytic weight derivative.
///
/// # Precision
///
/// Precision: the value has the plain `f64` bits. Weight derivatives are analytic;
/// node and shared-index derivatives use checked differences in `f64`. This is
/// first-order propagation and does not estimate quadrature error or correlations.
/// Convert measured `f32` inputs to `f64` before calling this form.
///
/// # Examples
///
/// ```
/// use ricemath_mie::{Complex, efficiency::mean_q_sca_u, uncertain::Measured};
/// let xs = [Measured::new(1.0, 0.001)?, Measured::new(2.0, 0.001)?];
/// let weights = [Measured::exact(1.0); 2];
/// let result = mean_q_sca_u(&xs, &weights, Measured::exact(1.5),
///     Measured::exact(0.01), &mut [0.0; 4], &mut [Complex::real(0.0); 128])?;
/// assert!(result.std_dev > 0.0);
/// # Ok::<(), ricemath_mie::uncertain::UncertainError>(())
/// ```
///
/// # See also
///
/// - [`mean_q_sca`]: the plain area-weighted mean.
///
/// # References
///
/// - Method: docs/methods/uncertain-rest-2.md, section `mean_q_sca_u` (kind: derived).
pub fn mean_q_sca_u(
    xs: &[crate::uncertain::Measured<f64>],
    weights: &[crate::uncertain::Measured<f64>],
    m_re: crate::uncertain::Measured<f64>,
    m_im: crate::uncertain::Measured<f64>,
    inputs: &mut [f64],
    work: &mut [Complex<f64>],
) -> Result<crate::uncertain::Uncertain<f64>, UncertainError> {
    mean_u(xs, weights, [m_re, m_im], inputs, work, q_sca)
}

/// [`mean_q_abs`] with independent measured nodes, number weights and index components.
///
/// # Usage
///
/// Supply equal nonempty measured slices. `inputs` is caller scratch with at least
/// twice the node count; `work` follows [`crate::coefficients::work_len`] and must
/// also fit perturbed sizes. All quantities and standard deviations are dimensionless.
/// The two index measurements are shared by all nodes; all inputs are independent.
///
/// # Errors
///
/// Returns plain input errors (including short `inputs`), or unavailable when a
/// finite consistent slope cannot be found. A warning names the first input group
/// whose two-standard-deviation interval leaves the domain. Zero weights with
/// nonzero uncertainty use the right-hand analytic weight derivative.
///
/// # Precision
///
/// Precision: the value has the plain `f64` bits. Weight derivatives are analytic;
/// node and shared-index derivatives use checked differences in `f64`. This is
/// first-order propagation and does not estimate quadrature error or correlations.
/// Convert measured `f32` inputs to `f64` before calling this form.
///
/// # Examples
///
/// ```
/// use ricemath_mie::{Complex, efficiency::mean_q_abs_u, uncertain::Measured};
/// let xs = [Measured::new(1.0, 0.001)?, Measured::new(2.0, 0.001)?];
/// let weights = [Measured::exact(1.0); 2];
/// let result = mean_q_abs_u(&xs, &weights, Measured::exact(1.5),
///     Measured::exact(0.01), &mut [0.0; 4], &mut [Complex::real(0.0); 128])?;
/// assert!(result.std_dev > 0.0);
/// # Ok::<(), ricemath_mie::uncertain::UncertainError>(())
/// ```
///
/// # See also
///
/// - [`mean_q_abs`]: the plain area-weighted mean.
///
/// # References
///
/// - Method: docs/methods/uncertain-rest-2.md, section `mean_q_abs_u` (kind: derived).
pub fn mean_q_abs_u(
    xs: &[crate::uncertain::Measured<f64>],
    weights: &[crate::uncertain::Measured<f64>],
    m_re: crate::uncertain::Measured<f64>,
    m_im: crate::uncertain::Measured<f64>,
    inputs: &mut [f64],
    work: &mut [Complex<f64>],
) -> Result<crate::uncertain::Uncertain<f64>, UncertainError> {
    mean_u(xs, weights, [m_re, m_im], inputs, work, q_abs)
}
