//! The error type of every function, and the shared input and result checks.
//!
//! Design point C4 (`PLAN.md`). The checks are crate-internal. A function checks its inputs
//! first, in the order of its arguments (`x`, then `m`, then `mu`, then the work slices), and
//! computes nothing before they pass. The first input that fails is the name in the error.

use core::fmt;

use crate::complex::Complex;
use crate::float::Float;

/// The smallest size parameter that the Mie functions accept: `2^-20` (about `9.54e-7`).
/// Below it, use the small-sphere functions of the module `rayleigh`.
pub const MIN_SIZE_PARAMETER: f64 = 1.0 / 1_048_576.0;

/// The largest size parameter that the Mie functions accept: `1e4`.
pub const MAX_SIZE_PARAMETER: f64 = 1e4;

/// The largest modulus of the refractive index that the functions accept: `1000`.
pub const MAX_INDEX_MODULUS: f64 = 1000.0;

/// Why a function gave no value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// An input is not valid: NaN, infinite, outside its domain, or a work slice that is too
    /// short.
    InvalidInput {
        /// The name of the argument (`"x"`, `"m"`, `"mu"`, `"a"`, `"b"`, `"work"`,
        /// `"radius"`, `"wavelength"`, `"n_medium"`, `"q"`).
        name: &'static str,
        /// What is wrong.
        reason: &'static str,
    },
    /// The inputs are valid, but the result is not a finite value of the type.
    NoValue {
        /// Why.
        reason: &'static str,
    },
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidInput { name, reason } => write!(f, "invalid input {name}: {reason}"),
            Self::NoValue { reason } => write!(f, "no value: {reason}"),
        }
    }
}

impl core::error::Error for Error {}

fn invalid(name: &'static str, reason: &'static str) -> Error {
    Error::InvalidInput { name, reason }
}

/// Checks a size parameter of the Mie functions: finite, at least [`MIN_SIZE_PARAMETER`] and
/// at most [`MAX_SIZE_PARAMETER`] (name `"x"`).
pub(crate) fn check_x<T: Float>(x: T) -> Result<(), Error> {
    let v = x.to_f64();
    if v.is_finite() && (MIN_SIZE_PARAMETER..=MAX_SIZE_PARAMETER).contains(&v) {
        Ok(())
    } else {
        Err(invalid("x", "must be finite and between 2^-20 and 1e4"))
    }
}

/// Checks a refractive index: both parts finite and at least 0, the modulus greater than 0
/// and at most [`MAX_INDEX_MODULUS`] (name `"m"`).
pub(crate) fn check_m<T: Float>(m: Complex<T>) -> Result<(), Error> {
    let (re, im) = (m.re.to_f64(), m.im.to_f64());
    let modulus = libm::hypot(re, im);
    if re.is_finite()
        && im.is_finite()
        && re >= 0.0
        && im >= 0.0
        && modulus > 0.0
        && modulus <= MAX_INDEX_MODULUS
    {
        Ok(())
    } else {
        Err(invalid(
            "m",
            "both parts must be finite and at least 0, the modulus greater than 0 and at most 1000",
        ))
    }
}

/// Checks the cosine of a scattering angle: finite and between -1 and 1 (name `"mu"`).
#[allow(dead_code)] // The amplitude, Mueller and phase rows of PLAN.md call it.
pub(crate) fn check_mu<T: Float>(mu: T) -> Result<(), Error> {
    if mu.is_finite() && mu >= -T::ONE && mu <= T::ONE {
        Ok(())
    } else {
        Err(invalid("mu", "must be finite and between -1 and 1"))
    }
}

/// Checks that `v` is finite and greater than 0.
#[allow(dead_code)] // The physical row of PLAN.md calls it.
pub(crate) fn check_positive<T: Float>(name: &'static str, v: T) -> Result<(), Error> {
    if v.is_finite() && v > T::ZERO {
        Ok(())
    } else {
        Err(invalid(name, "must be finite and greater than 0"))
    }
}

