//! The logarithmic derivative `D_n(z) = psi_n'(z) / psi_n(z)` by downward recurrence.
//!
//! Design point C6 (`PLAN.md`). The recurrence `D_(n-1) = n/z - 1 / (D_n + n/z)` is stable
//! downward. It starts with `D = 0` at the index of [`start_index`], high enough above
//! `max(n_max, |z|)` that the error of the start has decayed below the rounding error when
//! the recurrence reaches the orders that the series needs.

use crate::complex::Complex;
use crate::float::{Float, recurrence_index};

/// The start index of the downward recurrence: `max(n_max, ceil(|z|)) + ceil(8 cbrt(|z|)) +
/// 16`, computed in `f64`.
pub(crate) fn start_index(n_max: usize, abs_z: f64) -> usize {
    let ceil_z = recurrence_index(libm::ceil(abs_z));
    n_max.max(ceil_z) + recurrence_index(libm::ceil(8.0 * libm::cbrt(abs_z))) + 16
}

/// Writes `D_n(z)` to `out[n - 1]` for `n = 1..=out.len()`.
///
/// For a real `z = (a, +0)` with `a > 0`, and for an imaginary `z = (+0, b)` with `b > 0`,
/// the complex steps keep `D_n` on the same axis, with the other part `+0`. These steps run
/// on that one part with the same operations that the complex division (Smith's algorithm)
/// does there, so the bits are those of the complex steps and the loop over the start index
/// (up to about `1e7` at `|m x| = 1e7`) is faster. An infinite divisor gives the same bits on
/// both paths, and from `D = 0` the part on the axis is never NaN; a step whose divisor is
/// zero, and every step after it, runs the complex step.
pub(crate) fn log_derivative<T: Float>(z: Complex<T>, out: &mut [Complex<T>]) {
    let n_max = out.len();
    let mut axis = Axis::of(z);
    let mut d = Complex::real(T::ZERO);
    for n in (1..=start_index(n_max, z.abs().to_f64())).rev() {
        if let Some(slot) = out.get_mut(n - 1) {
            *slot = d;
        }
        let nt = T::from_f64(exact_f64(u32::try_from(n).unwrap_or(u32::MAX)));
        match axis {
            Axis::Real => {
                // (n, +0) / (a, +0) = (n / a, +0); 1 / (s, +0) = (1 / s, -0 or +0).
                let nx = nt / z.re;
                let s = d.re + nx;
                if is_nonzero(s) {
                    d = Complex::new(nx - T::ONE / s, T::ZERO);
                    continue;
                }
            }
            Axis::Imaginary => {
                // (n, +0) / (+0, b) = (+0, -n / b); 1 / (+0, t) = (-0 or +0, -1 / t).
                let ny = -nt / z.im;
                let t = d.im + ny;
                if is_nonzero(t) {
                    d = Complex::new(T::ZERO, ny - -T::ONE / t);
                    continue;
                }
            }
            Axis::Complex => {}
        }
        axis = Axis::Complex;
        let nz = Complex::real(nt) / z;
        d = nz - Complex::real(T::ONE) / (d + nz);
    }
}

/// `f64::from(n)`, built from the bits with integer operations only (the value is exact).
///
/// An emulator runs each floating-point operation as a slow call; the integer form keeps the
/// loop of [`log_derivative`] to its divisions, its sum and its difference.
fn exact_f64(n: u32) -> f64 {
    if n == 0 {
        return 0.0;
    }
    let exp = n.ilog2();
    let mantissa = (u64::from(n) << (52 - exp)) & ((1_u64 << 52) - 1);
    f64::from_bits((u64::from(1023 + exp) << 52) | mantissa)
}

/// `v != 0` (true also for NaN), from the bits with integer operations only.
fn is_nonzero<T: Float>(v: T) -> bool {
    v.to_f64().to_bits() << 1 != 0
}

/// The axis on which the downward recurrence of [`log_derivative`] stays.
#[derive(Clone, Copy)]
enum Axis {
    /// `z = (a, +0)`, `0 < a < inf`.
    Real,
    /// `z = (+0, b)`, `0 < b < inf`.
    Imaginary,
    /// Any other `z`, or a step after a zero or non-finite divisor.
    Complex,
}

impl Axis {
    fn of<T: Float>(z: Complex<T>) -> Self {
        let positive_zero = |v: T| v.to_f64().to_bits() == 0;
        if positive_zero(z.im) && z.re > T::ZERO && z.re.is_finite() {
            Self::Real
        } else if positive_zero(z.re) && z.im > T::ZERO && z.im.is_finite() {
            Self::Imaginary
        } else {
            Self::Complex
        }
    }
}

/// The complex steps of [`log_derivative`] only, for the tests.
#[cfg(test)]
fn log_derivative_complex<T: Float>(z: Complex<T>, out: &mut [Complex<T>]) {
    let n_max = out.len();
    let mut d = Complex::real(T::ZERO);
    for n in (1..=start_index(n_max, z.abs().to_f64())).rev() {
        if let Some(slot) = out.get_mut(n - 1) {
            *slot = d;
        }
        let nz = Complex::real(T::from_f64(f64::from(u32::try_from(n).unwrap_or(u32::MAX)))) / z;
        d = nz - Complex::real(T::ONE) / (d + nz);
    }
}

