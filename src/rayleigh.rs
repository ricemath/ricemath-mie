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
/// It computes the scattering efficiency in the small-particle limit. Use it when the size parameter is far below one.
///
/// # Usage
///
/// Use it for a sphere with `x` and `|m| x` much smaller than 1, for example below the smallest
/// `x` of [`q_sca`](crate::q_sca) (`2^-20`); otherwise use [`q_sca`](crate::q_sca).
/// `x = 2 pi r n_medium / wavelength` (no unit): finite and greater than 0. `m`: relative to
/// the medium, parts finite and at least 0, `0 < |m| <= 1000`. `f32` and `f64`.
/// A large `x` is accepted without an error, but the dipole approximation does not apply there.
/// Do not give the radius as `x`, or the index of the particle in vacuum as `m` in a medium.
///
/// # Errors
///
/// - [`Error::InvalidInput`] `"x"` when `x` is not finite or not greater than 0.
/// - Then [`Error::InvalidInput`] `"m"` when a part of `m` is not finite or is below 0, or its
///   modulus is 0 or above 1000.
/// - [`Error::NoValue`] when the result is not finite: a pole of `K` (`m^2 + 2 = 0`) or an
///   overflow.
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
/// use ricemath_mie::{Complex, rayleigh_q_sca};
///
/// let m = Complex::real(1.5_f64);
/// let q = rayleigh_q_sca(0.01, m)?;
/// assert!(q > 0.0);
/// // The x^4 law: twice the size gives 16 times the efficiency, exact in binary arithmetic.
/// assert_eq!(rayleigh_q_sca(0.02, m)?, 16.0 * q);
/// # Ok::<(), ricemath_mie::Error>(())
/// ```
///
/// # See also
///
/// - [`q_sca`](crate::q_sca): the full Mie series, with a work slice.
/// - [`rayleigh_q_abs`]: the absorption in the same limit.
/// - [`rayleigh_q_ext`]: scattering plus absorption.
/// - [`size_parameter`](crate::size_parameter): `x` from a radius and a wavelength.
/// - Reading: [Rayleigh scattering](https://en.wikipedia.org/wiki/Rayleigh_scattering) on English Wikipedia.
///
/// # References
///
/// - Method: docs/methods/rayleigh.md, section `rayleigh_q_sca` (kind: textbook).
/// - Gap: small-sphere formula; the specs name no work for it, so there is no source to read.
pub fn rayleigh_q_sca<T: Float>(x: T, m: Complex<T>) -> Result<T, Error> {
    check_positive("x", x)?;
    check_m(m)?;
    let m2 = m * m;
    let k = Complex::new(m2.re - T::ONE, m2.im) / Complex::new(m2.re + T::TWO, m2.im);
    value(T::from_f64(8.0 / 3.0) * (x * x) * (x * x) * k.norm_sqr())
}

/// Absorption efficiency `4 x Im(K)`, where `K = (m^2 - 1)/(m^2 + 2)`.
/// It computes the absorption efficiency in the small-particle limit. Use it when the size parameter is far below one.
///
/// # Usage
///
/// Use it for a sphere with `x` and `|m| x` much smaller than 1, for example below the smallest
/// `x` of [`q_abs`](crate::q_abs) (`2^-20`); otherwise use [`q_abs`](crate::q_abs).
/// `x = 2 pi r n_medium / wavelength` (no unit): finite and greater than 0. `m`: relative to
/// the medium, parts finite and at least 0, `0 < |m| <= 1000`. `f32` and `f64`.
/// A large `x` is accepted without an error, but the dipole approximation does not apply there.
/// A real index gives no absorption; an absorbing sphere has `m.im > 0`, not a negative one.
///
/// # Errors
///
/// - [`Error::InvalidInput`] `"x"` when `x` is not finite or not greater than 0.
/// - Then [`Error::InvalidInput`] `"m"` when a part of `m` is not finite or is below 0, or its
///   modulus is 0 or above 1000.
/// - [`Error::NoValue`] when the result is not finite: a pole of `K` (`m^2 + 2 = 0`) or an
///   overflow.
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
/// use ricemath_mie::{Complex, rayleigh_q_abs};
///
/// let m = Complex::new(1.5_f64, 0.01);
/// let q = rayleigh_q_abs(0.01, m)?;
/// assert!(q > 0.0);
/// // Linear in x: twice the size gives twice the efficiency, exact in binary arithmetic.
/// assert_eq!(rayleigh_q_abs(0.02, m)?, 2.0 * q);
/// // A real index does not absorb.
/// assert_eq!(rayleigh_q_abs(0.01, Complex::real(1.5_f64))?, 0.0);
/// # Ok::<(), ricemath_mie::Error>(())
/// ```
///
/// # See also
///
/// - [`q_abs`](crate::q_abs): the full Mie series, with a work slice.
/// - [`rayleigh_q_sca`]: the scattering in the same limit.
/// - [`rayleigh_q_ext`]: scattering plus absorption.
/// - [`cross_section`](crate::cross_section): the area from this efficiency.
/// - Reading: [Rayleigh scattering](https://en.wikipedia.org/wiki/Rayleigh_scattering) on English Wikipedia.
///
/// # References
///
/// - Method: docs/methods/rayleigh.md, section `rayleigh_q_abs` (kind: textbook).
/// - Gap: small-sphere formula; the specs name no work for it, so there is no source to read.
pub fn rayleigh_q_abs<T: Float>(x: T, m: Complex<T>) -> Result<T, Error> {
    check_positive("x", x)?;
    check_m(m)?;
    let m2 = m * m;
    let k = Complex::new(m2.re - T::ONE, m2.im) / Complex::new(m2.re + T::TWO, m2.im);
    value(T::from_f64(4.0) * x * k.im)
}

