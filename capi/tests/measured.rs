//! The `_u` and `_f32_u` exports: reference replay, nominal bits, notes, errors, threads.
#![expect(
    clippy::indexing_slicing,
    clippy::panic,
    clippy::unwrap_used,
    clippy::cast_sign_loss,
    reason = "test helpers outside test functions index slices and panic on a bad case table"
)]
use core::ffi::CStr;
use core::ptr::null_mut;
use ricemath_mie_capi::*;

type M = RmMeasured<f64>;
type Out = RmMeasuredOut<f64>;

fn m(v: &[f64], s: &[f64], i: usize) -> M {
    M {
        value: v[i],
        std_dev: s[i],
    }
}
fn mc(v: &[f64], s: &[f64], i: usize) -> RmMeasuredComplex<f64> {
    RmMeasuredComplex {
        re: m(v, s, i),
        im: m(v, s, i + 1),
    }
}
const SENTINEL: Out = Out {
    value: 7.0,
    std_dev: 8.0,
    note: 9,
};

/// Call the f64 export `name`; the status and the outputs (two for `relative_index`).
fn call(name: &str, v: &[f64], s: &[f64]) -> (i32, Vec<Out>) {
    let mut o = SENTINEL;
    let mut oc = RmMeasuredComplexOut {
        re: SENTINEL,
        im: SENTINEL,
    };
    let d: *mut RmMieErrorDetail = null_mut();
    macro_rules! r1 {
        ($f:ident) => {
            // SAFETY: `o` is a valid output; a null detail is allowed.
            unsafe { $f(m(v, s, 0), &raw mut o, d) }
        };
    }
    macro_rules! r2 {
        ($f:ident) => {
            // SAFETY: as above.
            unsafe { $f(m(v, s, 0), m(v, s, 1), &raw mut o, d) }
        };
    }
    macro_rules! r3 {
        ($f:ident) => {
            // SAFETY: as above.
            unsafe { $f(m(v, s, 0), m(v, s, 1), m(v, s, 2), &raw mut o, d) }
        };
    }
    macro_rules! xc {
        ($f:ident) => {
            // SAFETY: as above.
            unsafe { $f(m(v, s, 0), mc(v, s, 1), &raw mut o, d) }
        };
    }
    let st = match name {
        "anomalous_diffraction_q_ext" => xc!(rm_mie_anomalous_diffraction_q_ext_u),
        "anomalous_diffraction_q_abs" => xc!(rm_mie_anomalous_diffraction_q_abs_u),
        "rayleigh_phase" => r1!(rm_mie_rayleigh_phase_u),
        "henyey_greenstein_phase" => r2!(rm_mie_henyey_greenstein_phase_u),
        "henyey_greenstein_sample" => r2!(rm_mie_henyey_greenstein_sample_u),
        "rayleigh_phase_sample" => r1!(rm_mie_rayleigh_phase_sample_u),
        "size_parameter" => r3!(rm_mie_size_parameter_u),
        "cross_section" => r2!(rm_mie_cross_section_u),
        "radius_from_size_parameter" => r3!(rm_mie_radius_from_size_parameter_u),
        "wavelength_from_size_parameter" => r3!(rm_mie_wavelength_from_size_parameter_u),
        "efficiency_from_cross_section" => r2!(rm_mie_efficiency_from_cross_section_u),
        "mass_extinction_coefficient" => r3!(rm_mie_mass_extinction_coefficient_u),
        "rayleigh_q_sca" => xc!(rm_mie_rayleigh_q_sca_u),
        "rayleigh_q_abs" => xc!(rm_mie_rayleigh_q_abs_u),
        "rayleigh_q_ext" => xc!(rm_mie_rayleigh_q_ext_u),
        "rayleigh_q_back" => xc!(rm_mie_rayleigh_q_back_u),
        "rayleigh_q_ext_second_order" => xc!(rm_mie_rayleigh_q_ext_second_order_u),
        "relative_index_re" | "relative_index_im" => {
            // SAFETY: `oc` is a valid output; a null detail is allowed.
            let st = unsafe { rm_mie_relative_index_u(mc(v, s, 0), m(v, s, 2), &raw mut oc, d) };
            return (st, vec![oc.re, oc.im]);
        }
        other => panic!("unknown function {other}"),
    };
    (st, vec![o])
}

fn text(note: i32) -> String {
    // SAFETY: the function returns a static, 0-terminated string.
    unsafe { CStr::from_ptr(rm_mie_note_text(note)) }
        .to_str()
        .unwrap()
        .to_owned()
}

#[test]
fn replay_reference_deviation_and_exact_inputs() {
    let tsv = include_str!("../../tests/data/uncertain_reference.tsv");
    let mut n = 0;
    for line in tsv.lines().filter(|l| !l.starts_with('#') && !l.is_empty()) {
        let f: Vec<&str> = line.split('\t').collect();
        let v: Vec<f64> = f[1].split(';').map(|x| x.parse().unwrap()).collect();
        let i: usize = f[2].parse().unwrap();
        let want: f64 = f[3].parse().unwrap();
        let row = usize::from(f[0] == "relative_index_im");
        // The call has the inputs in call order: the flat list of the reference.
        let mut s = vec![0.0; v.len()];
        let (st, exact) = call(f[0], &v, &s);
        assert_eq!(st, 0, "{line}");
        assert_eq!(exact[row].std_dev, 0.0, "exact inputs: {line}");
        assert_eq!(exact[row].note, 0, "{line}");
        s[i] = 1e-6 * v[i].abs().max(1e-3);
        let (st, o) = call(f[0], &v, &s);
        assert_eq!(st, 0, "{line}");
        assert_eq!(o[row].value.to_bits(), exact[row].value.to_bits(), "{line}");
        let got = o[row].std_dev;
        let expect = want.abs() * s[i];
        assert!(
            (got - expect).abs() <= 1e-8 * expect.max(1e-300),
            "{line}: {got} {expect}"
        );
        n += 1;
    }
    assert!(n > 40);
}

