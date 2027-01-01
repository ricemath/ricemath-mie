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

macro_rules! series_case {
    ($test:ident, $module:ident, $plain:ident, $form:ident, $result:ident) => {
        #[test]
        fn $test() {
            check(
                |p| {
                    let mut work = [Complex::real(0.0); 128];
                    let v =
                        ricemath_mie::$module::$plain(p[0], Complex::new(p[1], p[2]), &mut work)
                            .unwrap();
                    result_vec!($result, v)
                },
                |u| {
                    let mut work = [Complex::real(0.0); 128];
                    let v = ricemath_mie::$module::$form(
                        measured(2.3, u[0]),
                        measured(1.5, u[1]),
                        measured(0.07, u[2]),
                        &mut work,
                    )
                    .unwrap();
                    uncertain_vec!($result, v)
                },
                3,
            );
        }
    };
}
macro_rules! angle_case {
    ($test:ident, $module:ident, $plain:ident, $form:ident, $result:ident) => {
        #[test]
        fn $test() {
            check(
                |p| {
                    let mut work = [Complex::real(0.0); 128];
                    let v = ricemath_mie::$module::$plain(
                        p[0],
                        Complex::new(p[1], p[2]),
                        p[3],
                        &mut work,
                    )
                    .unwrap();
                    result_vec!($result, v)
                },
                |u| {
                    let mut work = [Complex::real(0.0); 128];
                    let v = ricemath_mie::$module::$form(
                        measured(2.3, u[0]),
                        measured(1.5, u[1]),
                        measured(0.07, u[2]),
                        measured(0.3, u[3]),
                        &mut work,
                    )
                    .unwrap();
                    uncertain_vec!($result, v)
                },
                4,
            );
        }
    };
}
macro_rules! result_vec {
    (scalar, $v:ident) => {
        vec![$v]
    };
    (complex, $v:ident) => {
        vec![$v.re, $v.im]
    };
}
macro_rules! uncertain_vec {
    (scalar, $v:ident) => {
        vec![$v]
    };
    (complex, $v:ident) => {
        $v.to_vec()
    };
}
series_case!(
    forward_amplitude_u,
    amplitude,
    forward_amplitude,
    forward_amplitude_u,
    complex
);
series_case!(
    back_amplitude_u,
    amplitude,
    back_amplitude,
    back_amplitude_u,
    complex
);
series_case!(
    q_ext_optical_theorem_u,
    amplitude,
    q_ext_optical_theorem,
    q_ext_optical_theorem_u,
    scalar
);
angle_case!(
    amplitude_s1_u,
    amplitude,
    amplitude_s1,
    amplitude_s1_u,
    complex
);
angle_case!(
    amplitude_s2_u,
    amplitude,
    amplitude_s2,
    amplitude_s2_u,
    complex
);
series_case!(asymmetry_u, asymmetry, asymmetry, asymmetry_u, scalar);
series_case!(q_pr_u, asymmetry, q_pr, q_pr_u, scalar);
series_case!(q_back_u, backscatter, q_back, q_back_u, scalar);
series_case!(
    lidar_ratio_u,
    backscatter,
    lidar_ratio,
    lidar_ratio_u,
    scalar
);
series_case!(q_ext_u, efficiency, q_ext, q_ext_u, scalar);
series_case!(q_sca_u, efficiency, q_sca, q_sca_u, scalar);
series_case!(q_abs_u, efficiency, q_abs, q_abs_u, scalar);
series_case!(
    single_scattering_albedo_u,
    efficiency,
    single_scattering_albedo,
    single_scattering_albedo_u,
    scalar
);
angle_case!(mueller_s11_u, mueller, mueller_s11, mueller_s11_u, scalar);
angle_case!(mueller_s12_u, mueller, mueller_s12, mueller_s12_u, scalar);
angle_case!(mueller_s33_u, mueller, mueller_s33, mueller_s33_u, scalar);
angle_case!(mueller_s34_u, mueller, mueller_s34, mueller_s34_u, scalar);
angle_case!(
    phase_function_u,
    phase,
    phase_function,
    phase_function_u,
    scalar
);
angle_case!(
    linear_polarization_u,
    phase,
    linear_polarization,
    linear_polarization_u,
    scalar
);

#[test]
fn domain_edges_warnings_and_plain_errors() {
    use ricemath_mie::{
        efficiency::q_ext_u,
        phase::phase_function_u,
        uncertain::{UncertainError, WarningKind},
    };
    let exact = Measured::exact;
    let mut work = [Complex::real(0.0); 128];
    let edge = q_ext_u(exact(2.3), exact(1.5), measured(0.0, 1e-5), &mut work).unwrap();
    assert!(edge.std_dev.is_finite() && edge.std_dev > 0.0);
    let warning = edge.warning.unwrap();
    assert_eq!(warning.kind, WarningKind::NearLimit);
    assert_eq!(warning.input, "m_im");
    let edge = phase_function_u(
        exact(2.3),
        exact(1.5),
        exact(0.07),
        measured(1.0, 1e-5),
        &mut work,
    )
    .unwrap();
    assert!(edge.std_dev.is_finite() && edge.std_dev > 0.0);
    assert_eq!(edge.warning.unwrap().input, "mu");
    let err = q_ext_u(exact(-1.0), exact(1.5), exact(0.07), &mut work);
    assert!(matches!(err, Err(UncertainError::Plain(_))));
    let err = q_ext_u(exact(2.3), exact(1.5), exact(0.07), &mut []);
    assert!(matches!(err, Err(UncertainError::Plain(_))));
    let err = phase_function_u(exact(2.3), exact(1.5), exact(0.07), exact(1.01), &mut work);
    assert!(matches!(err, Err(UncertainError::Plain(_))));
}
