//! Helpers between physical quantities and the inputs of the Mie functions.
//!
//! Status: implemented. Row `PHYSICAL-UNITS-HELPERS` writes this module and its test file
//! `tests/physical.rs`, and sets `status: implemented` in `spec/physical.yaml`.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the
//! input rules, the citations and the routes):
//!
//! ```text
//! pub fn size_parameter<T: Float>(radius: T, wavelength: T, n_medium: T) -> Result<T, Error>
//! pub fn relative_index<T: Float>(m_particle: Complex<T>, n_medium: T) -> Result<Complex<T>, Error>
//! pub fn cross_section<T: Float>(q: T, radius: T) -> Result<T, Error>
//! ```
//!
//! The crate has no unit: `radius` and `wavelength` are in one length unit of the caller (the
//! wavelength in vacuum), and `cross_section` is in that unit squared. Fixture rows:
//! `tests/fixtures/values.tsv` and `values_f32.tsv` (`size_parameter`: `a1 = radius`,
//! `a2 = wavelength`, `a3 = n_medium`; `relative_index`: `a1 = m_re`, `a2 = m_im`,
//! `a3 = n_medium`; `cross_section`: `a1 = q`, `a2 = radius`).
//!
//! Inputs and errors, in the order of the arguments (`crate::error`): `radius`, `wavelength`
//! and `n_medium` with `check_positive`; `m_particle` with `check_m` (name `"m"`); `q` with
//! `check_non_negative`. Each result goes through `crate::error::value` (both parts for the
//! index).
//!
//! Method (`tools/oracle/mirror.py`, function `physical`):
//!
//! ```text
//! size_parameter = T::TWO * T::PI * radius * n_medium / wavelength
//! relative_index = Complex::new(m_particle.re / n_medium, m_particle.im / n_medium)
//! cross_section  = q * T::PI * radius * radius
//! ```

use crate::complex::Complex;
use crate::error::{Error, check_m, check_non_negative, check_positive, value};
use crate::float::Float;

/// The size parameter `x = 2 * pi * radius * n_medium / wavelength`.
/// It computes the size parameter from radius, wavelength and medium index. Use it to prepare input for every Mie call.
///
/// The operations are `2 * pi * radius * n_medium / wavelength`, from left to right.
///
/// # Usage
///
/// Use it to turn a sphere radius and a light wavelength into the `x` of the Mie and Rayleigh
/// functions; use [`relative_index`] for their `m`.
/// Inputs, each finite and greater than 0: `radius` and `wavelength` in one length unit,
/// `wavelength` in vacuum; `n_medium` is the refractive index of the medium. `f32` and `f64`.
/// Do not mix units (nm and um), and do not give a diameter or the wavelength in the medium.
/// The Mie functions accept only `x` in `[2^-20, 1e4]`; this function does not check that.
///
/// # Errors
///
/// - [`Error::InvalidInput`] with the name `"radius"`, `"wavelength"` or `"n_medium"` when that
///   argument is not finite or not greater than 0; the first failing one, in this order.
/// - [`Error::NoValue`] when the result is not finite in the type (overflow).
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
/// use ricemath_mie::size_parameter;
///
/// // Radius 0.5 um, vacuum wavelength 0.5 um, in water.
/// let x = size_parameter(0.5_f64, 0.5, 1.33)?;
/// let expected = 2.0 * core::f64::consts::PI * 1.33;
/// assert!((x - expected).abs() <= 4.0 * f64::EPSILON * expected);
/// # Ok::<(), ricemath_mie::Error>(())
/// ```
///
/// # See also
///
/// - [`relative_index`]: the other input of the Mie functions, `m`.
/// - [`cross_section`]: from an efficiency back to an area.
/// - [`terms`](crate::terms): the number of series terms at this `x`.
/// - Reading: [Size parameter](https://en.wikipedia.org/wiki/Size_parameter) on English Wikipedia.
///
/// # References
///
/// - Method: docs/methods/physical.md, section `size_parameter` (kind: definition).
pub fn size_parameter<T: Float>(radius: T, wavelength: T, n_medium: T) -> Result<T, Error> {
    check_positive("radius", radius)?;
    check_positive("wavelength", wavelength)?;
    check_positive("n_medium", n_medium)?;
    value(T::TWO * T::PI * radius * n_medium / wavelength)
}

