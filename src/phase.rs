//! The phase function and the degree of linear polarization of the light that a sphere
//! scatters at a scattering angle.
//!
//! Status: planned. Row `PHASE-FUNCTION-AND-POLARIZATION` writes this module and its test
//! file `tests/phase.rs`, and sets `status: implemented` in `spec/phase.yaml`. Nothing else is
//! in this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the
//! input rules, the citations and the routes):
//!
//! ```text
//! pub fn phase_function<T: Float>(x: T, m: Complex<T>, mu: T, work: &mut [Complex<T>]) -> Result<T, Error>
//! pub fn linear_polarization<T: Float>(x: T, m: Complex<T>, mu: T, work: &mut [Complex<T>]) -> Result<T, Error>
//! ```
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`, the functions of the same
//! names (`a1 = x`, `a2 = m_re`, `a3 = m_im`, `a4 = mu`).
//!
//! Inputs and errors: `let (s1, s2) = crate::amplitude::amplitudes(x, m, mu, work)?;` (it
//! checks `x`, `m`, `mu`, `work` in this order). Each result goes through
//! `crate::error::value`.
//!
//! Definitions (design point C8 of `PLAN.md`): the phase function is normalized so that its
//! integral over all directions (4 pi steradians) is 1, for unpolarized incident light; the
//! degree of linear polarization is `-S12 / S11` (positive when the scattered light is
//! polarized at right angles to the scattering plane).
//!
//! Method (`tools/oracle/mirror.py`, function `angle`), with `i1 = s1.norm_sqr()`,
//! `i2 = s2.norm_sqr()`, `n = crate::coefficients::terms(x)?` and
//! `let (_, s_sca) = crate::efficiency::sums(&work[..n], &work[n..2 * n]);`:
//!
//! ```text
//! phase_function      = (i1 + i2) / (T::from_f64(4.0) * T::PI * s_sca)
//! linear_polarization = (i1 - i2) / (i1 + i2)
//! ```
