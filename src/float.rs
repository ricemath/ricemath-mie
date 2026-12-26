//! The float trait of the crate: the operations that the formulas need, for `f32` and `f64`.
//!
//! Design point C1 (`PLAN.md`): the trait is sealed, so only `f32` and `f64` implement it.
//! Every function that is not exact in IEEE 754 arithmetic goes through the crate `libm`, so
//! a function gives the same bits on every platform.

use core::fmt::{Debug, Display};
use core::ops::{Add, Div, Mul, Neg, Sub};

mod private {
    pub trait Sealed {}
    impl Sealed for f32 {}
    impl Sealed for f64 {}
}

/// A binary floating-point type that the functions accept: `f32` or `f64`.
///
/// The trait is sealed: other crates cannot implement it.
pub trait Float:
    Copy
    + Debug
    + Display
    + Default
    + PartialOrd
    + Add<Output = Self>
    + Sub<Output = Self>
    + Mul<Output = Self>
    + Div<Output = Self>
    + Neg<Output = Self>
    + private::Sealed
    + num_core::measured::MeasuredFloat
{
    /// 0.
    const ZERO: Self;
    /// 1.
    const ONE: Self;
    /// 2.
    const TWO: Self;
    /// 1/2.
    const HALF: Self;
    /// The circle constant pi, rounded to the type.
    const PI: Self;
    /// A quiet NaN.
    const NAN: Self;
    /// The machine epsilon (the distance from 1 to the next larger value).
    const EPSILON: Self;
    /// The smallest positive normal value.
    const MIN_POSITIVE: Self;
    /// The number of significand bits, the hidden bit included (24 or 53).
    const MANTISSA_DIGITS: u32;

    /// The value nearest to `v`.
    fn from_f64(v: f64) -> Self;
    /// The value as `f64` (exact).
    fn to_f64(self) -> f64;
    /// The absolute value.
    #[must_use]
    fn abs(self) -> Self;
    /// The smaller of two values (`other` when `self` is NaN).
    #[must_use]
    fn min(self, other: Self) -> Self;
    /// The larger of two values (`other` when `self` is NaN).
    #[must_use]
    fn max(self, other: Self) -> Self;
    /// The square root (libm).
    #[must_use]
    fn sqrt(self) -> Self;
    /// The cube root (libm).
    #[must_use]
    fn cbrt(self) -> Self;
    /// The sine (libm).
    #[must_use]
    fn sin(self) -> Self;
    /// The cosine (libm).
    #[must_use]
    fn cos(self) -> Self;
    /// `sqrt(self^2 + other^2)` without overflow or underflow of the squares (libm).
    #[must_use]
    fn hypot(self, other: Self) -> Self;
    /// True for NaN.
    fn is_nan(self) -> bool;
    /// True when the value is neither infinite nor NaN.
    fn is_finite(self) -> bool;
}

/// Converts the integer part of a nonnegative recurrence bound below `2^24`.
/// The checked shifts also give zero for bounds below one.
pub(crate) fn recurrence_index(v: f64) -> usize {
    let bits = v.to_bits();
    let exponent = u32::try_from((bits >> 52) & 0x7ff).unwrap_or(0);
    let significand = (bits & ((1_u64 << 52) - 1)) | (1_u64 << 52);
    usize::try_from(significand.checked_shr(1075 - exponent).unwrap_or(0)).unwrap_or(0)
}

/// Rounds the significand to nearest, with ties to even, using integer bits.
fn rounded_significand(significand: u64, shift: u32) -> u32 {
    let whole = significand >> shift;
    let remainder = significand & ((1_u64 << shift) - 1);
    let halfway = 1_u64 << (shift - 1);
    let increment = remainder > halfway || (remainder == halfway && whole & 1 != 0);
    u32::try_from(whole + u64::from(increment)).unwrap_or(0)
}

/// IEEE binary64 to binary32, retaining the sign and rounding once to nearest-even.
/// This encodes the same narrowing as a float cast, including subnormals and overflow.
fn narrow_f64(v: f64) -> f32 {
    let bits = v.to_bits();
    let sign = u32::try_from(bits >> 63).unwrap_or(0) << 31;
    let exponent = i32::try_from((bits >> 52) & 0x7ff).unwrap_or(0) - 1023;
    let fraction = bits & ((1_u64 << 52) - 1);
    let magnitude = if exponent == 1024 {
        let payload = u32::try_from(fraction >> 29).unwrap_or(0);
        0x7f80_0000 | payload | if fraction == 0 { 0 } else { 1 << 22 }
    } else if exponent > 127 {
        0x7f80_0000
    } else if exponent < -150 {
        0
    } else {
        let significand = fraction | (1_u64 << 52);
        if exponent < -126 {
            rounded_significand(significand, u32::try_from(-exponent - 97).unwrap_or(0))
        } else {
            (u32::try_from(exponent + 126).unwrap_or(0) << 23)
                + rounded_significand(significand, 29)
        }
    };
    f32::from_bits(sign | magnitude)
}

