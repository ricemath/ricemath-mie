//! Independent-input uncertainty checks for the remaining Mie series functions.
use ricemath_mie::{
    Complex,
    uncertain::{Measured, Uncertain},
};
fn measured(v: f64, s: f64) -> Measured<f64> {
    Measured::new(v, s).unwrap()
}
fn check(
    plain: impl Fn([f64; 4]) -> Vec<f64>,
    uncertain: impl Fn([f64; 4]) -> Vec<Uncertain<f64>>,
    n: usize,
) {
    let x = [2.3, 1.5, 0.07, 0.3];
    let u = [2e-6, 1e-6, 1e-7, 1e-6];
    let value = plain(x);
    let out = uncertain(u);
    for (a, b) in value.iter().zip(&out) {
        assert_eq!(a.to_bits(), b.value.to_bits());
    }
    // Fixed-seed stratified Monte Carlo: all independent two-point strata once, shuffled.
    let count = 1usize << n;
    let mut strata: Vec<_> = (0..count).collect();
    let mut seed = 0x1234_5678_u64;
    for i in (1..count).rev() {
        seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
        strata.swap(
            i,
            usize::try_from(seed % u64::try_from(i + 1).unwrap()).unwrap(),
        );
    }
    let draws: Vec<_> = strata
        .iter()
        .map(|k| {
            let mut point = x;
            for i in 0..n {
                point[i] += if k & (1 << i) == 0 { -u[i] } else { u[i] };
            }
            plain(point)
        })
        .collect();
    for (j, result) in out.iter().enumerate() {
        let mean =
            draws.iter().map(|v| v[j]).sum::<f64>() / f64::from(u32::try_from(count).unwrap());
        let sd = (draws.iter().map(|v| (v[j] - mean).powi(2)).sum::<f64>()
            / f64::from(u32::try_from(count).unwrap()))
        .sqrt();
        assert!(
            (result.std_dev / sd - 1.0).abs() < 1e-6,
            "output {j}: {} vs {sd}",
            result.std_dev
        );
    }
    for a in uncertain([0.0; 4]) {
        assert_eq!(a.std_dev, 0.0);
    }
}

#[test]
fn forward_amplitude_uncertainty_matches_fixed_seed_monte_carlo() {
    check(
        |p| {
            let mut work = [Complex::real(0.0); 128];
            let v = ricemath_mie::amplitude::forward_amplitude(
                p[0],
                Complex::new(p[1], p[2]),
                &mut work,
            )
            .unwrap();
            vec![v.re, v.im]
        },
        |u| {
            let mut work = [Complex::real(0.0); 128];
            let v = ricemath_mie::amplitude::forward_amplitude_u(
                measured(2.3, u[0]),
                measured(1.5, u[1]),
                measured(0.07, u[2]),
                &mut work,
            )
            .unwrap();
            v.to_vec()
        },
        3,
    );
}

#[test]
fn back_amplitude_uncertainty_matches_fixed_seed_monte_carlo() {
    check(
        |p| {
            let mut work = [Complex::real(0.0); 128];
            let v =
                ricemath_mie::amplitude::back_amplitude(p[0], Complex::new(p[1], p[2]), &mut work)
                    .unwrap();
            vec![v.re, v.im]
        },
        |u| {
            let mut work = [Complex::real(0.0); 128];
            let v = ricemath_mie::amplitude::back_amplitude_u(
                measured(2.3, u[0]),
                measured(1.5, u[1]),
                measured(0.07, u[2]),
                &mut work,
            )
            .unwrap();
            v.to_vec()
        },
        3,
    );
}