/// Writes `D_n(x)` of a real `x` to `out[n - 1].re` for `n = n_low + 1..=out.len()`; the
/// other elements are not changed.
pub(crate) fn log_derivative_real<T: Float>(x: T, n_low: usize, out: &mut [Complex<T>]) {
    let n_max = out.len();
    let mut d = T::ZERO;
    for n in (n_low + 1..=start_index(n_max, x.to_f64())).rev() {
        if let Some(slot) = out.get_mut(n - 1) {
            slot.re = d;
        }
        let nx = T::from_f64(f64::from(u32::try_from(n).unwrap_or(u32::MAX))) / x;
        d = nx - T::ONE / (d + nx);
    }
}

#[cfg(test)]
mod tests {
    use super::{log_derivative, log_derivative_complex, log_derivative_real, start_index};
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

    /// The integer forms give the bits of `f64::from` and of `!= 0`.
    #[test]
    fn integer_forms_match_the_float_operations() {
        for n in (0..=4096_u32).chain([1 << 20, (1 << 24) + 1, 10_001_745, u32::MAX - 1, u32::MAX])
        {
            assert_eq!(super::exact_f64(n).to_bits(), f64::from(n).to_bits(), "{n}");
        }
        for v in [
            0.0_f64,
            -0.0,
            1.0,
            -1.0,
            f64::from_bits(1),
            f64::NAN,
            f64::INFINITY,
            -f64::MIN_POSITIVE,
        ] {
            assert_eq!(super::is_nonzero(v), v != 0.0, "{v}");
            assert_eq!(
                super::is_nonzero(<f32 as Float>::from_f64(v)),
                <f32 as Float>::from_f64(v) != 0.0,
                "{v}"
            );
        }
    }

    /// The one-axis steps give the bits of the complex steps, also for both signs of zero.
    #[test]
    fn axis_steps_keep_the_bits_of_the_complex_steps() {
        fn same<T: Float + core::fmt::Debug>(z: Complex<T>, n: usize) {
            let mut fast = [Complex::real(T::ZERO); 300];
            let mut slow = fast;
            log_derivative(z, &mut fast[..n]);
            log_derivative_complex(z, &mut slow[..n]);
            for (k, (f, s)) in fast[..n].iter().zip(&slow[..n]).enumerate() {
                let bits = |c: &Complex<T>| (c.re.to_f64().to_bits(), c.im.to_f64().to_bits());
                assert_eq!(bits(f), bits(s), "z = {z:?}, n = {}", k + 1);
            }
        }
        for v in [1e-3_f64, 0.137, 1.0, 3.17, 19.3, 77.3, 1473.0, 1.0e5] {
            for n in [1, 7, 40, 300] {
                same(Complex::new(v, 0.0), n);
                same(Complex::new(0.0, v), n);
                same(Complex::new(v, -0.0), n);
                same(Complex::new(-0.0, v), n);
                same(Complex::new(-v, 0.0), n);
                same(Complex::new(<f32 as Float>::from_f64(v), 0.0), n);
                same(Complex::new(0.0, <f32 as Float>::from_f64(v)), n);
            }
        }
        // A zero divisor: z = 1 gives D_0 + 1 / z = 0 at some orders only for special z;
        // a subnormal z makes n / z overflow, so the divisors are infinite.
        same(Complex::new(f64::MIN_POSITIVE / 1e10, 0.0), 3);
        same(Complex::new(0.0, f64::MIN_POSITIVE / 1e10), 3);
    }

    /// A `z` off both positive half axes (a zero, a signed zero, a negative imaginary part)
    /// runs the complex steps from the first order, so the bits are those of the complex steps.
    #[test]
    fn points_off_the_positive_half_axes_run_the_complex_steps() {
        fn same<T: Float + core::fmt::Debug>(z: Complex<T>) {
            let mut fast = [Complex::real(T::ZERO); 5];
            let mut slow = fast;
            log_derivative(z, &mut fast);
            log_derivative_complex(z, &mut slow);
            let bits = |c: &Complex<T>| (c.re.to_f64().to_bits(), c.im.to_f64().to_bits());
            for (k, (f, s)) in fast.iter().zip(&slow).enumerate() {
                assert_eq!(bits(f), bits(s), "z = {z:?}, n = {}", k + 1);
            }
        }
        for (re, im) in [(0.0_f64, 0.0), (-0.0, 0.0), (0.0, -0.0), (-0.0, -0.0)] {
            same(Complex::new(re, im));
            same(Complex::new(
                <f32 as Float>::from_f64(re),
                <f32 as Float>::from_f64(im),
            ));
        }
        for v in [1e-3_f64, 0.137, 1.0, 3.17, 19.3] {
            same(Complex::new(0.0, -v));
            same(Complex::new(-0.0, -v));
            same(Complex::new(0.0, <f32 as Float>::from_f64(-v)));
        }
    }
}
