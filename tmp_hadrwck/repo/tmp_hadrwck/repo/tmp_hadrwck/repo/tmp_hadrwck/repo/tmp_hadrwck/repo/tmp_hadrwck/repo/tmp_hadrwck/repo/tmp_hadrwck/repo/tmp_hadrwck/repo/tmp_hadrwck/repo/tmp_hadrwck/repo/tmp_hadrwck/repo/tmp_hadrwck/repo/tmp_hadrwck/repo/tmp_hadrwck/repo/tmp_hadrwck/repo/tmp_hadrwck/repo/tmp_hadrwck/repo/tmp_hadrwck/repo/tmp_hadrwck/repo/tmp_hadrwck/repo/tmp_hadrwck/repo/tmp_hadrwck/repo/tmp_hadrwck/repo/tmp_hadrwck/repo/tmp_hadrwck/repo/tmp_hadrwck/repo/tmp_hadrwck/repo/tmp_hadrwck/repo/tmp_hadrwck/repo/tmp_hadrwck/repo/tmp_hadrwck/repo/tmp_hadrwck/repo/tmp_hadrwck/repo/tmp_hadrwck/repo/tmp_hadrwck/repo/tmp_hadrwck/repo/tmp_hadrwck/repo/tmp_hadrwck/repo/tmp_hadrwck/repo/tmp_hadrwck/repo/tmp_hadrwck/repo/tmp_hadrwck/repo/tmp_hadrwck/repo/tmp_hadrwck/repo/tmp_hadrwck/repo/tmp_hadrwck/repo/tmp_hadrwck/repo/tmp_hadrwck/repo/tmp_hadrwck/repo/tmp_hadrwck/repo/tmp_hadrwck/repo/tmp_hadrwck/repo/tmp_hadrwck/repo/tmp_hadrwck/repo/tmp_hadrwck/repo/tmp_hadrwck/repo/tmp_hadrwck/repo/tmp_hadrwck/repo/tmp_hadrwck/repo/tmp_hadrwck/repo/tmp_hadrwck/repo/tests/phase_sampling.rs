//! Closed form phase functions and inverse-CDF sampling checks.
use ricemath_mie::Error;
use ricemath_mie::phase::{
    henyey_greenstein_phase, henyey_greenstein_sample, rayleigh_phase, rayleigh_phase_sample,
};

fn rows(data: &str, eps: f64, single: bool) {
    for line in data
        .lines()
        .filter(|line| !line.starts_with('#') && !line.is_empty())
    {
        let c: Vec<_> = line.split('\t').collect();
        let a_text = c[1];
        let b_text = c[2];
        let a: f64 = a_text.parse().unwrap();
        let b: f64 = b_text.parse().unwrap();
        if c[7] != "-" {
            let err = match c[0] {
                "henyey_greenstein_phase" => henyey_greenstein_phase(a, b).unwrap_err(),
                "henyey_greenstein_sample" => henyey_greenstein_sample(a, b).unwrap_err(),
                "rayleigh_phase" => rayleigh_phase(b).unwrap_err(),
                _ => rayleigh_phase_sample(b).unwrap_err(),
            };
            assert!(
                matches!(err, Error::InvalidInput { name, .. } if name == c[7]),
                "{line}: {err:?}"
            );
            continue;
        }
        let actual = if single {
            let a: f32 = a_text.parse().unwrap();
            let b: f32 = b_text.parse().unwrap();
            match c[0] {
                "henyey_greenstein_phase" => henyey_greenstein_phase(a, b).map(f64::from),
                "henyey_greenstein_sample" => henyey_greenstein_sample(a, b).map(f64::from),
                "rayleigh_phase" => rayleigh_phase(b).map(f64::from),
                "rayleigh_phase_sample" => rayleigh_phase_sample(b).map(f64::from),
                _ => panic!("unknown row: {line}"),
            }
        } else {
            match c[0] {
                "henyey_greenstein_phase" => henyey_greenstein_phase(a, b),
                "henyey_greenstein_sample" => henyey_greenstein_sample(a, b),
                "rayleigh_phase" => rayleigh_phase(b),
                "rayleigh_phase_sample" => rayleigh_phase_sample(b),
                _ => panic!("unknown row: {line}"),
            }
        }
        .unwrap();
        let expected: f64 = c[3].parse().unwrap();
        let k: f64 = c[6].parse().unwrap();
        assert!(
            (actual - expected).abs() <= k * eps * expected.abs().max(1.0),
            "{line}: {actual}"
        );
    }
}

#[test]
fn generated_rows_f64() {
    rows(include_str!("data/phase_sampling.tsv"), f64::EPSILON, false);
}

#[test]
fn generated_rows_f32() {
    rows(
        include_str!("data/phase_sampling_f32.tsv"),
        f64::from(f32::EPSILON),
        true,
    );
}

#[test]
fn sampling_endpoints_and_errors() {
    assert_eq!(henyey_greenstein_sample(0.0_f64, 0.0), Ok(-1.0));
    assert_eq!(henyey_greenstein_sample(0.0_f64, 1.0), Ok(1.0));
    assert_eq!(rayleigh_phase_sample(0.0_f64), Ok(-1.0));
    assert_eq!(rayleigh_phase_sample(1.0_f64), Ok(1.0));
    assert!(matches!(
        henyey_greenstein_phase(1.0_f64, 0.0),
        Err(Error::InvalidInput { name: "g", .. })
    ));
    assert!(matches!(
        henyey_greenstein_sample(0.0_f64, 1.1),
        Err(Error::InvalidInput { name: "u", .. })
    ));
    assert!(matches!(
        rayleigh_phase(1.1_f64),
        Err(Error::InvalidInput { name: "mu", .. })
    ));
}

#[test]
fn normalized_forms_and_monotone_samples() {
    let n = 20000;
    let h = 2.0 / f64::from(n);
    let mut integral = 0.0;
    for j in 0..=n {
        let mu = -1.0 + f64::from(j) * h;
        let w = if j == 0 || j == n { 0.5 } else { 1.0 };
        integral += w * rayleigh_phase(mu).unwrap();
    }
    assert!((integral * h * 2.0 * core::f64::consts::PI - 1.0).abs() < 1e-8);
    let mut prev = -1.0;
    for i in 0..=1000 {
        let v = henyey_greenstein_sample(0.8, f64::from(i) / 1000.0).unwrap();
        assert!(v >= prev);
        prev = v;
    }
}
