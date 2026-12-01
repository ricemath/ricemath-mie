//! The elements of the Mueller (scattering) matrix of a sphere at a scattering angle.
//!
//! Status: planned. Row `MUELLER-MATRIX-ELEMENTS` writes this module and its test file
//! `tests/mueller.rs`, and sets `status: implemented` in `spec/mueller.yaml`. Nothing else is
//! in this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the
//! input rules, the citations and the routes):
//!
//! ```text
//! pub fn mueller_s11<T: Float>(x: T, m: Complex<T>, mu: T, work: &mut [Complex<T>]) -> Result<T, Error>
//! pub fn mueller_s12<T: Float>(x: T, m: Complex<T>, mu: T, work: &mut [Complex<T>]) -> Result<T, Error>
//! pub fn mueller_s33<T: Float>(x: T, m: Complex<T>, mu: T, work: &mut [Complex<T>]) -> Result<T, Error>
//! pub fn mueller_s34<T: Float>(x: T, m: Complex<T>, mu: T, work: &mut [Complex<T>]) -> Result<T, Error>
//! ```
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`, the functions of the same
//! names (`a1 = x`, `a2 = m_re`, `a3 = m_im`, `a4 = mu`).
//!
//! Inputs and errors: `let (s1, s2) = crate::amplitude::amplitudes(x, m, mu, work)?;` (it
//! checks `x`, `m`, `mu`, `work` in this order). Each result goes through
//! `crate::error::value`.
//!
//! Method (design point C8 of `PLAN.md`; `tools/oracle/mirror.py`, function `angle`), with
//! `i1 = s1.norm_sqr()` and `i2 = s2.norm_sqr()`:
//!
//! ```text
//! mueller_s11 = (i1 + i2) * T::HALF
//! mueller_s12 = (i2 - i1) * T::HALF
//! mueller_s33 = s2.re * s1.re + s2.im * s1.im        (Re(S2 S1*))
//! mueller_s34 = s2.im * s1.re - s2.re * s1.im        (Im(S2 S1*))
//! ```
