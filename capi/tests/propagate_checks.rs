//! Checks of the C `_propagate` exports that the reference replay does not cover: nominal bits,
//! the correlated variance sum, exact inputs, invalid inputs and the near-limit note.
//! Every seam of the in-scope functions has a value step of 0 (`docs/uncertainty-scope.md`), so no
//! output is unavailable and the jump path has no case here.
use core::ptr::{null, null_mut};
use ricemath_mie_capi::*;

fn run3(v: [f64; 3], s: [f64; 3], r: Option<&[f64; 9]>) -> (i32, f64, f64, i32, [f64; 3]) {
    let (mut val, mut sd, mut note, mut g) = (0.0, 0.0, -1, [f64::NAN; 3]);
    // SAFETY: all pointers are valid for the documented counts.
    let st = unsafe {
        rm_mie_size_parameter_propagate(
            v.as_ptr(),
            s.as_ptr(),
            r.map_or(null(), |r| r.as_ptr()),
            &raw mut val,
            &raw mut sd,
            &raw mut note,
            g.as_mut_ptr(),
            null_mut(),
        )
    };
    (st, val, sd, note, g)
}

#[test]
fn nominal_bits_match_the_plain_call() {
    let v = [0.5, 0.55, 1.33];
    let (st, val, ..) = run3(v, [0.01, 0.02, 0.0], None);
    assert_eq!(st, 0);
    let plain = ricemath_mie::physical::size_parameter(v[0], v[1], v[2]).unwrap();
    assert_eq!(val.to_bits(), plain.to_bits());
}

#[test]
fn variance_is_the_double_sum_and_exact_inputs_add_nothing() {
    let v = [0.5, 0.55, 1.33];
    let s = [0.01, 0.02, 0.03];
    let r = [1.0, 0.3, -0.2, 0.3, 1.0, 0.5, -0.2, 0.5, 1.0];
    let (st, _, sd, _, g) = run3(v, s, Some(&r));
    assert_eq!(st, 0);
    let mut var = 0.0;
    for i in 0..3 {
        for j in 0..3 {
            var += g[i] * g[j] * s[i] * s[j] * r[3 * i + j];
        }
    }
    assert!((sd - var.sqrt()).abs() <= 1e-12 * sd);
    // Omitted correlation is the identity matrix.
    let id = [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];
    let a = run3(v, s, None);
    let b = run3(v, s, Some(&id));
    assert_eq!(a.2.to_bits(), b.2.to_bits());
    // An exact input contributes zero.
    let (_, _, sd1, _, g1) = run3(v, [0.01, 0.0, 0.0], None);
    assert!((sd1 - (g1[0] * 0.01).abs()).abs() <= 1e-15);
    assert_eq!(run3(v, [0.0; 3], None).2, 0.0);
}

#[test]
fn invalid_inputs_report_their_field() {
    let v = [0.5, 0.55, 1.33];
    let mut d = core::mem::MaybeUninit::<RmMieErrorDetail>::zeroed();
    let (mut val, mut sd, mut note, mut g) = (0.0, 0.0, 0, [0.0; 3]);
    let s = [0.0, f64::NAN, 0.0];
    // SAFETY: all pointers are valid for the documented counts.
    let st = unsafe {
        rm_mie_size_parameter_propagate(
            v.as_ptr(),
            s.as_ptr(),
            null(),
            &raw mut val,
            &raw mut sd,
            &raw mut note,
            g.as_mut_ptr(),
            d.as_mut_ptr(),
        )
    };
    assert_eq!(st, RM_MIE_BAD_STD_DEV + 512);
    // A nominal input outside its range is an invalid-input error.
    let (st, ..) = run3([-1.0, 0.55, 1.33], [0.0; 3], None);
    assert_ne!(st, 0);
    assert_eq!(st & 255, RM_MIE_INVALID_INPUT);
}

#[test]
fn input_near_its_limit_gives_a_note() {
    let (mut val, mut sd, mut note, mut g) = (0.0, 0.0, 0, [0.0; 1]);
    let (v, s) = ([0.99_f64], [0.02_f64]);
    // SAFETY: all pointers are valid for the documented counts.
    let st = unsafe {
        rm_mie_rayleigh_phase_propagate(
            v.as_ptr(),
            s.as_ptr(),
            null(),
            &raw mut val,
            &raw mut sd,
            &raw mut note,
            g.as_mut_ptr(),
            null_mut(),
        )
    };
    assert_eq!(st, 0);
    assert_eq!(note, RM_MIE_NOTE_NEAR_LIMIT + 256);
    assert!(sd > 0.0);
}
