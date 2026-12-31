//! The number of terms, the work rule and the Mie coefficients `a_n`, `b_n` of a sphere.
//!
//! Row: seed. Specs: `spec/terms.yaml`, `spec/coefficients.yaml`. Fixture rows:
//! `tests/fixtures/values.tsv` (and the `_f32` twin), functions `terms`, `work_len` and
//! `coefficients`.
//!
//! With the size parameter `x` and the refractive index `m` relative to the medium,
//! `psi_n(x) = x j_n(x)`, `chi_n(x) = -x y_n(x)`, `xi_n = psi_n - i chi_n` and
//! `D_n(z) = psi_n'(z) / psi_n(z)` (design points C2, C5 and C6 of `PLAN.md`):
//!
//! ```text
//! a_n = ((D_n(m x) / m + n/x) psi_n(x) - psi_(n-1)(x)) / ((D_n(m x) / m + n/x) xi_n(x) - xi_(n-1)(x))
//! b_n = ((m D_n(m x) + n/x) psi_n(x) - psi_(n-1)(x)) / ((m D_n(m x) + n/x) xi_n(x) - xi_(n-1)(x))
//! ```
//!
//! Method (each step is stable; `tools/oracle/mirror.py` follows it):
//!
//! 1. `D_n(m x)` for `n = 1..=n_max` by the downward recurrence of `src/bessel.rs`.
//! 2. `n_up = floor(x)`. Above `n_up`, `D_n(x)` of the real argument by the same downward
//!    recurrence.
//! 3. `chi_0 = cos x`, `chi_1 = cos x / x + sin x` and the upward recurrence
//!    `chi_n = (2n - 1)/x chi_(n-1) - chi_(n-2)` (stable: `chi` grows).
//! 4. `psi_0 = sin x`; for `n <= n_up` the upward recurrence from `psi_1 = sin x / x - cos x`;
//!    above `n_up` the ratio `psi_n = psi_(n-1) / (D_n(x) + n/x)` (the upward recurrence
//!    loses about `log10(chi_n / psi_n)` digits there: at `x = 1e-6` all of them).

use crate::bessel::{log_derivative, log_derivative_real};
use crate::complex::Complex;
use crate::error::{Error, check_len, check_m, check_x, complex_value};
use crate::float::{Float, recurrence_index};

/// `floor(x + 8 cbrt(x) + 3)`, computed in `f64` (design point C6).
fn n_max<T: Float>(x: T) -> usize {
    let v = x.to_f64();
    recurrence_index(libm::floor(v + 8.0 * libm::cbrt(v) + 3.0))
}

/// The number of terms `n_max` of the Mie series at the size parameter `x`:
/// `floor(x + 8 x^(1/3) + 3)`.
/// It computes how many series terms a size parameter needs. Use it to size loops and check inputs.
///
/// The rule has the form of Wiscombe's rule with larger constants: the generator of the
/// fixtures measured that the terms after `n_max` change no function by more than about
/// `1e-18` of its value for `x <= 1e4` (`PLAN.md`, design point C6).
///
/// # Usage
///
/// Use to size buffers or to learn the number of series terms `n_max`; use [`work_len`] for the `work` slice length.
/// `x` is the size parameter, finite, in `[2^-20, 1e4]`.
/// The rule is `floor(x + 8 x^(1/3) + 3)`, computed in `f64` for both float types.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"x"` when `x` is not finite or outside `[2^-20, 1e4]`.
///
/// # Precision
///
/// The term count is computed in `f64` for both `f32` and `f64` input (`x` is converted exactly), so
/// the count is the same for both types. The result is an integer; no `f32` rounding applies.
///
/// # Examples
///
/// ```
/// use ricemath_mie::coefficients::terms;
/// assert_eq!(terms(1.0_f64), Ok(12));
/// assert_eq!(terms(1e4_f32), Ok(10175));
/// ```
///
/// # See also
///
/// - [`work_len`]: the work slice length, `2 * terms(x)`.
/// - [`coefficients`]: the function that fills `n_max` coefficients.
/// - Reading: [Mie scattering](https://en.wikipedia.org/wiki/Mie_scattering) on English Wikipedia.
///
/// # References
///
/// - Method: docs/methods/coefficients.md, section terms (kind: algorithm).
/// - Wiscombe, W. J. (1980), algorithm; locator: missing; not read.
/// - Gap: the rule has fitted constants; the named source was not read.
pub fn terms<T: Float>(x: T) -> Result<usize, Error> {
    check_x(x)?;
    Ok(n_max(x))
}

