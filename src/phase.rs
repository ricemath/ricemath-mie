//! The phase function and the degree of linear polarization of the light that a sphere
//! scatters at a scattering angle.
//!
//! Status: implemented. Row `PHASE-FUNCTION-AND-POLARIZATION` writes this module and its test
//! file `tests/phase.rs`, and sets `status: implemented` in `spec/phase.yaml`.
//!
//! Function signatures (the spec file holds the formula, the
//! input rules, the citations and the routes):
//!
//! ```text
//! pub fn phase_function<T: Float>(x: T, m: Complex<T>, mu: T, work: &mut [Complex<T>]) -> Result<T, Error>
//! pub fn linear_polarization<T: Float>(x: T, m: Complex<T>, mu: T, work: &mut [Complex<T>]) -> Result<T, Error>
//! ```
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`, the functions of the same
//! names (`a1 = x`, `a2 = m_re`, `a3 = m_im`, `a4 = mu`).
//!
//! Inputs and errors: `let (s1, s2) = crate::amplitude::amplitudes(x, m, mu, work)?;` (it
//! checks `x`, `m`, `mu`, `work` in this order). Each result goes through
//! `crate::error::value`.
//!
//! Definitions (design point C8 of `PLAN.md`): the phase function is normalized so that its
//! integral over all directions (4 pi steradians) is 1, for unpolarized incident light; the
//! degree of linear polarization is `-S12 / S11` (positive when the scattered light is
//! polarized at right angles to the scattering plane).
//!
//! Method (`tools/oracle/mirror.py`, function `angle`), with `i1 = s1.norm_sqr()`,
//! `i2 = s2.norm_sqr()`, `n = crate::coefficients::terms(x)?` and
//! `let (_, s_sca) = crate::efficiency::sums(work.get(..n).ok_or(Error::InvalidInput { name: "work", reason: "is shorter than the stated rule (see work_len)" })?, work.get(n..2 * n).ok_or(Error::InvalidInput { name: "work", reason: "is shorter than the stated rule (see work_len)" })?);`:
//!
//! ```text
//! phase_function      = (i1 + i2) / (T::from_f64(4.0) * T::PI * s_sca)
//! linear_polarization = (i1 - i2) / (i1 + i2)
//! ```

use crate::complex::Complex;
use crate::error::{Error, value};
use crate::float::Float;

/// The phase function `p(mu) = (|S1|^2 + |S2|^2) / (4 pi s_sca)`, where
/// `s_sca = sum (2n+1)(|a_n|^2 + |b_n|^2)`. Its integral over the sphere is 1.
/// It computes how much light goes to one angle. Use it for radiative transfer and rendering.
///
/// Inputs are checked in order: finite `x` in `[2^-20, 1e4]`; finite,
/// nonnegative parts of `m` with `0 < |m| <= 1000`; finite `mu` in `[-1, 1]`;
/// then at least `crate::coefficients::work_len(x)` complex elements in `work`.
///
/// # Usage
///
/// Use for the angular intensity normalized so that its integral over the sphere is 1; use [`linear_polarization`] for polarization.
/// `x` is the size parameter `2 pi r / wavelength`, in `[2^-20, 1e4]`; `m` is the relative index, both parts finite and at least 0, `0 < |m| <= 1000`; `work` needs `work_len(x)` elements.
/// `mu` is the cosine of the scattering angle in `[-1, 1]` (not the angle in degrees or radians).
/// Use `f64` by default; `f32` is accepted but has lower accuracy.
/// Common mistake: passing an angle in degrees as `mu`.
///
/// # Errors
///
/// [`Error::InvalidInput`] names the first invalid input (`"x"`, `"m"`, `"mu"`,
/// or `"work"`). [`Error::NoValue`] means a computed amplitude or result is not
/// finite, including when zero scattering makes the normalization undefined.
///
/// # Precision
///
/// For `f32` every operation runs in `f32`: constants are rounded once to `f32`, sums run in ascending
/// term order, and each transcendental call is the `f32` function of `libm`. Nothing is promoted to `f64`.
/// For `f64` the same steps run in `f64`. Results are bit-identical on every platform.
///
/// # Examples
///
/// At a right angle, a small nonabsorbing sphere approaches `3 / (16 pi)`.
///
/// ```
/// use ricemath_mie::{Complex, coefficients::work_len};
/// let x = 1e-3_f64;
/// let mut work = vec![Complex::default(); work_len(x).unwrap()];
/// let p = ricemath_mie::phase::phase_function(
///     x, Complex::new(1.5, 0.0), 0.0, &mut work,
/// ).unwrap();
/// let limit = 3.0 / (16.0 * core::f64::consts::PI);
/// assert!((p - limit).abs() < 1e-5);
/// ```
///
/// # See also
///
/// - [`linear_polarization`]: the polarization at the same angle.
/// - [`mueller_s11`](crate::mueller::mueller_s11): the unnormalized intensity.
/// - [`q_sca`](crate::efficiency::q_sca): the normalization.
/// - Reading: [Phase function](https://en.wikipedia.org/wiki/Phase_function) on English Wikipedia.
///
/// # References
///
/// - Method: docs/methods/phase.md, section `phase_function` (kind: textbook).
/// - Bohren, C. F. (1998), formula; locator: missing; not read.
/// - Wiscombe, W. J. (1980), algorithm; locator: missing; not read.
/// - Gap: the specs name only a work that nobody read; the formula is not traced to a source that was read.
pub fn phase_function<T: Float>(
    x: T,
    m: Complex<T>,
    mu: T,
    work: &mut [Complex<T>],
) -> Result<T, Error> {
    let (s1, s2) = crate::amplitude::amplitudes(x, m, mu, work)?;
    let i1 = s1.norm_sqr();
    let i2 = s2.norm_sqr();
    let n = crate::coefficients::terms(x)?;
    let (_, s_sca) = crate::efficiency::sums(
        work.get(..n).ok_or(Error::InvalidInput {
            name: "work",
            reason: "is shorter than the stated rule (see work_len)",
        })?,
        work.get(n..2 * n).ok_or(Error::InvalidInput {
            name: "work",
            reason: "is shorter than the stated rule (see work_len)",
        })?,
    );
    value((i1 + i2) / (T::from_f64(4.0) * T::PI * s_sca))
}

