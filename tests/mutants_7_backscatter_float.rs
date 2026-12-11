//! Row MIE-MUTANTS-7: checks next to the mutants of `docs/mutants/7-backscatter-float.md`.
//! All 16 listed mutants are equivalent; this test pins the anomalous diffraction limit to its
//! closed form for a real index (van de Hulst), which reaches the changed line of `efficiency.rs`.

use ricemath_mie::efficiency::anomalous_diffraction_q_ext;
use ricemath_mie::Complex;

#[test]
fn anomalous_diffraction_real_index_matches_closed_form() {
    for (x, re) in [(0.5_f64, 1.33_f64), (3.0, 1.5), (10.0, 1.2), (7.7, 1.9)] {
        let rho = 2.0 * x * (re - 1.0);
        let exact = 2.0 - 4.0 * libm::sin(rho) / rho + 4.0 * (1.0 - libm::cos(rho)) / (rho * rho);
        let got = anomalous_diffraction_q_ext(x, Complex::new(re, 0.0)).unwrap();
        assert!(
            (got - exact).abs() <= 1e-12 * exact.abs().max(1.0),
            "x={x} re={re}"
        );
    }
}
