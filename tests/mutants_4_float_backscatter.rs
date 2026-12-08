//! Boundary tests at the places of the mutants of `docs/mutants/4-float-backscatter.md`.
//!
//! All 11 mutants of that list are equivalent (see the document). These tests pin the
//! behaviour that a user can see at each boundary, so that a later change of the code
//! there is seen: the bits of the binary32 narrowing at the normal/subnormal limit, the
//! error of `q_back` for a short work slice, the zero of the anomalous diffraction limit and
//! the centre and symmetry of the Rayleigh phase sample.
use ricemath_mie::phase::rayleigh_phase_sample;
use ricemath_mie::{Complex, Error, Float, q_back, work_len};

fn narrow(v: f64) -> u32 {
    <f32 as Float>::from_f64(v).to_bits()
}

/// At the limit `2^-126` between subnormal and normal binary32 values, the narrowing gives
/// the bits of exact rounding (round to nearest, ties to even), for both signs.
#[test]
fn narrowing_at_the_smallest_normal_matches_the_ieee_cast() {
    let min_normal = f64::from(f32::MIN_POSITIVE);
    let max_subnormal = f64::from(f32::from_bits(0x007f_ffff));
    let ulp = f64::from(f32::from_bits(1));
    // (value, bits of the exact rounding to nearest, ties to even)
    let cases = [
        (min_normal, 0x0080_0000_u32),
        (max_subnormal, 0x007f_ffff),
        // Exactly halfway between the largest subnormal and the smallest normal: ties to even.
        (max_subnormal + 0.5 * ulp, 0x0080_0000),
        (min_normal - 0.25 * ulp, 0x0080_0000),
        (min_normal + 0.25 * ulp, 0x0080_0000),
        (min_normal + 0.5 * ulp, 0x0080_0000),
        (min_normal + 1.5 * ulp, 0x0080_0002),
        // Exponent -126 with the largest significand: binary32 rounds up to `2^-125`.
        (f64::from_bits(0x381f_ffff_ffff_ffff), 0x0100_0000),
    ];
    for (v, bits) in cases {
        assert_eq!(narrow(v), bits, "value {v:e}");
        assert_eq!(narrow(-v), bits | 0x8000_0000, "value {:e}", -v);
    }
    assert_eq!(narrow(min_normal), 0x0080_0000);
    assert_eq!(narrow(-min_normal), 0x8080_0000);
    assert_eq!(narrow(max_subnormal + 0.5 * ulp), 0x0080_0000);
}

/// Infinities and the largest finite binary32 values keep their sign bit.
#[test]
fn narrowing_keeps_the_sign_of_the_largest_magnitudes() {
    assert_eq!(narrow(f64::NEG_INFINITY), 0xff80_0000);
    assert_eq!(narrow(-f64::from(f32::MAX)), 0xff7f_ffff);
    assert_eq!(narrow(-1e300), 0xff80_0000);
    assert_eq!(narrow(-0.0), 0x8000_0000);
}

/// A work slice one element shorter than `work_len` gives the `work` error, and so does a
/// slice of `n_max + 2` elements (the length that `2 + n` instead of `2 * n` would accept).
#[test]
fn q_back_rejects_every_short_work_slice() {
    let m = Complex::new(1.5_f64, 0.1);
    for x in [1e-3_f64, 1.0, 10.0] {
        let need = work_len(x).unwrap();
        let n = need / 2;
        assert!(n >= 3);
        for len in [need - 1, n + 2] {
            let mut work = vec![Complex::new(0.0, 0.0); len];
            match q_back(x, m, &mut work) {
                Err(Error::InvalidInput { name, .. }) => assert_eq!(name, "work"),
                other => panic!("x = {x}, len = {len}: {other:?}"),
            }
        }
        let mut work = vec![Complex::new(0.0, 0.0); need];
        assert!(q_back(x, m, &mut work).unwrap() > 0.0);
    }
}

/// With `m = 1` there is no phase shift and no absorption, so the extinction is exactly 0.
#[test]
fn anomalous_diffraction_extinction_is_zero_for_a_unit_index() {
    for x in [0.5_f64, 3.0, 100.0] {
        let q = ricemath_mie::efficiency::anomalous_diffraction_q_ext(x, Complex::new(1.0, 0.0));
        assert_eq!(q.unwrap(), 0.0);
    }
}

/// The sample at `u = 1/2` is exactly 0, and the sample is odd about `u = 1/2`.
#[test]
fn rayleigh_phase_sample_is_zero_at_the_centre_and_odd() {
    assert_eq!(rayleigh_phase_sample(0.5_f64).unwrap(), 0.0);
    assert_eq!(rayleigh_phase_sample(0.5_f32).unwrap(), 0.0);
    assert_eq!(rayleigh_phase_sample(0.0_f64).unwrap(), -1.0);
    assert_eq!(rayleigh_phase_sample(1.0_f64).unwrap(), 1.0);
    for u in [0.125_f64, 0.25, 0.375, 0.4375] {
        let low = rayleigh_phase_sample(u).unwrap();
        let high = rayleigh_phase_sample(1.0 - u).unwrap();
        assert!(low < 0.0);
        assert_eq!(low.to_bits(), (-high).to_bits());
    }
}
