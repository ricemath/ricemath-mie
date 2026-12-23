//! Tests of the `_u` and `_propagate` forms of `physical` (five helpers) and `rayleigh` (five
//! efficiencies): value bits, exact inputs, derivatives against a central difference of the plain
//! function (a check of the code, not a fixture), the two Smith seams, `near_limit`, errors, and a
//! fixed-seed Monte Carlo run through the plain function.

use ricemath_mie::Complex;
use ricemath_mie::physical::*;
use ricemath_mie::rayleigh::*;
use ricemath_mie::uncertain::{Measured, Propagated, Uncertain, UncertainError, WarningKind};

fn m(v: f64, s: f64) -> Measured<f64> {
    Measured::new(v, s).unwrap()
}

type Plain3 = fn(f64, Complex<f64>) -> Result<f64, ricemath_mie::Error>;
type U3 = fn(Measured<f64>, Measured<f64>, Measured<f64>) -> Result<Uncertain<f64>, UncertainError>;
type P3 =
    fn([f64; 3], [f64; 3], Option<&[[f64; 3]; 3]>) -> Result<Propagated<f64, 3>, UncertainError>;

fn rayleigh_all() -> [(&'static str, Plain3, U3, P3); 5] {
    [
        (
            "sca",
            rayleigh_q_sca,
            rayleigh_q_sca_u,
            rayleigh_q_sca_propagate,
        ),
        (
            "abs",
            rayleigh_q_abs,
            rayleigh_q_abs_u,
            rayleigh_q_abs_propagate,
        ),
        (
            "ext",
            rayleigh_q_ext,
            rayleigh_q_ext_u,
            rayleigh_q_ext_propagate,
        ),
        (
            "back",
            rayleigh_q_back,
            rayleigh_q_back_u,
            rayleigh_q_back_propagate,
        ),
        (
            "second",
            rayleigh_q_ext_second_order,
            rayleigh_q_ext_second_order_u,
            rayleigh_q_ext_second_order_propagate,
        ),
    ]
}

#[test]
fn physical_value_bits_equal_plain_and_exact_gives_zero() {
    let a = cross_section_u(m(0.5, 0.0), m(2.0, 0.0)).unwrap();
    assert_eq!(
        a.value.to_bits(),
        cross_section(0.5_f64, 2.0).unwrap().to_bits()
    );
    assert_eq!(a.std_dev, 0.0);
    let b = radius_from_size_parameter_u(m(10.0, 0.0), m(0.5, 0.0), m(1.33, 0.0)).unwrap();
    assert_eq!(
        b.value.to_bits(),
        radius_from_size_parameter(10.0_f64, 0.5, 1.33)
            .unwrap()
            .to_bits()
    );
    assert_eq!(b.std_dev, 0.0);
    let c = wavelength_from_size_parameter_u(m(10.0, 0.0), m(0.5, 0.0), m(1.33, 0.0)).unwrap();
    assert_eq!(
        c.value.to_bits(),
        wavelength_from_size_parameter(10.0_f64, 0.5, 1.33)
            .unwrap()
            .to_bits()
    );
    assert_eq!(c.std_dev, 0.0);
    let d = efficiency_from_cross_section_u(m(0.5, 0.0), m(2.0, 0.0)).unwrap();
    assert_eq!(
        d.value.to_bits(),
        efficiency_from_cross_section(0.5_f64, 2.0)
            .unwrap()
            .to_bits()
    );
    assert_eq!(d.std_dev, 0.0);
    let e = mass_extinction_coefficient_u(m(2.0, 0.0), m(1e-6, 0.0), m(1500.0, 0.0)).unwrap();
    assert_eq!(
        e.value.to_bits(),
        mass_extinction_coefficient(2.0_f64, 1e-6, 1500.0)
            .unwrap()
            .to_bits()
    );
    assert_eq!(e.std_dev, 0.0);
    let f = cross_section_u(
        Measured::new(0.5_f32, 0.01).unwrap(),
        Measured::exact(2.0_f32),
    )
    .unwrap();
    assert_eq!(
        f.value.to_bits(),
        cross_section(0.5_f32, 2.0).unwrap().to_bits()
    );
}

#[test]
fn rayleigh_value_bits_equal_plain_and_exact_gives_zero() {
    for (name, plain, u, _) in rayleigh_all() {
        let r = u(m(0.1, 0.0), m(1.5, 0.0), m(0.01, 0.0)).unwrap();
        let want = plain(0.1, Complex::new(1.5, 0.01)).unwrap();
        assert_eq!(r.value.to_bits(), want.to_bits(), "{name}");
        assert_eq!(r.std_dev, 0.0, "{name}");
        let s = u(m(0.1, 0.001), m(1.5, 0.01), m(0.01, 0.0)).unwrap();
        assert_eq!(s.value.to_bits(), want.to_bits(), "{name}");
        assert!(s.std_dev > 0.0, "{name}");
    }
    let f = rayleigh_q_ext_u(
        Measured::new(0.1_f32, 0.001).unwrap(),
        Measured::exact(1.5_f32),
        Measured::exact(0.01_f32),
    )
    .unwrap();
    let want = rayleigh_q_ext(0.1_f32, Complex::new(1.5, 0.01)).unwrap();
    assert_eq!(f.value.to_bits(), want.to_bits());
}

#[test]
fn rayleigh_gradients_match_central_difference_on_both_sides_of_each_seam() {
    // S1 crosses at b = sqrt(6.5) - 1.5 and S2 at b = sqrt(6) - 1.5 along m = 1.5 + i b.
    let s1 = 6.5_f64.sqrt() - 1.5;
    let s2 = 6.0_f64.sqrt() - 1.5;
    let bs = [0.01, 0.5, s2 - 1e-3, s2 + 1e-3, s1 - 1e-3, s1 + 1e-3, 1.3];
    for (name, plain, _, prop) in rayleigh_all() {
        for &b in &bs {
            for &(x, a) in &[(0.1_f64, 1.5_f64), (0.3, 0.8)] {
                let g = prop([x, a, b], [0.0; 3], None).unwrap().gradient;
                let f = |x: f64, a: f64, b: f64| plain(x, Complex::new(a, b)).unwrap();
                let h = 1e-6;
                let nd = [
                    (f(x + h, a, b) - f(x - h, a, b)) / (2.0 * h),
                    (f(x, a + h, b) - f(x, a - h, b)) / (2.0 * h),
                    (f(x, a, b + h) - f(x, a, b - h)) / (2.0 * h),
                ];
                for i in 0..3 {
                    let tol = 1e-6 * nd[i].abs().max(g[i].abs()) + 1e-9;
                    assert!(
                        (g[i] - nd[i]).abs() <= tol,
                        "{name} x={x} a={a} b={b} i={i}: {} {}",
                        g[i],
                        nd[i]
                    );
                }
            }
        }
    }
}

#[test]
fn physical_gradients_match_central_difference() {
    let h = 1e-6;
    let cases: [(&str, Vec<f64>, Vec<f64>); 5] = [
        (
            "cross_section",
            cross_section_propagate([0.5, 2.0], [0.0; 2], None)
                .unwrap()
                .gradient
                .to_vec(),
            (0..2)
                .map(|i| {
                    let f = |d: [f64; 2]| cross_section(0.5 + d[0], 2.0 + d[1]).unwrap();
                    let (mut p, mut q) = ([0.0; 2], [0.0; 2]);
                    p[i] = h;
                    q[i] = -h;
                    (f(p) - f(q)) / (2.0 * h)
                })
                .collect(),
        ),
        (
            "efficiency_from_cross_section",
            efficiency_from_cross_section_propagate([0.5, 2.0], [0.0; 2], None)
                .unwrap()
                .gradient
                .to_vec(),
            (0..2)
                .map(|i| {
                    let f = |d: [f64; 2]| {
                        efficiency_from_cross_section(0.5 + d[0], 2.0 + d[1]).unwrap()
                    };
                    let (mut p, mut q) = ([0.0; 2], [0.0; 2]);
                    p[i] = h;
                    q[i] = -h;
                    (f(p) - f(q)) / (2.0 * h)
                })
                .collect(),
        ),
        (
            "radius_from_size_parameter",
            radius_from_size_parameter_propagate([10.0, 0.5, 1.33], [0.0; 3], None)
                .unwrap()
                .gradient
                .to_vec(),
            (0..3)
                .map(|i| {
                    let f = |d: [f64; 3]| {
                        radius_from_size_parameter(10.0 + d[0], 0.5 + d[1], 1.33 + d[2]).unwrap()
                    };
                    let (mut p, mut q) = ([0.0; 3], [0.0; 3]);
                    p[i] = h;
                    q[i] = -h;
                    (f(p) - f(q)) / (2.0 * h)
                })
                .collect(),
        ),
        (
            "wavelength_from_size_parameter",
            wavelength_from_size_parameter_propagate([10.0, 0.5, 1.33], [0.0; 3], None)
                .unwrap()
                .gradient
                .to_vec(),
            (0..3)
                .map(|i| {
                    let f = |d: [f64; 3]| {
                        wavelength_from_size_parameter(10.0 + d[0], 0.5 + d[1], 1.33 + d[2])
                            .unwrap()
                    };
                    let (mut p, mut q) = ([0.0; 3], [0.0; 3]);
                    p[i] = h;
                    q[i] = -h;
                    (f(p) - f(q)) / (2.0 * h)
                })
                .collect(),
        ),
        (
            "mass_extinction_coefficient",
            mass_extinction_coefficient_propagate([2.0, 0.5, 1500.0], [0.0; 3], None)
                .unwrap()
                .gradient
                .to_vec(),
            (0..3)
                .map(|i| {
                    let f = |d: [f64; 3]| {
                        mass_extinction_coefficient(2.0 + d[0], 0.5 + d[1], 1500.0 + d[2]).unwrap()
                    };
                    let (mut p, mut q) = ([0.0; 3], [0.0; 3]);
                    p[i] = h;
                    q[i] = -h * if i == 2 { 1.0 } else { 1.0 };
                    (f(p) - f(q)) / (2.0 * h)
                })
                .collect(),
        ),
    ];
    for (name, g, nd) in cases {
        for (a, b) in g.iter().zip(nd.iter()) {
            assert!(
                (a - b).abs() <= 1e-5 * a.abs().max(b.abs()) + 1e-12,
                "{name}: {a} {b}"
            );
        }
    }
}

fn warned<T>(r: Result<Uncertain<T>, UncertainError>) -> Option<&'static str> {
    r.unwrap().warning.map(|w| {
        assert_eq!(w.kind, WarningKind::NearLimit);
        w.input
    })
}

