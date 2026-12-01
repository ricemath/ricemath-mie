//! The amplitude functions `S1` and `S2` of a sphere at a scattering angle.
//!
//! Status: planned. Row `AMPLITUDE-FUNCTIONS-S1-S2` writes this module and its test file
//! `tests/amplitude.rs`, and sets `status: implemented` in `spec/amplitude.yaml`. Nothing
//! else is in this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the
//! input rules, the citations and the routes):
//!
//! ```text
//! pub fn amplitude_s1<T: Float>(x: T, m: Complex<T>, mu: T, work: &mut [Complex<T>]) -> Result<Complex<T>, Error>
//! pub fn amplitude_s2<T: Float>(x: T, m: Complex<T>, mu: T, work: &mut [Complex<T>]) -> Result<Complex<T>, Error>
//! pub(crate) fn amplitudes<T: Float>(x: T, m: Complex<T>, mu: T, work: &mut [Complex<T>]) -> Result<(Complex<T>, Complex<T>), Error>
//! ```
//!
//! `mu` is the cosine of the scattering angle (1: forward, -1: back). Fixture rows:
//! `tests/fixtures/values.tsv` and `values_f32.tsv`, the functions `amplitude_s1` and
//! `amplitude_s2` (`a1 = x`, `a2 = m_re`, `a3 = m_im`, `a4 = mu`).
//!
//! Inputs and errors, in this order: `crate::error::check_x(x)?`, `crate::error::check_m(m)?`,
//! `crate::error::check_mu(mu)?`, then `let n = crate::coefficients::fill_work(x, m, work)?;`
//! (`a_n` is `work[n - 1]`, `b_n` is `work[n_max + n - 1]`). Each part of a result goes
//! through `crate::error::complex_value`.
//!
//! Method (design point C8 of `PLAN.md`; `tools/oracle/mirror.py`, function `angle`, measured
//! the tolerance factors for exactly these operations). `amplitudes` computes both sums in one
//! loop over `n = 1..=n_max`, with `pi_0 = 0`, `pi_1 = 1`:
//!
//! ```text
//! if n >= 2: (pi_0, pi_1) = (pi_1, (T(2n - 1) * mu * pi_1 - T(n) * pi_0) / T(n - 1))
//! tau = T(n) * mu * pi_1 - T(n + 1) * pi_0
//! c = T::from_f64((2 * n + 1) as f64 / (n * (n + 1)) as f64)
//! s1 = s1 + (a_n.scale(pi_1) + b_n.scale(tau)).scale(c)
//! s2 = s2 + (a_n.scale(tau) + b_n.scale(pi_1)).scale(c)
//! ```
//!
//! (`T(k)` is `T::from_f64(k as f64)`.) `amplitudes` is crate-internal: the rows of the
//! Mueller elements and of the phase function call it.
