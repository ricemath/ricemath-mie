//! Independent propagation checks for area-weighted efficiency means.
use ricemath_mie::{
    Complex, Error,
    efficiency::*,
    uncertain::{Measured, Uncertain, UncertainError, WarningKind},
};

type Plain = fn(&[f64], &[f64], Complex<f64>, &mut [Complex<f64>]) -> Result<f64, Error>;
type Form = fn(
    &[Measured<f64>],
    &[Measured<f64>],
    Measured<f64>,
    Measured<f64>,
    &mut [f64],
    &mut [Complex<f64>],
) -> Result<Uncertain<f64>, UncertainError>;
const FORMS: [(Plain, Form); 3] = [
    (mean_q_ext, mean_q_ext_u),
    (mean_q_sca, mean_q_sca_u),
    (mean_q_abs, mean_q_abs_u),
];
fn measured(x: f64, u: f64) -> Measured<f64> {
    Measured::new(x, u).unwrap()
}
fn close(a: f64, b: f64) {
    assert!((a - b).abs() <= 1e-6 * b.abs().max(1e-14), "{a} != {b}");
}

#[test]
fn values_are_bit_identical_and_exact_inputs_have_zero_deviation() {
    for (plain, form) in FORMS {
        let mut work = [Complex::real(0.0); 128];
        let xs = [1.0, 2.0];
        let ws = [0.3, 0.7];
        let value = plain(&xs, &ws, Complex::new(1.5, 0.1), &mut work).unwrap();
        let result = form(
            &xs.map(Measured::exact),
            &ws.map(Measured::exact),
            Measured::exact(1.5),
            Measured::exact(0.1),
            &mut [0.0; 4],
            &mut work,
        )
        .unwrap();
        assert_eq!(result.value.to_bits(), value.to_bits());
        assert_eq!(result.std_dev, 0.0);
        assert_eq!(result.warning, None);
    }
}

#[test]
fn weight_derivatives_match_the_analytic_normalized_mean() {
    for (plain, form) in FORMS {
        let mut work = [Complex::real(0.0); 128];
        let xs = [1.0, 2.0];
        let ws = [0.3, 0.7];
        let mean = plain(&xs, &ws, Complex::new(1.5, 0.1), &mut work).unwrap();
        let mut sd = 0.0_f64;
        for i in 0..2 {
            let qi = plain(&xs[i..=i], &[1.0], Complex::new(1.5, 0.1), &mut work).unwrap();
            sd = sd.hypot(
                xs[i] * xs[i] * (qi - mean) / (ws[0] * xs[0] * xs[0] + ws[1] * xs[1] * xs[1])
                    * 0.001,
            );
        }
        let result = form(
            &xs.map(Measured::exact),
            &ws.map(|w| measured(w, 0.001)),
            Measured::exact(1.5),
            Measured::exact(0.1),
            &mut [0.0; 4],
            &mut work,
        )
        .unwrap();
        close(result.std_dev, sd);
    }
}

#[test]
fn singleton_node_and_shared_index_match_the_scalar_forms() {
    for ((_, form), scalar) in FORMS.into_iter().zip([q_ext_u, q_sca_u, q_abs_u]) {
        let mut work = [Complex::real(0.0); 128];
        for u in [[0.001, 0.0, 0.0], [0.0, 0.001, 0.0], [0.0, 0.0, 0.001]] {
            let x = measured(2.0, u[0]);
            let re = measured(1.5, u[1]);
            let im = measured(0.1, u[2]);
            let expected = scalar(x, re, im, &mut work).unwrap();
            let result = form(
                &[x],
                &[measured(0.5, 0.01)],
                re,
                im,
                &mut [0.0; 2],
                &mut work,
            )
            .unwrap();
            assert_eq!(result.value.to_bits(), expected.value.to_bits());
            close(result.std_dev, expected.std_dev);
        }
    }
}

// A deterministic uniform variate has deviation 1 after scaling by sqrt(3).
fn draw(state: &mut u64) -> f64 {
    *state ^= *state << 13;
    *state ^= *state >> 7;
    *state ^= *state << 17;
    let unit = f64::from(u32::try_from(*state >> 32).unwrap()) / 4_294_967_296.0;
    (2.0 * unit - 1.0) * 3.0_f64.sqrt()
}

