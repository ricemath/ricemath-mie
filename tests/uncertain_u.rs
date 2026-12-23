//! Tests of the `_u` and `_propagate` forms: bits of the value, exact input, derivatives against a
//! central difference of the plain function (a check of the code, not a fixture), warnings, errors.

use ricemath_mie::Complex;
use ricemath_mie::phase::{
    henyey_greenstein_phase, henyey_greenstein_phase_propagate, henyey_greenstein_phase_u,
    rayleigh_phase, rayleigh_phase_propagate, rayleigh_phase_u,
};
use ricemath_mie::physical::{
    relative_index, relative_index_propagate, relative_index_u, size_parameter,
    size_parameter_propagate, size_parameter_u,
};
use ricemath_mie::uncertain::{Measured, UncertainError, WarningKind};

fn m(v: f64, s: f64) -> Measured<f64> {
    Measured::new(v, s).unwrap()
}

#[test]
fn value_bits_equal_plain_and_exact_gives_zero() {
    let x = size_parameter_u(m(0.5, 0.0), m(0.55, 0.0), m(1.33, 0.0)).unwrap();
    assert_eq!(
        x.value.to_bits(),
        size_parameter(0.5_f64, 0.55, 1.33).unwrap().to_bits()
    );
    assert_eq!(x.std_dev, 0.0);
    let h = henyey_greenstein_phase_u(m(0.7, 0.0), m(0.2, 0.0)).unwrap();
    assert_eq!(
        h.value.to_bits(),
        henyey_greenstein_phase(0.7_f64, 0.2).unwrap().to_bits()
    );
    assert_eq!(h.std_dev, 0.0);
    let r = rayleigh_phase_u(m(0.3, 0.0)).unwrap();
    assert_eq!(
        r.value.to_bits(),
        rayleigh_phase(0.3_f64).unwrap().to_bits()
    );
    assert_eq!(r.std_dev, 0.0);
    let f = size_parameter_u(
        Measured::new(0.5_f32, 0.0).unwrap(),
        Measured::exact(0.55_f32),
        Measured::exact(1.33_f32),
    )
    .unwrap();
    assert_eq!(
        f.value.to_bits(),
        size_parameter(0.5_f32, 0.55, 1.33).unwrap().to_bits()
    );
}

#[test]
fn gradients_match_central_difference() {
    let h = 1e-6;
    let g = size_parameter_propagate([0.5, 0.55, 1.33], [0.0; 3], None)
        .unwrap()
        .gradient;
    let f = |a: f64, b: f64, c: f64| size_parameter(a, b, c).unwrap();
    let nd = [
        (f(0.5 + h, 0.55, 1.33) - f(0.5 - h, 0.55, 1.33)) / (2.0 * h),
        (f(0.5, 0.55 + h, 1.33) - f(0.5, 0.55 - h, 1.33)) / (2.0 * h),
        (f(0.5, 0.55, 1.33 + h) - f(0.5, 0.55, 1.33 - h)) / (2.0 * h),
    ];
    for (a, b) in g.iter().zip(nd.iter()) {
        assert!((a - b).abs() <= 1e-7 * b.abs(), "{a} {b}");
    }
    let p = henyey_greenstein_phase_propagate([0.6, -0.2], [0.0; 2], None)
        .unwrap()
        .gradient;
    let hg = |g: f64, mu: f64| henyey_greenstein_phase(g, mu).unwrap();
    let ng = (hg(0.6 + h, -0.2) - hg(0.6 - h, -0.2)) / (2.0 * h);
    let nm = (hg(0.6, -0.2 + h) - hg(0.6, -0.2 - h)) / (2.0 * h);
    assert!((p[0] - ng).abs() <= 1e-7 * ng.abs());
    assert!((p[1] - nm).abs() <= 1e-7 * nm.abs());
    let rg = rayleigh_phase_propagate([0.4], [0.0], None)
        .unwrap()
        .gradient[0];
    let nr = (rayleigh_phase(0.4 + h).unwrap() - rayleigh_phase(0.4 - h).unwrap()) / (2.0 * h);
    assert!((rg - nr).abs() <= 1e-7 * nr.abs());
    let (re, im) = relative_index_propagate([1.5, 0.2, 1.33], [0.0; 3], None).unwrap();
    let rf = |a: f64, b: f64, c: f64| relative_index(Complex::new(a, b), c).unwrap();
    let nre = (rf(1.5, 0.2, 1.33 + h).re - rf(1.5, 0.2, 1.33 - h).re) / (2.0 * h);
    let nim = (rf(1.5, 0.2 + h, 1.33).im - rf(1.5, 0.2 - h, 1.33).im) / (2.0 * h);
    assert!((re.gradient[2] - nre).abs() <= 1e-7 * nre.abs());
    assert!((im.gradient[1] - nim).abs() <= 1e-7 * nim.abs());
}