/// The degree of linear polarization `P(mu) = (|S1|^2 - |S2|^2) / (|S1|^2 + |S2|^2)`.
/// Positive values mean polarization perpendicular to the scattering plane.
/// It computes the degree of linear polarization at one angle. Use it to compare with polarimetry.
///
/// Inputs are checked in order: finite `x` in `[2^-20, 1e4]`; finite,
/// nonnegative parts of `m` with `0 < |m| <= 1000`; finite `mu` in `[-1, 1]`;
/// then at least `crate::coefficients::work_len(x)` complex elements in `work`.
///
/// # Usage
///
/// Use for the degree of linear polarization; use [`phase_function`] for the intensity.
/// `x` is the size parameter `2 pi r / wavelength`, in `[2^-20, 1e4]`; `m` is the relative index, both parts finite and at least 0, `0 < |m| <= 1000`; `work` needs `work_len(x)` elements.
/// `mu` is the cosine of the scattering angle in `[-1, 1]` (not the angle in degrees or radians).
/// Use `f64` by default; `f32` is accepted but has lower accuracy.
/// Edge input: zero intensity gives [`Error::NoValue`].
///
/// # Errors
///
/// [`Error::InvalidInput`] names the first invalid input (`"x"`, `"m"`, `"mu"`,
/// or `"work"`). [`Error::NoValue`] means a computed amplitude or result is not
/// finite, including when zero intensity makes the polarization undefined.
///
/// # Precision
///
/// For `f32` every operation runs in `f32`: constants are rounded once to `f32`, sums run in ascending
/// term order, and each transcendental call is the `f32` function of `libm`. Nothing is promoted to `f64`.
/// For `f64` the same steps run in `f64`. Results are bit-identical on every platform.
///
/// # Examples
///
/// At a right angle, a small nonabsorbing sphere approaches full linear polarization.
///
/// ```
/// use ricemath_mie::{Complex, coefficients::work_len};
/// let x = 1e-3_f64;
/// let mut work = vec![Complex::default(); work_len(x).unwrap()];
/// let p = ricemath_mie::phase::linear_polarization(
///     x, Complex::new(1.5, 0.0), 0.0, &mut work,
/// ).unwrap();
/// assert!((p - 1.0).abs() < 1e-5);
/// ```
///
/// # See also
///
/// - [`phase_function`]: the intensity at the same angle.
/// - [`mueller_s12`](crate::mueller::mueller_s12): the numerator-like element.
/// - [`amplitude_s1`](crate::amplitude::amplitude_s1): the amplitudes it is made from.
/// - Reading: [Polarization (waves)](https://en.wikipedia.org/wiki/Polarization_(waves)) on English Wikipedia.
///
/// # References
///
/// - Method: docs/methods/phase.md, section `linear_polarization` (kind: textbook).
/// - Bohren, C. F. (1998), formula; locator: missing; not read.
/// - Wiscombe, W. J. (1980), algorithm; locator: missing; not read.
/// - Gap: the specs name only a work that nobody read; the formula is not traced to a source that was read.
pub fn linear_polarization<T: Float>(
    x: T,
    m: Complex<T>,
    mu: T,
    work: &mut [Complex<T>],
) -> Result<T, Error> {
    let (s1, s2) = crate::amplitude::amplitudes(x, m, mu, work)?;
    let i1 = s1.norm_sqr();
    let i2 = s2.norm_sqr();
    value((i1 - i2) / (i1 + i2))
}