/// The refractive index of the sphere relative to the medium, `m_particle / n_medium`.
/// It computes the particle index relative to the medium. Use it to prepare the m input.
///
/// Each part is divided by `n_medium`:
/// `(m_particle.re / n_medium, m_particle.im / n_medium)`.
///
/// # Usage
///
/// Use it to make the `m` of the Mie and Rayleigh functions when the medium is not vacuum;
/// use [`size_parameter`] for their `x`.
/// `m_particle`: both parts finite and at least 0, modulus greater than 0 and at most 1000.
/// `n_medium`: finite and greater than 0. No units. `f32` and `f64`.
/// An absorbing sphere has `m.im >= 0`; a negative imaginary part is rejected.
/// Do not divide by `n_medium` twice: give the index of the particle itself, not a relative one.
/// The input is checked, not the result: the Mie functions reject a result of modulus above 1000.
///
/// # Errors
///
/// - [`Error::InvalidInput`] `"m"` when `m_particle` breaks the rule above.
/// - Then [`Error::InvalidInput`] `"n_medium"` when it is not finite or not greater than 0.
/// - [`Error::NoValue`] when a part of the result is not finite in the type (overflow).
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
/// use ricemath_mie::{Complex, relative_index};
///
/// // A glass sphere (index 1.5) in water (index 1.33).
/// let m = relative_index(Complex::new(1.5_f64, 0.0), 1.33)?;
/// assert_eq!(m.re, 1.5 / 1.33);
/// assert_eq!(m.im, 0.0);
/// # Ok::<(), ricemath_mie::Error>(())
/// ```
///
/// # See also
///
/// - [`size_parameter`]: the other input of the Mie functions, `x`; it takes the same `n_medium`.
/// - [`q_ext`](crate::q_ext): the Mie extinction efficiency, which takes this `m`.
/// - [`rayleigh_q_ext`](crate::rayleigh_q_ext): the small-sphere form, which takes this `m`.
/// - Reading: [Refractive index](https://en.wikipedia.org/wiki/Refractive_index) on English Wikipedia.
///
/// # References
///
/// - Method: docs/methods/physical.md, section `relative_index` (kind: definition).
pub fn relative_index<T: Float>(m_particle: Complex<T>, n_medium: T) -> Result<Complex<T>, Error> {
    check_m(m_particle)?;
    check_positive("n_medium", n_medium)?;
    Ok(Complex::new(
        value(m_particle.re / n_medium)?,
        value(m_particle.im / n_medium)?,
    ))
}

/// The cross section `q * pi * radius * radius`, in the length unit of `radius` squared.
/// It turns an efficiency into an area. Use it when you need physical units.
///
/// An efficiency is a cross section over `pi * radius^2`, so `q = 2` is twice the geometric
/// cross section. The operations are `q * pi * radius * radius`, from left to right.
///
/// # Usage
///
/// Use it to turn an efficiency (extinction, scattering, absorption and so on) into an area;
/// use [`size_parameter`] for the opposite step, from physical lengths to the inputs.
/// `q`: a dimensionless efficiency, finite and at least 0.
/// `radius`: finite and greater than 0; the result is in its unit squared. `f32` and `f64`.
/// Give the radius, not the diameter, and do not multiply by `pi` again.
/// A negative `q` is rejected.
///
/// # Errors
///
/// - [`Error::InvalidInput`] `"q"` when `q` is not finite or is below 0.
/// - Then [`Error::InvalidInput`] `"radius"` when it is not finite or not greater than 0.
/// - [`Error::NoValue`] when the result is not finite in the type (overflow).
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
/// use ricemath_mie::cross_section;
///
/// // Efficiency 2 and radius 0.5 um give pi / 2 um^2; these operations are exact.
/// let c = cross_section(2.0_f64, 0.5)?;
/// assert_eq!(c, core::f64::consts::FRAC_PI_2);
/// # Ok::<(), ricemath_mie::Error>(())
/// ```
///
/// # See also
///
/// - [`q_ext`](crate::q_ext): an efficiency for the extinction cross section.
/// - [`q_sca`](crate::q_sca): an efficiency for the scattering cross section.
/// - [`q_abs`](crate::q_abs): an efficiency for the absorption cross section.
/// - [`size_parameter`]: `x` from the same radius.
/// - Reading: [Cross section (physics)](https://en.wikipedia.org/wiki/Cross_section_(physics)) on English Wikipedia.
///
/// # References
///
/// - Method: docs/methods/physical.md, section `cross_section` (kind: definition).
pub fn cross_section<T: Float>(q: T, radius: T) -> Result<T, Error> {
    check_non_negative("q", q)?;
    check_positive("radius", radius)?;
    value(q * T::PI * radius * radius)
}

/// Recover radius `x * wavelength / (2 * pi * n_medium)`.
/// It computes the radius from the size parameter. Use it to invert [`size_parameter`].
///
/// # Usage
///
/// Use it to recover a sphere radius from its dimensionless size parameter `x`, vacuum
/// `wavelength` and medium refractive index `n_medium`. All inputs must be finite and greater
/// than 0. The result uses the length unit of `wavelength`. Supports `f32` and `f64`.
///
/// # Errors
///
/// Returns `InvalidInput` for the first nonpositive or nonfinite argument, and `NoValue` if the
/// result is not finite in `T`.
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
/// use ricemath_mie::physical::{radius_from_size_parameter, size_parameter};
///
/// let x = size_parameter(0.5_f64, 0.7, 1.33)?;
/// let radius = radius_from_size_parameter(x, 0.7, 1.33)?;
/// assert!((radius - 0.5).abs() <= 4.0 * f64::EPSILON);
/// # Ok::<(), ricemath_mie::Error>(())
/// ```
///
/// # See also
///
/// - [`size_parameter`]: compute `x` from the radius.
/// - [`wavelength_from_size_parameter`]: recover the vacuum wavelength instead.
/// - Reading: [Size parameter](https://en.wikipedia.org/wiki/Size_parameter) on English Wikipedia.
///
/// # References
///
/// - Method: docs/methods/physical.md, section `radius_from_size_parameter` (kind: definition).
pub fn radius_from_size_parameter<T: Float>(x: T, wavelength: T, n_medium: T) -> Result<T, Error> {
    check_positive("x", x)?;
    check_positive("wavelength", wavelength)?;
    check_positive("n_medium", n_medium)?;
    value(x * wavelength / (T::TWO * T::PI * n_medium))
}