#[test]
fn linked_inputs_use_the_correlation() {
    // x = 2 pi r n / l: r and n fully correlated double the relative std_dev of the product.
    let v = [0.5_f64, 0.55, 1.33];
    let s = [0.01, 0.0, 0.01];
    let ind = size_parameter_propagate(v, s, None).unwrap().output.std_dev;
    let c = [[1.0, 0.0, 1.0], [0.0, 1.0, 0.0], [1.0, 0.0, 1.0]];
    let lin = size_parameter_propagate(v, s, Some(&c))
        .unwrap()
        .output
        .std_dev;
    assert!(lin > ind);
    let g = size_parameter_propagate(v, s, None).unwrap().gradient;
    let expect = (g[0] * 0.01 + g[2] * 0.01).abs();
    assert!((lin - expect).abs() <= 1e-12 * expect);
}

#[test]
fn bad_correlation_and_std_dev_are_errors() {
    let bad_diag = [[2.0, 0.0], [0.0, 1.0]];
    assert!(matches!(
        henyey_greenstein_phase_propagate([0.1, 0.1], [0.1, 0.1], Some(&bad_diag)),
        Err(UncertainError::BadCorrelation { .. })
    ));
    let asym = [[1.0, 0.3], [0.2, 1.0]];
    assert!(henyey_greenstein_phase_propagate([0.1, 0.1], [0.1, 0.1], Some(&asym)).is_err());
    let not_psd = [[1.0, 1.0, -1.0], [1.0, 1.0, 1.0], [-1.0, 1.0, 1.0]];
    assert!(size_parameter_propagate([1.0; 3], [0.1; 3], Some(&not_psd)).is_err());
    assert!(Measured::new(1.0_f64, f64::NAN).is_err());
    assert!(Measured::new(1.0_f64, f64::INFINITY).is_err());
    let e = size_parameter_propagate([1.0; 3], [0.1, -0.1, 0.1], None).unwrap_err();
    assert_eq!(
        e,
        UncertainError::BadStdDev {
            input: "wavelength"
        }
    );
}

#[test]
fn near_limit_names_each_input_and_plain_errors_pass_through() {
    let w = |u: Result<ricemath_mie::uncertain::Uncertain<f64>, UncertainError>| {
        u.unwrap().warning.map(|w| (w.kind, w.input))
    };
    assert_eq!(
        w(size_parameter_u(m(0.5, 0.3), m(0.5, 0.0), m(1.0, 0.0))),
        Some((WarningKind::NearLimit, "radius"))
    );
    assert_eq!(
        w(size_parameter_u(m(0.5, 0.0), m(0.5, 0.0), m(1.0, 0.6))),
        Some((WarningKind::NearLimit, "n_medium"))
    );
    assert_eq!(
        w(size_parameter_u(m(0.5, 0.1), m(0.5, 0.0), m(1.0, 0.1))),
        None
    );
    assert_eq!(
        w(rayleigh_phase_u(m(0.99, 0.01))),
        Some((WarningKind::NearLimit, "mu"))
    );
    assert_eq!(w(rayleigh_phase_u(m(1.0, 0.0))), None);
    assert_eq!(
        w(henyey_greenstein_phase_u(m(0.97, 0.02), m(0.0, 0.0))),
        Some((WarningKind::NearLimit, "g"))
    );
    assert_eq!(
        w(henyey_greenstein_phase_u(m(0.5, 0.0), m(-0.99, 0.01))),
        Some((WarningKind::NearLimit, "mu"))
    );
    let r = relative_index_u(m(0.02, 0.02), m(0.0, 0.0), m(1.0, 0.0)).unwrap();
    assert_eq!(r.re.unwrap().warning.unwrap().input, "m_re");
    assert!(matches!(
        size_parameter_u(m(-1.0, 0.1), m(0.5, 0.0), m(1.0, 0.0)),
        Err(UncertainError::Plain(_))
    ));
}

#[test]
fn display_text() {
    let u = rayleigh_phase_u(m(0.99, 0.01)).unwrap();
    assert!(format!("{u}").ends_with("(warning: near_limit: mu)"));
    let e = UncertainError::BadStdDev { input: "" };
    assert_eq!(format!("{e}"), "std_dev is negative, infinite or NaN");
}

#[test]
fn monte_carlo_size_parameter_correlated() {
    // Fixed-seed linear congruential generator; Box-Muller; r and n driven by the same draw.
    let (r0, l0, n0, sr, sn) = (0.5_f64, 0.55_f64, 1.33_f64, 0.01_f64, 0.02_f64);
    let mut state = 12345_u64;
    let mut next = || {
        state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        f64::from(u32::try_from(state >> 32).unwrap_or(1) | 1) / 4_294_967_296.0
    };
    let (mut s1, mut s2, k) = (0.0, 0.0, 20000_u32);
    for _ in 0..k {
        let z = (-2.0 * next().ln()).sqrt() * (2.0 * core::f64::consts::PI * next()).cos();
        let x = size_parameter(r0 + sr * z, l0, n0 + sn * z).unwrap();
        s1 += x;
        s2 += x * x;
    }
    let mean = s1 / f64::from(k);
    let mc = (s2 / f64::from(k) - mean * mean).sqrt();
    let c = [[1.0, 0.0, 1.0], [0.0, 1.0, 0.0], [1.0, 0.0, 1.0]];
    let u = size_parameter_propagate([r0, l0, n0], [sr, 0.0, sn], Some(&c))
        .unwrap()
        .output
        .std_dev;
    assert!((u - mc).abs() <= 0.03 * mc, "{u} {mc}");
}
