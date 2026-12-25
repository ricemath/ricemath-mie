//! A small complex number type for the refractive index, the coefficients and the amplitudes.
//!
//! Design point C3 (`PLAN.md`). The operations are the plain formulas, except the division,
//! which uses Smith's algorithm (no overflow of `|q|^2`), and the modulus, which uses
//! `hypot`. `tools/oracle/mirror.py` follows the same operations in the same order.

use core::ops::{Add, Div, Mul, Neg, Sub};

use crate::float::Float;

/// A complex number `re + i im`.
///
/// The refractive index of an absorbing sphere has `im > 0` (the time factor is
/// `exp(-i omega t)`, design point C2 of `PLAN.md`).
///
/// The layout is `#[repr(C)]` (`re`, then `im`), the C struct `rm_mie_complex`.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Complex<T> {
    /// The real part.
    pub re: T,
    /// The imaginary part.
    pub im: T,
}

impl<T: Float> Complex<T> {
    /// `re + i im`.
    ///
    /// # Usage
    ///
    /// Use to build a value from its two parts; for a real number use [`Complex::real`].
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_mie::Complex;
    /// let z = Complex::new(3.0_f64, -4.0);
    /// assert_eq!((z.re, z.im), (3.0, -4.0));
    /// ```
    ///
    /// # See also
    ///
    /// - [`Complex::real`]: a value with a zero imaginary part.
    ///
    /// # References
    ///
    /// - Method: docs/methods/complex.md, section complexnew (kind: definition).
    pub const fn new(re: T, im: T) -> Self {
        Self { re, im }
    }

    /// The real number `re + i 0`.
    /// It builds a complex number with a zero imaginary part. Use it for a lossless refractive index.
    ///
    /// # Usage
    ///
    /// Use for a real refractive index, for example of a sphere that does not absorb.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_mie::Complex;
    /// assert_eq!(Complex::real(1.5_f64), Complex::new(1.5, 0.0));
    /// ```
    ///
    /// # See also
    ///
    /// - [`Complex::new`]: a value from both parts.
    /// - Reading: [Complex number](https://en.wikipedia.org/wiki/Complex_number) on English Wikipedia.
    ///
    /// # References
    ///
    /// - Method: docs/methods/complex.md, section complexreal (kind: definition).
    pub fn real(re: T) -> Self {
        Self { re, im: T::ZERO }
    }

    /// The complex conjugate `re - i im`.
    /// It returns the complex conjugate. Use it when a formula needs the conjugate of a coefficient.
    ///
    /// # Usage
    ///
    /// Use to change the sign of the imaginary part.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_mie::Complex;
    /// let z = Complex::new(3.0_f64, -4.0);
    /// assert_eq!(z.conj(), Complex::new(3.0, 4.0));
    /// ```
    ///
    /// # See also
    ///
    /// - [`Complex::norm_sqr`]: the real part of `z` times its conjugate.
    /// - Reading: [Complex conjugate](https://en.wikipedia.org/wiki/Complex_conjugate) on English Wikipedia.
    ///
    /// # References
    ///
    /// - Method: docs/methods/complex.md, section complexconj (kind: definition).
    #[must_use]
    pub fn conj(self) -> Self {
        Self {
            re: self.re,
            im: -self.im,
        }
    }

    /// `re^2 + im^2`.
    /// It computes the squared magnitude. Use it to avoid a square root.
    ///
    /// # Usage
    ///
    /// Use for the squared modulus. It needs no square root, but large parts overflow.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_mie::Complex;
    /// assert_eq!(Complex::new(3.0_f64, -4.0).norm_sqr(), 25.0);
    /// ```
    ///
    /// # See also
    ///
    /// - [`Complex::abs`]: the modulus.
    /// - Reading: [Absolute value](https://en.wikipedia.org/wiki/Absolute_value) on English Wikipedia.
    ///
    /// # References
    ///
    /// - Method: docs/methods/complex.md, section `complexnorm_sqr` (kind: definition).
    pub fn norm_sqr(self) -> T {
        self.re * self.re + self.im * self.im
    }

    /// The modulus `|z|`, computed with `hypot`.
    /// It computes the magnitude of a complex number. Use it to check the size of a value.
    ///
    /// # Usage
    ///
    /// Use for the modulus; `hypot` does not overflow on the squares of the parts.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_mie::Complex;
    /// assert_eq!(Complex::new(3.0_f64, -4.0).abs(), 5.0);
    /// ```
    ///
    /// # See also
    ///
    /// - [`Complex::norm_sqr`]: the squared modulus.
    /// - Reading: [Absolute value](https://en.wikipedia.org/wiki/Absolute_value) on English Wikipedia.
    ///
    /// # References
    ///
    /// - Method: docs/methods/complex.md, section complexabs (kind: definition).
    pub fn abs(self) -> T {
        self.re.hypot(self.im)
    }