/// Recover vacuum wavelength `2 * pi * radius * n_medium / x`.
/// It computes the wavelength from the size parameter. Use it to invert [`size_parameter`].
///
/// # Usage
///
/// Use it to recover the vacuum wavelength from a dimensionless size parameter `x`, sphere
/// `radius` and medium refractive index `n_medium`. All inputs must be finite and greater
/// than 0. The result uses the length unit of `radius`. Supports `f32` and `f64`.
///
/// # Errors
///
/// Returns `InvalidInput` for the first nonpositive or nonfinite argument, and `NoValue` if the
/// result is not finite in `T`.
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
/// use ricemath_mie::physical::{size_parameter, wavelength_from_size_parameter};
///
/// let x = size_parameter(0.5_f64, 0.7, 1.33)?;
/// let wavelength = wavelength_from_size_parameter(x, 0.5, 1.33)?;
/// assert!((wavelength - 0.7).abs() <= 4.0 * f64::EPSILON);
/// # Ok::<(), ricemath_mie::Error>(())
/// ```
///
/// # See also
///
/// - [`size_parameter`]: compute `x` from the vacuum wavelength.
/// - [`radius_from_size_parameter`]: recover the sphere radius instead.
/// - Reading: [Size parameter](https://en.wikipedia.org/wiki/Size_parameter) on English Wikipedia.
///
/// # References
///
/// - Method: docs/methods/physical.md, section `wavelength_from_size_parameter` (kind: definition).
pub fn wavelength_from_size_parameter<T: Float>(x: T, radius: T, n_medium: T) -> Result<T, Error> {
    check_positive("x", x)?;
    check_positive("radius", radius)?;
    check_positive("n_medium", n_medium)?;
    value(T::TWO * T::PI * radius * n_medium / x)
}

/// Recover efficiency `c / (pi * radius^2)`.
/// It turns an area into an efficiency. Use it to invert [`cross_section`].
///
/// # Usage
///
/// Use it to turn an extinction, scattering or absorption cross section `c` into a
/// dimensionless efficiency. Give `c` in the length unit of `radius` squared. `c` must be
/// finite and at least 0; `radius` must be finite and greater than 0. Supports `f32` and `f64`.
///
/// # Errors
///
/// Returns `InvalidInput` when `c` is negative or nonfinite, or `radius` is nonpositive or
/// nonfinite. Returns `NoValue` if the result is not finite in `T`.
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
/// use ricemath_mie::physical::{cross_section, efficiency_from_cross_section};
///
/// let area = cross_section(2.0_f64, 0.5)?;
/// let q = efficiency_from_cross_section(area, 0.5)?;
/// assert!((q - 2.0).abs() <= 4.0 * f64::EPSILON);
/// # Ok::<(), ricemath_mie::Error>(())
/// ```
///
/// # See also
///
/// - [`cross_section`]: convert an efficiency to an area.
/// - [`mass_extinction_coefficient`]: convert extinction efficiency to area per mass.
/// - Reading: [Cross section (physics)](https://en.wikipedia.org/wiki/Cross_section_(physics)) on English Wikipedia.
///
/// # References
///
/// - Method: docs/methods/physical.md, section `efficiency_from_cross_section` (kind: definition).
pub fn efficiency_from_cross_section<T: Float>(c: T, radius: T) -> Result<T, Error> {
    check_non_negative("c", c)?;
    check_positive("radius", radius)?;
    value(c / (T::PI * radius * radius))
}

/// Mass extinction coefficient in inverse density-length units of the caller.
/// It computes extinction per unit mass. Use it for dust and aerosol mass budgets.
///
/// # Usage
///
/// Use it to divide the extinction cross section of a homogeneous sphere by its mass:
/// `3 * q_ext / (4 * density * radius)`. `q_ext` is a dimensionless efficiency, finite and
/// at least 0. `radius` and the particle mass `density` must be finite and greater than 0.
/// Use consistent units: radius in metres and density in kilograms per cubic metre give
/// square metres per kilogram. Supports `f32` and `f64`.
///
/// # Errors
///
/// Returns `InvalidInput` when `q_ext` is negative or nonfinite, or `radius` or `density` is
/// nonpositive or nonfinite. Returns `NoValue` if the result is not finite in `T`.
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
/// use ricemath_mie::physical::mass_extinction_coefficient;
///
/// // Extinction efficiency 2, radius 1 micrometre, density 1500 kg/m^3.
/// let coefficient = mass_extinction_coefficient(2.0_f64, 1.0e-6, 1500.0)?;
/// assert!((coefficient - 1000.0).abs() <= 4.0 * f64::EPSILON * 1000.0);
/// assert_eq!(mass_extinction_coefficient(0.0_f64, 1.0e-6, 1500.0)?, 0.0);
/// # Ok::<(), ricemath_mie::Error>(())
/// ```
///
/// # See also
///
/// - [`crate::q_ext`]: compute the extinction efficiency.
/// - [`cross_section`]: convert an efficiency to an area.
/// - Reading: [Mass attenuation coefficient](https://en.wikipedia.org/wiki/Mass_attenuation_coefficient) on English Wikipedia.
///
/// # References
///
/// - Method: docs/methods/physical.md, section `mass_extinction_coefficient` (kind: derived).
pub fn mass_extinction_coefficient<T: Float>(q_ext: T, radius: T, density: T) -> Result<T, Error> {
    check_non_negative("q_ext", q_ext)?;
    check_positive("radius", radius)?;
    check_positive("density", density)?;
    value(T::from_f64(3.0) * q_ext / (T::from_f64(4.0) * density * radius))
}