#[test]
fn near_limit_names_each_input() {
    assert_eq!(
        warned(cross_section_u(m(0.01, 0.01), m(2.0, 0.0))),
        Some("q")
    );
    assert_eq!(
        warned(cross_section_u(m(0.5, 0.0), m(0.1, 0.06))),
        Some("radius")
    );
    assert_eq!(warned(cross_section_u(m(0.5, 0.1), m(2.0, 0.1))), None);
    assert_eq!(
        warned(radius_from_size_parameter_u(
            m(1.0, 0.6),
            m(0.5, 0.0),
            m(1.0, 0.0)
        )),
        Some("x")
    );
    assert_eq!(
        warned(radius_from_size_parameter_u(
            m(10.0, 0.0),
            m(0.5, 0.3),
            m(1.0, 0.0)
        )),
        Some("wavelength")
    );
    assert_eq!(
        warned(radius_from_size_parameter_u(
            m(10.0, 0.0),
            m(0.5, 0.0),
            m(1.0, 0.6)
        )),
        Some("n_medium")
    );
    assert_eq!(
        warned(wavelength_from_size_parameter_u(
            m(10.0, 6.0),
            m(0.5, 0.0),
            m(1.0, 0.0)
        )),
        Some("x")
    );
    assert_eq!(
        warned(wavelength_from_size_parameter_u(
            m(10.0, 0.0),
            m(0.5, 0.3),
            m(1.0, 0.0)
        )),
        Some("radius")
    );
    assert_eq!(
        warned(wavelength_from_size_parameter_u(
            m(10.0, 0.0),
            m(0.5, 0.0),
            m(1.0, 0.6)
        )),
        Some("n_medium")
    );
    assert_eq!(
        warned(efficiency_from_cross_section_u(m(0.1, 0.06), m(2.0, 0.0))),
        Some("c")
    );
    assert_eq!(
        warned(efficiency_from_cross_section_u(m(0.5, 0.0), m(0.1, 0.06))),
        Some("radius")
    );
    assert_eq!(
        warned(mass_extinction_coefficient_u(
            m(0.1, 0.06),
            m(1.0, 0.0),
            m(1.0, 0.0)
        )),
        Some("q_ext")
    );
    assert_eq!(
        warned(mass_extinction_coefficient_u(
            m(2.0, 0.0),
            m(1.0, 0.6),
            m(1.0, 0.0)
        )),
        Some("radius")
    );
    assert_eq!(
        warned(mass_extinction_coefficient_u(
            m(2.0, 0.0),
            m(1.0, 0.0),
            m(1.0, 0.6)
        )),
        Some("density")
    );
    for (name, _, u, _) in rayleigh_all() {
        assert_eq!(
            warned(u(m(0.1, 0.06), m(1.5, 0.0), m(0.1, 0.0))),
            Some("x"),
            "{name}"
        );
        assert_eq!(
            warned(u(m(0.1, 0.0), m(1.5, 0.8), m(0.1, 0.0))),
            Some("m_re"),
            "{name}"
        );
        assert_eq!(
            warned(u(m(0.1, 0.0), m(1.5, 0.0), m(0.1, 0.06))),
            Some("m_im"),
            "{name}"
        );
        assert_eq!(
            warned(u(m(0.1, 0.0), m(999.0, 0.6), m(0.1, 0.0))),
            Some("m"),
            "{name}"
        );
        assert_eq!(
            warned(u(m(0.1, 0.001), m(1.5, 0.01), m(0.1, 0.01))),
            None,
            "{name}"
        );
    }
}

