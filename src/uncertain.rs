//! Numbers with an uncertainty: the types and helpers of the `_u` and `_propagate` functions.
//!
//! A plain function is unchanged. A `_u` function takes one [`Measured`] (value and standard
//! deviation) for each real input, in the order of the plain function, and returns the plain value
//! (same bits) with a standard deviation from the exact first derivatives. A `_propagate` function
//! takes arrays of values and standard deviations and an optional correlation matrix and also
//! returns the full gradient. `f32` forms calculate the derivatives in `f64` and round once.

use core::fmt;

use crate::error::Error;
use crate::float::Float;

/// A measured number: a value and its standard deviation (0 means exact).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Measured<T> {
    value: T,
    std_dev: T,
}

impl<T: Float> Measured<T> {
    /// A measured number. The value is not checked here: the function that receives it checks its range.
    ///
    /// # Usage
    ///
    /// Read the stored number, or its standard deviation, of a measured input.
    ///
    /// # Errors
    ///
    /// [`UncertainError::BadStdDev`] when `std_dev` is negative, infinite or NaN.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_mie::uncertain::Measured;
    /// assert!(Measured::new(1.0_f64, 0.1).is_ok());
    /// assert!(Measured::new(1.0_f64, -0.1).is_err());
    /// ```
    ///
    /// # See also
    ///
    /// - [`Measured`]: the measured input type.
    ///
    /// # References
    ///
    /// - Method: docs/methods/uncertain.md, section measurednew (kind: definition).
    pub fn new(value: T, std_dev: T) -> Result<Self, UncertainError> {
        if !std_dev.is_finite() || std_dev < T::ZERO {
            return Err(UncertainError::BadStdDev { input: "" });
        }
        Ok(Self { value, std_dev })
    }

    /// An exact number: standard deviation 0.
    ///
    /// # Usage
    ///
    /// Read the stored number, or its standard deviation, of a measured input.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_mie::uncertain::Measured;
    /// assert_eq!(Measured::exact(2.0_f64).std_dev(), 0.0);
    /// ```
    ///
    /// # See also
    ///
    /// - [`Measured`]: the measured input type.
    ///
    /// # References
    ///
    /// - Method: docs/methods/uncertain.md, section measuredexact (kind: definition).
    pub fn exact(value: T) -> Self {
        Self {
            value,
            std_dev: T::ZERO,
        }
    }

    /// The nominal value.
    ///
    /// # Usage
    ///
    /// Read the stored number, or its standard deviation, of a measured input.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_mie::uncertain::Measured;
    /// let m = Measured::new(1.0_f64, 0.1).unwrap();
    /// assert_eq!(m.value(), 1.0);
    /// ```
    ///
    /// # See also
    ///
    /// - [`Measured`]: the measured input type.
    ///
    /// # References
    ///
    /// - Method: docs/methods/uncertain.md, section measured (kind: definition).
    pub fn value(&self) -> T {
        self.value
    }

    /// The standard deviation.
    ///
    /// # Usage
    ///
    /// Read the stored number, or its standard deviation, of a measured input.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_mie::uncertain::Measured;
    /// let m = Measured::new(1.0_f64, 0.1).unwrap();
    /// assert_eq!(m.std_dev(), 0.1);
    /// ```
    ///
    /// # See also
    ///
    /// - [`Measured`]: the measured input type.
    ///
    /// # References
    ///
    /// - Method: docs/methods/uncertain.md, section measured (kind: definition).
    pub fn std_dev(&self) -> T {
        self.std_dev
    }
}

/// The kind of a warning.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum WarningKind {
    /// The nominal value plus or minus 2 standard deviations leaves the range of an input.
    NearLimit,
}

/// A warning that names the input.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Warning {
    /// The kind.
    pub kind: WarningKind,
    /// The name of the input.
    pub input: &'static str,
}

impl fmt::Display for Warning {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.kind {
            WarningKind::NearLimit => write!(f, "near_limit: {}", self.input),
        }
    }
}