#[test]
fn q_ext_optical_theorem_uncertainty_matches_fixed_seed_monte_carlo() {
    check(
        |p| {
            let mut work = [Complex::real(0.0); 128];
            let v = ricemath_mie::amplitude::q_ext_optical_theorem(
                p[0],
                Complex::new(p[1], p[2]),
                &mut work,
            )
            .unwrap();
            vec![v]
        },
        |u| {
            let mut work = [Complex::real(0.0); 128];
            let v = ricemath_mie::amplitude::q_ext_optical_theorem_u(
                measured(2.3, u[0]),
                measured(1.5, u[1]),
                measured(0.07, u[2]),
                &mut work,
            )
            .unwrap();
            vec![v]
        },
        3,
    );
}

#[test]
fn amplitude_s1_uncertainty_matches_fixed_seed_monte_carlo() {
    check(
        |p| {
            let mut work = [Complex::real(0.0); 128];
            let v = ricemath_mie::amplitude::amplitude_s1(
                p[0],
                Complex::new(p[1], p[2]),
                p[3],
                &mut work,
            )
            .unwrap();
            vec![v.re, v.im]
        },
        |u| {
            let mut work = [Complex::real(0.0); 128];
            let v = ricemath_mie::amplitude::amplitude_s1_u(
                measured(2.3, u[0]),
                measured(1.5, u[1]),
                measured(0.07, u[2]),
                measured(0.3, u[3]),
                &mut work,
            )
            .unwrap();
            v.to_vec()
        },
        4,
    );
}

#[test]
fn amplitude_s2_uncertainty_matches_fixed_seed_monte_carlo() {
    check(
        |p| {
            let mut work = [Complex::real(0.0); 128];
            let v = ricemath_mie::amplitude::amplitude_s2(
                p[0],
                Complex::new(p[1], p[2]),
                p[3],
                &mut work,
            )
            .unwrap();
            vec![v.re, v.im]
        },
        |u| {
            let mut work = [Complex::real(0.0); 128];
            let v = ricemath_mie::amplitude::amplitude_s2_u(
                measured(2.3, u[0]),
                measured(1.5, u[1]),
                measured(0.07, u[2]),
                measured(0.3, u[3]),
                &mut work,
            )
            .unwrap();
            v.to_vec()
        },
        4,
    );
}

#[test]
fn asymmetry_uncertainty_matches_fixed_seed_monte_carlo() {
    check(
        |p| {
            let mut work = [Complex::real(0.0); 128];
            let v = ricemath_mie::asymmetry::asymmetry(p[0], Complex::new(p[1], p[2]), &mut work)
                .unwrap();
            vec![v]
        },
        |u| {
            let mut work = [Complex::real(0.0); 128];
            let v = ricemath_mie::asymmetry::asymmetry_u(
                measured(2.3, u[0]),
                measured(1.5, u[1]),
                measured(0.07, u[2]),
                &mut work,
            )
            .unwrap();
            vec![v]
        },
        3,
    );
}

#[test]
fn q_pr_uncertainty_matches_fixed_seed_monte_carlo() {
    check(
        |p| {
            let mut work = [Complex::real(0.0); 128];
            let v =
                ricemath_mie::asymmetry::q_pr(p[0], Complex::new(p[1], p[2]), &mut work).unwrap();
            vec![v]
        },
        |u| {
            let mut work = [Complex::real(0.0); 128];
            let v = ricemath_mie::asymmetry::q_pr_u(
                measured(2.3, u[0]),
                measured(1.5, u[1]),
                measured(0.07, u[2]),
                &mut work,
            )
            .unwrap();
            vec![v]
        },
        3,
    );
}

#[test]
fn q_back_uncertainty_matches_fixed_seed_monte_carlo() {
    check(
        |p| {
            let mut work = [Complex::real(0.0); 128];
            let v = ricemath_mie::backscatter::q_back(p[0], Complex::new(p[1], p[2]), &mut work)
                .unwrap();
            vec![v]
        },
        |u| {
            let mut work = [Complex::real(0.0); 128];
            let v = ricemath_mie::backscatter::q_back_u(
                measured(2.3, u[0]),
                measured(1.5, u[1]),
                measured(0.07, u[2]),
                &mut work,
            )
            .unwrap();
            vec![v]
        },
        3,
    );
}

