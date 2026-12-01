//! The asymmetry parameter `g = <cos theta>` and the radiation pressure efficiency.
//!
//! Status: planned. Row `ASYMMETRY-AND-RADIATION-PRESSURE` writes this module and its test
//! file `tests/asymmetry.rs`, and sets `status: implemented` in `spec/asymmetry.yaml`.
//! Nothing else is in this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the
//! input rules, the citations and the routes):
//!
//! ```text
//! pub fn asymmetry<T: Float>(x: T, m: Complex<T>, work: &mut [Complex<T>]) -> Result<T, Error>
//! pub fn q_pr<T: Float>(x: T, m: Complex<T>, work: &mut [Complex<T>]) -> Result<T, Error>
//! ```
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`, the functions of the same
//! names (`a1 = x`, `a2 = m_re`, `a3 = m_im`).
//!
//! Inputs and errors: `let n = crate::coefficients::fill_work(x, m, work)?;` (checks `x`, `m`,
//! `work` in this order; `a_n` is `work[n - 1]`, `b_n` is `work[n_max + n - 1]`). Each result
//! goes through `crate::error::value`.
//!
//! Method (design point C7 of `PLAN.md`; `tools/oracle/mirror.py`, function `sums`, measured
//! the tolerance factors for exactly these operations, in one loop over `n = 1..=n_max`):
//!
//! ```text
//! c = T::from_f64((2 * n + 1) as f64)
//! s_ext = s_ext + c * (a_n.re + b_n.re)
//! s_sca = s_sca + c * (a_n.norm_sqr() + b_n.norm_sqr())
//! if n < n_max:
//!     w = T::from_f64((n * (n + 2)) as f64 / (n + 1) as f64)
//!     g = g + w * (a_n.re * a_(n+1).re + a_n.im * a_(n+1).im + b_n.re * b_(n+1).re + b_n.im * b_(n+1).im)
//! w = T::from_f64((2 * n + 1) as f64 / (n * (n + 1)) as f64)
//! g = g + w * (a_n.re * b_n.re + a_n.im * b_n.im)
//!
//! asymmetry = T::TWO * g / s_sca
//! q_pr      = T::TWO * (s_ext - T::TWO * g) / (x * x)
//! ```
//!
//! This is `g = (4 / (x^2 q_sca)) sum [n (n + 2) / (n + 1) Re(a_n a*_(n+1) + b_n b*_(n+1))
//! + (2n + 1) / (n (n + 1)) Re(a_n b*_n)]` and `q_pr = q_ext - g q_sca`.