/// The normalized Henyey-Greenstein phase function, with mean cosine `g`.
/// It computes a simple phase function from the asymmetry g. Use it as a cheap stand-in for a Mie phase function.
///
/// `g` must be finite and strictly between -1 and 1; `mu` must be finite in [-1, 1].
///
/// # Usage
///
/// Use it as a simple model of the angular density of scattered light when you know only the mean
/// cosine `g` of the scattering angle. `g` is in the open interval (-1, 1); `g = 0` is isotropic.
/// `mu` is the cosine of the scattering angle in `[-1, 1]`, not an angle. The density integrates
/// to 1 over the sphere. Supports `f32` and `f64`.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for an invalid `g` or `mu`, or [`Error::NoValue`]
/// if the computed density is not finite.
///
/// # Precision
///
/// For `f32` every operation runs in `f32`: constants are rounded once to `f32`, sums run in ascending
/// term order, and each transcendental call is the `f32` function of `libm`. Nothing is promoted to `f64`.
/// For `f64` the same steps run in `f64`. Results are bit-identical on every platform.
///
/// # Examples
///
/// With `g = 0` the density is isotropic: `1 / (4 pi)`.
///
/// ```
/// use ricemath_mie::phase::henyey_greenstein_phase;
///
/// let p = henyey_greenstein_phase(0.0_f64, 0.3)?;
/// let isotropic = 1.0 / (4.0 * core::f64::consts::PI);
/// assert!((p - isotropic).abs() <= 4.0 * f64::EPSILON);
/// # Ok::<(), ricemath_mie::Error>(())
/// ```
///
/// # See also
///
/// - [`henyey_greenstein_sample`]: draw `mu` from this density.
/// - [`rayleigh_phase`]: the density for a small sphere.
/// - [`phase_function`]: the density for a Mie sphere.
/// - Reading: [Henyey–Greenstein phase function](https://en.wikipedia.org/wiki/Henyey%E2%80%93Greenstein_phase_function) on English Wikipedia.
///
/// # References
///
/// - Method: docs/methods/phase.md, section `henyey_greenstein_phase` (kind: definition).
pub fn henyey_greenstein_phase<T: Float>(g: T, mu: T) -> Result<T, Error> {
    if !g.is_finite() || g <= -T::ONE || g >= T::ONE {
        return Err(Error::InvalidInput {
            name: "g",
            reason: "must be finite and strictly between -1 and 1",
        });
    }
    crate::error::check_mu(mu)?;
    let d = (T::ONE - g) * (T::ONE - g) + T::TWO * g * (T::ONE - mu);
    value((T::ONE - g * g) / (T::from_f64(4.0) * T::PI * d * d.sqrt()))
}

/// Inverse-CDF sample of `mu` for the normalized Henyey-Greenstein phase function.
/// It draws a scattering cosine from a uniform number. Use it in Monte Carlo light transport.
///
/// # Usage
///
/// Use it in a Monte Carlo code to turn a uniform random number `u` in `[0, 1]` into a scattering
/// cosine `mu` in `[-1, 1]` with the density of [`henyey_greenstein_phase`]. `g` is in the open
/// interval (-1, 1). The function draws no random number; you give `u`. `u = 0` gives -1 and
/// `u = 1` gives 1. Supports `f32` and `f64`.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for an invalid `g` or `u`, or [`Error::NoValue`]
/// if the computed sample is not finite.
///
/// # Precision
///
/// For `f32` every operation runs in `f32`: constants are rounded once to `f32`, sums run in ascending
/// term order, and each transcendental call is the `f32` function of `libm`. Nothing is promoted to `f64`.
/// For `f64` the same steps run in `f64`. Results are bit-identical on every platform.
///
/// # Examples
///
/// With `g = 0` the sample is uniform: `mu = 2u - 1`.
///
/// ```
/// use ricemath_mie::phase::henyey_greenstein_sample;
///
/// let mu = henyey_greenstein_sample(0.0_f64, 0.75)?;
/// assert_eq!(mu, 0.5);
/// # Ok::<(), ricemath_mie::Error>(())
/// ```
///
/// # See also
///
/// - [`henyey_greenstein_phase`]: the density that this function samples.
/// - [`rayleigh_phase_sample`]: the sample for a small sphere.
/// - Reading: [Henyey–Greenstein phase function](https://en.wikipedia.org/wiki/Henyey%E2%80%93Greenstein_phase_function) on English Wikipedia.
///
/// # References
///
/// - Method: docs/methods/phase.md, section `henyey_greenstein_sample` (kind: derived).
pub fn henyey_greenstein_sample<T: Float>(g: T, u: T) -> Result<T, Error> {
    if !g.is_finite() || g <= -T::ONE || g >= T::ONE {
        return Err(Error::InvalidInput {
            name: "g",
            reason: "must be finite and strictly between -1 and 1",
        });
    }
    if !u.is_finite() || u < T::ZERO || u > T::ONE {
        return Err(Error::InvalidInput {
            name: "u",
            reason: "must be finite and between 0 and 1",
        });
    }
    if u == T::ZERO {
        return Ok(-T::ONE);
    }
    if u == T::ONE {
        return Ok(T::ONE);
    }
    let v = T::TWO * u - T::ONE;
    let g2 = g * g;
    if g.abs() < T::from_f64(0.001) {
        return value(v + T::from_f64(1.5) * g * (T::ONE - v * v));
    }
    let denominator = T::ONE - g + T::TWO * g * u;
    let ratio = (T::ONE - g2) / denominator;
    value((T::ONE + g2 - ratio * ratio) / (T::TWO * g))
}