    /// The product with a real number: `(re s, im s)`.
    /// It multiplies both parts by a real number. Use it to rescale a complex value.
    ///
    /// # Usage
    ///
    /// Use to multiply both parts by the real number `s`.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_mie::Complex;
    /// let z = Complex::new(3.0_f64, -4.0);
    /// assert_eq!(z.scale(2.0), Complex::new(6.0, -8.0));
    /// ```
    ///
    /// # See also
    ///
    /// - [`Complex::real`]: a real number as a complex value.
    /// - Reading: [Complex number](https://en.wikipedia.org/wiki/Complex_number) on English Wikipedia.
    ///
    /// # References
    ///
    /// - Method: docs/methods/complex.md, section complexscale (kind: definition).
    #[must_use]
    pub fn scale(self, s: T) -> Self {
        Self {
            re: self.re * s,
            im: self.im * s,
        }
    }

    /// True when both parts are finite.
    /// It tells whether both parts are finite. Use it to check inputs before a call.
    ///
    /// # Usage
    ///
    /// Use to reject a value with a NaN or infinite part.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_mie::Complex;
    /// assert!(Complex::new(1.0_f64, 0.0).is_finite());
    /// assert!(!Complex::new(f64::NAN, 0.0).is_finite());
    /// ```
    ///
    /// # See also
    ///
    /// - [`Complex::abs`]: the modulus, which can overflow for finite parts.
    /// - Reading: [Complex number](https://en.wikipedia.org/wiki/Complex_number) on English Wikipedia.
    ///
    /// # References
    ///
    /// - Method: docs/methods/complex.md, section `complexis_finite` (kind: definition).
    pub fn is_finite(self) -> bool {
        self.re.is_finite() && self.im.is_finite()
    }
}

impl<T: Float> Add for Complex<T> {
    type Output = Self;
    fn add(self, q: Self) -> Self {
        Self::new(self.re + q.re, self.im + q.im)
    }
}

impl<T: Float> Sub for Complex<T> {
    type Output = Self;
    fn sub(self, q: Self) -> Self {
        Self::new(self.re - q.re, self.im - q.im)
    }
}

impl<T: Float> Mul for Complex<T> {
    type Output = Self;
    fn mul(self, q: Self) -> Self {
        Self::new(
            self.re * q.re - self.im * q.im,
            self.re * q.im + self.im * q.re,
        )
    }
}

impl<T: Float> Div for Complex<T> {
    type Output = Self;
    /// Smith's algorithm: divide by the larger part of `q` first.
    fn div(self, q: Self) -> Self {
        let p = self;
        if q.re.abs() >= q.im.abs() {
            let r = q.im / q.re;
            let d = q.re + q.im * r;
            Self::new((p.re + p.im * r) / d, (p.im - p.re * r) / d)
        } else {
            let r = q.re / q.im;
            let d = q.re * r + q.im;
            Self::new((p.re * r + p.im) / d, (p.im * r - p.re) / d)
        }
    }
}

impl<T: Float> Neg for Complex<T> {
    type Output = Self;
    fn neg(self) -> Self {
        Self::new(-self.re, -self.im)
    }
}

#[cfg(test)]
mod tests {
    use super::Complex;

    #[test]
    fn arithmetic() {
        let p = Complex::new(1.0_f64, 2.0);
        let q = Complex::new(3.0_f64, -4.0);
        assert_eq!(p + q, Complex::new(4.0, -2.0));
        assert_eq!(p - q, Complex::new(-2.0, 6.0));
        assert_eq!(p * q, Complex::new(11.0, 2.0));
        assert_eq!(-p, Complex::new(-1.0, -2.0));
        assert_eq!(p.conj(), Complex::new(1.0, -2.0));
        assert_eq!(q.norm_sqr(), 25.0);
        assert_eq!(q.abs(), 5.0);
        assert_eq!(p.scale(2.0), Complex::new(2.0, 4.0));
        assert_eq!(Complex::real(2.5_f32), Complex::new(2.5, 0.0));
        assert!(p.is_finite());
        assert!(!Complex::new(f64::NAN, 0.0).is_finite());
    }

    #[test]
    fn division_both_branches_and_no_overflow() {
        let p = Complex::new(11.0_f64, 2.0);
        assert_eq!(p / Complex::new(3.0, -4.0), Complex::new(1.0, 2.0));
        assert_eq!(p / Complex::new(-4.0, 2.0), Complex::new(-2.0, -1.5));
        assert_eq!(p / Complex::new(2.0, -4.0), Complex::new(0.7, 2.4));
        let big = Complex::new(1e200_f64, 1e200);
        assert_eq!(big / big, Complex::new(1.0, 0.0));
        let one = Complex::new(1.0_f32, 0.0);
        assert_eq!(one / Complex::new(0.0, 2.0), Complex::new(0.0, -0.5));
    }
}