/// Extinction efficiency `(8/3) x^4 |K|^2 + 4 x Im(K)` for `K = (m^2 - 1)/(m^2 + 2)`.
/// It computes the extinction efficiency in the small-particle limit. Use it when the size parameter is far below one.
///
/// # Usage
///
/// Use it for a sphere with `x` and `|m| x` much smaller than 1, for example below the smallest
/// `x` of [`q_ext`](crate::q_ext) (`2^-20`); otherwise use [`q_ext`](crate::q_ext).
/// `x = 2 pi r n_medium / wavelength` (no unit): finite and greater than 0. `m`: relative to
/// the medium, parts finite and at least 0, `0 < |m| <= 1000`. `f32` and `f64`.
/// A large `x` is accepted without an error, but the dipole approximation does not apply there.
/// This is scattering plus absorption: do not add either one to it again.
///
/// # Errors
///
/// - [`Error::InvalidInput`] `"x"` when `x` is not finite or not greater than 0.
/// - Then [`Error::InvalidInput`] `"m"` when a part of `m` is not finite or is below 0, or its
///   modulus is 0 or above 1000.
/// - [`Error::NoValue`] when the result is not finite: a pole of `K` (`m^2 + 2 = 0`) or an
///   overflow.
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
/// use ricemath_mie::{Complex, rayleigh_q_abs, rayleigh_q_ext, rayleigh_q_sca};
///
/// let (x, m) = (0.01_f64, Complex::new(1.5, 0.01));
/// let q = rayleigh_q_ext(x, m)?;
/// assert_eq!(q, rayleigh_q_sca(x, m)? + rayleigh_q_abs(x, m)?);
/// # Ok::<(), ricemath_mie::Error>(())
/// ```
///
/// # See also
///
/// - [`q_ext`](crate::q_ext): the full Mie series, with a work slice.
/// - [`rayleigh_q_sca`]: the scattering part only.
/// - [`rayleigh_q_abs`]: the absorption part only.
/// - [`cross_section`](crate::cross_section): the area from this efficiency.
/// - Reading: [Rayleigh scattering](https://en.wikipedia.org/wiki/Rayleigh_scattering) on English Wikipedia.
///
/// # References
///
/// - Method: docs/methods/rayleigh.md, section `rayleigh_q_ext` (kind: textbook).
/// - Gap: small-sphere formula; the specs name no work for it, so there is no source to read.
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
/// It computes the backscattering efficiency in the small-particle limit. Use it for lidar with very small particles.
///
/// # Usage
///
/// Use it for a sphere with `x` and `|m| x` much smaller than 1, when you need the power
/// scattered straight back. `x = 2 pi r n_medium / wavelength` (no unit): finite and greater
/// than 0. `m`: relative to the medium, parts finite and at least 0, `0 < |m| <= 1000`.
/// `f32` and `f64`. It is 1.5 times [`rayleigh_q_sca`] in this limit.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for invalid `x` or `m`, and [`Error::NoValue`] when the
/// formula has a pole or produces a non-finite result.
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
/// use ricemath_mie::rayleigh::{rayleigh_q_back, rayleigh_q_sca};
///
/// let m = Complex::new(1.5_f64, 0.01);
/// let back = rayleigh_q_back(0.01, m)?;
/// let sca = rayleigh_q_sca(0.01, m)?;
/// assert!((back - 1.5 * sca).abs() <= 8.0 * f64::EPSILON * back);
/// # Ok::<(), ricemath_mie::Error>(())
/// ```
///
/// # See also
///
/// - [`rayleigh_q_sca`]: the scattering over all angles.
/// - [`rayleigh_q_ext`]: scattering plus absorption.
/// - Reading: [Rayleigh scattering](https://en.wikipedia.org/wiki/Rayleigh_scattering) on English Wikipedia.
///
/// # References
///
/// - Method: docs/methods/rayleigh.md, section `rayleigh_q_back` (kind: textbook).
/// - Gap: small-sphere formula; the specs name no work for it, so there is no source to read.
pub fn rayleigh_q_back<T: Float>(x: T, m: Complex<T>) -> Result<T, Error> {
    check_positive("x", x)?;
    check_m(m)?;
    let m2 = m * m;
    let k = Complex::new(m2.re - T::ONE, m2.im) / Complex::new(m2.re + T::TWO, m2.im);
    let x2 = x * x;
    value(T::from_f64(4.0) * x2 * x2 * k.norm_sqr())
}

