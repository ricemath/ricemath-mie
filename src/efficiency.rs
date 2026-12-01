//! The extinction, scattering and absorption efficiencies of a sphere.
//!
//! Status: planned. Row `EXTINCTION-SCATTERING-ABSORPTION-EFFICIENCIES` writes this module and
//! its test file `tests/efficiency.rs`, and sets `status: implemented` in
//! `spec/efficiency.yaml`. Nothing else is in this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the
//! input rules, the citations and the routes):
//!
//! ```text
//! pub fn q_ext<T: Float>(x: T, m: Complex<T>, work: &mut [Complex<T>]) -> Result<T, Error>
//! pub fn q_sca<T: Float>(x: T, m: Complex<T>, work: &mut [Complex<T>]) -> Result<T, Error>
//! pub fn q_abs<T: Float>(x: T, m: Complex<T>, work: &mut [Complex<T>]) -> Result<T, Error>
//! pub(crate) fn sums<T: Float>(a: &[Complex<T>], b: &[Complex<T>]) -> (T, T)
//! ```
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`, the functions of the same
//! names (`a1 = x`, `a2 = m_re`, `a3 = m_im`).
//!
//! Inputs and errors: `let n = crate::coefficients::fill_work(x, m, work)?;` checks `x`, `m`
//! and `work` (at least `work_len(x)` elements) in this order and writes `a_n` to
//! `work[n - 1]` and `b_n` to `work[n_max + n - 1]`. Each result goes through
//! `crate::error::value`.
//!
//! Method (design point C7 of `PLAN.md`; `tools/oracle/mirror.py`, function `sums`, measured
//! the tolerance factors of the fixture rows for exactly these operations):
//!
//! ```text
//! sums(a, b): s_ext = 0, s_sca = 0; for n in 1..=a.len():
//!     c = T::from_f64((2 * n + 1) as f64)
//!     s_ext = s_ext + c * (a[n - 1].re + b[n - 1].re)
//!     s_sca = s_sca + c * (a[n - 1].norm_sqr() + b[n - 1].norm_sqr())
//!     returns (s_ext, s_sca)
//! q_ext = T::TWO * s_ext / (x * x)
//! q_sca = T::TWO * s_sca / (x * x)
//! q_abs = T::TWO * (s_ext - s_sca) / (x * x)
//! ```
//!
//! `sums` is crate-internal: the row of the phase function calls it.
