//! The backscattering efficiency of a sphere.
//!
//! Status: planned. Row `BACKSCATTERING-EFFICIENCY` writes this module and its test file
//! `tests/backscatter.rs`, and sets `status: implemented` in `spec/backscatter.yaml`.
//! Nothing else is in this file yet.
//!
//! Function to write (keep the signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub fn q_back<T: Float>(x: T, m: Complex<T>, work: &mut [Complex<T>]) -> Result<T, Error>
//! ```
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`, function `q_back`
//! (`a1 = x`, `a2 = m_re`, `a3 = m_im`).
//!
//! Inputs and errors: `let n = crate::coefficients::fill_work(x, m, work)?;` (checks `x`, `m`,
//! `work` in this order; `a_n` is `work[n - 1]`, `b_n` is `work[n_max + n - 1]`). The result
//! goes through `crate::error::value`.
//!
//! Definition (design point C7 of `PLAN.md`): the backscattering cross section over the
//! geometric cross section, `q_back = |sum (2n + 1) (-1)^n (a_n - b_n)|^2 / x^2`, that is
//! `4 pi` times the differential scattering cross section at 180 degrees over `pi r^2`.
//!
//! Method (`tools/oracle/mirror.py`, function `sums`, measured the tolerance factors for
//! exactly these operations):
//!
//! ```text
//! back = Complex::real(T::ZERO); for n in 1..=n_max:
//!     c = T::from_f64((2 * n + 1) as f64); sign = -1 for odd n, +1 for even n (as T)
//!     back = back + (a_n - b_n).scale(c * sign)
//! q_back = back.norm_sqr() / (x * x)
//! ```