/// Extinction efficiency through second order in `x` for a small sphere.
/// It computes the extinction efficiency with a second-order correction. Use it when the plain Rayleigh value is too rough.
///
/// # Usage
///
/// Use it for a sphere with `x` small but not negligible, when the leading term of
/// [`rayleigh_q_ext`] is too coarse: it adds the first `x^2` correction to the absorption part.
/// `x = 2 pi r n_medium / wavelength` (no unit): finite and greater than 0. `m`: relative to
/// the medium, parts finite and at least 0, `0 < |m| <= 1000`. `f32` and `f64`.
/// For a large `x` use [`q_ext`](crate::q_ext).
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for invalid `x` or `m`, and [`Error::NoValue`] when the
/// formula has a pole or produces a non-finite result.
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
/// use ricemath_mie::rayleigh::{rayleigh_q_ext, rayleigh_q_ext_second_order};
///
/// // For a small x the correction is tiny, so both results agree to a relative 1e-3.
/// let m = Complex::new(1.5_f64, 0.01);
/// let leading = rayleigh_q_ext(0.01, m)?;
/// let second = rayleigh_q_ext_second_order(0.01, m)?;
/// assert!(((second - leading) / leading).abs() < 1.0e-3);
/// # Ok::<(), ricemath_mie::Error>(())
/// ```
///
/// # See also
///
/// - [`rayleigh_q_ext`]: the leading term only.
/// - [`q_ext`](crate::q_ext): the full Mie series, with a work slice.
/// - Reading: [Rayleigh scattering](https://en.wikipedia.org/wiki/Rayleigh_scattering) on English Wikipedia.
///
/// # References
///
/// - Method: docs/methods/rayleigh.md, section `rayleigh_q_ext_second_order` (kind: textbook).
/// - Gap: small-sphere formula; the specs name no work for it, so there is no source to read.
pub fn rayleigh_q_ext_second_order<T: Float>(x: T, m: Complex<T>) -> Result<T, Error> {
    check_positive("x", x)?;
    check_m(m)?;
    let m2 = m * m;
    let k = Complex::new(m2.re - T::ONE, m2.im) / Complex::new(m2.re + T::TWO, m2.im);
    let m4 = m2 * m2;
    let numerator = k * (m4 + m2.scale(T::from_f64(27.0)) + Complex::real(T::from_f64(38.0)));
    let denominator = Complex::new(T::TWO * m2.re + T::from_f64(3.0), T::TWO * m2.im);
    let correction =
        Complex::real(T::ONE) + (numerator / denominator).scale((x * x) / T::from_f64(15.0));
    let leading = (k * correction).im * (T::from_f64(4.0) * x);
    let scattering = (k * k).re * (T::from_f64(8.0 / 3.0) * (x * x) * (x * x));
    value(leading + scattering)
}

// ---- Uncertain forms (see `crate::uncertain`) ----

use crate::uncertain::{
    Measured, Propagated, Uncertain, UncertainError, check_std_devs, make, near_limit, read_corr,
    to_f64s, warn,
};

type C64 = Complex<f64>;

fn c_mul_re(a: C64, b: C64) -> f64 {
    a.re * b.re - a.im * b.im
}

/// The `near_limit` warning of the inputs `x`, `m_re` and `m_im`, and of the modulus of `m`.
fn rayleigh_near(v: &[f64; 3], u: &[f64; 3]) -> Option<crate::uncertain::Warning> {
    let modulus = libm::hypot(v[1], v[2]);
    let modulus_sd = libm::hypot(u[1], u[2]);
    if near_limit(v[0], u[0], Some(0.0), None, true) {
        Some(warn("x"))
    } else if near_limit(v[1], u[1], Some(0.0), None, false) {
        Some(warn("m_re"))
    } else if near_limit(v[2], u[2], Some(0.0), None, false) {
        Some(warn("m_im"))
    } else if near_limit(
        modulus,
        modulus_sd,
        None,
        Some(crate::error::MAX_INDEX_MODULUS),
        false,
    ) {
        Some(warn("m"))
    } else {
        None
    }
}