/// The length of the work slice that the functions of the series need at the size
/// parameter `x`: `2 * terms(x)` complex values.
/// It computes how many work elements the other functions need. Use it to size the work buffer before a call.
///
/// # Usage
///
/// Use to allocate the `work` slice that the efficiency, amplitude and Mueller functions need; use [`terms`] for the term count.
/// `x` is the size parameter, finite, in `[2^-20, 1e4]`.
/// Common mistake: a `work` slice sized for a smaller `x`; the callee returns `InvalidInput` for `"work"`.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"x"` as [`terms`].
///
/// # Precision
///
/// The term count is computed in `f64` for both `f32` and `f64` input (`x` is converted exactly), so
/// the count is the same for both types. The result is an integer; no `f32` rounding applies.
///
/// # Examples
///
/// ```
/// use ricemath_mie::coefficients::work_len;
/// use ricemath_mie::Complex;
/// let work = vec![Complex::<f64>::default(); work_len(2.0_f64).unwrap()];
/// assert_eq!(work.len(), 30);
/// ```
///
/// # See also
///
/// - [`terms`]: the number of terms; `work_len` is twice that.
/// - [`coefficients`]: needs two slices of `terms(x)` each.
/// - Reading: [Mie scattering](https://en.wikipedia.org/wiki/Mie_scattering) on English Wikipedia.
///
/// # References
///
/// - Method: docs/methods/coefficients.md, section `work_len` (kind: definition).
pub fn work_len<T: Float>(x: T) -> Result<usize, Error> {
    Ok(2 * terms(x)?)
}

/// The Mie coefficients `a_n` and `b_n` of a homogeneous sphere, `n = 1..=terms(x)`.
/// It computes the Mie coefficients `a_n` and `b_n`. Use it when you need the raw series terms.
///
/// `x` is the size parameter `2 pi r n_medium / wavelength` and `m` the refractive index of
/// the sphere relative to the medium (`m.im >= 0` for an absorbing sphere). The function
/// writes `a_n` to `a[n - 1]` and `b_n` to `b[n - 1]` and returns `n_max = terms(x)`; the
/// elements after `n_max` are not changed. Method: the module doc.
///
/// # Usage
///
/// Use to read the Mie coefficients `a_n`, `b_n` yourself; use [`q_ext`](crate::efficiency::q_ext) and the other functions when you need a result.
/// `x` is the size parameter in `[2^-20, 1e4]`; `m` is the relative index with parts at least 0 and `0 < |m| <= 1000`.
/// `a` and `b` need at least [`terms`]`(x)` elements each; this is not `work_len(x)`.
/// Use `f64` by default; `f32` is accepted but has lower accuracy.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"x"` (not finite or outside `[2^-20, 1e4]`), `"m"` (a part that
/// is not finite or below 0, a modulus of 0 or above 1000), `"a"` or `"b"` (shorter than
/// `terms(x)`), in this order.
/// Returns [`Error::NoValue`] if a computed coefficient is not finite in the
/// selected float type, including for valid tiny indices. On this error, the first
/// `terms(x)` elements of both slices may contain partial results or scratch values.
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
/// use ricemath_mie::coefficients::{coefficients, terms};
/// use ricemath_mie::Complex;
/// let x = 0.5_f64;
/// let m = Complex::new(1.5, 0.0);
/// let n = terms(x).unwrap();
/// let (mut a, mut b) = (vec![Complex::default(); n], vec![Complex::default(); n]);
/// assert_eq!(coefficients(x, m, &mut a, &mut b), Ok(n));
/// // A sphere that does not absorb: Re(a_n) = |a_n|^2.
/// assert!((a[0].re - a[0].norm_sqr()).abs() < 1e-17);
/// ```
///
/// # See also
///
/// - [`terms`]: the length each slice needs.
/// - [`work_len`]: the combined length for the other functions.
/// - [`q_ext`](crate::efficiency::q_ext): a sum over these coefficients.
/// - Reading: [Mie scattering](https://en.wikipedia.org/wiki/Mie_scattering) on English Wikipedia.
///
/// # References
///
/// - Method: docs/methods/coefficients.md, section coefficients (kind: textbook).
/// - Bohren, C. F. (1998), formula; locator: missing; not read.
/// - Wiscombe, W. J. (1980), algorithm; locator: missing; not read.
/// - Gap: the specs name only a work that nobody read; the formula is not traced to a source that was read.
pub fn coefficients<T: Float>(
    x: T,
    m: Complex<T>,
    a: &mut [Complex<T>],
    b: &mut [Complex<T>],
) -> Result<usize, Error> {
    check_x(x)?;
    check_m(m)?;
    let n = n_max(x);
    check_len("a", a.len(), n)?;
    check_len("b", b.len(), n)?;
    fill(
        x,
        m,
        a.get_mut(..n).ok_or(Error::InvalidInput {
            name: "a",
            reason: "is shorter than the stated rule (see work_len)",
        })?,
        b.get_mut(..n).ok_or(Error::InvalidInput {
            name: "b",
            reason: "is shorter than the stated rule (see work_len)",
        })?,
    )?;
    Ok(n)
}