/// A result with its standard deviation and an optional warning.
#[must_use]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Uncertain<T> {
    /// The value; the same bits as the plain result.
    pub value: T,
    /// The standard deviation.
    pub std_dev: T,
    /// A warning, or `None`.
    pub warning: Option<Warning>,
}

impl<T: fmt::Display> fmt::Display for Uncertain<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} +/- {}", self.value, self.std_dev)?;
        if let Some(w) = &self.warning {
            write!(f, " (warning: {w})")?;
        }
        Ok(())
    }
}

/// An output that has no correct standard deviation, with the reason.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Unavailable {
    /// The reason.
    pub reason: &'static str,
}

impl fmt::Display for Unavailable {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "unavailable: {}", self.reason)
    }
}

/// One output of a function with more outputs.
pub type Field<T> = Result<Uncertain<T>, Unavailable>;

/// The error of the uncertain calls.
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub enum UncertainError {
    /// A standard deviation is negative, infinite or NaN.
    BadStdDev {
        /// The input, or empty.
        input: &'static str,
    },
    /// The correlation matrix is not valid.
    BadCorrelation {
        /// Why.
        reason: &'static str,
    },
    /// The only output is unavailable.
    Unavailable(Unavailable),
    /// The plain call gives this error.
    Plain(Error),
}

impl fmt::Display for UncertainError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BadStdDev { input } => {
                if input.is_empty() {
                    write!(f, "std_dev is negative, infinite or NaN")
                } else {
                    write!(f, "std_dev of input `{input}` is negative, infinite or NaN")
                }
            }
            Self::BadCorrelation { reason } => write!(f, "correlation matrix {reason}"),
            Self::Unavailable(u) => u.fmt(f),
            Self::Plain(e) => e.fmt(f),
        }
    }
}

impl From<Error> for UncertainError {
    fn from(e: Error) -> Self {
        Self::Plain(e)
    }
}

/// The result of a `_propagate` form with one output: the output and the full gradient.
#[derive(Debug, Clone, Copy, PartialEq)]
#[must_use]
pub struct Propagated<T, const N: usize> {
    /// The output.
    pub output: Uncertain<T>,
    /// The partial derivative for each input, also of an exact input.
    pub gradient: [T; N],
}

/// The two parts of a complex output, each available or not.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ComplexUncertain<T> {
    /// The real part.
    pub re: Field<T>,
    /// The imaginary part.
    pub im: Field<T>,
}