/// Checks that `v` is finite and at least 0.
#[allow(dead_code)] // The physical row of PLAN.md calls it.
pub(crate) fn check_non_negative<T: Float>(name: &'static str, v: T) -> Result<(), Error> {
    if v.is_finite() && v >= T::ZERO {
        Ok(())
    } else {
        Err(invalid(name, "must be finite and at least 0"))
    }
}

/// Checks that a slice has at least `need` elements (name: the argument).
pub(crate) fn check_len(name: &'static str, len: usize, need: usize) -> Result<(), Error> {
    if len >= need {
        Ok(())
    } else {
        Err(invalid(
            name,
            "is shorter than the stated rule (see work_len)",
        ))
    }
}

/// Returns `v` when it is finite, else [`Error::NoValue`].
#[allow(dead_code)] // The function rows of PLAN.md call it.
pub(crate) fn value<T: Float>(v: T) -> Result<T, Error> {
    if v.is_finite() {
        Ok(v)
    } else {
        Err(Error::NoValue {
            reason: "the result is not a finite value of the type",
        })
    }
}

/// Returns `v` when both parts are finite, else [`Error::NoValue`].
#[allow(dead_code)] // The function rows of PLAN.md call it.
pub(crate) fn complex_value<T: Float>(v: Complex<T>) -> Result<Complex<T>, Error> {
    if v.is_finite() {
        Ok(v)
    } else {
        Err(Error::NoValue {
            reason: "the result is not a finite value of the type",
        })
    }
}

#[cfg(test)]
mod tests {
    use super::{
        Error, check_len, check_m, check_mu, check_non_negative, check_positive, check_x,
        complex_value, value,
    };
    use crate::complex::Complex;

    #[test]
    fn checks() {
        assert_eq!(check_x(1.0_f64), Ok(()));
        assert_eq!(check_x(1e4_f32), Ok(()));
        assert_eq!(check_x(1e-6_f32), Ok(()));
        for bad in [0.0, -1.0, 1e-7, 1.0001e4, f64::NAN, f64::INFINITY] {
            assert!(matches!(
                check_x(bad),
                Err(Error::InvalidInput { name: "x", .. })
            ));
        }
        assert_eq!(check_m(Complex::new(1.5_f64, 0.0)), Ok(()));
        assert_eq!(check_m(Complex::new(0.0_f32, 3.0)), Ok(()));
        for bad in [
            (-0.1, 0.0),
            (1.5, -0.01),
            (0.0, 0.0),
            (1000.0, 1.0),
            (f64::NAN, 0.0),
        ] {
            assert!(matches!(
                check_m(Complex::new(bad.0, bad.1)),
                Err(Error::InvalidInput { name: "m", .. })
            ));
        }
        assert_eq!(check_mu(-1.0_f64), Ok(()));
        assert!(check_mu(1.0_f32 + f32::EPSILON).is_err());
        assert!(check_mu(f64::NAN).is_err());
        assert_eq!(check_positive("radius", 1e-9_f64), Ok(()));
        assert!(check_positive("radius", 0.0_f32).is_err());
        assert_eq!(check_non_negative("q", 0.0_f64), Ok(()));
        assert!(check_non_negative("q", -1e-300_f64).is_err());
        assert_eq!(check_len("work", 4, 4), Ok(()));
        assert!(matches!(
            check_len("work", 3, 4),
            Err(Error::InvalidInput { name: "work", .. })
        ));
        assert_eq!(value(0.5_f64), Ok(0.5));
        assert!(matches!(value(f64::INFINITY), Err(Error::NoValue { .. })));
        assert!(complex_value(Complex::new(1.0_f32, f32::NAN)).is_err());
    }

    #[cfg(feature = "std")]
    #[test]
    fn errors_display() {
        extern crate std;
        use std::string::ToString;
        let e = Error::InvalidInput {
            name: "x",
            reason: "r",
        };
        assert_eq!(e.to_string(), "invalid input x: r");
        assert_eq!(Error::NoValue { reason: "r" }.to_string(), "no value: r");
        let e: &dyn core::error::Error = &e;
        assert!(e.source().is_none());
    }
}