/// The normalized Rayleigh phase function.
/// It computes the Rayleigh phase function at one cosine. Use it for light scattered by very small particles.
///
/// # Usage
///
/// Use it for the angular density `3 (1 + mu^2) / (16 pi)` of unpolarized light that a sphere much
/// smaller than the wavelength scatters. `mu` is the cosine of the scattering angle in `[-1, 1]`,
/// not an angle. The density integrates to 1 over the sphere. Supports `f32` and `f64`.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for an invalid `mu`, or [`Error::NoValue`] if the
/// computed density is not finite.
///
/// # Precision
///
/// For `f32` every operation runs in `f32`: constants are rounded once to `f32`, sums run in ascending
/// term order, and each transcendental call is the `f32` function of `libm`. Nothing is promoted to `f64`.
/// For `f64` the same steps run in `f64`. Results are bit-identical on every platform.
///
/// # Examples
///
/// At a right angle (`mu = 0`) the density is `3 / (16 pi)`.
///
/// ```
/// use ricemath_mie::phase::rayleigh_phase;
///
/// let p = rayleigh_phase(0.0_f64)?;
/// let expected = 3.0 / (16.0 * core::f64::consts::PI);
/// assert!((p - expected).abs() <= 4.0 * f64::EPSILON);
/// # Ok::<(), ricemath_mie::Error>(())
/// ```
///
/// # See also
///
/// - [`rayleigh_phase_sample`]: draw `mu` from this density.
/// - [`henyey_greenstein_phase`]: a density with a mean cosine `g`.
/// - [`phase_function`]: the density for a Mie sphere.
/// - Reading: [Rayleigh scattering](https://en.wikipedia.org/wiki/Rayleigh_scattering) on English Wikipedia.
///
/// # References
///
/// - Method: docs/methods/phase.md, section `rayleigh_phase` (kind: definition).
pub fn rayleigh_phase<T: Float>(mu: T) -> Result<T, Error> {
    crate::error::check_mu(mu)?;
    let result = T::from_f64(3.0) * (T::ONE + mu * mu) / (T::from_f64(16.0) * T::PI);
    value(result)
}

/// Inverse-CDF sample of `mu` for the normalized Rayleigh phase function.
/// It draws a Rayleigh scattering cosine from a uniform number. Use it in Monte Carlo light transport.
///
/// # Usage
///
/// Use it in a Monte Carlo code to turn a uniform random number `u` in `[0, 1]` into a scattering
/// cosine `mu` in `[-1, 1]` with the density of [`rayleigh_phase`]. The function draws no random
/// number; you give `u`. `u = 0.5` gives 0, and `u = 0` and `u = 1` give the ends -1 and 1.
/// Supports `f32` and `f64`.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for an invalid `u`, or [`Error::NoValue`] if the
/// computed sample is not finite.
///
/// # Precision
///
/// For `f32` every operation runs in `f32`: constants are rounded once to `f32`, sums run in ascending
/// term order, and each transcendental call is the `f32` function of `libm`. Nothing is promoted to `f64`.
/// For `f64` the same steps run in `f64`. Results are bit-identical on every platform.
///
/// # Examples
///
/// The median of the density is at a right angle, so `u = 0.5` gives `mu = 0`.
///
/// ```
/// use ricemath_mie::phase::rayleigh_phase_sample;
///
/// let mu = rayleigh_phase_sample(0.5_f64)?;
/// assert_eq!(mu, 0.0);
/// # Ok::<(), ricemath_mie::Error>(())
/// ```
///
/// # See also
///
/// - [`rayleigh_phase`]: the density that this function samples.
/// - [`henyey_greenstein_sample`]: the sample for a density with a mean cosine `g`.
/// - Reading: [Rayleigh scattering](https://en.wikipedia.org/wiki/Rayleigh_scattering) on English Wikipedia.
///
/// # References
///
/// - Method: docs/methods/phase.md, section `rayleigh_phase_sample` (kind: derived).
pub fn rayleigh_phase_sample<T: Float>(u: T) -> Result<T, Error> {
    if !u.is_finite() || u < T::ZERO || u > T::ONE {
        return Err(Error::InvalidInput {
            name: "u",
            reason: "must be finite and between 0 and 1",
        });
    }
    let q = T::from_f64(4.0) * (T::TWO * u - T::ONE);
    if q == T::ZERO {
        return Ok(T::ZERO);
    }
    let aq = q.abs();
    let w = ((aq * aq * T::from_f64(0.25) + T::ONE).sqrt() + aq * T::HALF).cbrt();
    let mu = aq / (w * w + T::ONE + T::ONE / (w * w));
    value(if q < T::ZERO { -mu } else { mu })
}