// ---- Uncertain forms (see `crate::uncertain`) ----

use crate::uncertain::{
    ComplexUncertain, Measured, Propagated, Uncertain, UncertainError, check_std_devs, make,
    near_limit, read_corr, to_f64s, warn,
};

/// `size_parameter` with a standard deviation: the value is the plain result, bit for bit.
///
/// # Usage
///
/// Use it when the inputs are measured numbers with a standard deviation; the plain call needs none.
///
/// `radius`, `wavelength` and `n_medium` are measured numbers in the order of [`size_parameter`].
/// The result carries a `near_limit` warning when a nominal value plus or minus 2 standard
/// deviations reaches 0 or below.
///
/// # Errors
///
/// [`UncertainError::Plain`] with the error of [`size_parameter`].
///
/// # Precision
///
/// For `f32` the value is the plain result, bit for bit; the derivatives run in `f64` and are rounded once to `f32`.
///
/// # Examples
///
/// ```
/// use ricemath_mie::physical::{size_parameter, size_parameter_u};
/// use ricemath_mie::uncertain::Measured;
///
/// let r = Measured::new(0.5_f64, 0.01)?;
/// let l = Measured::exact(0.5_f64);
/// let n = Measured::exact(1.33_f64);
/// let x = size_parameter_u(r, l, n)?;
/// assert_eq!(x.value.to_bits(), size_parameter(0.5_f64, 0.5, 1.33)?.to_bits());
/// assert!(x.std_dev > 0.0);
/// # Ok::<(), ricemath_mie::uncertain::UncertainError>(())
/// ```
///
/// # See also
///
/// - [`size_parameter`]: the plain call.
///
/// # References
///
/// - Same method as `size_parameter`; see its sources.
pub fn size_parameter_u<T: Float>(
    radius: Measured<T>,
    wavelength: Measured<T>,
    n_medium: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let p = size_parameter_propagate(
        [radius.value(), wavelength.value(), n_medium.value()],
        [radius.std_dev(), wavelength.std_dev(), n_medium.std_dev()],
        None,
    )?;
    Ok(p.output)
}