#[test]
fn nominal_bits_equal_the_plain_call_in_both_precisions() {
    let mut plain = 0.0_f64;
    // SAFETY: valid output pointer; null detail allowed.
    let st = unsafe { rm_mie_size_parameter(0.5, 0.55, 1.33, &raw mut plain, null_mut()) };
    assert_eq!(st, 0);
    let (st, o) = call("size_parameter", &[0.5, 0.55, 1.33], &[1e-3; 3]);
    assert_eq!((st, o[0].value.to_bits()), (0, plain.to_bits()));
    assert_eq!(o[0].note, 0);

    let mut plain32 = 0.0_f32;
    // SAFETY: as above.
    let st = unsafe { rm_mie_size_parameter_f32(0.5, 0.55, 1.33, &raw mut plain32, null_mut()) };
    assert_eq!(st, 0);
    let a = |v: f32| RmMeasured {
        value: v,
        std_dev: 1e-3,
    };
    let mut o32 = RmMeasuredOut {
        value: 0.0_f32,
        std_dev: 0.0,
        note: -1,
    };
    // SAFETY: as above.
    let st =
        unsafe { rm_mie_size_parameter_f32_u(a(0.5), a(0.55), a(1.33), &raw mut o32, null_mut()) };
    assert_eq!(
        (st, o32.value.to_bits(), o32.note),
        (0, plain32.to_bits(), 0)
    );
    assert!(o32.std_dev > 0.0);

    // A complex input and a complex result, f32.
    let mut pc = ricemath_mie::Complex::<f32>::new(0.0, 0.0);
    let mc32 = ricemath_mie::Complex::<f32>::new(1.5, 0.1);
    // SAFETY: as above.
    let st = unsafe { rm_mie_relative_index_f32(mc32, 1.33, &raw mut pc, null_mut()) };
    assert_eq!(st, 0);
    let mut oc = RmMeasuredComplexOut { re: o32, im: o32 };
    let mm = RmMeasuredComplex {
        re: a(1.5),
        im: a(0.1),
    };
    // SAFETY: as above.
    let st = unsafe { rm_mie_relative_index_f32_u(mm, a(1.33), &raw mut oc, null_mut()) };
    assert_eq!(st, 0);
    assert_eq!(
        (oc.re.value.to_bits(), oc.im.value.to_bits()),
        (pc.re.to_bits(), pc.im.to_bits())
    );
}

#[test]
fn warning_keeps_the_result_and_names_the_input() {
    let (st, o) = call("size_parameter", &[0.5, 0.55, 1.33], &[0.3, 0.0, 0.0]);
    assert_eq!(st, 0);
    assert!(o[0].value.is_finite());
    assert_eq!(o[0].note, RM_MIE_NOTE_NEAR_LIMIT + 256);
    assert_eq!(text(o[0].note), "near_limit: input 1");
}

#[test]
fn errors_name_std_dev_and_write_nothing() {
    for bad in [-1.0, f64::NAN, f64::INFINITY] {
        let (st, o) = call("size_parameter", &[0.5, 0.55, 1.33], &[0.0, bad, 0.0]);
        assert_eq!(st, RM_MIE_BAD_STD_DEV + 512);
        assert_eq!(o[0], SENTINEL);
    }
    let mut d = core::mem::MaybeUninit::<RmMieErrorDetail>::zeroed();
    let mut o = SENTINEL;
    let bad = M {
        value: 0.5,
        std_dev: -1.0,
    };
    let ok = M {
        value: 0.55,
        std_dev: 0.0,
    };
    // SAFETY: valid pointers.
    let st = unsafe { rm_mie_size_parameter_u(bad, ok, ok, &raw mut o, d.as_mut_ptr()) };
    // SAFETY: the call wrote the detail.
    let d = unsafe { d.assume_init() };
    assert_eq!(st & 255, RM_MIE_BAD_STD_DEV);
    assert_eq!(
        d.field[..7].iter().map(|c| *c as u8).collect::<Vec<_>>(),
        b"std_dev"
    );
    assert_eq!(o, SENTINEL);
    // A nominal input out of range.
    let (st, o) = call("size_parameter", &[-0.5, 0.55, 1.33], &[0.0; 3]);
    assert_eq!(st & 255, RM_MIE_INVALID_INPUT);
    assert_eq!(o[0], SENTINEL);
    // A null output.
    // SAFETY: a null `out` is rejected before any write.
    let st = unsafe { rm_mie_size_parameter_u(ok, ok, ok, null_mut(), null_mut()) };
    assert_eq!(st, RM_MIE_NULL_POINTER + 256 * 4);
}

#[test]
fn four_threads_agree_with_isolated_calls() {
    let cases: [(&str, [f64; 3], [f64; 3]); 4] = [
        ("size_parameter", [0.5, 0.55, 1.33], [1e-3; 3]),
        ("size_parameter", [0.5, 0.55, 1.33], [0.3, 0.0, 0.0]),
        ("size_parameter", [0.5, 0.55, 1.33], [0.0, -1.0, 0.0]),
        ("rayleigh_q_ext", [0.1, 1.5, 0.1], [1e-3; 3]),
    ];
    let want: Vec<_> = cases.iter().map(|c| call(c.0, &c.1, &c.2)).collect();
    std::thread::scope(|sc| {
        for (c, w) in cases.iter().zip(&want) {
            sc.spawn(move || {
                for _ in 0..500 {
                    assert_eq!(&call(c.0, &c.1, &c.2), w);
                }
            });
        }
    });
}