/// Internal field coefficients `c_n`, `d_n`, in order `n = 1..=terms(x)`.
/// It computes the Mie coefficients inside the sphere. Use it to study the field in the particle.
///
/// With `xi = psi - i chi` and `D = psi'(mx)/psi(mx)`, the Wronskian is
/// `psi xi' - psi' xi = i` (also at order zero). Thus
/// `c = i m / (psi(mx) (xi' - m D xi))` and
/// `d = i m / (psi(mx) (m xi' - D xi))`.
///
/// # Usage
///
/// Give two slices of at least [`terms`]`(x)` elements. The function writes the
/// coefficients and returns their count; extra elements remain unchanged.
/// `x` and `m` have the same domain as [`coefficients`]. Use `f64` by default.
/// The slices also hold the downward logarithmic derivatives during computation.
///
/// # Errors
///
/// Invalid inputs are checked in order: `"x"`, `"m"`, `"c"`, `"d"`.
/// Returns [`Error::NoValue`] if an intermediate or result is not finite,
/// including overflow of `sin(mx)` for large `Im(mx)`. On this error the
/// first `terms(x)` elements may contain partial results or scratch values.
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
/// use ricemath_mie::{Complex, coefficients::internal_coefficients};
/// let mut c = [Complex::real(0.0_f64); 12];
/// let mut d = c;
/// assert_eq!(internal_coefficients(1.0, Complex::real(1.0), &mut c, &mut d), Ok(12));
/// assert!((d[0].re - 1.0).abs() < 1e-14);
/// ```
///
/// # See also
///
/// - [`coefficients`]: external scattering coefficients `a_n`, `b_n`.
/// - [`terms`]: required slice length.
/// - Reading: [Mie scattering](https://en.wikipedia.org/wiki/Mie_scattering) on English Wikipedia.
///
/// # References
///
/// - Method: docs/methods/coefficients.md, section `internal_coefficients` (kind: textbook).
/// - Bohren, C. F. (1998), formula; locator: missing; not read.
/// - Wiscombe, W. J. (1980), algorithm; locator: missing; not read.
/// - Gap: the specs name only a work that nobody read; the formula is not traced to a source that was read.
pub fn internal_coefficients<T: Float>(
    x: T,
    m: Complex<T>,
    c: &mut [Complex<T>],
    d: &mut [Complex<T>],
) -> Result<usize, Error> {
    check_x(x)?;
    check_m(m)?;
    let nm = n_max(x);
    check_len("c", c.len(), nm)?;
    check_len("d", d.len(), nm)?;
    let z = m.scale(x);
    let c = c.get_mut(..nm).ok_or(Error::InvalidInput {
        name: "c",
        reason: "is shorter than the stated rule (see work_len)",
    })?;
    let d = d.get_mut(..nm).ok_or(Error::InvalidInput {
        name: "d",
        reason: "is shorter than the stated rule (see work_len)",
    })?;
    log_derivative(z, c);
    let n_up = recurrence_index(libm::floor(x.to_f64()));
    log_derivative_real(x, n_up, d);
    let mut pm = complex_value(Complex::new(
        z.re.sin() * T::from_f64(libm::cosh(z.im.to_f64())),
        z.re.cos() * T::from_f64(libm::sinh(z.im.to_f64())),
    ))?;
    let (s, co) = (x.sin(), x.cos());
    let (mut p0, mut h0) = (s, co);
    let (mut p1, mut h1) = (s / x - co, co / x + s);
    let im = Complex::new(-m.im, m.re);
    for (n, (c_slot, d_slot)) in (1_u32..).zip(c.iter_mut().zip(d.iter_mut())) {
        let nt = T::from_f64(f64::from(n));
        if n >= 2 {
            let k = T::from_f64(f64::from(2 * n - 1)) / x;
            let p2 = if usize::try_from(n).unwrap_or(usize::MAX) <= n_up {
                k * p1 - p0
            } else {
                p1 / (d_slot.re + nt / x)
            };
            (p0, p1) = (p1, p2);
            (h0, h1) = (h1, k * h1 - h0);
        } else if n_up < 1 {
            p1 = p0 / (d_slot.re + T::ONE / x);
        }
        let dn = *c_slot;
        pm = complex_value(pm / (dn + Complex::real(nt) / z))?;
        let xi = complex_value(Complex::new(p1, -h1))?;
        let dx = Complex::new(p0, -h0) - xi.scale(nt / x);
        let dc = complex_value(pm * (dx - m * dn * xi))?;
        let dd = complex_value(pm * (m * dx - dn * xi))?;
        *c_slot = complex_value(im / dc)?;
        *d_slot = complex_value(im / dd)?;
    }
    Ok(nm)
}

