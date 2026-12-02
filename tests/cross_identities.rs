//! Cross-function identities for Mie amplitudes, angular quantities, and efficiencies.

use ricemath_mie::Complex;
use ricemath_mie::amplitude::{amplitude_s1, amplitude_s2};
use ricemath_mie::asymmetry::asymmetry;
use ricemath_mie::backscatter::q_back;
use ricemath_mie::coefficients::work_len;
use ricemath_mie::efficiency::{mean_q_ext, q_abs, q_ext, q_sca};
use ricemath_mie::mueller::{mueller_s11, mueller_s12, mueller_s33, mueller_s34};
use ricemath_mie::phase::{linear_polarization, phase_function};

fn close(got: f64, expected: f64, scale: f64, x: f64, m: Complex<f64>, mu: f64, label: &str) {
    let bound = 64.0 * f64::EPSILON * scale.max(f64::MIN_POSITIVE);
    assert!(
        (got - expected).abs() <= bound,
        "{label}: x={x} m={m:?} mu={mu}, got={got:.17e}, expected={expected:.17e}, bound={bound:.3e}"
    );
}

#[test]
fn angular_identities_from_amplitudes_and_mueller() {
    let indices = [
        Complex::new(1.33, 0.0),
        Complex::new(1.5, 0.01),
        Complex::new(1.33, 0.5),
        Complex::new(2.0, 1.0),
    ];
    for x in [0.1, 1.0, 5.0, 10.0] {
        for m in indices {
            let mut work = vec![Complex::default(); work_len(x).unwrap()];
            let q = q_sca(x, m, &mut work).unwrap();
            for mu in [-1.0, -0.5, 0.0, 0.3, 0.9, 1.0] {
                let s1 = amplitude_s1(x, m, mu, &mut work).unwrap();
                let s2 = amplitude_s2(x, m, mu, &mut work).unwrap();
                let i1 = s1.norm_sqr();
                let i2 = s2.norm_sqr();
                let product = s2 * s1.conj();
                let elements = [
                    (
                        mueller_s11(x, m, mu, &mut work).unwrap(),
                        f64::midpoint(i1, i2),
                        (i1 + i2).max(i1).max(i2),
                        "S11",
                    ),
                    (
                        mueller_s12(x, m, mu, &mut work).unwrap(),
                        (i2 - i1) * 0.5,
                        (i1 + i2).max(i1).max(i2),
                        "S12",
                    ),
                    (
                        mueller_s33(x, m, mu, &mut work).unwrap(),
                        product.re,
                        product.abs().max(i1).max(i2),
                        "S33",
                    ),
                    (
                        mueller_s34(x, m, mu, &mut work).unwrap(),
                        product.im,
                        product.abs().max(i1).max(i2),
                        "S34",
                    ),
                ];
                for (got, expected, scale, name) in elements {
                    close(got, expected, scale, x, m, mu, name);
                }
                let s11 = mueller_s11(x, m, mu, &mut work).unwrap();
                let s12 = mueller_s12(x, m, mu, &mut work).unwrap();
                close(
                    linear_polarization(x, m, mu, &mut work).unwrap(),
                    -s12 / s11,
                    1.0,
                    x,
                    m,
                    mu,
                    "polarization",
                );
                let phase = phase_function(x, m, mu, &mut work).unwrap();
                close(
                    phase,
                    s11 / (core::f64::consts::PI * x * x * q),
                    phase.max(s11 / (core::f64::consts::PI * x * x * q)),
                    x,
                    m,
                    mu,
                    "phase normalization",
                );
            }
            let p_back = phase_function(x, m, -1.0, &mut work).unwrap();
            close(
                q_back(x, m, &mut work).unwrap(),
                4.0 * core::f64::consts::PI * q * p_back,
                q_back(x, m, &mut work).unwrap().abs(),
                x,
                m,
                -1.0,
                "backscatter",
            );
        }
    }
}

#[test]
fn efficiency_and_phase_integral_identities() {
    let indices = [
        Complex::new(1.33, 0.0),
        Complex::new(1.5, 0.01),
        Complex::new(1.33, 0.5),
        Complex::new(2.0, 1.0),
    ];
    for x in [0.1, 1.0, 5.0, 10.0] {
        for m in indices {
            let mut work = vec![Complex::default(); work_len(x).unwrap()];
            let ext = q_ext(x, m, &mut work).unwrap();
            let sca = q_sca(x, m, &mut work).unwrap();
            close(
                q_abs(x, m, &mut work).unwrap(),
                ext - sca,
                ext.abs(),
                x,
                m,
                0.0,
                "absorption",
            );
            let albedo = sca / ext;
            close(
                albedo * ext,
                sca,
                sca.abs(),
                x,
                m,
                0.0,
                "single scattering albedo",
            );
            let mean = mean_q_ext(&[x], &[1.0], m, &mut work).unwrap();
            close(
                mean,
                ext,
                ext.abs(),
                x,
                m,
                0.0,
                "single-node mean extinction",
            );

            let intervals = 4000;
            let step = 2.0 / f64::from(intervals);
            let mut weighted = 0.0;
            for j in 0..=intervals {
                let mu = -1.0 + f64::from(j) * step;
                let p = phase_function(x, m, mu, &mut work).unwrap();
                let weight = if j == 0 || j == intervals {
                    1.0
                } else if j % 2 == 0 {
                    2.0
                } else {
                    4.0
                };
                weighted += weight * mu * p;
            }
            let integral = 2.0 * core::f64::consts::PI * step * weighted / 3.0;
            let g = asymmetry(x, m, &mut work).unwrap();
            assert!(
                (integral - g).abs() <= 1e-6,
                "g quadrature: x={x} m={m:?}, integral={integral:.12e}, g={g:.12e}"
            );
        }
    }
}