#[test]
fn errors_name_the_input() {
    assert!(matches!(
        cross_section_u(m(0.5, 0.0), m(0.0, 0.0)),
        Err(UncertainError::Plain(_))
    ));
    assert!(matches!(
        rayleigh_q_ext_u(m(-0.1, 0.0), m(1.5, 0.0), m(0.0, 0.0)),
        Err(UncertainError::Plain(_))
    ));
    assert!(matches!(
        cross_section_propagate([0.5, 2.0], [0.0, f64::NAN], None),
        Err(UncertainError::BadStdDev { input: "radius" })
    ));
    assert!(matches!(
        rayleigh_q_sca_propagate([0.1, 1.5, 0.0], [0.0, -1.0, 0.0], None),
        Err(UncertainError::BadStdDev { input: "m_re" })
    ));
    let bad = [[1.0, 0.5], [0.4, 1.0]];
    assert!(matches!(
        cross_section_propagate([0.5, 2.0], [0.1, 0.1], Some(&bad)),
        Err(UncertainError::BadCorrelation { .. })
    ));
}

/// Fixed-seed Monte Carlo through the plain function; inputs are driven by `z` with `weights`.
fn monte_carlo(f: &dyn Fn(&[f64; 3]) -> f64, v: [f64; 3], sd: [f64; 3], link: [f64; 3]) -> f64 {
    let mut state = 987_654_321_u64;
    let mut next = || {
        state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        f64::from(u32::try_from(state >> 32).unwrap_or(1) | 1) / 4_294_967_296.0
    };
    let (mut s1, mut s2, k) = (0.0, 0.0, 20000_u32);
    for _ in 0..k {
        let z = (-2.0 * next().ln()).sqrt() * (2.0 * core::f64::consts::PI * next()).cos();
        let mut p = v;
        for i in 0..3 {
            p[i] += sd[i] * link[i] * z;
        }
        let y = f(&p);
        s1 += y;
        s2 += y * y;
    }
    let mean = s1 / f64::from(k);
    (s2 / f64::from(k) - mean * mean).sqrt()
}

