//! The efficiencies of a small sphere in the Rayleigh (dipole) limit.
//!
//! Status: planned. Row `RAYLEIGH-SMALL-SPHERE-LIMIT` writes this module and its test file
//! `tests/rayleigh.rs`, and sets `status: implemented` in `spec/rayleigh.yaml`. Nothing else
//! is in this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the
//! input rules, the citations and the routes):
//!
//! ```text
//! pub fn rayleigh_q_sca<T: Float>(x: T, m: Complex<T>) -> Result<T, Error>
//! pub fn rayleigh_q_abs<T: Float>(x: T, m: Complex<T>) -> Result<T, Error>
//! pub fn rayleigh_q_ext<T: Float>(x: T, m: Complex<T>) -> Result<T, Error>
//! ```
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`, the functions of the same
//! names (`a1 = x`, `a2 = m_re`, `a3 = m_im`).
//!
//! Inputs and errors, in this order: `crate::error::check_positive("x", x)?` (any finite
//! `x > 0`: these are closed forms, valid for `x` much smaller than 1 and `|m| x` much
//! smaller than 1; the caller decides), then `crate::error::check_m(m)?`. Each result goes
//! through `crate::error::value` (`m^2 + 2 = 0` gives `Error::NoValue`).
//!
//! Method (design point C9 of `PLAN.md`; `tools/oracle/mirror.py`, function `rayleigh`):
//!
//! ```text
//! m2 = m * m
//! k = Complex::new(m2.re - T::ONE, m2.im) / Complex::new(m2.re + T::TWO, m2.im)    ((m^2 - 1) / (m^2 + 2))
//! rayleigh_q_sca = T::from_f64(8.0 / 3.0) * (x * x) * (x * x) * k.norm_sqr()
//! rayleigh_q_abs = T::from_f64(4.0) * x * k.im
//! rayleigh_q_ext = rayleigh_q_sca + rayleigh_q_abs
//! ```
