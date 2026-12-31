//! Edge inputs: NaN, infinity, -0.0, the smallest and the largest numbers in each argument of each plain function,
//! and wrong lengths. The result is an error or a value without NaN, never a panic. The message names the function.

use core::fmt::Debug;
use core::panic::AssertUnwindSafe;
use ricemath_mie::amplitude::{back_amplitude, forward_amplitude, q_ext_optical_theorem};
use ricemath_mie::backscatter::lidar_ratio;
use ricemath_mie::coefficients::internal_coefficients;
use ricemath_mie::efficiency::{
    anomalous_diffraction_q_abs, anomalous_diffraction_q_ext, mean_q_abs, mean_q_ext, mean_q_sca,
    single_scattering_albedo,
};
use ricemath_mie::phase::{
    henyey_greenstein_phase, henyey_greenstein_sample, rayleigh_phase, rayleigh_phase_sample,
};
use ricemath_mie::physical::{
    efficiency_from_cross_section, mass_extinction_coefficient, radius_from_size_parameter,
    wavelength_from_size_parameter,
};
use ricemath_mie::rayleigh::{rayleigh_q_back, rayleigh_q_ext_second_order};
use ricemath_mie::*;
use std::panic::catch_unwind;

const SPECIAL: [f64; 12] = [
    f64::NAN,
    f64::INFINITY,
    f64::NEG_INFINITY,
    0.0,
    -0.0,
    5.0e-324,
    -5.0e-324,
    f64::MIN_POSITIVE,
    f64::MAX,
    f64::MIN,
    1.0,
    -1.0,
];

type C = Complex<f64>;

/// Runs the call; a panic gives the name of the function.
fn run<R: Debug, E: Debug>(name: &str, a: &[f64], call: impl FnOnce() -> Result<R, E>) {
    let result = catch_unwind(AssertUnwindSafe(call));
    let result = result.unwrap_or_else(|_| panic!("panic in {name}{a:?}"));
    if let Ok(value) = result {
        assert!(
            !a.iter().any(|x| x.is_nan()),
            "{name}{a:?}: NaN was accepted"
        );
        let text = format!("{value:?}");
        assert!(!text.contains("NaN"), "{name}{a:?} gave {text}");
    }
}

/// Puts each special value in each argument, alone and in two arguments at the same time.
fn sweep<const N: usize, R: Debug, E: Debug>(
    name: &str,
    good: [f64; N],
    call: impl Fn([f64; N]) -> Result<R, E>,
) {
    assert!(call(good).is_ok(), "{name}: the good input fails");
    for i in 0..N {
        for j in i..N {
            for x in SPECIAL {
                for y in SPECIAL {
                    let mut a = good;
                    a[j] = y;
                    a[i] = x;
                    run(name, &a, || call(a));
                }
            }
        }
    }
}

macro_rules! sweeps {
    ($($name:ident($($a:ident = $good:expr),+) => $call:expr;)+) => {
        $(sweep(stringify!($name), [$($good),+], |[$($a),+]| $call);)+
    };
}

/// A batch call reports a bad element in its own slot: that slot is the error.
fn each_ok(out: [Result<f64, Error>; 1]) -> Result<[f64; 1], Error> {
    out[0].map(|v| [v])
}

fn work() -> Vec<C> {
    vec![C::new(0.0, 0.0); 256]
}

#[test]
fn mie_efficiencies() {
    sweeps! {
        q_ext(x = 1.0, re = 1.5, im = 0.01) => q_ext(x, C::new(re, im), &mut work());
        q_sca(x = 1.0, re = 1.5, im = 0.01) => q_sca(x, C::new(re, im), &mut work());
        q_abs(x = 1.0, re = 1.5, im = 0.01) => q_abs(x, C::new(re, im), &mut work());
        q_back(x = 1.0, re = 1.5, im = 0.01) => q_back(x, C::new(re, im), &mut work());
        q_pr(x = 1.0, re = 1.5, im = 0.01) => q_pr(x, C::new(re, im), &mut work());
        asymmetry(x = 1.0, re = 1.5, im = 0.01) => asymmetry(x, C::new(re, im), &mut work());
        lidar_ratio(x = 1.0, re = 1.5, im = 0.01) => lidar_ratio(x, C::new(re, im), &mut work());
        single_scattering_albedo(x = 1.0, re = 1.5, im = 0.01) =>
            single_scattering_albedo(x, C::new(re, im), &mut work());
        q_ext_optical_theorem(x = 1.0, re = 1.5, im = 0.01) =>
            q_ext_optical_theorem(x, C::new(re, im), &mut work());
        forward_amplitude(x = 1.0, re = 1.5, im = 0.01) =>
            forward_amplitude(x, C::new(re, im), &mut work());
        back_amplitude(x = 1.0, re = 1.5, im = 0.01) =>
            back_amplitude(x, C::new(re, im), &mut work());
        anomalous_diffraction_q_ext(x = 1.0, re = 1.5, im = 0.01) =>
            anomalous_diffraction_q_ext(x, C::new(re, im));
        anomalous_diffraction_q_abs(x = 1.0, re = 1.5, im = 0.01) =>
            anomalous_diffraction_q_abs(x, C::new(re, im));
    }
}

