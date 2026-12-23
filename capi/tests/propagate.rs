#![allow(clippy::panic, reason = "a test helper may panic on an unknown name")]
//! Replays `tests/data/uncertain_reference.tsv` through the exported `_propagate` functions.
use core::ptr::{null, null_mut};
use ricemath_mie_capi::*;

type Prop = unsafe extern "C" fn(
    *const f64,
    *const f64,
    *const f64,
    *mut f64,
    *mut f64,
    *mut i32,
    *mut f64,
    *mut RmMieErrorDetail,
) -> i32;

fn lookup(name: &str) -> (Prop, usize, usize, usize) {
    let (f, n_in, n_out, row): (Prop, usize, usize, usize) = match name {
        "anomalous_diffraction_q_ext" => (rm_mie_anomalous_diffraction_q_ext_propagate, 3, 1, 0),
        "anomalous_diffraction_q_abs" => (rm_mie_anomalous_diffraction_q_abs_propagate, 3, 1, 0),
        "rayleigh_phase" => (rm_mie_rayleigh_phase_propagate, 1, 1, 0),
        "henyey_greenstein_phase" => (rm_mie_henyey_greenstein_phase_propagate, 2, 1, 0),
        "henyey_greenstein_sample" => (rm_mie_henyey_greenstein_sample_propagate, 2, 1, 0),
        "rayleigh_phase_sample" => (rm_mie_rayleigh_phase_sample_propagate, 1, 1, 0),
        "size_parameter" => (rm_mie_size_parameter_propagate, 3, 1, 0),
        "relative_index_re" => (rm_mie_relative_index_propagate, 3, 2, 0),
        "relative_index_im" => (rm_mie_relative_index_propagate, 3, 2, 1),
        "cross_section" => (rm_mie_cross_section_propagate, 2, 1, 0),
        "radius_from_size_parameter" => (rm_mie_radius_from_size_parameter_propagate, 3, 1, 0),
        "wavelength_from_size_parameter" => {
            (rm_mie_wavelength_from_size_parameter_propagate, 3, 1, 0)
        }
        "efficiency_from_cross_section" => {
            (rm_mie_efficiency_from_cross_section_propagate, 2, 1, 0)
        }
        "mass_extinction_coefficient" => (rm_mie_mass_extinction_coefficient_propagate, 3, 1, 0),
        "rayleigh_q_sca" => (rm_mie_rayleigh_q_sca_propagate, 3, 1, 0),
        "rayleigh_q_abs" => (rm_mie_rayleigh_q_abs_propagate, 3, 1, 0),
        "rayleigh_q_ext" => (rm_mie_rayleigh_q_ext_propagate, 3, 1, 0),
        "rayleigh_q_back" => (rm_mie_rayleigh_q_back_propagate, 3, 1, 0),
        "rayleigh_q_ext_second_order" => (rm_mie_rayleigh_q_ext_second_order_propagate, 3, 1, 0),
        _ => panic!("unknown function {name}"),
    };
    (f, n_in, n_out, row)
}

#[test]
fn c_gradients_match_the_reference() {
    let text = include_str!("../../tests/data/uncertain_reference.tsv");
    let mut n = 0;
    for line in text
        .lines()
        .filter(|l| !l.starts_with('#') && !l.is_empty())
    {
        let f: Vec<&str> = line.split('\t').collect();
        let v: Vec<f64> = f[1].split(';').map(|s| s.parse().unwrap()).collect();
        let i: usize = f[2].parse().unwrap();
        let want: f64 = f[3].parse().unwrap();
        let (func, n_in, n_out, row) = lookup(f[0]);
        let zero = vec![0.0; n_in];
        let (mut val, mut sd, mut note) = (vec![0.0; n_out], vec![0.0; n_out], vec![-1; n_out]);
        let mut grad = vec![f64::NAN; n_out * n_in];
        // SAFETY: every buffer has the length that the export documents.
        let st = unsafe {
            func(
                v.as_ptr(),
                zero.as_ptr(),
                null(),
                val.as_mut_ptr(),
                sd.as_mut_ptr(),
                note.as_mut_ptr(),
                grad.as_mut_ptr(),
                null_mut(),
            )
        };
        assert_eq!(st, 0, "{line}");
        let got = grad[row * n_in + i];
        assert!(
            (got - want).abs() <= 1e-9 * want.abs().max(1e-12),
            "{line}: got {got}"
        );
        assert_eq!(sd[row], 0.0, "all-exact inputs give zero deviation");
        n += 1;
    }
    assert!(n > 40);
}

#[test]
fn invalid_inputs_leave_outputs_unchanged() {
    let v = [0.5, 0.55, 1.33];
    let (mut val, mut sd, mut note, mut grad) = (7.0, 8.0, 9, [10.0; 3]);
    let mut detail = core::mem::MaybeUninit::<RmMieErrorDetail>::zeroed();
    for bad in [-1.0, f64::NAN, f64::INFINITY] {
        let s = [0.0, bad, 0.0];
        // SAFETY: all pointers are valid for the documented counts.
        let st = unsafe {
            rm_mie_size_parameter_propagate(
                v.as_ptr(),
                s.as_ptr(),
                null(),
                core::ptr::addr_of_mut!(val),
                core::ptr::addr_of_mut!(sd),
                core::ptr::addr_of_mut!(note),
                grad.as_mut_ptr(),
                detail.as_mut_ptr(),
            )
        };
        assert_eq!(st, RM_MIE_BAD_STD_DEV + 512);
        assert_eq!((val, sd, note, grad), (7.0, 8.0, 9, [10.0; 3]));
    }
}