/// Exact gradient `[d/dx, d/d(m_re), d/d(m_im)]` of the output `kind` in `f64`.
///
/// With `w = m^2` and `K = (w - 1) / (w + 2)` we have `dK/dw = 3 / (w + 2)^2`, `dw/d(m_re) = 2 m` and
/// `dw/d(m_im) = 2 i m`. Both Smith division branches give the same rational function, so the
/// seams S1 and S2 of `docs/uncertainty-scope.md` have a value step of 0 and equal slopes.
fn rayleigh_gradient(kind: u8, x: f64, a: f64, b: f64) -> [f64; 3] {
    let m = C64::new(a, b);
    let w = m * m;
    let den = C64::new(w.re + 2.0, w.im);
    let k = C64::new(w.re - 1.0, w.im) / den;
    let dk_dw = C64::new(3.0, 0.0) / (den * den);
    // d w / d theta for theta = m_re and m_im.
    let wa = m.scale(2.0);
    let wb = C64::new(-wa.im, wa.re);
    let ka = dk_dw * wa;
    let kb = dk_dw * wb;
    let k2 = k.norm_sqr();
    let dk2 = |d: C64| 2.0 * (k.re * d.re + k.im * d.im);
    let x2 = x * x;
    let x3 = x2 * x;
    let x4 = x2 * x2;
    match kind {
        0 => [
            32.0 / 3.0 * x3 * k2,
            8.0 / 3.0 * x4 * dk2(ka),
            8.0 / 3.0 * x4 * dk2(kb),
        ],
        1 => [4.0 * k.im, 4.0 * x * ka.im, 4.0 * x * kb.im],
        2 => [
            32.0 / 3.0 * x3 * k2 + 4.0 * k.im,
            8.0 / 3.0 * x4 * dk2(ka) + 4.0 * x * ka.im,
            8.0 / 3.0 * x4 * dk2(kb) + 4.0 * x * kb.im,
        ],
        3 => [16.0 * x3 * k2, 4.0 * x4 * dk2(ka), 4.0 * x4 * dk2(kb)],
        _ => {
            let w2 = w * w;
            let p = w2 + w.scale(27.0) + C64::real(38.0);
            let dp = |dw: C64| (w.scale(2.0) + C64::real(27.0)) * dw;
            let n = k * p;
            let d = C64::new(2.0 * w.re + 3.0, 2.0 * w.im);
            let q = n / d;
            let dq = |dkk: C64, dw: C64| {
                let dn = dkk * p + k * dp(dw);
                let dd = dw.scale(2.0);
                (dn * d - n * dd) / (d * d)
            };
            let c = C64::real(1.0) + q.scale(x2 / 15.0);
            let dc_x = q.scale(2.0 * x / 15.0);
            let dc_a = dq(ka, wa).scale(x2 / 15.0);
            let dc_b = dq(kb, wb).scale(x2 / 15.0);
            let kc = k * c;
            let k_sq_re = c_mul_re(k, k);
            let dsq = |dkk: C64| 2.0 * c_mul_re(k, dkk);
            [
                4.0 * kc.im + 4.0 * x * (k * dc_x).im + 32.0 / 3.0 * x3 * k_sq_re,
                4.0 * x * (ka * c + k * dc_a).im + 8.0 / 3.0 * x4 * dsq(ka),
                4.0 * x * (kb * c + k * dc_b).im + 8.0 / 3.0 * x4 * dsq(kb),
            ]
        }
    }
}

/// `rayleigh_q_sca` with a standard deviation: the value is the plain result, bit for bit.
///
/// # Usage
///
/// Use it when the inputs are measured numbers with a standard deviation; the plain call needs none.
///
/// `x`, `m_re` and `m_im` are measured numbers in the order of [`rayleigh_q_sca`] (the index `m` is split
/// into its real and imaginary part). The result carries a `near_limit` warning, naming the input,
/// when a nominal value plus or minus 2 standard deviations leaves its range (`x` above 0, `m_re`
/// and `m_im` at least 0, the modulus of `m` at most 1000). The two Smith division seams of the
/// complex division give the same rational function on both sides, so the value step is 0 and no
/// output is unavailable.
///
/// # Errors
///
/// [`UncertainError::Plain`] with the error of [`rayleigh_q_sca`]; [`UncertainError::Unavailable`] when a
/// derivative is not finite.
///
/// # Precision
///
/// For `f32` the value is the plain result, bit for bit; the derivatives run in `f64` and are rounded once to `f32`.
///
/// # Examples
///
/// ```
/// use ricemath_mie::Complex;
/// use ricemath_mie::rayleigh::{rayleigh_q_sca, rayleigh_q_sca_u};
/// use ricemath_mie::uncertain::Measured;
///
/// let r = rayleigh_q_sca_u(
///     Measured::new(0.1_f64, 0.001)?,
///     Measured::new(1.5, 0.01)?,
///     Measured::exact(0.01),
/// )?;
/// let plain = rayleigh_q_sca(0.1_f64, Complex::new(1.5, 0.01))?;
/// assert_eq!(r.value.to_bits(), plain.to_bits());
/// assert!(r.std_dev > 0.0);
/// # Ok::<(), ricemath_mie::uncertain::UncertainError>(())
/// ```
///
/// # See also
///
/// - [`rayleigh_q_sca`]: the plain call.
///
/// # References
///
/// - Same method as `rayleigh_q_sca`; see its sources.
/// - Gap: same as `rayleigh_q_sca`, which is in the gap list.
pub fn rayleigh_q_sca_u<T: Float>(
    x: Measured<T>,
    m_re: Measured<T>,
    m_im: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let p = rayleigh_q_sca_propagate(
        [x.value(), m_re.value(), m_im.value()],
        [x.std_dev(), m_re.std_dev(), m_im.std_dev()],
        None,
    )?;
    Ok(p.output)
}

