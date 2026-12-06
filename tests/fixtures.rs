//! Checks of the fixture files themselves: both files hold every function of the plan, the
//! tolerance factors have their floor, and the hard cases of `PLAN.md` have rows.

mod common;

use common::{Table, num, opt};
use ricemath_mie::Float;

const PLAN: [&str; 23] = [
    "amplitude_s1",
    "amplitude_s2",
    "asymmetry",
    "coefficients",
    "cross_section",
    "linear_polarization",
    "mueller_s11",
    "mueller_s12",
    "mueller_s33",
    "mueller_s34",
    "phase_function",
    "q_abs",
    "q_back",
    "q_ext",
    "q_pr",
    "q_sca",
    "rayleigh_q_abs",
    "rayleigh_q_ext",
    "rayleigh_q_sca",
    "relative_index",
    "size_parameter",
    "terms",
    "work_len",
];

fn names<T: Float>() -> Vec<String> {
    let t = Table::read::<T>();
    let c = t.col("function");
    let mut v: Vec<String> = t.rows.iter().map(|r| r[c].clone()).collect();
    v.sort();
    v.dedup();
    v
}

#[test]
fn both_files_hold_the_plan() {
    assert_eq!(names::<f64>(), PLAN, "values.tsv");
    assert_eq!(names::<f32>(), PLAN, "values_f32.tsv");
}

#[test]
fn value_rows_have_a_bound_and_error_rows_have_none() {
    for t in [Table::read::<f64>(), Table::read::<f32>()] {
        let (e, o, s, k) = (t.col("error"), t.col("o_re"), t.col("scale"), t.col("k"));
        for r in &t.rows {
            if r[e] == "-" {
                assert!(num(&r[k]) >= 16.0, "{}: {r:?}", t.name);
                assert!(num(&r[s]) >= num(&r[o]).abs(), "{}: {r:?}", t.name);
            } else {
                assert!(r[o] == "-" && r[k] == "-", "{}: {r:?}", t.name);
                assert!(r[e].starts_with("InvalidInput:"), "{}: {r:?}", t.name);
            }
        }
    }
}

/// The hard cases of `PLAN.md` have value rows in both files: the smallest size parameter,
/// the largest (1e4), an index near 1, a metal, a large imaginary part and the back and
/// forward directions.
#[test]
fn the_hard_cases_have_rows() {
    for t in [Table::read::<f64>(), Table::read::<f32>()] {
        let (f, a1, a2, a3, a4, o) = (
            t.col("function"),
            t.col("a1"),
            t.col("a2"),
            t.col("a3"),
            t.col("a4"),
            t.col("o_re"),
        );
        let has = |function: &str, x: f64, m: (f64, f64), mu: Option<f64>| {
            t.rows.iter().any(|r| {
                r[f] == function
                    && r[o] != "-"
                    && opt(&r[a1]).is_some_and(|v| (v - x).abs() <= 1e-6 * x)
                    && opt(&r[a2]).is_some_and(|v| (v - m.0).abs() <= 1e-6)
                    && opt(&r[a3]).is_some_and(|v| (v - m.1).abs() <= 1e-6)
                    && mu.is_none_or(|w| opt(&r[a4]) == Some(w))
            })
        };
        for function in ["q_ext", "q_sca", "q_back", "asymmetry"] {
            assert!(
                has(function, 1e-6, (1.5, 0.0), None),
                "{}: {function}",
                t.name
            );
            assert!(
                has(function, 1e4, (1.33, 0.0), None),
                "{}: {function}",
                t.name
            );
            assert!(
                has(function, 100.0, (1.01, 0.0), None),
                "{}: {function}",
                t.name
            );
            assert!(
                has(function, 2000.0, (0.2, 3.0), None),
                "{}: {function}",
                t.name
            );
            assert!(
                has(function, 100.0, (10.0, 10.0), None),
                "{}: {function}",
                t.name
            );
        }
        for mu in [1.0, -1.0] {
            assert!(
                has("amplitude_s1", 1e4, (1.33, 0.0), Some(mu)),
                "{}",
                t.name
            );
            assert!(
                has("phase_function", 2000.0, (1.5, 1.0), Some(mu)),
                "{}",
                t.name
            );
        }
        assert!(has("coefficients", 1e-3, (4.0, 0.0), None), "{}", t.name);
    }
}

/// Replay the term-count fixtures and check the helpers used to interpret Mie rows.
#[test]
fn fixture_replay_helpers_preserve_arguments_and_bounds() {
    for report in [
        common::replay::<f64, _>("terms", |a, _, _| {
            ricemath_mie::terms(a[0]).map(|n| common::re(f64::from(u32::try_from(n).unwrap())))
        }),
        common::replay::<f32, _>("terms", |a, _, _| {
            ricemath_mie::terms(a[0]).map(|n| common::re(f32::from(u16::try_from(n).unwrap())))
        }),
    ] {
        assert!(report.rows > report.error_rows);
        assert!(report.x_rows > 0);
    }
    assert_eq!(
        common::m(&[0.5_f64, 1.5, 0.01]),
        ricemath_mie::Complex::new(1.5, 0.01)
    );
    assert_eq!(common::work(f64::NAN), []);
    assert_eq!(
        common::work(0.5_f64).len(),
        ricemath_mie::work_len(0.5).unwrap()
    );
    assert!(common::close(1.0_f64, 1.0, 0.0));
    assert!(!common::close(f64::NAN, 1.0, 4.0));
    assert!(!common::close(1.0_f64 + 8.0 * f64::EPSILON, 1.0, 4.0));
}