#[test]
fn all_three_forms_agree_with_4000_independent_samples() {
    for (plain, form) in FORMS {
        let mut work = [Complex::real(0.0); 128];
        let xs = [measured(1.0, 0.0002), measured(2.0, 0.0003)];
        let ws = [measured(0.3, 0.0002), measured(0.7, 0.0003)];
        let re = measured(1.5, 0.0002);
        let im = measured(0.1, 0.0001);
        let result = form(&xs, &ws, re, im, &mut [0.0; 4], &mut work).unwrap();
        let mut state = 0x0123_4567_89ab_cdef;
        let (mut mean, mut m2) = (0.0, 0.0);
        for count in 1..=4000 {
            let mut sample = |x: Measured<f64>| x.value() + x.std_dev() * draw(&mut state);
            let x = xs.map(&mut sample);
            let w = ws.map(&mut sample);
            let m = Complex::new(sample(re), sample(im));
            let value = plain(&x, &w, m, &mut work).unwrap();
            let delta = value - mean;
            mean += delta / f64::from(count);
            m2 += delta * (value - mean);
        }
        let observed = (m2 / 3999.0).sqrt();
        assert!(
            (result.std_dev / observed - 1.0).abs() < 0.05,
            "{} versus {observed}",
            result.std_dev
        );
    }
}

#[test]
fn invalid_buffers_domains_and_zero_weights_preserve_errors() {
    for (_, form) in FORMS {
        let exact = Measured::exact;
        let mut work = [Complex::real(0.0); 128];
        for (xs, ws) in [
            (vec![], vec![]),
            (vec![exact(1.0)], vec![]),
            (vec![exact(0.0)], vec![exact(1.0)]),
            (vec![exact(1.0)], vec![exact(-1.0)]),
            (vec![exact(1.0)], vec![exact(0.0)]),
        ] {
            assert!(matches!(
                form(&xs, &ws, exact(1.5), exact(0.1), &mut [0.0; 4], &mut work),
                Err(UncertainError::Plain(_))
            ));
        }
        assert!(matches!(
            form(
                &[exact(1.0)],
                &[exact(1.0)],
                exact(1.5),
                exact(0.1),
                &mut [],
                &mut work
            ),
            Err(UncertainError::Plain(Error::InvalidInput {
                name: "inputs",
                ..
            }))
        ));
        assert!(
            form(
                &[exact(1.0)],
                &[exact(1.0)],
                exact(1.5),
                exact(0.1),
                &mut [0.0; 2],
                &mut []
            )
            .is_err()
        );
        let result = form(
            &[measured(1.0, 0.1), exact(2.0)],
            &[measured(0.0, 0.01), exact(1.0)],
            exact(1.5),
            exact(0.1),
            &mut [0.0; 4],
            &mut work,
        )
        .unwrap();
        assert!(result.std_dev > 0.0);
        assert_eq!(result.warning.unwrap().kind, WarningKind::NearLimit);
    }
}

#[test]
fn weight_scaling_and_boundary_warnings_are_consistent() {
    for (_, form) in FORMS {
        let exact = Measured::exact;
        let mut work = [Complex::real(0.0); 128];
        let xs = [measured(1.0, 0.001), measured(2.0, 0.001)];
        let run = |scale: f64, work: &mut [Complex<f64>]| {
            form(
                &xs,
                &[
                    measured(0.3 * scale, 0.001 * scale),
                    measured(0.7 * scale, 0.001 * scale),
                ],
                exact(1.5),
                exact(0.1),
                &mut [0.0; 4],
                work,
            )
            .unwrap()
        };
        let base = run(1.0, &mut work);
        for scale in [1e-200, 1e200] {
            close(run(scale, &mut work).std_dev, base.std_dev);
        }
        let constant = form(
            &[exact(1.0)],
            &[measured(1e-300, 1e300)],
            exact(1.5),
            exact(0.1),
            &mut [0.0; 2],
            &mut work,
        )
        .unwrap();
        assert_eq!(constant.std_dev.to_bits(), 0.0_f64.to_bits());
        assert_eq!(constant.warning.unwrap().input, "weights");
        let edge = form(
            &[
                measured(ricemath_mie::MIN_SIZE_PARAMETER, 0.001),
                exact(2.0),
            ],
            &[exact(0.0), exact(1.0)],
            exact(1.5),
            exact(0.1),
            &mut [0.0; 4],
            &mut work,
        )
        .unwrap();
        assert_eq!(edge.warning.unwrap().input, "xs");
    }
}