/// `rayleigh_q_sca` with arrays (`x`, `m_re`, `m_im`), an optional correlation matrix, and the full gradient.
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
/// use ricemath_mie::rayleigh::rayleigh_q_sca_propagate;
///
/// let p = rayleigh_q_sca_propagate([0.1_f64, 1.5, 0.01], [0.0; 3], None)?;
/// assert_eq!(p.output.std_dev, 0.0);
/// assert!(p.gradient[0] > 0.0);
/// # Ok::<(), ricemath_mie::uncertain::UncertainError>(())
/// ```
///
/// # See also
///
/// - [`rayleigh_q_sca`]: the plain call.
///
/// # References
///
/// - Same method as `rayleigh_q_sca`; see its sources.
/// - Gap: same as `rayleigh_q_sca`, which is in the gap list.
pub fn rayleigh_q_sca_propagate<T: Float>(
    values: [T; 3],
    std_devs: [T; 3],
    correlation: Option<&[[T; 3]; 3]>,
) -> Result<Propagated<T, 3>, UncertainError> {
    const NAMES: [&str; 3] = ["x", "m_re", "m_im"];
    check_std_devs(&std_devs, &NAMES)?;
    let r = read_corr(correlation)?;
    let v = rayleigh_q_sca(values[0], Complex::new(values[1], values[2]))?;
    let f = to_f64s(&values);
    let u = to_f64s(&std_devs);
    let grad = rayleigh_gradient(0, f[0], f[1], f[2]);
    make(v, grad, &std_devs, &r, rayleigh_near(&f, &u))
}

/// `rayleigh_q_abs` with a standard deviation: the value is the plain result, bit for bit.
///
/// # Usage
///
/// Use it when the inputs are measured numbers with a standard deviation; the plain call needs none.
///
/// `x`, `m_re` and `m_im` are measured numbers in the order of [`rayleigh_q_abs`] (the index `m` is split
/// into its real and imaginary part). The result carries a `near_limit` warning, naming the input,
/// when a nominal value plus or minus 2 standard deviations leaves its range (`x` above 0, `m_re`
/// and `m_im` at least 0, the modulus of `m` at most 1000). The two Smith division seams of the
/// complex division give the same rational function on both sides, so the value step is 0 and no
/// output is unavailable.
///
/// # Errors
///
/// [`UncertainError::Plain`] with the error of [`rayleigh_q_abs`]; [`UncertainError::Unavailable`] when a
/// derivative is not finite.
///
/// # Precision
///
/// For `f32` the value is the plain result, bit for bit; the derivatives run in `f64` and are rounded once to `f32`.
///
/// # Examples
///
/// ```
/// use ricemath_mie::Complex;
/// use ricemath_mie::rayleigh::{rayleigh_q_abs, rayleigh_q_abs_u};
/// use ricemath_mie::uncertain::Measured;
///
/// let r = rayleigh_q_abs_u(
///     Measured::new(0.1_f64, 0.001)?,
///     Measured::new(1.5, 0.01)?,
///     Measured::exact(0.01),
/// )?;
/// let plain = rayleigh_q_abs(0.1_f64, Complex::new(1.5, 0.01))?;
/// assert_eq!(r.value.to_bits(), plain.to_bits());
/// assert!(r.std_dev > 0.0);
/// # Ok::<(), ricemath_mie::uncertain::UncertainError>(())
/// ```
///
/// # See also
///
/// - [`rayleigh_q_abs`]: the plain call.
///
/// # References
///
/// - Same method as `rayleigh_q_abs`; see its sources.
/// - Gap: same as `rayleigh_q_abs`, which is in the gap list.
pub fn rayleigh_q_abs_u<T: Float>(
    x: Measured<T>,
    m_re: Measured<T>,
    m_im: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let p = rayleigh_q_abs_propagate(
        [x.value(), m_re.value(), m_im.value()],
        [x.std_dev(), m_re.std_dev(), m_im.std_dev()],
        None,
    )?;
    Ok(p.output)
}