#[test]
fn lidar_ratio_uncertainty_matches_fixed_seed_monte_carlo() {
    check(
        |p| {
            let mut work = [Complex::real(0.0); 128];
            let v =
                ricemath_mie::backscatter::lidar_ratio(p[0], Complex::new(p[1], p[2]), &mut work)
                    .unwrap();
            vec![v]
        },
        |u| {
            let mut work = [Complex::real(0.0); 128];
            let v = ricemath_mie::backscatter::lidar_ratio_u(
                measured(2.3, u[0]),
                measured(1.5, u[1]),
                measured(0.07, u[2]),
                &mut work,
            )
            .unwrap();
            vec![v]
        },
        3,
    );
}

#[test]
fn q_ext_uncertainty_matches_fixed_seed_monte_carlo() {
    check(
        |p| {
            let mut work = [Complex::real(0.0); 128];
            let v =
                ricemath_mie::efficiency::q_ext(p[0], Complex::new(p[1], p[2]), &mut work).unwrap();
            vec![v]
        },
        |u| {
            let mut work = [Complex::real(0.0); 128];
            let v = ricemath_mie::efficiency::q_ext_u(
                measured(2.3, u[0]),
                measured(1.5, u[1]),
                measured(0.07, u[2]),
                &mut work,
            )
            .unwrap();
            vec![v]
        },
        3,
    );
}

#[test]
fn q_sca_uncertainty_matches_fixed_seed_monte_carlo() {
    check(
        |p| {
            let mut work = [Complex::real(0.0); 128];
            let v =
                ricemath_mie::efficiency::q_sca(p[0], Complex::new(p[1], p[2]), &mut work).unwrap();
            vec![v]
        },
        |u| {
            let mut work = [Complex::real(0.0); 128];
            let v = ricemath_mie::efficiency::q_sca_u(
                measured(2.3, u[0]),
                measured(1.5, u[1]),
                measured(0.07, u[2]),
                &mut work,
            )
            .unwrap();
            vec![v]
        },
        3,
    );
}

#[test]
fn q_abs_uncertainty_matches_fixed_seed_monte_carlo() {
    check(
        |p| {
            let mut work = [Complex::real(0.0); 128];
            let v =
                ricemath_mie::efficiency::q_abs(p[0], Complex::new(p[1], p[2]), &mut work).unwrap();
            vec![v]
        },
        |u| {
            let mut work = [Complex::real(0.0); 128];
            let v = ricemath_mie::efficiency::q_abs_u(
                measured(2.3, u[0]),
                measured(1.5, u[1]),
                measured(0.07, u[2]),
                &mut work,
            )
            .unwrap();
            vec![v]
        },
        3,
    );
}

#[test]
fn single_scattering_albedo_uncertainty_matches_fixed_seed_monte_carlo() {
    check(
        |p| {
            let mut work = [Complex::real(0.0); 128];
            let v = ricemath_mie::efficiency::single_scattering_albedo(
                p[0],
                Complex::new(p[1], p[2]),
                &mut work,
            )
            .unwrap();
            vec![v]
        },
        |u| {
            let mut work = [Complex::real(0.0); 128];
            let v = ricemath_mie::efficiency::single_scattering_albedo_u(
                measured(2.3, u[0]),
                measured(1.5, u[1]),
                measured(0.07, u[2]),
                &mut work,
            )
            .unwrap();
            vec![v]
        },
        3,
    );
}

#[test]
fn mueller_s11_uncertainty_matches_fixed_seed_monte_carlo() {
    check(
        |p| {
            let mut work = [Complex::real(0.0); 128];
            let v =
                ricemath_mie::mueller::mueller_s11(p[0], Complex::new(p[1], p[2]), p[3], &mut work)
                    .unwrap();
            vec![v]
        },
        |u| {
            let mut work = [Complex::real(0.0); 128];
            let v = ricemath_mie::mueller::mueller_s11_u(
                measured(2.3, u[0]),
                measured(1.5, u[1]),
                measured(0.07, u[2]),
                measured(0.3, u[3]),
                &mut work,
            )
            .unwrap();
            vec![v]
        },
        4,
    );
}