macro_rules! impl_float {
    (@from f32, $v:ident) => {
        narrow_f64($v)
    };
    (@from f64, $v:ident) => {
        $v
    };
    (@to f32, $self:ident) => {
        f64::from($self)
    };
    (@to f64, $self:ident) => {
        $self
    };
    // `$t` is `tt`, not `ty`: a `ty` fragment cannot be forwarded into the `@from` / `@to`
    // rules, which match the literal tokens `f32` and `f64`.
    ($t:tt, $bits:ty, $consts:ident, $sqrt:path, $cbrt:path, $sin:path, $cos:path,
     $hypot:path) => {
        impl Float for $t {
            const ZERO: Self = 0.0;
            const ONE: Self = 1.0;
            const TWO: Self = 2.0;
            const HALF: Self = 0.5;
            const PI: Self = core::$consts::consts::PI;
            const NAN: Self = <$t>::NAN;
            const EPSILON: Self = <$t>::EPSILON;
            const MIN_POSITIVE: Self = <$t>::MIN_POSITIVE;
            const MANTISSA_DIGITS: u32 = <$t>::MANTISSA_DIGITS;

            #[inline]
            fn from_f64(v: f64) -> Self {
                impl_float!(@from $t, v)
            }
            #[inline]
            fn to_f64(self) -> f64 {
                impl_float!(@to $t, self)
            }
            #[inline]
            fn abs(self) -> Self {
                <$t>::from_bits(self.to_bits() & !(1 << (<$bits>::BITS - 1)))
            }
            #[inline]
            fn min(self, other: Self) -> Self {
                if self < other { self } else { other }
            }
            #[inline]
            fn max(self, other: Self) -> Self {
                if self > other { self } else { other }
            }
            #[inline]
            fn sqrt(self) -> Self {
                $sqrt(self)
            }
            #[inline]
            fn cbrt(self) -> Self {
                $cbrt(self)
            }
            #[inline]
            fn sin(self) -> Self {
                $sin(self)
            }
            #[inline]
            fn cos(self) -> Self {
                $cos(self)
            }
            #[inline]
            fn hypot(self, other: Self) -> Self {
                $hypot(self, other)
            }
            #[inline]
            fn is_nan(self) -> bool {
                <$t>::is_nan(self)
            }
            #[inline]
            fn is_finite(self) -> bool {
                <$t>::is_finite(self)
            }
        }
    };
}

impl_float!(
    f32,
    u32,
    f32,
    libm::sqrtf,
    libm::cbrtf,
    libm::sinf,
    libm::cosf,
    libm::hypotf
);
impl_float!(
    f64,
    u64,
    f64,
    libm::sqrt,
    libm::cbrt,
    libm::sin,
    libm::cos,
    libm::hypot
);

#[cfg(test)]
mod tests {
    use super::Float;

    #[test]
    fn recurrence_bounds_truncate_exactly() {
        for n in [0_u32, 1, 3, 10_000, 10_000_000] {
            assert_eq!(
                super::recurrence_index(f64::from(n)),
                usize::try_from(n).unwrap()
            );
            assert_eq!(
                super::recurrence_index(f64::from(n) + 0.75),
                usize::try_from(n).unwrap()
            );
        }
    }

    #[test]
    fn narrowing_roundtrips_and_ties() {
        // Exercise both signs, every binary32 exponent, and significand edges.
        for sign in [0_u32, 1 << 31] {
            for exponent in 0_u32..255 {
                for fraction in [0, 1, 2, 0x003f_ffff, 0x007f_fffe] {
                    let bits = sign | (exponent << 23) | fraction;
                    let a = f32::from_bits(bits);
                    let b = f32::from_bits(bits + 1);
                    assert_eq!(super::narrow_f64(f64::from(a)).to_bits(), bits);
                    let half_gap = (f64::from(b) - f64::from(a)) * 0.5;
                    let midpoint = f64::from(a) + half_gap;
                    let even = if bits & 1 == 0 { bits } else { bits + 1 };
                    assert_eq!(super::narrow_f64(midpoint).to_bits(), even);
                }
            }
        }
        assert_eq!(
            super::narrow_f64(f64::MAX).to_bits(),
            f32::INFINITY.to_bits()
        );
        assert_eq!(
            super::narrow_f64(-f64::MAX).to_bits(),
            f32::NEG_INFINITY.to_bits()
        );
        assert_eq!(super::narrow_f64(f64::MIN_POSITIVE).to_bits(), 0);
        assert_eq!(super::narrow_f64(-f64::MIN_POSITIVE).to_bits(), 1 << 31);
        assert!(super::narrow_f64(f64::NAN).is_nan());
    }

    #[test]
    fn libm_functions_are_used() {
        assert_eq!(Float::sqrt(4.0_f64), 2.0);
        assert_eq!(Float::cbrt(27.0_f32), 3.0);
        assert_eq!(Float::sin(0.0_f64), 0.0);
        assert_eq!(Float::cos(0.0_f32), 1.0);
        assert_eq!(Float::hypot(3.0_f64, 4.0), 5.0);
        assert!(Float::abs(Float::hypot(3e30_f32, 4e30) / 5e30 - 1.0) < 1e-6);
        assert_eq!(Float::abs(-0.0_f64).to_bits(), 0);
        assert_eq!(Float::abs(-2.5_f32), 2.5);
    }

    #[test]
    fn conversions_constants_and_flags() {
        assert_eq!(<f32 as Float>::from_f64(0.1), 0.1_f32);
        assert_eq!(Float::to_f64(0.5_f32), 0.5);
        assert!(Float::is_nan(f64::NAN));
        assert!(Float::is_nan(<f32 as Float>::NAN));
        assert!(!Float::is_finite(f32::INFINITY));
        assert_eq!(<f64 as Float>::MANTISSA_DIGITS, 53);
        assert_eq!(
            <f32 as Float>::MIN_POSITIVE.to_bits(),
            f32::MIN_POSITIVE.to_bits()
        );
        assert_eq!(
            (<f64 as Float>::TWO * <f64 as Float>::HALF).to_bits(),
            1.0_f64.to_bits()
        );
        assert_eq!(
            <f64 as Float>::PI.to_bits(),
            core::f64::consts::PI.to_bits()
        );
        assert_eq!(Float::min(1.0_f64, 2.0), 1.0);
        assert_eq!(Float::max(1.0_f32, 2.0), 2.0);
    }
}
