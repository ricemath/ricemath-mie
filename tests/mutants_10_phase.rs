//! Boundary checks supporting the Rayleigh sign-comparison equivalence proof.
use ricemath_mie::phase::rayleigh_phase_sample;

#[test]
fn rayleigh_median_returns_positive_zero_bits() {
    // Given the exact median, when sampled, then both types return positive zero.
    assert_eq!(
        rayleigh_phase_sample(0.5_f32).unwrap().to_bits(),
        0.0_f32.to_bits()
    );
    assert_eq!(
        rayleigh_phase_sample(0.5_f64).unwrap().to_bits(),
        0.0_f64.to_bits()
    );
}

#[test]
fn rayleigh_neighbors_straddle_the_median() {
    // Given adjacent representable inputs, when sampled, then their signs straddle zero.
    let median = 0.5_f32.to_bits();
    let below = rayleigh_phase_sample(f32::from_bits(median - 1)).unwrap();
    let above = rayleigh_phase_sample(f32::from_bits(median + 1)).unwrap();
    assert!(below.is_finite() && below < 0.0);
    assert!(above.is_finite() && above > 0.0);

    let median = 0.5_f64.to_bits();
    let below = rayleigh_phase_sample(f64::from_bits(median - 1)).unwrap();
    let above = rayleigh_phase_sample(f64::from_bits(median + 1)).unwrap();
    assert!(below.is_finite() && below < 0.0);
    assert!(above.is_finite() && above > 0.0);
}