#[test]
fn mueller_s12_uncertainty_matches_fixed_seed_monte_carlo() {
    check(
        |p| {
            let mut work = [Complex::real(0.0); 128];
            let v =
                ricemath_mie::mueller::mueller_s12(p[0], Complex::new(p[1], p[2]), p[3], &mut work)
                    .unwrap();
            vec![v]
        },
        |u| {
            let mut work = [Complex::real(0.0); 128];
            let v = ricemath_mie::mueller::mueller_s12_u(
                measured(2.3, u[0]),
                measured(1.5, u[1]),
                measured(0.07, u[2]),
                measured(0.3, u[3]),
                &mut work,
            )
            .unwrap();
            vec![v]
        },
        4,
    );
}

#[test]
fn mueller_s33_uncertainty_matches_fixed_seed_monte_carlo() {
    check(
        |p| {
            let mut work = [Complex::real(0.0); 128];
            let v =
                ricemath_mie::mueller::mueller_s33(p[0], Complex::new(p[1], p[2]), p[3], &mut work)
                    .unwrap();
            vec![v]
        },
        |u| {
            let mut work = [Complex::real(0.0); 128];
            let v = ricemath_mie::mueller::mueller_s33_u(
                measured(2.3, u[0]),
                measured(1.5, u[1]),
                measured(0.07, u[2]),
                measured(0.3, u[3]),
                &mut work,
            )
            .unwrap();
            vec![v]
        },
        4,
    );
}

#[test]
fn mueller_s34_uncertainty_matches_fixed_seed_monte_carlo() {
    check(
        |p| {
            let mut work = [Complex::real(0.0); 128];
            let v =
                ricemath_mie::mueller::mueller_s34(p[0], Complex::new(p[1], p[2]), p[3], &mut work)
                    .unwrap();
            vec![v]
        },
        |u| {
            let mut work = [Complex::real(0.0); 128];
            let v = ricemath_mie::mueller::mueller_s34_u(
                measured(2.3, u[0]),
                measured(1.5, u[1]),
                measured(0.07, u[2]),
                measured(0.3, u[3]),
                &mut work,
            )
            .unwrap();
            vec![v]
        },
        4,
    );
}

#[test]
fn phase_function_uncertainty_matches_fixed_seed_monte_carlo() {
    check(
        |p| {
            let mut work = [Complex::real(0.0); 128];
            let v = ricemath_mie::phase::phase_function(
                p[0],
                Complex::new(p[1], p[2]),
                p[3],
                &mut work,
            )
            .unwrap();
            vec![v]
        },
        |u| {
            let mut work = [Complex::real(0.0); 128];
            let v = ricemath_mie::phase::phase_function_u(
                measured(2.3, u[0]),
                measured(1.5, u[1]),
                measured(0.07, u[2]),
                measured(0.3, u[3]),
                &mut work,
            )
            .unwrap();
            vec![v]
        },
        4,
    );
}

#[test]
fn linear_polarization_uncertainty_matches_fixed_seed_monte_carlo() {
    check(
        |p| {
            let mut work = [Complex::real(0.0); 128];
            let v = ricemath_mie::phase::linear_polarization(
                p[0],
                Complex::new(p[1], p[2]),
                p[3],
                &mut work,
            )
            .unwrap();
            vec![v]
        },
        |u| {
            let mut work = [Complex::real(0.0); 128];
            let v = ricemath_mie::phase::linear_polarization_u(
                measured(2.3, u[0]),
                measured(1.5, u[1]),
                measured(0.07, u[2]),
                measured(0.3, u[3]),
                &mut work,
            )
            .unwrap();
            vec![v]
        },
        4,
    );
}
