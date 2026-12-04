//! Focused checks for the additional Rayleigh efficiencies.
use ricemath_mie::rayleigh::{rayleigh_q_back, rayleigh_q_ext, rayleigh_q_ext_second_order};
use ricemath_mie::{Complex, Error, Float};

fn replay_fixtures<T: core::str::FromStr + Float>(data: &str) {
    let mut rows = 0;
    for line in data
        .lines()
        .filter(|line| !line.starts_with('#') && !line.starts_with("function"))
    {
        let c: Vec<_> = line.split('\t').collect();
        if c.len() != 8 {
            continue;
        }
        if c[4] != "-" {
            assert_eq!(c[4], "InvalidInput:x");
            assert!(matches!(
                rayleigh_q_back(T::ZERO, Complex::real(T::ONE)),
                Err(Error::InvalidInput { name: "x", .. })
            ));
            rows += 1;
            continue;
        }
        let x: T = c[1].parse().ok().unwrap();
        let m = Complex::new(c[2].parse().ok().unwrap(), c[3].parse().ok().unwrap());
        let expected: T = c[5].parse().ok().unwrap();
        let scale: T = c[6].parse().ok().unwrap();
        let k: T = c[7].parse().ok().unwrap();
        let actual = match c[0] {
            "rayleigh_q_back" => rayleigh_q_back(x, m),
            "rayleigh_q_ext_second_order" => rayleigh_q_ext_second_order(x, m),
            _ => continue,
        }
        .unwrap();
        assert!((actual - expected).abs() <= k * T::EPSILON * scale);
        rows += 1;
    }
    assert!(rows > 0, "fixture contains no value rows");
}

#[test]
fn replay_f64_fixtures() {
    replay_fixtures::<f64>(include_str!("data/rayleigh_more.tsv"));
}

#[test]
fn replay_f32_fixtures() {
    replay_fixtures::<f32>(include_str!("data/rayleigh_more_f32.tsv"));
}

#[test]
fn backscatter_small_sphere_limit() {
    let x = 1e-3_f64;
    let m = Complex::new(1.5, 0.01);
    let q = rayleigh_q_back(x, m).unwrap();
    let from_sca = 1.5 * ricemath_mie::rayleigh::rayleigh_q_sca(x, m).unwrap();
    assert!((q - from_sca).abs() < 1e-3 * from_sca);
}

#[test]
fn second_order_improves_absorbing_extinction() {
    let x = 0.05_f64;
    let m = Complex::new(1.5, 0.01);
    let n = ricemath_mie::coefficients::terms(x).unwrap();
    let mut a = vec![Complex::default(); n];
    let mut b = vec![Complex::default(); n];
    ricemath_mie::coefficients::coefficients(x, m, &mut a, &mut b).unwrap();
    let mut ext = 0.0;
    for (i, (a, b)) in a.iter().zip(&b).enumerate() {
        ext += f64::from(u32::try_from(2 * (i + 1) + 1).unwrap()) * (*a + *b).re;
    }
    ext *= 2.0 / (x * x);
    let first = rayleigh_q_ext(x, m).unwrap();
    let second = rayleigh_q_ext_second_order(x, m).unwrap();
    assert!((second - ext).abs() < (first - ext).abs());
}

#[test]
fn checks_inputs_and_nonfinite_values() {
    let good = Complex::new(1.5_f64, 0.01);
    assert!(matches!(
        rayleigh_q_back(0.0, good),
        Err(Error::InvalidInput { name: "x", .. })
    ));
    assert!(matches!(
        rayleigh_q_ext_second_order(1.0, Complex::real(0.0)),
        Err(Error::InvalidInput { name: "m", .. })
    ));
    assert!(matches!(
        rayleigh_q_back(f64::MAX, good),
        Err(Error::NoValue { .. })
    ));
}

#[test]
fn generic_f32_smoke() {
    fn check<T: Float>() {
        let x = T::from_f64(0.01);
        let m = Complex::new(T::from_f64(1.5), T::from_f64(0.01));
        assert!(rayleigh_q_back(x, m).unwrap().is_finite());
        assert!(rayleigh_q_ext_second_order(x, m).unwrap().is_finite());
    }
    check::<f32>();
    check::<f64>();
}