// ---- Uncertain forms (see `crate::uncertain`) ----

use crate::uncertain::{
    Measured, Propagated, Uncertain, UncertainError, check_std_devs, make, near_limit, read_corr,
    to_f64s, warn,
};

/// `rayleigh_phase` with a standard deviation: the value is the plain result, bit for bit.
///
/// # Usage
///
/// Use it when the inputs are measured numbers with a standard deviation; the plain call needs none.
///
/// A `near_limit` warning names `mu` when `mu` plus or minus 2 standard deviations leaves `[-1, 1]`.
///
/// # Errors
///
/// [`UncertainError::Plain`] with the error of [`rayleigh_phase`].
///
/// # Precision
///
/// For `f32` the value is the plain result, bit for bit; the derivatives run in `f64` and are rounded once to `f32`.
///
/// # Examples
///
/// ```
/// use ricemath_mie::phase::{rayleigh_phase, rayleigh_phase_u};
/// use ricemath_mie::uncertain::Measured;
///
/// let p = rayleigh_phase_u(Measured::new(0.5_f64, 0.01)?)?;
/// assert_eq!(p.value.to_bits(), rayleigh_phase(0.5_f64)?.to_bits());
/// # Ok::<(), ricemath_mie::uncertain::UncertainError>(())
/// ```
///
/// # See also
///
/// - [`rayleigh_phase`]: the plain call.
///
/// # References
///
/// - Same method as `rayleigh_phase`; see its sources.
pub fn rayleigh_phase_u<T: Float>(mu: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    Ok(rayleigh_phase_propagate([mu.value()], [mu.std_dev()], None)?.output)
}

/// `rayleigh_phase` with arrays (`mu`), an optional correlation matrix, and the gradient.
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
/// use ricemath_mie::phase::rayleigh_phase_propagate;
///
/// let p = rayleigh_phase_propagate([0.0_f64], [0.1], None)?;
/// assert_eq!(p.gradient[0], 0.0);
/// # Ok::<(), ricemath_mie::uncertain::UncertainError>(())
/// ```
///
/// # See also
///
/// - [`rayleigh_phase`]: the plain call.
///
/// # References
///
/// - Same method as `rayleigh_phase`; see its sources.
pub fn rayleigh_phase_propagate<T: Float>(
    values: [T; 1],
    std_devs: [T; 1],
    correlation: Option<&[[T; 1]; 1]>,
) -> Result<Propagated<T, 1>, UncertainError> {
    check_std_devs(&std_devs, &["mu"])?;
    let r = read_corr(correlation)?;
    let [mu_t] = values;
    let p = rayleigh_phase(mu_t)?;
    let [mu] = to_f64s(&values);
    let [mu_u] = to_f64s(&std_devs);
    let warning = near_limit(mu, mu_u, Some(-1.0), Some(1.0), false).then(|| warn("mu"));
    make(
        p,
        [3.0 * mu / (8.0 * core::f64::consts::PI)],
        &std_devs,
        &r,
        warning,
    )
}

