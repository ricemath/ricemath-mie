//! Boundary test that kills the `ada_k` branch-limit mutant of the efficiency module.
use ricemath_mie::Complex;
use ricemath_mie::efficiency::anomalous_diffraction_q_ext;

/// `x = 0.5`, `m = 0.5` gives `w = 0.5i`, so `|w|^2` is exactly at the series limit 0.25.
/// The closed form (used at the limit) and the series differ in the last bits.
#[test]
fn anomalous_diffraction_at_the_series_limit_uses_the_closed_form() {
    for re in [0.5_f64, 1.5] {
        let q = anomalous_diffraction_q_ext(0.5_f64, Complex::new(re, 0.0)).unwrap();
        assert!((q - 0.1232).abs() < 1e-3, "q={q:e}");
        assert_eq!(
            q.to_bits(),
            0x3fbf_8eee_48e0_9a00_u64,
            "bits {:#x}",
            q.to_bits()
        );
    }
}
