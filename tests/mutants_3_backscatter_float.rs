//! Boundary tests that kill the `narrow_f64` mutants of the float module.
//!
//! `<f32 as Float>::from_f64` is the public path to the binary64 to binary32 narrowing.
//! Expected bits come from the Rust `as f32` cast (round to nearest, ties to even) for
//! finite values, and from the IEEE 754 rule for NaN: the 23 high bits of the payload are kept
//! and the quiet bit is set.
use ricemath_mie::Float;

fn narrow(v: f64) -> u32 {
    <f32 as Float>::from_f64(v).to_bits()
}

/// A NaN whose only payload bit is bit 29 keeps that bit as bit 0 of the binary32 payload.
/// This needs the right shift of the payload and the OR with the quiet bit.
#[test]
fn nan_payload_keeps_its_high_bits_and_gets_the_quiet_bit() {
    // Signalling NaN: fraction = 2^29, exponent all ones.
    assert_eq!(narrow(f64::from_bits(0x7ff0_0000_2000_0000)), 0x7fc0_0001);
    assert_eq!(narrow(f64::from_bits(0xfff0_0000_2000_0000)), 0xffc0_0001);
    // Quiet NaN with the same low payload bit.
    assert_eq!(narrow(f64::from_bits(0x7ff8_0000_2000_0000)), 0x7fc0_0001);
    // All payload bits kept by the narrowing are set.
    assert_eq!(narrow(f64::from_bits(0x7fff_ffff_e000_0000)), 0x7fff_ffff);
    // Infinity has no payload and no quiet bit.
    assert_eq!(narrow(f64::INFINITY), f32::INFINITY.to_bits());
}

/// Values in `[2^-150, 2^-149)` have the binade exponent exactly at the flush limit -150.
/// Above the half-way point `2^-150` they round up to the smallest subnormal.
#[test]
fn values_at_the_flush_limit_round_like_the_cast() {
    let two_m150 = f64::from_bits(u64::from(1023_u32 - 150) << 52);
    for v in [
        two_m150,
        f64::from_bits(two_m150.to_bits() + 1),
        two_m150 * 1.5,
        f64::from_bits(two_m150.to_bits() + (1 << 52) - 1),
    ] {
        let expected = (v as f32).to_bits();
        assert_eq!(narrow(v), expected, "v={v:e}");
        assert_eq!(narrow(-v), (-v as f32).to_bits(), "v={v:e}");
    }
    // Exactly half of the smallest subnormal is a tie and goes to the even value 0.
    assert_eq!(narrow(two_m150), 0);
    assert_eq!(narrow(f64::from_bits(two_m150.to_bits() + 1)), 1);
    // Just below the limit, the value flushes to zero.
    assert_eq!(narrow(f64::from_bits(two_m150.to_bits() - 1)), 0);
}