/// `henyey_greenstein_phase` with a standard deviation: the value is the plain result, bit for bit.
///
/// # Usage
///
/// Use it when the inputs are measured numbers with a standard deviation; the plain call needs none.
///
/// Inputs `g` and `mu`. A `near_limit` warning names the first input whose nominal value plus or
/// minus 2 standard deviations leaves its range (`g` in the open interval (-1, 1), `mu` in `[-1, 1]`).
///
/// # Errors
///
/// [`UncertainError::Plain`] with the error of [`henyey_greenstein_phase`].
///
/// # Precision
///
/// For `f32` the value is the plain result, bit for bit; the derivatives run in `f64` and are rounded once to `f32`.
///
/// # Examples
///
/// ```
/// use ricemath_mie::phase::{henyey_greenstein_phase, henyey_greenstein_phase_u};
/// use ricemath_mie::uncertain::Measured;
///
/// let p = henyey_greenstein_phase_u(Measured::new(0.5_f64, 0.01)?, Measured::exact(0.3))?;
/// assert_eq!(p.value.to_bits(), henyey_greenstein_phase(0.5_f64, 0.3)?.to_bits());
/// # Ok::<(), ricemath_mie::uncertain::UncertainError>(())
/// ```
///
/// # See also
///
/// - [`henyey_greenstein_phase`]: the plain call.
///
/// # References
///
/// - Same method as `henyey_greenstein_phase`; see its sources.
pub fn henyey_greenstein_phase_u<T: Float>(
    g: Measured<T>,
    mu: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let p = henyey_greenstein_phase_propagate(
        [g.value(), mu.value()],
        [g.std_dev(), mu.std_dev()],
        None,
    )?;
    Ok(p.output)
}

