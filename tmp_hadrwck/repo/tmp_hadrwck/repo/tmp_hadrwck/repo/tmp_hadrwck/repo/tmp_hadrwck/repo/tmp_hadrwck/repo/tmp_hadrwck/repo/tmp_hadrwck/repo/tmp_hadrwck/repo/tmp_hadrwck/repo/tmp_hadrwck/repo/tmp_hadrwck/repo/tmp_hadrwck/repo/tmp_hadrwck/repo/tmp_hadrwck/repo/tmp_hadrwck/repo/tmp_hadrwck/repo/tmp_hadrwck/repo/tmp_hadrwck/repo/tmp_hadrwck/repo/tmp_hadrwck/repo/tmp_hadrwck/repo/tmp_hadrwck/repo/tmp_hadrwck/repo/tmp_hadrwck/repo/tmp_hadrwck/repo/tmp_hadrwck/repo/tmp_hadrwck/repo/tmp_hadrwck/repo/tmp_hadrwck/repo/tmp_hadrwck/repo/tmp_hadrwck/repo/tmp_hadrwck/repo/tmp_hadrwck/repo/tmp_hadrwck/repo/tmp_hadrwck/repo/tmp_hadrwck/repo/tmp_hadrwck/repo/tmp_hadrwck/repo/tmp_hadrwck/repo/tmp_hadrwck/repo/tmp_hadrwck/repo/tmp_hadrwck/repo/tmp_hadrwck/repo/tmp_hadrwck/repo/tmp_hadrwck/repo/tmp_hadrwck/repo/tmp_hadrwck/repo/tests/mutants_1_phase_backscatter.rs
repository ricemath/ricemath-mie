//! Boundary tests that kill mutants of the phase and efficiency modules.
use ricemath_mie::coefficients::work_len;
use ricemath_mie::efficiency::mean_q_ext;
use ricemath_mie::phase::{henyey_greenstein_phase, henyey_greenstein_sample};
use ricemath_mie::{Complex, Error};

fn invalid_name<T: core::fmt::Debug>(r: Result<T, Error>) -> &'static str {
    match r {
        Err(Error::InvalidInput { name, .. }) => name,
        other => panic!("expected InvalidInput, got {other:?}"),
    }
}

#[test]
fn hg_phase_rejects_bad_g_as_invalid_input() {
    for g in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, 1.0, -1.0, 2.0] {
        assert_eq!(invalid_name(henyey_greenstein_phase(g, 0.5)), "g", "g={g}");
    }
}

#[test]
fn hg_sample_rejects_bad_g_as_invalid_input() {
    for g in [
        f64::NAN,
        f64::INFINITY,
        f64::NEG_INFINITY,
        1.0,
        -1.0,
        2.0,
        -2.0,
    ] {
        assert_eq!(invalid_name(henyey_greenstein_sample(g, 0.5)), "g", "g={g}");
    }
}

#[test]
fn hg_sample_rejects_bad_u_as_invalid_input() {
    for u in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, -0.5, 1.5] {
        assert_eq!(invalid_name(henyey_greenstein_sample(0.5, u)), "u", "u={u}");
    }
}

#[test]
fn hg_sample_is_continuous_at_the_series_limit() {
    // At |g| = 0.001 the exact branch must be used: it agrees with the value one ulp
    // above, while the first-order series differs by about g^2.
    let g = 0.001_f64;
    let above = f64::from_bits(g.to_bits() + 1);
    for u in [0.1, 0.3, 0.9] {
        let a = henyey_greenstein_sample(g, u).unwrap();
        let b = henyey_greenstein_sample(above, u).unwrap();
        assert!((a - b).abs() < 1e-11, "u={u}: {a} vs {b}");
    }
}

#[test]
fn mean_q_ext_is_scale_free_in_the_weights() {
    let m = Complex::real(1.5_f64);
    let xs = [1.0_f64, 2.0];
    let mut work = vec![Complex::default(); work_len(2.0_f64).unwrap()];
    let small = mean_q_ext(&xs, &[1.0, 1.0], m, &mut work).unwrap();
    let huge = mean_q_ext(&xs, &[1e200, 1e200], m, &mut work).unwrap();
    assert_eq!(small.to_bits(), huge.to_bits());
    let tiny = mean_q_ext(&xs, &[1e-200, 1e-200], m, &mut work).unwrap();
    assert_eq!(small.to_bits(), tiny.to_bits());
}
