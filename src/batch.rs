//! Slice APIs for the leading Rayleigh efficiencies, with scalar lane semantics.
//!
//! All slices must have equal lengths. Lengths are checked before any output is written.
//! Empty batches succeed. A lane error does not stop other lanes. At most 64 results are
//! held on the stack at once. The crate allocates nothing and supports `no_std`.
use core::fmt;

use crate::{Complex, Error, Float, rayleigh_q_abs, rayleigh_q_ext, rayleigh_q_sca};

mod kernel;

/// A batch shape error, separate from the scalar error stored in each output lane.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum BatchError {
    /// A slice length differs from the length of `xs`.
    LengthMismatch {
        /// The argument: `"m"` or `"out"`, checked in that order.
        name: &'static str,
        /// The length of `xs`.
        expected: usize,
        /// The length of the named slice.
        actual: usize,
    },
}

impl fmt::Display for BatchError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::LengthMismatch {
                name,
                expected,
                actual,
            } => write!(
                f,
                "length mismatch for {name}: expected {expected}, got {actual}"
            ),
        }
    }
}

impl core::error::Error for BatchError {}

fn run<T: Float>(
    xs: &[T],
    m: &[Complex<T>],
    out: &mut [Result<T, Error>],
    lane: fn(T, Complex<T>) -> Result<T, Error>,
) -> Result<(), BatchError> {
    for (name, actual) in [("m", m.len()), ("out", out.len())] {
        if actual != xs.len() {
            return Err(BatchError::LengthMismatch {
                name,
                expected: xs.len(),
                actual,
            });
        }
    }
    kernel::scalar(xs, m, out, lane);
    Ok(())
}

/// Name of the batch kernel in use.
/// # Usage
/// Returns `"scalar"`, independent of precision (f32 or f64).
/// # Examples
/// ```
/// assert_eq!(ricemath_mie::batch_kernel(), "scalar");
/// ```
/// # See also
/// [`rayleigh_q_sca_batch`] uses this backend.
#[must_use]
pub fn batch_kernel() -> &'static str {
    "scalar"
}

/// Batch scattering efficiency in the Rayleigh limit.
/// # Usage
/// Evaluate [`rayleigh_q_sca`] per lane; see the [module contract](self).
/// # Errors
/// [`BatchError`] means unequal lengths; no output is written.
/// Each lane stores its scalar value or [`Error`], independently of other lanes.
/// # Precision
/// Scalar bits and operation order, in f32 or f64.
/// # Examples
/// ```
/// use ricemath_mie::{Complex, rayleigh_q_sca_batch};
/// let mut out = [Ok(0.0_f64)];
/// rayleigh_q_sca_batch(&[0.01], &[Complex::real(1.5)], &mut out)?;
/// # Ok::<(), ricemath_mie::BatchError>(())
/// ```
/// # See also
/// [`rayleigh_q_sca`] defines the input domain.
pub fn rayleigh_q_sca_batch<T: Float>(
    xs: &[T],
    m: &[Complex<T>],
    out: &mut [Result<T, Error>],
) -> Result<(), BatchError> {
    run(xs, m, out, rayleigh_q_sca)
}

/// Batch absorption efficiency in the Rayleigh limit.
/// # Usage
/// Evaluate [`rayleigh_q_abs`] per lane; see the [module contract](self).
/// # Errors
/// [`BatchError`] means unequal lengths; no output is written.
/// Each lane stores its scalar value or [`Error`], independently of other lanes.
/// # Precision
/// Scalar bits and operation order, in f32 or f64.
/// # Examples
/// ```
/// use ricemath_mie::{Complex, rayleigh_q_abs_batch};
/// let mut out = [Ok(0.0_f64)];
/// rayleigh_q_abs_batch(&[0.01], &[Complex::real(1.5)], &mut out)?;
/// # Ok::<(), ricemath_mie::BatchError>(())
/// ```
/// # See also
/// [`rayleigh_q_abs`] defines the input domain.
pub fn rayleigh_q_abs_batch<T: Float>(
    xs: &[T],
    m: &[Complex<T>],
    out: &mut [Result<T, Error>],
) -> Result<(), BatchError> {
    run(xs, m, out, rayleigh_q_abs)
}

/// Batch extinction efficiency in the Rayleigh limit.
/// # Usage
/// Evaluate [`rayleigh_q_ext`] per lane; see the [module contract](self).
/// # Errors
/// [`BatchError`] means unequal lengths; no output is written.
/// Each lane stores its scalar value or [`Error`], independently of other lanes.
/// # Precision
/// Scalar bits and operation order, in f32 or f64.
/// # Examples
/// ```
/// use ricemath_mie::{Complex, rayleigh_q_ext_batch};
/// let mut out = [Ok(0.0_f64)];
/// rayleigh_q_ext_batch(&[0.01], &[Complex::real(1.5)], &mut out)?;
/// # Ok::<(), ricemath_mie::BatchError>(())
/// ```
/// # See also
/// [`rayleigh_q_ext`] defines the input domain.
pub fn rayleigh_q_ext_batch<T: Float>(
    xs: &[T],
    m: &[Complex<T>],
    out: &mut [Result<T, Error>],
) -> Result<(), BatchError> {
    run(xs, m, out, rayleigh_q_ext)
}