/// `rayleigh_q_abs` with arrays (`x`, `m_re`, `m_im`), an optional correlation matrix, and the full gradient.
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
/// use ricemath_mie::rayleigh::rayleigh_q_abs_propagate;
///
/// let p = rayleigh_q_abs_propagate([0.1_f64, 1.5, 0.01], [0.0; 3], None)?;
/// assert_eq!(p.output.std_dev, 0.0);
/// assert!(p.gradient[0] > 0.0);
/// # Ok::<(), ricemath_mie::uncertain::UncertainError>(())
/// ```
///
/// # See also
///
/// - [`rayleigh_q_abs`]: the plain call.
///
/// # References
///
/// - Same method as `rayleigh_q_abs`; see its sources.
/// - Gap: same as `rayleigh_q_abs`, which is in the gap list.
pub fn rayleigh_q_abs_propagate<T: Float>(
    values: [T; 3],
    std_devs: [T; 3],
    correlation: Option<&[[T; 3]; 3]>,
) -> Result<Propagated<T, 3>, UncertainError> {
    const NAMES: [&str; 3] = ["x", "m_re", "m_im"];
    check_std_devs(&std_devs, &NAMES)?;
    let r = read_corr(correlation)?;
    let v = rayleigh_q_abs(values[0], Complex::new(values[1], values[2]))?;
    let f = to_f64s(&values);
    let u = to_f64s(&std_devs);
    let grad = rayleigh_gradient(1, f[0], f[1], f[2]);
    make(v, grad, &std_devs, &r, rayleigh_near(&f, &u))
}

/// `rayleigh_q_ext` with a standard deviation: the value is the plain result, bit for bit.
///
/// # Usage
///
/// Use it when the inputs are measured numbers with a standard deviation; the plain call needs none.
///
/// `x`, `m_re` and `m_im` are measured numbers in the order of [`rayleigh_q_ext`] (the index `m` is split
/// into its real and imaginary part). The result carries a `near_limit` warning, naming the input,
/// when a nominal value plus or minus 2 standard deviations leaves its range (`x` above 0, `m_re`
/// and `m_im` at least 0, the modulus of `m` at most 1000). The two Smith division seams of the
/// complex division give the same rational function on both sides, so the value step is 0 and no
/// output is unavailable.
///
/// # Errors
///
/// [`UncertainError::Plain`] with the error of [`rayleigh_q_ext`]; [`UncertainError::Unavailable`] when a
/// derivative is not finite.
///
/// # Precision
///
/// For `f32` the value is the plain result, bit for bit; the derivatives run in `f64` and are rounded once to `f32`.
///
/// # Examples
///
/// ```
/// use ricemath_mie::Complex;
/// use ricemath_mie::rayleigh::{rayleigh_q_ext, rayleigh_q_ext_u};
/// use ricemath_mie::uncertain::Measured;
///
/// let r = rayleigh_q_ext_u(
///     Measured::new(0.1_f64, 0.001)?,
///     Measured::new(1.5, 0.01)?,
///     Measured::exact(0.01),
/// )?;
/// let plain = rayleigh_q_ext(0.1_f64, Complex::new(1.5, 0.01))?;
/// assert_eq!(r.value.to_bits(), plain.to_bits());
/// assert!(r.std_dev > 0.0);
/// # Ok::<(), ricemath_mie::uncertain::UncertainError>(())
/// ```
///
/// # See also
///
/// - [`rayleigh_q_ext`]: the plain call.
///
/// # References
///
/// - Same method as `rayleigh_q_ext`; see its sources.
/// - Gap: same as `rayleigh_q_ext`, which is in the gap list.
pub fn rayleigh_q_ext_u<T: Float>(
    x: Measured<T>,
    m_re: Measured<T>,
    m_im: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let p = rayleigh_q_ext_propagate(
        [x.value(), m_re.value(), m_im.value()],
        [x.std_dev(), m_re.std_dev(), m_im.std_dev()],
        None,
    )?;
    Ok(p.output)
}