/// Checks `x`, `m` and the work slice (name `"work"`, at least `work_len(x)` elements, in
/// this order), and writes `a_n` to `work[n - 1]` and `b_n` to `work[n_max + n - 1]`.
/// Returns `n_max`. The function rows of `PLAN.md` call it.
pub(crate) fn fill_work<T: Float>(
    x: T,
    m: Complex<T>,
    work: &mut [Complex<T>],
) -> Result<usize, Error> {
    check_x(x)?;
    check_m(m)?;
    let n = n_max(x);
    check_len("work", work.len(), 2 * n)?;
    let (a, b) = work.split_at_mut(n);
    fill(
        x,
        m,
        a,
        b.get_mut(..n).ok_or(Error::InvalidInput {
            name: "work",
            reason: "is shorter than the stated rule (see work_len)",
        })?,
    )?;
    Ok(n)
}

/// The method of the module doc; `a.len() == b.len() == n_max`.
fn fill<T: Float>(
    x: T,
    m: Complex<T>,
    a: &mut [Complex<T>],
    b: &mut [Complex<T>],
) -> Result<(), Error> {
    let n_max = a.len();
    log_derivative(Complex::new(m.re * x, m.im * x), a);
    let n_up = recurrence_index(libm::floor(x.to_f64()));
    if n_up < n_max {
        log_derivative_real(x, n_up, b);
    }
    let (s, c) = (x.sin(), x.cos());
    let (mut p0, mut c0) = (s, c);
    let mut p1 = s / x - c;
    let mut c1 = c / x + s;
    for (n, (a_slot, b_slot)) in (1_u32..).zip(a.iter_mut().zip(b.iter_mut())) {
        let nt = T::from_f64(f64::from(n));
        if n >= 2 {
            let k = T::from_f64(f64::from(2 * n - 1)) / x;
            let c2 = k * c1 - c0;
            let p2 = if usize::try_from(n).unwrap_or(usize::MAX) <= n_up {
                k * p1 - p0
            } else {
                p1 / (b_slot.re + nt / x)
            };
            (c0, c1) = (c1, c2);
            (p0, p1) = (p1, p2);
        } else if n_up < 1 {
            p1 = p0 / (b_slot.re + T::ONE / x);
        }
        let xi = Complex::new(p1, -c1);
        let xim = Complex::new(p0, -c0);
        let nx = Complex::real(nt / x);
        let dn = *a_slot;
        let da = dn / m + nx;
        let db = m * dn + nx;
        let p0c = Complex::real(p0);
        *a_slot = complex_value((da.scale(p1) - p0c) / (da * xi - xim))?;
        *b_slot = complex_value((db.scale(p1) - p0c) / (db * xi - xim))?;
    }
    Ok(())
}