#[test]
fn mie_angular() {
    sweeps! {
        amplitude_s1(x = 1.0, re = 1.5, im = 0.01, mu = 0.5) =>
            amplitude_s1(x, C::new(re, im), mu, &mut work());
        amplitude_s2(x = 1.0, re = 1.5, im = 0.01, mu = 0.5) =>
            amplitude_s2(x, C::new(re, im), mu, &mut work());
        mueller_s11(x = 1.0, re = 1.5, im = 0.01, mu = 0.5) =>
            mueller_s11(x, C::new(re, im), mu, &mut work());
        mueller_s12(x = 1.0, re = 1.5, im = 0.01, mu = 0.5) =>
            mueller_s12(x, C::new(re, im), mu, &mut work());
        mueller_s33(x = 1.0, re = 1.5, im = 0.01, mu = 0.5) =>
            mueller_s33(x, C::new(re, im), mu, &mut work());
        mueller_s34(x = 1.0, re = 1.5, im = 0.01, mu = 0.5) =>
            mueller_s34(x, C::new(re, im), mu, &mut work());
        phase_function(x = 1.0, re = 1.5, im = 0.01, mu = 0.5) =>
            phase_function(x, C::new(re, im), mu, &mut work());
        linear_polarization(x = 1.0, re = 1.5, im = 0.01, mu = 0.5) =>
            linear_polarization(x, C::new(re, im), mu, &mut work());
    }
}

#[test]
fn coefficients_and_terms() {
    sweeps! {
        terms(x = 1.0) => terms(x);
        work_len(x = 1.0) => work_len(x);
        coefficients(x = 1.0, re = 1.5, im = 0.01) => {
            let (mut a, mut b) = (work(), work());
            coefficients(x, C::new(re, im), &mut a, &mut b)
        };
        internal_coefficients(x = 1.0, re = 1.5, im = 0.01) => {
            let (mut a, mut b) = (work(), work());
            internal_coefficients(x, C::new(re, im), &mut a, &mut b)
        };
    }
}

#[test]
fn rayleigh_and_phase() {
    sweeps! {
        rayleigh_q_sca(x = 0.1, re = 1.5, im = 0.01) => rayleigh_q_sca(x, C::new(re, im));
        rayleigh_q_abs(x = 0.1, re = 1.5, im = 0.01) => rayleigh_q_abs(x, C::new(re, im));
        rayleigh_q_ext(x = 0.1, re = 1.5, im = 0.01) => rayleigh_q_ext(x, C::new(re, im));
        rayleigh_q_back(x = 0.1, re = 1.5, im = 0.01) => rayleigh_q_back(x, C::new(re, im));
        rayleigh_q_ext_second_order(x = 0.1, re = 1.5, im = 0.01) =>
            rayleigh_q_ext_second_order(x, C::new(re, im));
        henyey_greenstein_phase(g = 0.5, mu = 0.5) => henyey_greenstein_phase(g, mu);
        henyey_greenstein_sample(g = 0.5, u = 0.5) => henyey_greenstein_sample(g, u);
        rayleigh_phase(mu = 0.5) => rayleigh_phase(mu);
        rayleigh_phase_sample(u = 0.5) => rayleigh_phase_sample(u);
    }
}

#[test]
fn physical_conversions() {
    sweeps! {
        size_parameter(r = 1.0, w = 2.0, n = 1.0) => size_parameter(r, w, n);
        radius_from_size_parameter(x = 1.0, w = 2.0, n = 1.0) =>
            radius_from_size_parameter(x, w, n);
        wavelength_from_size_parameter(x = 1.0, r = 2.0, n = 1.0) =>
            wavelength_from_size_parameter(x, r, n);
        relative_index(re = 1.5, im = 0.01, n = 1.0) =>
            relative_index(C::new(re, im), n);
        cross_section(q = 2.0, r = 1.0) => cross_section(q, r);
        efficiency_from_cross_section(c = 2.0, r = 1.0) => efficiency_from_cross_section(c, r);
        mass_extinction_coefficient(q = 2.0, r = 1.0, d = 1000.0) =>
            mass_extinction_coefficient(q, r, d);
    }
}