/// Check the standard deviations of an array; name the input.
pub(crate) fn check_std_devs<T: Float, const N: usize>(
    sd: &[T; N],
    names: &[&'static str; N],
) -> Result<(), UncertainError> {
    for (s, name) in sd.iter().zip(names.iter()) {
        if !s.is_finite() || *s < T::ZERO {
            return Err(UncertainError::BadStdDev { input: name });
        }
    }
    Ok(())
}

fn el<const N: usize>(m: &[[f64; N]; N], i: usize, j: usize) -> f64 {
    m.get(i).and_then(|row| row.get(j)).copied().unwrap_or(0.0)
}

fn set<const N: usize>(m: &mut [[f64; N]; N], i: usize, j: usize, v: f64) {
    if let Some(c) = m.get_mut(i).and_then(|row| row.get_mut(j)) {
        *c = v;
    }
}

fn differs(a: f64, b: f64) -> bool {
    libm::fabs(a - b) > 0.0
}

/// Convert and check a correlation matrix: symmetric, diagonal 1, positive semidefinite.
pub(crate) fn read_corr<T: Float, const N: usize>(
    r: Option<&[[T; N]; N]>,
) -> Result<[[f64; N]; N], UncertainError> {
    let mut out = [[0.0_f64; N]; N];
    let Some(r) = r else {
        for (i, row) in out.iter_mut().enumerate() {
            if let Some(c) = row.get_mut(i) {
                *c = 1.0;
            }
        }
        return Ok(out);
    };
    for (row_out, row_in) in out.iter_mut().zip(r.iter()) {
        for (o, v) in row_out.iter_mut().zip(row_in.iter()) {
            let v = v.to_f64();
            if !v.is_finite() || !(-1.0..=1.0).contains(&v) {
                return Err(UncertainError::BadCorrelation {
                    reason: "has an entry outside -1..1",
                });
            }
            *o = v;
        }
    }
    for i in 0..N {
        if differs(el(&out, i, i), 1.0) {
            return Err(UncertainError::BadCorrelation {
                reason: "has a diagonal other than 1",
            });
        }
        for j in 0..i {
            if differs(el(&out, i, j), el(&out, j, i)) {
                return Err(UncertainError::BadCorrelation {
                    reason: "is not symmetric",
                });
            }
        }
    }
    // Cholesky with a tolerance: a tiny negative pivot is rounding; a larger one is an error.
    let not_psd = UncertainError::BadCorrelation {
        reason: "is not positive semidefinite",
    };
    let mut l = [[0.0_f64; N]; N];
    for i in 0..N {
        for j in 0..=i {
            let mut s = el(&out, i, j);
            for k in 0..j {
                s -= el(&l, i, k) * el(&l, j, k);
            }
            if i == j {
                if s < -1e-12 {
                    return Err(not_psd);
                }
                set(&mut l, i, i, if s > 0.0 { libm::sqrt(s) } else { 0.0 });
            } else if el(&l, j, j) > 1e-6 {
                let piv = el(&l, j, j);
                set(&mut l, i, j, s / piv);
            } else if !(-1e-9..=1e-9).contains(&s) {
                return Err(not_psd);
            }
        }
    }
    Ok(out)
}

/// The standard deviation `sqrt(sum g_i g_j u_i u_j r_ij)`, in `f64`.
pub(crate) fn combine<const N: usize>(g: &[f64; N], u: &[f64; N], r: &[[f64; N]; N]) -> f64 {
    let mut var = 0.0;
    for (i, (gi, ui)) in g.iter().zip(u.iter()).enumerate() {
        for (j, (gj, uj)) in g.iter().zip(u.iter()).enumerate() {
            var += gi * gj * ui * uj * el(r, i, j);
        }
    }
    if var > 0.0 { libm::sqrt(var) } else { 0.0 }
}

/// `true` when `value` plus or minus 2 `sd` leaves the range. An `open` limit includes the bound.
pub(crate) fn near_limit(
    value: f64,
    sd: f64,
    lo: Option<f64>,
    hi: Option<f64>,
    open: bool,
) -> bool {
    let (a, b) = (value - 2.0 * sd, value + 2.0 * sd);
    if let Some(lo) = lo {
        if a < lo || (open && a <= lo) {
            return true;
        }
    }
    if let Some(hi) = hi {
        if b > hi || (open && b >= hi) {
            return true;
        }
    }
    false
}

pub(crate) fn to_f64s<T: Float, const N: usize>(a: &[T; N]) -> [f64; N] {
    let mut o = [0.0; N];
    for (x, y) in o.iter_mut().zip(a.iter()) {
        *x = y.to_f64();
    }
    o
}

/// Build the output of one plain value with its derivatives.
pub(crate) fn make<T: Float, const N: usize>(
    value: T,
    grad: [f64; N],
    sd: &[T; N],
    r: &[[f64; N]; N],
    warning: Option<Warning>,
) -> Result<Propagated<T, N>, UncertainError> {
    let u = to_f64s(sd);
    let s = combine(&grad, &u, r);
    let mut gradient = [T::ZERO; N];
    for (out, g) in gradient.iter_mut().zip(grad.iter()) {
        if !g.is_finite() {
            return Err(UncertainError::Unavailable(Unavailable {
                reason: "the derivative is not finite",
            }));
        }
        *out = T::from_f64(*g);
    }
    let s = T::from_f64(s);
    if !s.is_finite() {
        return Err(UncertainError::Unavailable(Unavailable {
            reason: "the std_dev is not finite",
        }));
    }
    Ok(Propagated {
        output: Uncertain {
            value,
            std_dev: s,
            warning,
        },
        gradient,
    })
}

pub(crate) const fn warn(input: &'static str) -> Warning {
    Warning {
        kind: WarningKind::NearLimit,
        input,
    }
}
