//! Row MIE-MUTANTS-9: checks next to the mutants of `docs/mutants/9-backscatter-float.md`.
//! The 16 listed mutants are equivalent; these tests pin the public values that reach the changed lines.

use ricemath_mie::Complex;
use ricemath_mie::Float;
use ricemath_mie::efficiency::anomalous_diffraction_q_ext;

/// A real index gives the closed form (van de Hulst); this reaches the changed line of `efficiency.rs`.
#[test]
fn anomalous_diffraction_real_index_matches_closed_form() {
    for (x, re) in [(1.0_f64, 1.5_f64), (5.0, 1.33), (12.0, 1.1)] {
        let rho = 2.0 * x * (re - 1.0);
        let exact = 2.0 - 4.0 * libm::sin(rho) / rho + 4.0 * (1.0 - libm::cos(rho)) / (rho * rho);
        let got = anomalous_diffraction_q_ext(x, Complex::new(re, 0.0)).unwrap();
        assert!((got - exact).abs() <= 1e-12 * exact.abs().max(1.0), "x={x}");
    }
}

/// An exactly representable binary32 value narrows to itself, with its sign.
#[test]
fn narrowing_keeps_exact_values_and_sign() {
    for v in [
        1.0_f32,
        -1.0,
        0.15625,
        -3.5,
        1.0e-40,
        f32::MAX,
        f32::MIN_POSITIVE,
    ] {
        assert_eq!(
            <f32 as Float>::from_f64(f64::from(v)).to_bits(),
            v.to_bits()
        );
    }
}