#[test]
fn size_distribution_means() {
    sweeps! {
        mean_q_ext(x1 = 1.0, x2 = 2.0, w1 = 1.0, w2 = 1.0, re = 1.5, im = 0.01) =>
            mean_q_ext(&[x1, x2], &[w1, w2], C::new(re, im), &mut work());
        mean_q_sca(x1 = 1.0, x2 = 2.0, w1 = 1.0, w2 = 1.0, re = 1.5, im = 0.01) =>
            mean_q_sca(&[x1, x2], &[w1, w2], C::new(re, im), &mut work());
        mean_q_abs(x1 = 1.0, x2 = 2.0, w1 = 1.0, w2 = 1.0, re = 1.5, im = 0.01) =>
            mean_q_abs(&[x1, x2], &[w1, w2], C::new(re, im), &mut work());
    }
}

#[test]
fn batch_functions() {
    sweeps! {
        rayleigh_q_sca_batch(x = 0.1, re = 1.5, im = 0.01) => {
            let mut out = [Ok(0.0); 1];
            rayleigh_q_sca_batch(&[x], &[C::new(re, im)], &mut out).map_or_else(|_| Err(Error::NoValue { reason: "batch shape" }), |()| each_ok(out))
        };
        rayleigh_q_abs_batch(x = 0.1, re = 1.5, im = 0.01) => {
            let mut out = [Ok(0.0); 1];
            rayleigh_q_abs_batch(&[x], &[C::new(re, im)], &mut out).map_or_else(|_| Err(Error::NoValue { reason: "batch shape" }), |()| each_ok(out))
        };
        rayleigh_q_ext_batch(x = 0.1, re = 1.5, im = 0.01) => {
            let mut out = [Ok(0.0); 1];
            rayleigh_q_ext_batch(&[x], &[C::new(re, im)], &mut out).map_or_else(|_| Err(Error::NoValue { reason: "batch shape" }), |()| each_ok(out))
        };
    }
}

#[test]
fn empty_and_wrong_length_lists() {
    let m = C::new(1.5, 0.01);
    let mut none: [C; 0] = [];
    run("q_ext", &[], || q_ext(1.0, m, &mut none));
    run("q_ext", &[], || q_ext(1.0, m, &mut work()[..1]));
    run("coefficients", &[], || {
        coefficients(1.0, m, &mut none, &mut [])
    });
    run("amplitude_s1", &[], || amplitude_s1(1.0, m, 0.5, &mut none));
    run("mean_q_ext", &[], || mean_q_ext(&[], &[], m, &mut work()));
    run("mean_q_ext", &[], || {
        mean_q_ext(&[1.0], &[], m, &mut work())
    });
    run("mean_q_sca", &[], || {
        mean_q_sca(&[1.0, 2.0], &[1.0], m, &mut work())
    });
    run("mean_q_abs", &[], || {
        mean_q_abs(&[1.0], &[1.0, 2.0], m, &mut work())
    });
    let mut out = [Ok(0.0); 2];
    run("rayleigh_q_sca_batch", &[], || {
        rayleigh_q_sca_batch(&[0.1], &[m], &mut out).map(|()| out)
    });
    run("rayleigh_q_abs_batch", &[], || {
        rayleigh_q_abs_batch(&[], &[], &mut out).map(|()| out)
    });
    run("rayleigh_q_ext_batch", &[], || {
        rayleigh_q_ext_batch(&[0.1, 0.2], &[m], &mut out).map(|()| out)
    });
}

// not here: batch_kernel: gives a text, no number argument; checked by tests/batch.rs
// not here: force_scalar_kernel: sets a switch for tests, no number argument; needs the feature simd
// not here: abs: method of Complex, no error type; checked by tests/plain_api_unchanged.rs
// not here: conj: method of Complex, no error type
// not here: is_finite: method of Complex, gives a bool
// not here: new: constructor of Complex, accepts any number
// not here: norm_sqr: method of Complex, no error type
// not here: real: constructor of Complex, accepts any number
// not here: scale: method of Complex, no error type
// not here: error_kind: C boundary function, gives a code from an error value
// not here: error_kind_name: C boundary function, gives a text
// not here: note_text: C boundary function, gives a text
// not here: version: C boundary function, gives a text