#[rustfmt::skip]
#[path = "generated/coefficients.rs"]
mod forms;
pub use forms::*;

#[cfg(test)]
mod tests {
    use super::{coefficients, fill_work, terms, work_len};
    use crate::complex::Complex;
    use crate::error::Error;
    use crate::float::Float;

    #[test]
    fn terms_and_work_rule() {
        assert_eq!(terms(1.0_f64), Ok(12));
        assert_eq!(work_len(1.0_f32), Ok(24));
        assert_eq!(terms(1e-6_f64), Ok(3));
        assert!(matches!(
            terms(0.0_f64),
            Err(Error::InvalidInput { name: "x", .. })
        ));
    }

    #[test]
    fn errors_in_the_order_of_the_arguments() {
        let mut a = [Complex::real(0.0_f64); 2];
        let mut b = [Complex::real(0.0_f64); 20];
        let m = Complex::new(1.5, 0.0);
        assert!(matches!(
            coefficients(f64::NAN, Complex::new(-1.0, 0.0), &mut a, &mut b),
            Err(Error::InvalidInput { name: "x", .. })
        ));
        assert!(matches!(
            coefficients(1.0, Complex::new(-1.0, 0.0), &mut a, &mut b),
            Err(Error::InvalidInput { name: "m", .. })
        ));
        assert!(matches!(
            coefficients(1.0, m, &mut a, &mut b),
            Err(Error::InvalidInput { name: "a", .. })
        ));
        assert!(matches!(
            coefficients(1.0, m, &mut b.clone(), &mut a),
            Err(Error::InvalidInput { name: "b", .. })
        ));
        assert!(matches!(
            fill_work(1.0, m, &mut b),
            Err(Error::InvalidInput { name: "work", .. })
        ));
    }

    /// `fill_work` gives the same coefficients as `coefficients`.
    #[test]
    fn work_layout() {
        let m = Complex::new(1.33_f32, 0.01);
        let mut a = [Complex::real(0.0); 12];
        let mut b = [Complex::real(0.0); 12];
        assert_eq!(coefficients(1.0, m, &mut a, &mut b), Ok(12));
        let mut w = [Complex::real(0.0); 24];
        assert_eq!(fill_work(1.0, m, &mut w), Ok(12));
        assert_eq!(&w[..12], &a);
        assert_eq!(&w[12..], &b);
    }

    /// A sphere that does not absorb: `|a_n - 1/2| = 1/2` (`Re(a_n) = |a_n|^2`), also for `b_n`.
    #[test]
    fn lossless_identity() {
        let m = Complex::new(1.5_f64, 0.0);
        let mut a = [Complex::real(0.0); 50];
        let mut b = [Complex::real(0.0); 50];
        let n = coefficients(20.0, m, &mut a, &mut b).unwrap();
        for k in 0..n {
            assert!(Float::abs(a[k].re - a[k].norm_sqr()) < 1e-14, "a_{}", k + 1);
            assert!(Float::abs(b[k].re - b[k].norm_sqr()) < 1e-14, "b_{}", k + 1);
        }
    }
}
