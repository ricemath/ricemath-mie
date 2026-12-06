//! Boundary test that kills the `ada_k` branch-limit mutant of the efficiency module.
use ricemath_mie::efficiency::anomalous_diffraction_q_ext;
use ricemath_mie::Complex;

/// `x = 0.25`, `m = 1 + i` gives `w = 0.5` exactly, so `|w|^2` is exactly at the
/// series limit 0.25. The series and the closed form differ in the last bits, and the
/// result must be the series result.
#[test]
fn anomalous_diffraction_at_the_series_limit_uses_the_closed_form() {
    let q = anomalous_diffraction_q_ext(0.25_f64, Complex::new(1.0, 1.0)).unwrap();
    // exact: 4 K(0.5), K(w) = 1/2 + e^-w/w + (e^-w - 1)/w^2
    let exact = 4.0 * (0.5 + libm::exp(-0.5) / 0.5 + (libm::exp(-0.5) - 1.0) / 0.25);
    assert!((q - exact).abs() < 1e-13, "q={q:e} exact={exact:e}");
    assert_eq!(q.to_bits(), 0x3fe1_d0c7_aa76_10f0_u64, "bits {:#x}", q.to_bits());
}
