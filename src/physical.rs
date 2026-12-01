//! Helpers between physical quantities and the inputs of the Mie functions.
//!
//! Status: planned. Row `PHYSICAL-UNITS-HELPERS` writes this module and its test file
//! `tests/physical.rs`, and sets `status: implemented` in `spec/physical.yaml`. Nothing else
//! is in this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the
//! input rules, the citations and the routes):
//!
//! ```text
//! pub fn size_parameter<T: Float>(radius: T, wavelength: T, n_medium: T) -> Result<T, Error>
//! pub fn relative_index<T: Float>(m_particle: Complex<T>, n_medium: T) -> Result<Complex<T>, Error>
//! pub fn cross_section<T: Float>(q: T, radius: T) -> Result<T, Error>
//! ```
//!
//! The crate has no unit: `radius` and `wavelength` are in one length unit of the caller (the
//! wavelength in vacuum), and `cross_section` is in that unit squared. Fixture rows:
//! `tests/fixtures/values.tsv` and `values_f32.tsv` (`size_parameter`: `a1 = radius`,
//! `a2 = wavelength`, `a3 = n_medium`; `relative_index`: `a1 = m_re`, `a2 = m_im`,
//! `a3 = n_medium`; `cross_section`: `a1 = q`, `a2 = radius`).
//!
//! Inputs and errors, in the order of the arguments (`crate::error`): `radius`, `wavelength`
//! and `n_medium` with `check_positive`; `m_particle` with `check_m` (name `"m"`); `q` with
//! `check_non_negative`. Each result goes through `crate::error::value` (both parts for the
//! index).
//!
//! Method (`tools/oracle/mirror.py`, function `physical`):
//!
//! ```text
//! size_parameter = T::TWO * T::PI * radius * n_medium / wavelength
//! relative_index = Complex::new(m_particle.re / n_medium, m_particle.im / n_medium)
//! cross_section  = q * T::PI * radius * radius
//! ```