#[test]
fn monte_carlo_agrees_for_five_functions_one_with_linked_inputs() {
    let ray = |plain: Plain3| move |p: &[f64; 3]| plain(p[0], Complex::new(p[1], p[2])).unwrap();
    let all = [[1.0, 0.0, 0.0], [1.0, 1.0, 0.0]];
    // Linked inputs: x and m_re are driven by the same draw (correlation 1).
    let c = [[1.0, 1.0, 0.0], [1.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    let c = [
        [c[0][0], c[0][1], 0.0],
        [c[1][0], 1.0, 0.0],
        [0.0, 0.0, 1.0],
    ];
    let cases: [(
        &str,
        Plain3,
        P3,
        [f64; 3],
        [f64; 3],
        [f64; 3],
        Option<[[f64; 3]; 3]>,
    ); 4] = [
        (
            "ext S1 corner",
            rayleigh_q_ext,
            rayleigh_q_ext_propagate,
            [0.1, 1.5, 6.5_f64.sqrt() - 1.5],
            [0.002, 0.01, 0.02],
            all[0],
            None,
        ),
        (
            "second S2 corner",
            rayleigh_q_ext_second_order,
            rayleigh_q_ext_second_order_propagate,
            [0.1, 1.5, 6.0_f64.sqrt() - 1.5],
            [0.002, 0.01, 0.02],
            all[0],
            None,
        ),
        (
            "sca",
            rayleigh_q_sca,
            rayleigh_q_sca_propagate,
            [0.2, 1.4, 0.1],
            [0.004, 0.01, 0.01],
            all[1],
            Some(c),
        ),
        (
            "back",
            rayleigh_q_back,
            rayleigh_q_back_propagate,
            [0.2, 1.4, 0.1],
            [0.004, 0.01, 0.01],
            all[0],
            None,
        ),
    ];
    for (name, plain, prop, v, sd, _link, corr) in cases {
        // Linked case: x and m_re share one draw (correlation 1); otherwise all inputs share it.
        let link = if corr.is_some() {
            [1.0, 1.0, 0.0]
        } else {
            [1.0, 1.0, 1.0]
        };
        let mc = monte_carlo(&ray(plain), v, sd, link);
        let all_one = [[1.0; 3]; 3];
        let used = if corr.is_some() { corr } else { Some(all_one) };
        let u = prop(v, sd, used.as_ref()).unwrap().output.std_dev;
        assert!(u >= 0.99 * mc && u <= 1.05 * mc, "{name}: {u} {mc}");
    }
    // The fifth function: mass_extinction_coefficient with q_ext and radius linked.
    let f = |p: &[f64; 3]| mass_extinction_coefficient(p[0], p[1], p[2]).unwrap();
    let (v, sd) = ([2.0, 1.0e-6, 1500.0], [0.02, 1.0e-8, 15.0]);
    let mc = monte_carlo(&f, v, sd, [1.0, 1.0, 1.0]);
    let u = mass_extinction_coefficient_propagate(v, sd, Some(&[[1.0; 3]; 3]))
        .unwrap()
        .output
        .std_dev;
    assert!(u >= 0.99 * mc && u <= 1.05 * mc, "mass: {u} {mc}");
}
