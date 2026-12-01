//! Closed form phase functions and inverse-CDF sampling checks.
use ricemath_mie::Error;
use ricemath_mie::phase::{
    henyey_greenstein_phase, henyey_greenstein_sample, rayleigh_phase, rayleigh_phase_sample,
};

fn rows(data: &str, eps: f64, mut eval: impl FnMut(usize, f64, f64) -> Result<f64, Error>) {
    for line in data
        .lines()
        .filter(|line| !line.starts_with('#') && !line.is_empty())
    {
        let c: Vec<_> = line.split('\t').collect();
        if c[0] == "error" {
            continue;
        }
        let kind: usize = c[0].parse().unwrap();
        let a: f64 = c[1].parse().unwrap();
        let b: f64 = c[2].parse().unwrap();
        let expected: f64 = c[3].parse().unwrap();
        let k: f64 = c[4].parse().unwrap();
        let actual = eval(kind, a, b).unwrap();
        assert!(
            (actual - expected).abs() <= k * eps * expected.abs().max(1.0),
            "{line}: {actual}"
        );
    }
}

#[test]
fn generated_rows_f64() {
    rows(
        include_str!("data/phase_sampling.tsv"),
        f64::EPSILON,
        |kind, a, b| match kind {
            0 => henyey_greenstein_phase(a, b),
            1 => henyey_greenstein_sample(a, b),
            2 => rayleigh_phase(b),
            _ => rayleigh_phase_sample(b),
        },
    );
}

#[test]
fn generated_rows_f32() {
    rows(
        include_str!("data/phase_sampling_f32.tsv"),
        f32::EPSILON as f64,
        |kind, a, b| {
            let a = a as f32;
            let b = b as f32;
            match kind {
                0 => henyey_greenstein_phase(a, b).map(f64::from),
                1 => henyey_greenstein_sample(a, b).map(f64::from),
                2 => rayleigh_phase(b).map(f64::from),
                _ => rayleigh_phase_sample(b).map(f64::from),
            }
        },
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
    let h = 2.0 / n as f64;
    let mut integral = 0.0;
    for j in 0..=n {
        let mu = -1.0 + j as f64 * h;
        let w = if j == 0 || j == n { 0.5 } else { 1.0 };
        integral += w * rayleigh_phase(mu).unwrap();
    }
    assert!((integral * h * 2.0 * core::f64::consts::PI - 1.0).abs() < 1e-8);
    let mut prev = -1.0;
    for i in 0..=1000 {
        let v = henyey_greenstein_sample(0.8, i as f64 / 1000.0).unwrap();
        assert!(v >= prev);
        prev = v;
    }
}
