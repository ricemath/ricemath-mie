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
pub fn anomalous_diffraction_q_abs<T: Float>(x: T, m: Complex<T>) -> Result<T, Error> {
    check_positive("x", x)?;
    check_m(m)?;
    let w = T::from_f64(4.0) * x * m.im;
    value(T::TWO * ada_k(Complex::real(w)).re)
}
