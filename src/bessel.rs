//! The logarithmic derivative `D_n(z) = psi_n'(z) / psi_n(z)` by downward recurrence.
//!
//! Design point C6 (`PLAN.md`). The recurrence `D_(n-1) = n/z - 1 / (D_n + n/z)` is stable
//! downward. It starts with `D = 0` at the index of [`start_index`], high enough above
//! `max(n_max, |z|)` that the error of the start has decayed below the rounding error when
//! the recurrence reaches the orders that the series needs.

#![expect(
    clippy::cast_possible_truncation,
    clippy::cast_precision_loss,
    clippy::cast_sign_loss,
    clippy::indexing_slicing,
    reason = "lint standard v1 baseline: refactory clears it"
)]

use crate::complex::Complex;
use crate::float::Float;

/// The start index of the downward recurrence: `max(n_max, ceil(|z|)) + ceil(8 cbrt(|z|)) +
/// 16`, computed in `f64`.
pub(crate) fn start_index(n_max: usize, abs_z: f64) -> usize {
    let ceil_z = libm::ceil(abs_z) as usize;
    n_max.max(ceil_z) + libm::ceil(8.0 * libm::cbrt(abs_z)) as usize + 16
}

/// Writes `D_n(z)` to `out[n - 1]` for `n = 1..=out.len()`.
pub(crate) fn log_derivative<T: Float>(z: Complex<T>, out: &mut [Complex<T>]) {
    let n_max = out.len();
    let mut d = Complex::real(T::ZERO);
    for n in (1..=start_index(n_max, z.abs().to_f64())).rev() {
        if n <= n_max {
            out[n - 1] = d;
        }
        let nz = Complex::real(T::from_f64(n as f64)) / z;
        d = nz - Complex::real(T::ONE) / (d + nz);
    }
}

/// Writes `D_n(x)` of a real `x` to `out[n - 1].re` for `n = n_low + 1..=out.len()`; the
/// other elements are not changed.
pub(crate) fn log_derivative_real<T: Float>(x: T, n_low: usize, out: &mut [Complex<T>]) {
    let n_max = out.len();
    let mut d = T::ZERO;
    for n in (n_low + 1..=start_index(n_max, x.to_f64())).rev() {
        if n <= n_max {
            out[n - 1].re = d;
        }
        let nx = T::from_f64(n as f64) / x;
        d = nx - T::ONE / (d + nx);
    }
}

#[cfg(test)]
mod tests {
    use super::{log_derivative, log_derivative_real, start_index};
    use crate::complex::Complex;
    use crate::float::Float;

    #[test]
    fn start_index_rule() {
        assert_eq!(start_index(10, 0.0), 26);
        assert_eq!(start_index(10, 1.0), 10 + 8 + 16);
        assert_eq!(start_index(3, 27.0), 27 + 24 + 16);
    }

    /// `D_1(x) = 1 / (1/x - cot x) - 1/x`, from `psi_1 = sin x / x - cos x`.
    #[test]
    fn first_order_against_the_closed_form() {
        for x in [0.5_f64, 2.0, 7.5] {
            let mut out = [Complex::real(0.0); 3];
            log_derivative(Complex::real(x), &mut out);
            let want = 1.0 / (1.0 / x - Float::cos(x) / Float::sin(x)) - 1.0 / x;
            assert!(Float::abs(out[0].re - want) < 1e-14, "x = {x}");
            assert_eq!(out[0].im, 0.0);
            let mut real = [Complex::real(0.0); 3];
            log_derivative_real(x, 0, &mut real);
            assert!(Float::abs(real[0].re - want) < 1e-14, "x = {x}");
        }
    }

    /// For a large positive imaginary part, `D_n(z)` tends to `cot(z)`, that is to `-i`.
    #[test]
    fn large_imaginary_argument() {
        let mut out = [Complex::real(0.0_f32); 2];
        log_derivative(Complex::new(1.0, 200.0), &mut out);
        assert!(Float::abs(out[0].re) < 1e-2 && Float::abs(out[0].im + 1.0) < 1e-2);
    }
}