/// `henyey_greenstein_phase` with arrays (`g`, `mu`), an optional correlation matrix, and the gradient.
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
/// use ricemath_mie::phase::henyey_greenstein_phase_propagate;
///
/// let p = henyey_greenstein_phase_propagate([0.0_f64, 0.3], [0.0, 0.0], None)?;
/// assert_eq!(p.gradient[1], 0.0);
/// # Ok::<(), ricemath_mie::uncertain::UncertainError>(())
/// ```
///
/// # See also
///
/// - [`henyey_greenstein_phase`]: the plain call.
///
/// # References
///
/// - Same method as `henyey_greenstein_phase`; see its sources.
pub fn henyey_greenstein_phase_propagate<T: Float>(
    values: [T; 2],
    std_devs: [T; 2],
    correlation: Option<&[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError> {
    check_std_devs(&std_devs, &["g", "mu"])?;
    let r = read_corr(correlation)?;
    let [g_t, mu_t] = values;
    let p = henyey_greenstein_phase(g_t, mu_t)?;
    let [g, mu] = to_f64s(&values);
    let [g_u, mu_u] = to_f64s(&std_devs);
    let d = 1.0 + g * g - 2.0 * g * mu;
    let c = 4.0 * core::f64::consts::PI * d * d * libm::sqrt(d);
    let grad = [
        (-2.0 * g * d - 3.0 * (1.0 - g * g) * (g - mu)) / c,
        3.0 * g * (1.0 - g * g) / c,
    ];
    let warning = if near_limit(g, g_u, Some(-1.0), Some(1.0), true) {
        Some(warn("g"))
    } else if near_limit(mu, mu_u, Some(-1.0), Some(1.0), false) {
        Some(warn("mu"))
    } else {
        None
    };
    make(p, grad, &std_devs, &r, warning)
}

/// `henyey_greenstein_sample` with standard deviations: the value is the plain result, bit for bit.
///
/// # Usage
///
/// Use it when `g` and `u` are measured numbers with a standard deviation; the plain call needs none.
///
/// Inputs `g` and `u`. A `near_limit` warning names the first input whose nominal value plus or
/// minus 2 standard deviations leaves its range (`g` in the open interval (-1, 1), `u` in `[0, 1]`).
///
/// # Errors
///
/// [`UncertainError::Plain`] with the error of [`henyey_greenstein_sample`].
///
/// # Precision
///
/// For `f32` the value is the plain result, bit for bit; the derivatives run in `f64` and are rounded once to `f32`.
///
/// # Examples
///
/// ```
/// use ricemath_mie::phase::{henyey_greenstein_sample, henyey_greenstein_sample_u};
/// use ricemath_mie::uncertain::Measured;
///
/// let s = henyey_greenstein_sample_u(Measured::exact(0.3_f64), Measured::new(0.4, 0.01)?)?;
/// assert_eq!(s.value.to_bits(), henyey_greenstein_sample(0.3_f64, 0.4)?.to_bits());
/// # Ok::<(), ricemath_mie::uncertain::UncertainError>(())
/// ```
///
/// # See also
///
/// - [`henyey_greenstein_sample`]: the plain call.
///
/// # References
///
/// - Same method as `henyey_greenstein_sample`; see its sources.
pub fn henyey_greenstein_sample_u<T: Float>(
    g: Measured<T>,
    u: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let p = henyey_greenstein_sample_propagate(
        [g.value(), u.value()],
        [g.std_dev(), u.std_dev()],
        None,
    )?;
    Ok(p.output)
}

/// `henyey_greenstein_sample` with arrays (`g`, `u`), an optional correlation matrix, and the gradient.
///
/// # Usage
///
/// Use it when you need the full gradient or a correlation matrix; use the `_u` form for one result.
/// The derivatives are the exact derivatives of the closed form; for `abs(g)` below `1e-5` they are
/// the first-order series in `g`.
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
/// use ricemath_mie::phase::henyey_greenstein_sample_propagate;
///
/// let p = henyey_greenstein_sample_propagate([0.0_f64, 0.5], [0.0, 0.0], None)?;
/// assert_eq!(p.gradient[1], 2.0);
/// # Ok::<(), ricemath_mie::uncertain::UncertainError>(())
/// ```
///
/// # See also
///
/// - [`henyey_greenstein_sample`]: the plain call.
///
/// # References
///
/// - Same method as `henyey_greenstein_sample`; see its sources.
pub fn henyey_greenstein_sample_propagate<T: Float>(
    values: [T; 2],
    std_devs: [T; 2],
    correlation: Option<&[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError> {
    check_std_devs(&std_devs, &["g", "u"])?;
    let r = read_corr(correlation)?;
    let [g_t, u_t] = values;
    let p = henyey_greenstein_sample(g_t, u_t)?;
    let [g, u] = to_f64s(&values);
    let [g_u, u_u] = to_f64s(&std_devs);
    let grad = if libm::fabs(g) < 1e-5 {
        let v = 2.0 * u - 1.0;
        [1.5 * (1.0 - v * v), 2.0 - 6.0 * g * v]
    } else {
        let d = 1.0 - g + 2.0 * g * u;
        let q = (1.0 - g * g) / d;
        let n = 1.0 + g * g - q * q;
        let dq = (-2.0 * g * d - (1.0 - g * g) * (2.0 * u - 1.0)) / (d * d);
        let dnum = 2.0 * g - 2.0 * q * dq;
        [dnum / (2.0 * g) - n / (2.0 * g * g), 2.0 * q * q / d]
    };
    let warning = if near_limit(g, g_u, Some(-1.0), Some(1.0), true) {
        Some(warn("g"))
    } else if near_limit(u, u_u, Some(0.0), Some(1.0), false) {
        Some(warn("u"))
    } else {
        None
    };
    make(p, grad, &std_devs, &r, warning)
}

/// `rayleigh_phase_sample` with a standard deviation: the value is the plain result, bit for bit.
///
/// # Usage
///
/// Use it when `u` is a measured number with a standard deviation; the plain call needs none.
///
/// A `near_limit` warning names `u` when `u` plus or minus 2 standard deviations leaves `[0, 1]`.
///
/// # Errors
///
/// [`UncertainError::Plain`] with the error of [`rayleigh_phase_sample`].
///
/// # Precision
///
/// For `f32` the value is the plain result, bit for bit; the derivatives run in `f64` and are rounded once to `f32`.
///
/// # Examples
///
/// ```
/// use ricemath_mie::phase::{rayleigh_phase_sample, rayleigh_phase_sample_u};
/// use ricemath_mie::uncertain::Measured;
///
/// let s = rayleigh_phase_sample_u(Measured::new(0.3_f64, 0.01)?)?;
/// assert_eq!(s.value.to_bits(), rayleigh_phase_sample(0.3_f64)?.to_bits());
/// # Ok::<(), ricemath_mie::uncertain::UncertainError>(())
/// ```
///
/// # See also
///
/// - [`rayleigh_phase_sample`]: the plain call.
///
/// # References
///
/// - Same method as `rayleigh_phase_sample`; see its sources.
pub fn rayleigh_phase_sample_u<T: Float>(u: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    Ok(rayleigh_phase_sample_propagate([u.value()], [u.std_dev()], None)?.output)
}

/// `rayleigh_phase_sample` with an array (`u`), an optional correlation matrix, and the gradient.
///
/// # Usage
///
/// Use it when you need the full gradient or a correlation matrix; use the `_u` form for one result.
/// The sample `mu` solves `(mu^3 + 3 mu + 4) / 8 = u`; the derivative is the implicit one,
/// `8 / (3 (1 + mu^2))`.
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
/// use ricemath_mie::phase::rayleigh_phase_sample_propagate;
///
/// let p = rayleigh_phase_sample_propagate([0.5_f64], [0.0], None)?;
/// assert_eq!(p.gradient[0], 8.0 / 3.0);
/// # Ok::<(), ricemath_mie::uncertain::UncertainError>(())
/// ```
///
/// # See also
///
/// - [`rayleigh_phase_sample`]: the plain call.
///
/// # References
///
/// - Same method as `rayleigh_phase_sample`; see its sources.
pub fn rayleigh_phase_sample_propagate<T: Float>(
    values: [T; 1],
    std_devs: [T; 1],
    correlation: Option<&[[T; 1]; 1]>,
) -> Result<Propagated<T, 1>, UncertainError> {
    check_std_devs(&std_devs, &["u"])?;
    let r = read_corr(correlation)?;
    let [u_t] = values;
    let p = rayleigh_phase_sample(u_t)?;
    let [u] = to_f64s(&values);
    let [u_u] = to_f64s(&std_devs);
    let [mu] = to_f64s(&[p]);
    let warning = near_limit(u, u_u, Some(0.0), Some(1.0), false).then(|| warn("u"));
    make(p, [8.0 / (3.0 * (1.0 + mu * mu))], &std_devs, &r, warning)
}

#[rustfmt::skip]
#[path = "generated/phase.rs"]
mod forms;
pub use forms::*;

/// [`phase_function`] with independent measured inputs and first-order standard deviations.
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
/// use ricemath_mie::{Complex, phase::phase_function_u, uncertain::Measured};
/// let mut work = [Complex::real(0.0); 128];
/// let result = phase_function_u(Measured::new(2.0, 0.001)?, Measured::new(1.5, 0.001)?, Measured::new(0.01, 0.0001)?, Measured::new(0.5, 0.001)?, &mut work)?;
/// assert!(result.std_dev >= 0.0);
/// # Ok::<(), ricemath_mie::uncertain::UncertainError>(())
/// ```
///
/// # See also
///
/// - [`phase_function`]: the plain function.
///
/// # References
///
/// - Same method as `phase_function`; see its sources.
/// - Gap: Same method as `phase_function`; its formula is not traced to a source that was read..
pub fn phase_function_u(
    x: Measured<f64>,
    m_re: Measured<f64>,
    m_im: Measured<f64>,
    mu: Measured<f64>,
    work: &mut [Complex<f64>],
) -> Result<Uncertain<f64>, UncertainError> {
    let value = phase_function(
        x.value(),
        Complex::new(m_re.value(), m_im.value()),
        mu.value(),
        work,
    )?;
    let work = core::cell::RefCell::new(work);
    let (sd, warning) = crate::numeric_slope::std_devs(
        |&[a, b, c, d]| {
            phase_function(a, Complex::new(b, c), d, &mut work.borrow_mut())
                .ok()
                .map(|v| [v])
        },
        &["x", "m_re", "m_im", "mu"],
        &[x.value(), m_re.value(), m_im.value(), mu.value()],
        &[x.std_dev(), m_re.std_dev(), m_im.std_dev(), mu.std_dev()],
    )?;
    Ok(Uncertain {
        value,
        std_dev: sd[0],
        warning,
    })
}

/// [`linear_polarization`] with independent measured inputs and first-order standard deviations.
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
/// use ricemath_mie::{Complex, phase::linear_polarization_u, uncertain::Measured};
/// let mut work = [Complex::real(0.0); 128];
/// let result = linear_polarization_u(Measured::new(2.0, 0.001)?, Measured::new(1.5, 0.001)?, Measured::new(0.01, 0.0001)?, Measured::new(0.5, 0.001)?, &mut work)?;
/// assert!(result.std_dev >= 0.0);
/// # Ok::<(), ricemath_mie::uncertain::UncertainError>(())
/// ```
///
/// # See also
///
/// - [`linear_polarization`]: the plain function.
///
/// # References
///
/// - Same method as `linear_polarization`; see its sources.
/// - Gap: Same method as `linear_polarization`; its formula is not traced to a source that was read..
pub fn linear_polarization_u(
    x: Measured<f64>,
    m_re: Measured<f64>,
    m_im: Measured<f64>,
    mu: Measured<f64>,
    work: &mut [Complex<f64>],
) -> Result<Uncertain<f64>, UncertainError> {
    let value = linear_polarization(
        x.value(),
        Complex::new(m_re.value(), m_im.value()),
        mu.value(),
        work,
    )?;
    let work = core::cell::RefCell::new(work);
    let (sd, warning) = crate::numeric_slope::std_devs(
        |&[a, b, c, d]| {
            linear_polarization(a, Complex::new(b, c), d, &mut work.borrow_mut())
                .ok()
                .map(|v| [v])
        },
        &["x", "m_re", "m_im", "mu"],
        &[x.value(), m_re.value(), m_im.value(), mu.value()],
        &[x.std_dev(), m_re.std_dev(), m_im.std_dev(), mu.std_dev()],
    )?;
    Ok(Uncertain {
        value,
        std_dev: sd[0],
        warning,
    })
}
