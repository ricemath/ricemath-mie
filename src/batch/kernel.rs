//! Scalar lanes. Each call preserves the scalar operation order and error checks.
use crate::{Complex, Error, Float};

pub(super) fn scalar<T: Float>(
    xs: &[T],
    ms: &[Complex<T>],
    out: &mut [Result<T, Error>],
    lane: fn(T, Complex<T>) -> Result<T, Error>,
) {
    for ((xs, ms), out) in xs.chunks(64).zip(ms.chunks(64)).zip(out.chunks_mut(64)) {
        let mut values = [Ok(T::ZERO); 64];
        for ((x, m), value) in xs.iter().zip(ms).zip(&mut values) {
            *value = lane(*x, *m);
        }
        for (dst, value) in out.iter_mut().zip(values) {
            *dst = value;
        }
    }
}