/// `rayleigh_q_ext` with arrays (`x`, `m_re`, `m_im`), an optional correlation matrix, and the full gradient.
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
/// use ricemath_mie::rayleigh::rayleigh_q_ext_propagate;
///
/// let p = rayleigh_q_ext_propagate([0.1_f64, 1.5, 0.01], [0.0; 3], None)?;
/// assert_eq!(p.output.std_dev, 0.0);
/// assert!(p.gradient[0] > 0.0);
/// # Ok::<(), ricemath_mie::uncertain::UncertainError>(())
/// ```
///
/// # See also
///
/// - [`rayleigh_q_ext`]: the plain call.
///
/// # References
///
/// - Same method as `rayleigh_q_ext`; see its sources.
/// - Gap: same as `rayleigh_q_ext`, which is in the gap list.
pub fn rayleigh_q_ext_propagate<T: Float>(
    values: [T; 3],
    std_devs: [T; 3],
    correlation: Option<&[[T; 3]; 3]>,
) -> Result<Propagated<T, 3>, UncertainError> {
    const NAMES: [&str; 3] = ["x", "m_re", "m_im"];
    check_std_devs(&std_devs, &NAMES)?;
    let r = read_corr(correlation)?;
    let v = rayleigh_q_ext(values[0], Complex::new(values[1], values[2]))?;
    let f = to_f64s(&values);
    let u = to_f64s(&std_devs);
    let grad = rayleigh_gradient(2, f[0], f[1], f[2]);
    make(v, grad, &std_devs, &r, rayleigh_near(&f, &u))
}

/// `rayleigh_q_back` with a standard deviation: the value is the plain result, bit for bit.
///
/// # Usage
///
/// Use it when the inputs are measured numbers with a standard deviation; the plain call needs none.
///
/// `x`, `m_re` and `m_im` are measured numbers in the order of [`rayleigh_q_back`] (the index `m` is split
/// into its real and imaginary part). The result carries a `near_limit` warning, naming the input,
/// when a nominal value plus or minus 2 standard deviations leaves its range (`x` above 0, `m_re`
/// and `m_im` at least 0, the modulus of `m` at most 1000). The two Smith division seams of the
/// complex division give the same rational function on both sides, so the value step is 0 and no
/// output is unavailable.
///
/// # Errors
///
/// [`UncertainError::Plain`] with the error of [`rayleigh_q_back`]; [`UncertainError::Unavailable`] when a
/// derivative is not finite.
///
/// # Precision
///
/// For `f32` the value is the plain result, bit for bit; the derivatives run in `f64` and are rounded once to `f32`.
///
/// # Examples
///
/// ```
/// use ricemath_mie::Complex;
/// use ricemath_mie::rayleigh::{rayleigh_q_back, rayleigh_q_back_u};
/// use ricemath_mie::uncertain::Measured;
///
/// let r = rayleigh_q_back_u(
///     Measured::new(0.1_f64, 0.001)?,
///     Measured::new(1.5, 0.01)?,
///     Measured::exact(0.01),
/// )?;
/// let plain = rayleigh_q_back(0.1_f64, Complex::new(1.5, 0.01))?;
/// assert_eq!(r.value.to_bits(), plain.to_bits());
/// assert!(r.std_dev > 0.0);
/// # Ok::<(), ricemath_mie::uncertain::UncertainError>(())
/// ```
///
/// # See also
///
/// - [`rayleigh_q_back`]: the plain call.
///
/// # References
///
/// - Same method as `rayleigh_q_back`; see its sources.
/// - Gap: same as `rayleigh_q_back`, which is in the gap list.
pub fn rayleigh_q_back_u<T: Float>(
    x: Measured<T>,
    m_re: Measured<T>,
    m_im: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let p = rayleigh_q_back_propagate(
        [x.value(), m_re.value(), m_im.value()],
        [x.std_dev(), m_re.std_dev(), m_im.std_dev()],
        None,
    )?;
    Ok(p.output)
}

/// `rayleigh_q_back` with arrays (`x`, `m_re`, `m_im`), an optional correlation matrix, and the full gradient.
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
/// use ricemath_mie::rayleigh::rayleigh_q_back_propagate;
///
/// let p = rayleigh_q_back_propagate([0.1_f64, 1.5, 0.01], [0.0; 3], None)?;
/// assert_eq!(p.output.std_dev, 0.0);
/// assert!(p.gradient[0] > 0.0);
/// # Ok::<(), ricemath_mie::uncertain::UncertainError>(())
/// ```
///
/// # See also
///
/// - [`rayleigh_q_back`]: the plain call.
///
/// # References
///
/// - Same method as `rayleigh_q_back`; see its sources.
/// - Gap: same as `rayleigh_q_back`, which is in the gap list.
pub fn rayleigh_q_back_propagate<T: Float>(
    values: [T; 3],
    std_devs: [T; 3],
    correlation: Option<&[[T; 3]; 3]>,
) -> Result<Propagated<T, 3>, UncertainError> {
    const NAMES: [&str; 3] = ["x", "m_re", "m_im"];
    check_std_devs(&std_devs, &NAMES)?;
    let r = read_corr(correlation)?;
    let v = rayleigh_q_back(values[0], Complex::new(values[1], values[2]))?;
    let f = to_f64s(&values);
    let u = to_f64s(&std_devs);
    let grad = rayleigh_gradient(3, f[0], f[1], f[2]);
    make(v, grad, &std_devs, &r, rayleigh_near(&f, &u))
}

