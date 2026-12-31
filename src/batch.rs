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
        let Self::LengthMismatch {
            name,
            expected,
            actual,
        } = self;
        write!(
            f,
            "length mismatch for {name}: expected {expected}, got {actual}"
        )
    }
}

impl core::error::Error for BatchError {}

/// Name of the batch kernel in use.
/// # Usage
/// Identifies the backend.
/// # Precision
/// Returns `"scalar"`, `"avx2"` with `simd` and `std` on a processor with AVX2, or `"neon"`
/// with `simd` on ARM64. The same kernel serves f32 and f64.
/// # Examples
/// ```
/// assert!(["scalar", "avx2", "neon"].contains(&ricemath_mie::batch_kernel()));
/// ```
/// # See also
/// [`rayleigh_q_sca_batch`] uses this backend.
/// It reports which batch kernel runs on this machine. Use it to log or test the code path.
/// - Reading: [Single instruction, multiple data](https://en.wikipedia.org/wiki/Single_instruction,_multiple_data) on English Wikipedia.
///
/// # References
///
/// - Method: docs/methods/batch.md, section `batch_kernel` (kind: definition).
#[must_use]
pub fn batch_kernel() -> &'static str {
    #[cfg(feature = "simd")]
    return crate::simd::kernel_name();
    #[cfg(not(feature = "simd"))]
    "scalar"
}

/// Test hook: force the scalar kernel. It changes no result bits.
#[cfg(feature = "simd")]
#[doc(hidden)]
pub mod test_hook {
    /// Force the scalar kernel (`true`) or allow the run-time choice (`false`).
    /// # Usage
    /// Select the scalar backend for tests. This setting applies to all threads.
    /// Restore the run-time choice after the test.
    /// # Examples
    /// ```
    /// use ricemath_mie::batch::test_hook::force_scalar_kernel;
    /// force_scalar_kernel(true);
    /// assert_eq!(ricemath_mie::batch_kernel(), "scalar");
    /// force_scalar_kernel(false);
    /// ```
    /// # See also
    /// [`crate::batch_kernel`] reports the selected backend.
    /// It forces the scalar batch kernel on or off. Use it in tests to compare the code paths.
    /// - Reading: [Single instruction, multiple data](https://en.wikipedia.org/wiki/Single_instruction,_multiple_data) on English Wikipedia.
    ///
    /// # References
    ///
    /// - Method: docs/methods/batch.md, section `force_scalar_kernel` (kind: definition).
    pub fn force_scalar_kernel(on: bool) {
        crate::simd::force_scalar(on);
    }
}

/// Batch scattering efficiency in the Rayleigh limit.
/// # Usage
/// Evaluate [`rayleigh_q_sca`] per lane with equal length slices.
/// # Errors
/// [`BatchError`] leaves outputs unchanged. Each lane stores its scalar value or [`Error`].
/// # Precision
/// Scalar bits and operation order, in f32 or f64.
/// # Examples
/// ```
/// use ricemath_mie::{Complex, rayleigh_q_sca_batch};
/// rayleigh_q_sca_batch(&[0.01], &[Complex::real(1.5)], &mut [Ok(0.0_f64)])?;
/// # Ok::<(), ricemath_mie::BatchError>(())
/// ```
/// # See also
/// [`rayleigh_q_sca`] defines the input domain.
/// It computes the Rayleigh scattering efficiency for many sizes in one call. Use it for large arrays of small particles.
/// - Reading: [Rayleigh scattering](https://en.wikipedia.org/wiki/Rayleigh_scattering) on English Wikipedia.
///
/// # References
///
/// - Same method as `rayleigh_q_sca`; see its sources.
/// - Gap: same as `rayleigh_q_sca`, which is in the gap list.
pub fn rayleigh_q_sca_batch<T: Float>(
    xs: &[T],
    m: &[Complex<T>],
    out: &mut [Result<T, Error>],
) -> Result<(), BatchError> {
    kernel::scalar(
        xs,
        m,
        out,
        rayleigh_q_sca,
        #[cfg(feature = "simd")]
        crate::simd::Op::Sca,
    )
}

/// Batch absorption efficiency in the Rayleigh limit.
/// # Usage
/// Evaluate [`rayleigh_q_abs`] per lane with equal length slices.
/// # Errors
/// [`BatchError`] leaves outputs unchanged. Each lane stores its scalar value or [`Error`].
/// # Precision
/// Scalar bits and operation order, in f32 or f64.
/// # Examples
/// ```
/// use ricemath_mie::{Complex, rayleigh_q_abs_batch};
/// rayleigh_q_abs_batch(&[0.01], &[Complex::real(1.5)], &mut [Ok(0.0_f64)])?;
/// # Ok::<(), ricemath_mie::BatchError>(())
/// ```
/// # See also
/// [`rayleigh_q_abs`] defines the input domain.
/// It computes the Rayleigh absorption efficiency for many sizes in one call. Use it for large arrays of small particles.
/// - Reading: [Rayleigh scattering](https://en.wikipedia.org/wiki/Rayleigh_scattering) on English Wikipedia.
///
/// # References
///
/// - Same method as `rayleigh_q_abs`; see its sources.
/// - Gap: same as `rayleigh_q_abs`, which is in the gap list.
pub fn rayleigh_q_abs_batch<T: Float>(
    xs: &[T],
    m: &[Complex<T>],
    out: &mut [Result<T, Error>],
) -> Result<(), BatchError> {
    kernel::scalar(
        xs,
        m,
        out,
        rayleigh_q_abs,
        #[cfg(feature = "simd")]
        crate::simd::Op::Abs,
    )
}

/// Batch extinction efficiency in the Rayleigh limit.
/// # Usage
/// Evaluate [`rayleigh_q_ext`] per lane with equal length slices.
/// # Errors
/// [`BatchError`] leaves outputs unchanged. Each lane stores its scalar value or [`Error`].
/// # Precision
/// Scalar bits and operation order, in f32 or f64.
/// # Examples
/// ```
/// use ricemath_mie::{Complex, rayleigh_q_ext_batch};
/// rayleigh_q_ext_batch(&[0.01], &[Complex::real(1.5)], &mut [Ok(0.0_f64)])?;
/// # Ok::<(), ricemath_mie::BatchError>(())
/// ```
/// # See also
/// [`rayleigh_q_ext`] defines the input domain.
/// It computes the Rayleigh extinction efficiency for many sizes in one call. Use it for large arrays of small particles.
/// - Reading: [Rayleigh scattering](https://en.wikipedia.org/wiki/Rayleigh_scattering) on English Wikipedia.
///
/// # References
///
/// - Same method as `rayleigh_q_ext`; see its sources.
/// - Gap: same as `rayleigh_q_ext`, which is in the gap list.
pub fn rayleigh_q_ext_batch<T: Float>(
    xs: &[T],
    m: &[Complex<T>],
    out: &mut [Result<T, Error>],
) -> Result<(), BatchError> {
    kernel::scalar(
        xs,
        m,
        out,
        rayleigh_q_ext,
        #[cfg(feature = "simd")]
        crate::simd::Op::Ext,
    )
}

#[rustfmt::skip]
#[path = "generated/batch.rs"]
mod forms;
pub use forms::*;