fn values_near(
    v: &[f64; 3],
    u: &[f64; 3],
    names: &[&'static str; 3],
) -> Option<crate::uncertain::Warning> {
    v.iter()
        .zip(u.iter())
        .zip(names.iter())
        .find(|((x, s), _)| near_limit(**x, **s, Some(0.0), None, true))
        .map(|(_, name)| warn(name))
}

/// `size_parameter` with arrays of values and standard deviations (`radius`, `wavelength`,
///
/// # Usage
///
/// Use it when you need the full gradient or a correlation matrix; use the `_u` form for one result.
/// `n_medium`), an optional correlation matrix, and the full gradient.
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
/// use ricemath_mie::physical::size_parameter_propagate;
///
/// let p = size_parameter_propagate([0.5_f64, 0.5, 1.33], [0.0, 0.0, 0.0], None)?;
/// assert_eq!(p.output.std_dev, 0.0);
/// assert!(p.gradient[0] > 0.0 && p.gradient[1] < 0.0);
/// # Ok::<(), ricemath_mie::uncertain::UncertainError>(())
/// ```
///
/// # See also
///
/// - [`size_parameter`]: the plain call.
///
/// # References
///
/// - Same method as `size_parameter`; see its sources.
pub fn size_parameter_propagate<T: Float>(
    values: [T; 3],
    std_devs: [T; 3],
    correlation: Option<&[[T; 3]; 3]>,
) -> Result<Propagated<T, 3>, UncertainError> {
    const NAMES: [&str; 3] = ["radius", "wavelength", "n_medium"];
    check_std_devs(&std_devs, &NAMES)?;
    let r = read_corr(correlation)?;
    let [radius, wavelength, n_medium] = values;
    let x = size_parameter(radius, wavelength, n_medium)?;
    let [r_f, l_f, n_f] = to_f64s(&values);
    let u = to_f64s(&std_devs);
    let xf = 2.0 * core::f64::consts::PI * r_f * n_f / l_f;
    let grad = [xf / r_f, -xf / l_f, xf / n_f];
    let warning = values_near(&[r_f, l_f, n_f], &u, &NAMES);
    make(x, grad, &std_devs, &r, warning)
}

/// `relative_index` with standard deviations. The inputs are `m_particle.re`, `m_particle.im` and
///
/// # Usage
///
/// Use it when the inputs are measured numbers with a standard deviation; the plain call needs none.
/// `n_medium`; the result has a measured real part and a measured imaginary part.
///
/// # Errors
///
/// [`UncertainError::Plain`] with the error of [`relative_index`].
///
/// # Precision
///
/// For `f32` the value is the plain result, bit for bit; the derivatives run in `f64` and are rounded once to `f32`.
///
/// # Examples
///
/// ```
/// use ricemath_mie::physical::relative_index_u;
/// use ricemath_mie::uncertain::Measured;
///
/// let m = relative_index_u(
///     Measured::new(1.5_f64, 0.01)?,
///     Measured::exact(0.0),
///     Measured::new(1.33, 0.005)?,
/// )?;
/// assert_eq!(m.re.unwrap().value, 1.5 / 1.33);
/// assert_eq!(m.im.unwrap().std_dev, 0.0);
/// # Ok::<(), ricemath_mie::uncertain::UncertainError>(())
/// ```
///
/// # See also
///
/// - [`relative_index`]: the plain call.
///
/// # References
///
/// - Same method as `relative_index`; see its sources.
pub fn relative_index_u<T: Float>(
    m_re: Measured<T>,
    m_im: Measured<T>,
    n_medium: Measured<T>,
) -> Result<ComplexUncertain<T>, UncertainError> {
    let (re, im) = relative_index_propagate(
        [m_re.value(), m_im.value(), n_medium.value()],
        [m_re.std_dev(), m_im.std_dev(), n_medium.std_dev()],
        None,
    )?;
    Ok(ComplexUncertain {
        re: Ok(re.output),
        im: Ok(im.output),
    })
}

/// The real part and the imaginary part of `relative_index`, each with its gradient.
pub type RelativeIndexGradients<T> = (Propagated<T, 3>, Propagated<T, 3>);

/// `relative_index` with arrays (`m_particle.re`, `m_particle.im`, `n_medium`), an optional
///
/// # Usage
///
/// Use it when you need the full gradient or a correlation matrix; use the `_u` form for one result.
/// correlation matrix, and the gradient of the real part and of the imaginary part.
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
/// use ricemath_mie::physical::relative_index_propagate;
///
/// let (re, im) = relative_index_propagate([1.5_f64, 0.1, 1.5], [0.0; 3], None)?;
/// assert_eq!(re.gradient[0], 1.0 / 1.5);
/// assert_eq!(im.gradient[0], 0.0);
/// # Ok::<(), ricemath_mie::uncertain::UncertainError>(())
/// ```
///
/// # See also
///
/// - [`relative_index`]: the plain call.
///
/// # References
///
/// - Same method as `relative_index`; see its sources.
pub fn relative_index_propagate<T: Float>(
    values: [T; 3],
    std_devs: [T; 3],
    correlation: Option<&[[T; 3]; 3]>,
) -> Result<RelativeIndexGradients<T>, UncertainError> {
    const NAMES: [&str; 3] = ["m_re", "m_im", "n_medium"];
    check_std_devs(&std_devs, &NAMES)?;
    let r = read_corr(correlation)?;
    let [re_t, im_t, n_t] = values;
    let m = relative_index(Complex::new(re_t, im_t), n_t)?;
    let [re_f, im_f, n] = to_f64s(&values);
    let [re_u, im_u, n_u] = to_f64s(&std_devs);
    let modulus = libm::hypot(re_f, im_f);
    let modulus_sd = libm::hypot(re_u, im_u);
    let max = crate::error::MAX_INDEX_MODULUS;
    let warning = if near_limit(re_f, re_u, Some(0.0), None, false) {
        Some(warn("m_re"))
    } else if near_limit(im_f, im_u, Some(0.0), None, false) {
        Some(warn("m_im"))
    } else if near_limit(modulus, modulus_sd, None, Some(max), false) {
        Some(warn("m_particle"))
    } else if near_limit(n, n_u, Some(0.0), None, true) {
        Some(warn("n_medium"))
    } else {
        None
    };
    let re = make(
        m.re,
        [1.0 / n, 0.0, -re_f / (n * n)],
        &std_devs,
        &r,
        warning,
    )?;
    let im = make(
        m.im,
        [0.0, 1.0 / n, -im_f / (n * n)],
        &std_devs,
        &r,
        warning,
    )?;
    Ok((re, im))
}

// ---- Uncertain forms of the helpers above ----

const PI: f64 = core::f64::consts::PI;

fn near_lower<const N: usize>(
    v: &[f64; N],
    u: &[f64; N],
    names: &[&'static str; N],
    closed: &[bool; N],
) -> Option<crate::uncertain::Warning> {
    v.iter()
        .zip(u.iter())
        .zip(names.iter().zip(closed.iter()))
        .find(|((x, s), (_, c))| near_limit(**x, **s, Some(0.0), None, !**c))
        .map(|(_, (name, _))| warn(name))
}

/// `cross_section` with a standard deviation: the value is the plain result, bit for bit.
///
/// # Usage
///
/// Use it when the inputs are measured numbers with a standard deviation; the plain call needs none.
///
/// The inputs are measured numbers in the order of [`cross_section`]. The result carries a `near_limit`
/// warning, naming the input, when a nominal value plus or minus 2 standard deviations reaches
/// the edge of its range. The formula has no seam and no jump.
///
/// # Errors
///
/// [`UncertainError::Plain`] with the error of [`cross_section`].
///
/// # Precision
///
/// For `f32` the value is the plain result, bit for bit; the derivatives run in `f64` and are rounded once to `f32`.
///
/// # Examples
///
/// ```
/// use ricemath_mie::physical::{cross_section, cross_section_u};
/// use ricemath_mie::uncertain::Measured;
///
/// let q = Measured::new(0.5_f64, 0.01)?;
/// let radius = Measured::exact(2.0);
/// let r = cross_section_u(q, radius)?;
/// assert_eq!(r.value.to_bits(), cross_section(0.5_f64, 2.0)?.to_bits());
/// assert!(r.std_dev > 0.0);
/// # Ok::<(), ricemath_mie::uncertain::UncertainError>(())
/// ```
///
/// # See also
///
/// - [`cross_section`]: the plain call.
///
/// # References
///
/// - Same method as `cross_section`; see its sources.
pub fn cross_section_u<T: Float>(
    q: Measured<T>,
    radius: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let p = cross_section_propagate(
        [q.value(), radius.value()],
        [q.std_dev(), radius.std_dev()],
        None,
    )?;
    Ok(p.output)
}

/// `cross_section` with arrays of values and standard deviations, an optional correlation matrix, and
/// the full gradient (also of an exact input).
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
/// use ricemath_mie::physical::cross_section_propagate;
///
/// let p = cross_section_propagate([0.5_f64, 2.0], [0.0; 2], None)?;
/// assert_eq!(p.output.std_dev, 0.0);
/// assert!(p.gradient[0] != 0.0);
/// # Ok::<(), ricemath_mie::uncertain::UncertainError>(())
/// ```
///
/// # See also
///
/// - [`cross_section`]: the plain call.
///
/// # References
///
/// - Same method as `cross_section`; see its sources.
pub fn cross_section_propagate<T: Float>(
    values: [T; 2],
    std_devs: [T; 2],
    correlation: Option<&[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError> {
    const NAMES: [&str; 2] = ["q", "radius"];
    check_std_devs(&std_devs, &NAMES)?;
    let r = read_corr(correlation)?;
    let [q, radius] = values;
    let v = cross_section(q, radius)?;
    let [q_f, radius_f] = to_f64s(&values);
    let u = to_f64s(&std_devs);
    let grad = [PI * radius_f * radius_f, 2.0 * q_f * PI * radius_f];
    let warning = near_lower(&[q_f, radius_f], &u, &NAMES, &[true, false]);
    make(v, grad, &std_devs, &r, warning)
}

/// `radius_from_size_parameter` with a standard deviation: the value is the plain result, bit for bit.
///
/// # Usage
///
/// Use it when the inputs are measured numbers with a standard deviation; the plain call needs none.
///
/// The inputs are measured numbers in the order of [`radius_from_size_parameter`]. The result carries a `near_limit`
/// warning, naming the input, when a nominal value plus or minus 2 standard deviations reaches
/// the edge of its range. The formula has no seam and no jump.
///
/// # Errors
///
/// [`UncertainError::Plain`] with the error of [`radius_from_size_parameter`].
///
/// # Precision
///
/// For `f32` the value is the plain result, bit for bit; the derivatives run in `f64` and are rounded once to `f32`.
///
/// # Examples
///
/// ```
/// use ricemath_mie::physical::{radius_from_size_parameter, radius_from_size_parameter_u};
/// use ricemath_mie::uncertain::Measured;
///
/// let x = Measured::new(10.0_f64, 0.01)?;
/// let wavelength = Measured::exact(0.5);
/// let n_medium = Measured::exact(1.33);
/// let r = radius_from_size_parameter_u(x, wavelength, n_medium)?;
/// assert_eq!(r.value.to_bits(), radius_from_size_parameter(10.0_f64, 0.5, 1.33)?.to_bits());
/// assert!(r.std_dev > 0.0);
/// # Ok::<(), ricemath_mie::uncertain::UncertainError>(())
/// ```
///
/// # See also
///
/// - [`radius_from_size_parameter`]: the plain call.
///
/// # References
///
/// - Same method as `radius_from_size_parameter`; see its sources.
pub fn radius_from_size_parameter_u<T: Float>(
    x: Measured<T>,
    wavelength: Measured<T>,
    n_medium: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let p = radius_from_size_parameter_propagate(
        [x.value(), wavelength.value(), n_medium.value()],
        [x.std_dev(), wavelength.std_dev(), n_medium.std_dev()],
        None,
    )?;
    Ok(p.output)
}

/// `radius_from_size_parameter` with arrays of values and standard deviations, an optional correlation matrix, and
/// the full gradient (also of an exact input).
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
/// use ricemath_mie::physical::radius_from_size_parameter_propagate;
///
/// let p = radius_from_size_parameter_propagate([10.0_f64, 0.5, 1.33], [0.0; 3], None)?;
/// assert_eq!(p.output.std_dev, 0.0);
/// assert!(p.gradient[0] != 0.0);
/// # Ok::<(), ricemath_mie::uncertain::UncertainError>(())
/// ```
///
/// # See also
///
/// - [`radius_from_size_parameter`]: the plain call.
///
/// # References
///
/// - Same method as `radius_from_size_parameter`; see its sources.
pub fn radius_from_size_parameter_propagate<T: Float>(
    values: [T; 3],
    std_devs: [T; 3],
    correlation: Option<&[[T; 3]; 3]>,
) -> Result<Propagated<T, 3>, UncertainError> {
    const NAMES: [&str; 3] = ["x", "wavelength", "n_medium"];
    check_std_devs(&std_devs, &NAMES)?;
    let r = read_corr(correlation)?;
    let [x, wavelength, n_medium] = values;
    let v = radius_from_size_parameter(x, wavelength, n_medium)?;
    let [x_f, wavelength_f, n_medium_f] = to_f64s(&values);
    let u = to_f64s(&std_devs);
    let grad = [
        wavelength_f / (2.0 * PI * n_medium_f),
        x_f / (2.0 * PI * n_medium_f),
        -(x_f * wavelength_f) / (2.0 * PI * n_medium_f * n_medium_f),
    ];
    let warning = near_lower(
        &[x_f, wavelength_f, n_medium_f],
        &u,
        &NAMES,
        &[false, false, false],
    );
    make(v, grad, &std_devs, &r, warning)
}

/// `wavelength_from_size_parameter` with a standard deviation: the value is the plain result, bit for bit.
///
/// # Usage
///
/// Use it when the inputs are measured numbers with a standard deviation; the plain call needs none.
///
/// The inputs are measured numbers in the order of [`wavelength_from_size_parameter`]. The result carries a `near_limit`
/// warning, naming the input, when a nominal value plus or minus 2 standard deviations reaches
/// the edge of its range. The formula has no seam and no jump.
///
/// # Errors
///
/// [`UncertainError::Plain`] with the error of [`wavelength_from_size_parameter`].
///
/// # Precision
///
/// For `f32` the value is the plain result, bit for bit; the derivatives run in `f64` and are rounded once to `f32`.
///
/// # Examples
///
/// ```
/// use ricemath_mie::physical::{wavelength_from_size_parameter, wavelength_from_size_parameter_u};
/// use ricemath_mie::uncertain::Measured;
///
/// let x = Measured::new(10.0_f64, 0.01)?;
/// let radius = Measured::exact(0.5);
/// let n_medium = Measured::exact(1.33);
/// let r = wavelength_from_size_parameter_u(x, radius, n_medium)?;
/// assert_eq!(r.value.to_bits(), wavelength_from_size_parameter(10.0_f64, 0.5, 1.33)?.to_bits());
/// assert!(r.std_dev > 0.0);
/// # Ok::<(), ricemath_mie::uncertain::UncertainError>(())
/// ```
///
/// # See also
///
/// - [`wavelength_from_size_parameter`]: the plain call.
///
/// # References
///
/// - Same method as `wavelength_from_size_parameter`; see its sources.
pub fn wavelength_from_size_parameter_u<T: Float>(
    x: Measured<T>,
    radius: Measured<T>,
    n_medium: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let p = wavelength_from_size_parameter_propagate(
        [x.value(), radius.value(), n_medium.value()],
        [x.std_dev(), radius.std_dev(), n_medium.std_dev()],
        None,
    )?;
    Ok(p.output)
}

/// `wavelength_from_size_parameter` with arrays of values and standard deviations, an optional correlation matrix, and
/// the full gradient (also of an exact input).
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
/// use ricemath_mie::physical::wavelength_from_size_parameter_propagate;
///
/// let p = wavelength_from_size_parameter_propagate([10.0_f64, 0.5, 1.33], [0.0; 3], None)?;
/// assert_eq!(p.output.std_dev, 0.0);
/// assert!(p.gradient[0] != 0.0);
/// # Ok::<(), ricemath_mie::uncertain::UncertainError>(())
/// ```
///
/// # See also
///
/// - [`wavelength_from_size_parameter`]: the plain call.
///
/// # References
///
/// - Same method as `wavelength_from_size_parameter`; see its sources.
pub fn wavelength_from_size_parameter_propagate<T: Float>(
    values: [T; 3],
    std_devs: [T; 3],
    correlation: Option<&[[T; 3]; 3]>,
) -> Result<Propagated<T, 3>, UncertainError> {
    const NAMES: [&str; 3] = ["x", "radius", "n_medium"];
    check_std_devs(&std_devs, &NAMES)?;
    let r = read_corr(correlation)?;
    let [x, radius, n_medium] = values;
    let v = wavelength_from_size_parameter(x, radius, n_medium)?;
    let [x_f, radius_f, n_medium_f] = to_f64s(&values);
    let u = to_f64s(&std_devs);
    let grad = [
        -(2.0 * PI * radius_f * n_medium_f) / (x_f * x_f),
        2.0 * PI * n_medium_f / x_f,
        2.0 * PI * radius_f / x_f,
    ];
    let warning = near_lower(
        &[x_f, radius_f, n_medium_f],
        &u,
        &NAMES,
        &[false, false, false],
    );
    make(v, grad, &std_devs, &r, warning)
}

/// `efficiency_from_cross_section` with a standard deviation: the value is the plain result, bit for bit.
///
/// # Usage
///
/// Use it when the inputs are measured numbers with a standard deviation; the plain call needs none.
///
/// The inputs are measured numbers in the order of [`efficiency_from_cross_section`]. The result carries a `near_limit`
/// warning, naming the input, when a nominal value plus or minus 2 standard deviations reaches
/// the edge of its range. The formula has no seam and no jump.
///
/// # Errors
///
/// [`UncertainError::Plain`] with the error of [`efficiency_from_cross_section`].
///
/// # Precision
///
/// For `f32` the value is the plain result, bit for bit; the derivatives run in `f64` and are rounded once to `f32`.
///
/// # Examples
///
/// ```
/// use ricemath_mie::physical::{efficiency_from_cross_section, efficiency_from_cross_section_u};
/// use ricemath_mie::uncertain::Measured;
///
/// let c = Measured::new(0.5_f64, 0.01)?;
/// let radius = Measured::exact(2.0);
/// let r = efficiency_from_cross_section_u(c, radius)?;
/// assert_eq!(r.value.to_bits(), efficiency_from_cross_section(0.5_f64, 2.0)?.to_bits());
/// assert!(r.std_dev > 0.0);
/// # Ok::<(), ricemath_mie::uncertain::UncertainError>(())
/// ```
///
/// # See also
///
/// - [`efficiency_from_cross_section`]: the plain call.
///
/// # References
///
/// - Same method as `efficiency_from_cross_section`; see its sources.
pub fn efficiency_from_cross_section_u<T: Float>(
    c: Measured<T>,
    radius: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let p = efficiency_from_cross_section_propagate(
        [c.value(), radius.value()],
        [c.std_dev(), radius.std_dev()],
        None,
    )?;
    Ok(p.output)
}

/// `efficiency_from_cross_section` with arrays of values and standard deviations, an optional correlation matrix, and
/// the full gradient (also of an exact input).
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
/// use ricemath_mie::physical::efficiency_from_cross_section_propagate;
///
/// let p = efficiency_from_cross_section_propagate([0.5_f64, 2.0], [0.0; 2], None)?;
/// assert_eq!(p.output.std_dev, 0.0);
/// assert!(p.gradient[0] != 0.0);
/// # Ok::<(), ricemath_mie::uncertain::UncertainError>(())
/// ```
///
/// # See also
///
/// - [`efficiency_from_cross_section`]: the plain call.
///
/// # References
///
/// - Same method as `efficiency_from_cross_section`; see its sources.
pub fn efficiency_from_cross_section_propagate<T: Float>(
    values: [T; 2],
    std_devs: [T; 2],
    correlation: Option<&[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError> {
    const NAMES: [&str; 2] = ["c", "radius"];
    check_std_devs(&std_devs, &NAMES)?;
    let r = read_corr(correlation)?;
    let [c, radius] = values;
    let v = efficiency_from_cross_section(c, radius)?;
    let [c_f, radius_f] = to_f64s(&values);
    let u = to_f64s(&std_devs);
    let grad = [
        1.0 / (PI * radius_f * radius_f),
        -2.0 * c_f / (PI * radius_f * radius_f * radius_f),
    ];
    let warning = near_lower(&[c_f, radius_f], &u, &NAMES, &[true, false]);
    make(v, grad, &std_devs, &r, warning)
}

/// `mass_extinction_coefficient` with a standard deviation: the value is the plain result, bit for bit.
///
/// # Usage
///
/// Use it when the inputs are measured numbers with a standard deviation; the plain call needs none.
///
/// The inputs are measured numbers in the order of [`mass_extinction_coefficient`]. The result carries a `near_limit`
/// warning, naming the input, when a nominal value plus or minus 2 standard deviations reaches
/// the edge of its range. The formula has no seam and no jump.
///
/// # Errors
///
/// [`UncertainError::Plain`] with the error of [`mass_extinction_coefficient`].
///
/// # Precision
///
/// For `f32` the value is the plain result, bit for bit; the derivatives run in `f64` and are rounded once to `f32`.
///
/// # Examples
///
/// ```
/// use ricemath_mie::physical::{mass_extinction_coefficient, mass_extinction_coefficient_u};
/// use ricemath_mie::uncertain::Measured;
///
/// let q_ext = Measured::new(2.0_f64, 0.01)?;
/// let radius = Measured::exact(1.0e-6);
/// let density = Measured::exact(1500.0);
/// let r = mass_extinction_coefficient_u(q_ext, radius, density)?;
/// assert_eq!(r.value.to_bits(), mass_extinction_coefficient(2.0_f64, 1.0e-6, 1500.0)?.to_bits());
/// assert!(r.std_dev > 0.0);
/// # Ok::<(), ricemath_mie::uncertain::UncertainError>(())
/// ```
///
/// # See also
///
/// - [`mass_extinction_coefficient`]: the plain call.
///
/// # References
///
/// - Same method as `mass_extinction_coefficient`; see its sources.
pub fn mass_extinction_coefficient_u<T: Float>(
    q_ext: Measured<T>,
    radius: Measured<T>,
    density: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let p = mass_extinction_coefficient_propagate(
        [q_ext.value(), radius.value(), density.value()],
        [q_ext.std_dev(), radius.std_dev(), density.std_dev()],
        None,
    )?;
    Ok(p.output)
}

/// `mass_extinction_coefficient` with arrays of values and standard deviations, an optional correlation matrix, and
/// the full gradient (also of an exact input).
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
/// use ricemath_mie::physical::mass_extinction_coefficient_propagate;
///
/// let p = mass_extinction_coefficient_propagate([2.0_f64, 1.0e-6, 1500.0], [0.0; 3], None)?;
/// assert_eq!(p.output.std_dev, 0.0);
/// assert!(p.gradient[0] != 0.0);
/// # Ok::<(), ricemath_mie::uncertain::UncertainError>(())
/// ```
///
/// # See also
///
/// - [`mass_extinction_coefficient`]: the plain call.
///
/// # References
///
/// - Same method as `mass_extinction_coefficient`; see its sources.
pub fn mass_extinction_coefficient_propagate<T: Float>(
    values: [T; 3],
    std_devs: [T; 3],
    correlation: Option<&[[T; 3]; 3]>,
) -> Result<Propagated<T, 3>, UncertainError> {
    const NAMES: [&str; 3] = ["q_ext", "radius", "density"];
    check_std_devs(&std_devs, &NAMES)?;
    let r = read_corr(correlation)?;
    let [q_ext, radius, density] = values;
    let v = mass_extinction_coefficient(q_ext, radius, density)?;
    let [q_ext_f, radius_f, density_f] = to_f64s(&values);
    let u = to_f64s(&std_devs);
    let grad = [
        3.0 / (4.0 * density_f * radius_f),
        -3.0 * q_ext_f / (4.0 * density_f * radius_f * radius_f),
        -3.0 * q_ext_f / (4.0 * density_f * density_f * radius_f),
    ];
    let warning = near_lower(
        &[q_ext_f, radius_f, density_f],
        &u,
        &NAMES,
        &[true, false, false],
    );
    make(v, grad, &std_devs, &r, warning)
}

#[rustfmt::skip]
#[path = "generated/physical.rs"]
mod forms;
pub use forms::*;