/// `rayleigh_q_ext_second_order` with a standard deviation: the value is the plain result, bit for bit.
///
/// # Usage
///
/// Use it when the inputs are measured numbers with a standard deviation; the plain call needs none.
///
/// `x`, `m_re` and `m_im` are measured numbers in the order of [`rayleigh_q_ext_second_order`] (the index `m` is split
/// into its real and imaginary part). The result carries a `near_limit` warning, naming the input,
/// when a nominal value plus or minus 2 standard deviations leaves its range (`x` above 0, `m_re`
/// and `m_im` at least 0, the modulus of `m` at most 1000). The two Smith division seams of the
/// complex division give the same rational function on both sides, so the value step is 0 and no
/// output is unavailable.
///
/// # Errors
///
/// [`UncertainError::Plain`] with the error of [`rayleigh_q_ext_second_order`]; [`UncertainError::Unavailable`] when a
/// derivative is not finite.
///
/// # Precision
///
/// For `f32` the value is the plain result, bit for bit; the derivatives run in `f64` and are rounded once to `f32`.
///
/// # Examples
///
/// ```
/// use ricemath_mie::Complex;
/// use ricemath_mie::rayleigh::{rayleigh_q_ext_second_order, rayleigh_q_ext_second_order_u};
/// use ricemath_mie::uncertain::Measured;
///
/// let r = rayleigh_q_ext_second_order_u(
///     Measured::new(0.1_f64, 0.001)?,
///     Measured::new(1.5, 0.01)?,
///     Measured::exact(0.01),
/// )?;
/// let plain = rayleigh_q_ext_second_order(0.1_f64, Complex::new(1.5, 0.01))?;
/// assert_eq!(r.value.to_bits(), plain.to_bits());
/// assert!(r.std_dev > 0.0);
/// # Ok::<(), ricemath_mie::uncertain::UncertainError>(())
/// ```
///
/// # See also
///
/// - [`rayleigh_q_ext_second_order`]: the plain call.
///
/// # References
///
/// - Same method as `rayleigh_q_ext_second_order`; see its sources.
/// - Gap: same as `rayleigh_q_ext_second_order`, which is in the gap list.
pub fn rayleigh_q_ext_second_order_u<T: Float>(
    x: Measured<T>,
    m_re: Measured<T>,
    m_im: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let p = rayleigh_q_ext_second_order_propagate(
        [x.value(), m_re.value(), m_im.value()],
        [x.std_dev(), m_re.std_dev(), m_im.std_dev()],
        None,
    )?;
    Ok(p.output)
}

/// `rayleigh_q_ext_second_order` with arrays (`x`, `m_re`, `m_im`), an optional correlation matrix, and the full gradient.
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
/// use ricemath_mie::rayleigh::rayleigh_q_ext_second_order_propagate;
///
/// let p = rayleigh_q_ext_second_order_propagate([0.1_f64, 1.5, 0.01], [0.0; 3], None)?;
/// assert_eq!(p.output.std_dev, 0.0);
/// assert!(p.gradient[0] > 0.0);
/// # Ok::<(), ricemath_mie::uncertain::UncertainError>(())
/// ```
///
/// # See also
///
/// - [`rayleigh_q_ext_second_order`]: the plain call.
///
/// # References
///
/// - Same method as `rayleigh_q_ext_second_order`; see its sources.
/// - Gap: same as `rayleigh_q_ext_second_order`, which is in the gap list.
pub fn rayleigh_q_ext_second_order_propagate<T: Float>(
    values: [T; 3],
    std_devs: [T; 3],
    correlation: Option<&[[T; 3]; 3]>,
) -> Result<Propagated<T, 3>, UncertainError> {
    const NAMES: [&str; 3] = ["x", "m_re", "m_im"];
    check_std_devs(&std_devs, &NAMES)?;
    let r = read_corr(correlation)?;
    let v = rayleigh_q_ext_second_order(values[0], Complex::new(values[1], values[2]))?;
    let f = to_f64s(&values);
    let u = to_f64s(&std_devs);
    let grad = rayleigh_gradient(4, f[0], f[1], f[2]);
    make(v, grad, &std_devs, &r, rayleigh_near(&f, &u))
}

#[rustfmt::skip]
#[path = "generated/rayleigh.rs"]
mod forms;
pub use forms::*;
