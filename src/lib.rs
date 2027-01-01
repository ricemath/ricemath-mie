//! Mie scattering of light by a homogeneous sphere, for `f32` and `f64`.
//!
//! The size parameter `x = 2 pi r n_medium / wavelength` and the refractive index of the
//! sphere relative to the medium, `m` (a [`Complex`]; `m.im >= 0` for an absorbing sphere),
//! give the Mie coefficients `a_n` and `b_n`, and from them the efficiencies, the asymmetry
//! parameter, the amplitude functions `S1` and `S2`, the phase function and the elements of
//! the Mueller matrix. The functions are generic over the sealed trait [`Float`] and return
//! a value or an [`Error`].
//!
//! The crate allocates nothing: a function of the series takes a work slice of
//! [`coefficients::work_len`] complex values from the caller. The size parameter must be in
//! `[2^-20, 1e4]` and the modulus of `m` at most 1000.
//!
//! Public functions are available at the crate root and through their modules, including
//! efficiencies, amplitudes, Mueller elements, phase and polarization, the Rayleigh limit,
//! and helpers for physical quantities.
//!
//! The `_f32` forms take `f32`. The `_ratio` forms take integers and exact ratios ([`ExactNumber`]).
//!
//! The crate is `no_std` without the default feature `std`. All transcendental math goes
//! through `libm`, so results are the same bits on every platform. The other dependency,
//! `ricemath-core` (alias `num_core`), supplies the shared uncertainty types `Measured`,
//! `Uncertain`, `Warning` and `Fraction`.
//!
//! ```
//! use ricemath_mie::{
//!     Complex, q_ext, q_sca, q_abs, asymmetry, q_pr, q_back, amplitude_s1, amplitude_s2,
//!     mueller_s11, mueller_s12, mueller_s33, mueller_s34, phase_function,
//!     linear_polarization, rayleigh_q_sca, rayleigh_q_abs, rayleigh_q_ext,
//!     size_parameter, relative_index, cross_section, terms, work_len, coefficients,
//! };
//! let (x, m) = (1.0_f64, Complex::new(1.5, 0.0));
//! let n = terms(x).unwrap();
//! let (mut a, mut b) = (vec![Complex::default(); n], vec![Complex::default(); n]);
//! coefficients(x, m, &mut a, &mut b).unwrap();
//! // The extinction efficiency (2 / x^2) sum (2n + 1) Re(a_n + b_n) of a glass sphere at x = 1.
//! let q: f64 = (0..n).map(|k| (2 * k + 3) as f64 * (a[k].re + b[k].re)).sum::<f64>() * 2.0;
//! assert!((q - 0.215_097_596_042_885_3).abs() < 1e-13);
//! let mut work = vec![Complex::default(); work_len(x).unwrap()];
//! assert_eq!(ricemath_mie::q_ext(x, m, &mut work).unwrap(), q);
//! ```
#![cfg_attr(not(feature = "std"), no_std)]
#![cfg_attr(not(feature = "simd"), forbid(unsafe_code))]
#![cfg_attr(feature = "simd", deny(unsafe_code))]

mod bessel;
mod complex;
mod error;
mod float;
mod number;
mod numeric_slope;
#[cfg(feature = "simd")]
#[cfg_attr(
    any(target_arch = "x86_64", target_arch = "aarch64"),
    expect(
        unsafe_code,
        reason = "SIMD kernels: std::arch intrinsics, scalar kernels are the reference"
    )
)]
mod simd;

pub mod amplitude;
pub mod asymmetry;
pub mod backscatter;
pub mod batch;
pub mod coefficients;
pub mod efficiency;
pub mod mueller;
pub mod phase;
pub mod physical;
pub mod rayleigh;
pub mod uncertain;

pub use complex::Complex;
pub use error::{Error, MAX_INDEX_MODULUS, MAX_SIZE_PARAMETER, MIN_SIZE_PARAMETER};
pub use float::Float;
pub use number::{ExactNumber, Fraction};

// Root-level re-exports of the public functions.
pub use amplitude::{amplitude_s1, amplitude_s1_ratio, amplitude_s2, amplitude_s2_ratio};
pub use asymmetry::{asymmetry, asymmetry_ratio, q_pr, q_pr_ratio};
pub use backscatter::{q_back, q_back_ratio};
pub use batch::{
    BatchError, batch_kernel, rayleigh_q_abs_batch, rayleigh_q_ext_batch, rayleigh_q_sca_batch,
};
pub use coefficients::{
    coefficients, coefficients_ratio, terms, terms_ratio, work_len, work_len_ratio,
};
pub use efficiency::{q_abs, q_abs_ratio, q_ext, q_ext_ratio, q_sca, q_sca_ratio};
pub use mueller::{
    mueller_s11, mueller_s11_ratio, mueller_s12, mueller_s12_ratio, mueller_s33, mueller_s33_ratio,
    mueller_s34, mueller_s34_ratio,
};
pub use phase::{
    linear_polarization, linear_polarization_ratio, phase_function, phase_function_ratio,
};
pub use physical::{
    cross_section, cross_section_ratio, relative_index, relative_index_ratio, size_parameter,
    size_parameter_ratio,
};
pub use rayleigh::{
    rayleigh_q_abs, rayleigh_q_abs_ratio, rayleigh_q_ext, rayleigh_q_ext_ratio, rayleigh_q_sca,
    rayleigh_q_sca_ratio,
};

/// The crate version, from `Cargo.toml`.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(test)]
mod tests {
    #[test]
    fn version_is_set() {
        assert_ne!(super::VERSION, "");
    }

    #[test]
    fn validation_report_has_all_26_functions_for_both_types() {
        let report = include_str!("../docs/validation-report.json");
        let names = [
            "q_ext",
            "q_sca",
            "q_abs",
            "asymmetry",
            "q_pr",
            "q_back",
            "amplitude_s1",
            "amplitude_s2",
            "mueller_s11",
            "mueller_s12",
            "mueller_s33",
            "mueller_s34",
            "phase_function",
            "linear_polarization",
            "rayleigh_q_sca",
            "rayleigh_q_abs",
            "rayleigh_q_ext",
            "rayleigh_q_sca_batch",
            "rayleigh_q_abs_batch",
            "rayleigh_q_ext_batch",
            "size_parameter",
            "relative_index",
            "cross_section",
            "terms",
            "work_len",
            "coefficients",
        ];
        // The report holds more functions than these 26; the full list is
        // checked by tests/validation_report_coverage.rs.
        assert!(
            report
                .lines()
                .filter(|line| line.starts_with("  {"))
                .count()
                >= 52
        );
        for name in names {
            for kind in ["\"type\":\"f64\"", "\"type\":\"f32\""] {
                assert_eq!(
                    report
                        .lines()
                        .filter(|line| {
                            line.split('"').nth(3) == Some(name) && line.contains(kind)
                        })
                        .count(),
                    1,
                    "{name} {kind}"
                );
            }
        }
    }
}
