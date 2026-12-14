//! Row MIE-MUTANTS-10-PHASE: checks next to the mutant of `docs/mutants/10-phase.md`.
//! The one listed mutant is equivalent; these tests pin the public values near the changed line.

use ricemath_mie::phase::rayleigh_phase_sample;

/// `u = 0.5` gives exactly 0, and `u` and `1 - u` give values with opposite signs and equal size.
#[test]
fn rayleigh_sample_median_and_sign_symmetry() {
    assert_eq!(
        rayleigh_phase_sample(0.5_f64).unwrap().to_bits(),
        0.0_f64.to_bits()
    );
    assert_eq!(
        rayleigh_phase_sample(0.5_f32).unwrap().to_bits(),
        0.0_f32.to_bits()
    );
    for u in [0.0_f64, 0.125, 0.25, 0.375] {
        let lo = rayleigh_phase_sample(u).unwrap();
        let hi = rayleigh_phase_sample(1.0 - u).unwrap();
        assert!(lo < 0.0 && hi > 0.0, "u={u}");
        assert_eq!(lo, -hi, "u={u}");
    }
    assert_eq!(rayleigh_phase_sample(0.0_f64).unwrap(), -1.0);
    assert_eq!(rayleigh_phase_sample(1.0_f64).unwrap(), 1.0);
}
