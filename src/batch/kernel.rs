//! Scalar lanes. Each call preserves the scalar operation order and error checks.
use super::BatchError;
use crate::{Complex, Error, Float};

pub(super) fn scalar<T: Float>(
    xs: &[T],
    ms: &[Complex<T>],
    out: &mut [Result<T, Error>],
    lane: fn(T, Complex<T>) -> Result<T, Error>,
    #[cfg(feature = "simd")] op: crate::simd::Op,
) -> Result<(), BatchError> {
    for (name, actual) in [("m", ms.len()), ("out", out.len())] {
        if actual != xs.len() {
            return Err(BatchError::LengthMismatch {
                name,
                expected: xs.len(),
                actual,
            });
        }
    }
    #[cfg(feature = "simd")]
    if crate::simd::run(op, xs, ms, out, lane) {
        return Ok(());
    }
    for ((xs, ms), out) in xs.chunks(64).zip(ms.chunks(64)).zip(out.chunks_mut(64)) {
        let mut values = [Ok(T::ZERO); 64];
        for ((x, m), value) in xs.iter().zip(ms).zip(&mut values) {
            *value = lane(*x, *m);
        }
        let (values, _) = values.split_at(out.len());
        out.copy_from_slice(values);
    }
    Ok(())
}
