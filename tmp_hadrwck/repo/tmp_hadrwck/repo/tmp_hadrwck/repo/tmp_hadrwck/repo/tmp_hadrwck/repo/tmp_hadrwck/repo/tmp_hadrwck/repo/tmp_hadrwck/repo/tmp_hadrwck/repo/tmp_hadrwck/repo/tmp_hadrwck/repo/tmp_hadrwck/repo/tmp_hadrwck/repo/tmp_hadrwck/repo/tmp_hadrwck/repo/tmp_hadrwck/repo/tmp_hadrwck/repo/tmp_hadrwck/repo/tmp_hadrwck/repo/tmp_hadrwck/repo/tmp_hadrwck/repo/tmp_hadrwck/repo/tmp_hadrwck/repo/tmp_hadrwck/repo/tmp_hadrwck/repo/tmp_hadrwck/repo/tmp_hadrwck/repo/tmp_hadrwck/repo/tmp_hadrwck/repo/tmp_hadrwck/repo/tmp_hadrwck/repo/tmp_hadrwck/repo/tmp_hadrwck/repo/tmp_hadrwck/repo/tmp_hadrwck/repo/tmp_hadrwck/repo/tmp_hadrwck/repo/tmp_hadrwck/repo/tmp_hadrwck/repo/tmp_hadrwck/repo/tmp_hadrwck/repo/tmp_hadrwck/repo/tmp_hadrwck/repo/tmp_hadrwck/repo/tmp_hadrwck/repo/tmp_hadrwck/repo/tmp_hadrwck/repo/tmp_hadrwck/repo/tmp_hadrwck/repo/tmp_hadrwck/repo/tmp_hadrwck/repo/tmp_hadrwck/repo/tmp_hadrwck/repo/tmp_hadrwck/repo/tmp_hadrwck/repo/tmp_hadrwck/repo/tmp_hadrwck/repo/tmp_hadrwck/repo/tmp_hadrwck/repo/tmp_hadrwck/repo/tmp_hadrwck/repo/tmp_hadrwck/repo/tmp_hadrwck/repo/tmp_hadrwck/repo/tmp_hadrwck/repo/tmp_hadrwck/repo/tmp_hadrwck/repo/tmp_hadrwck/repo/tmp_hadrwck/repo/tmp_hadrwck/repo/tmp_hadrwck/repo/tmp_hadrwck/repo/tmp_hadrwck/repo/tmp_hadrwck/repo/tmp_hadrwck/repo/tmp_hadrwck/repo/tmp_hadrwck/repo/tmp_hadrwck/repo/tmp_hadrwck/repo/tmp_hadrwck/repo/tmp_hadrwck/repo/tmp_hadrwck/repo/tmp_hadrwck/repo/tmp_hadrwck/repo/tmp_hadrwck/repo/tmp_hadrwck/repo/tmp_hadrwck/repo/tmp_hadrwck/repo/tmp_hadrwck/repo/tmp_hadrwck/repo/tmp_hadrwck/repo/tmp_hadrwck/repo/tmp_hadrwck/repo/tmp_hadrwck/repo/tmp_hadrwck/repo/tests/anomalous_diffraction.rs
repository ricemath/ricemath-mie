//! Anomalous diffraction efficiencies: generated rows (routes O and X) and properties (route P).
use ricemath_mie::efficiency::{
    anomalous_diffraction_q_abs as qa, anomalous_diffraction_q_ext as qe,
};
use ricemath_mie::{Complex, Error, Float};

fn verify<T: Float>(data: &str) {
    for line in data.lines().filter(|s| !s.starts_with('#')) {
        let c: Vec<_> = line.split('\t').collect();
        let p = |s: &str| T::from_f64(s.parse().unwrap());
        let (x, m) = (p(c[1]), Complex::new(p(c[2]), p(c[3])));
        let y = if c[0].ends_with("q_ext") {
            qe(x, m)
        } else {
            qa(x, m)
        };
        if c[8] == "-" {
            let o: f64 = c[4].parse().unwrap();
            let (scale, k): (f64, f64) = (c[6].parse().unwrap(), c[7].parse().unwrap());
            let y = y.unwrap().to_f64();
            assert!((y - o).abs() <= k * T::EPSILON.to_f64() * scale, "{line}");
            if c[5] != "-" {
                let mie: f64 = c[5].parse().unwrap();
                assert!((y - mie).abs() <= 0.15 * mie.abs(), "route X: {line}");
            }
        } else {
            assert!(
                matches!(y.unwrap_err(), Error::InvalidInput { name, .. } if name == c[8]),
                "{line}"
            );
        }
    }
}

#[test]
fn generated_rows() {
    verify::<f64>(include_str!("data/anomalous_diffraction.tsv"));
    verify::<f32>(include_str!("data/anomalous_diffraction_f32.tsv"));
}

#[test]
fn real_index_matches_the_non_absorbing_form() {
    // Given a real m, when q_abs runs, then it is 0 and q_ext is the van de Hulst form.
    for m in [1.001_f64, 1.05, 1.33, 1.5, 0.8] {
        for x in [1.0, 10.0, 77.7, 1e3, 1e4] {
            let r = 2.0 * x * (m - 1.0);
            if r.abs() < 1.0 {
                continue;
            }
            assert_eq!(qa(x, Complex::real(m)).unwrap(), 0.0);
            let want = 2.0 - 4.0 * r.sin() / r + 4.0 * (1.0 - r.cos()) / (r * r);
            let y = qe(x, Complex::real(m)).unwrap();
            assert!((y - want).abs() <= 1e-12 * want.abs(), "{m} {x}");
        }
    }
}

#[test]
fn limits_and_bounds() {
    // Small w: q_abs / (8 x m_im / 3) tends to 1.
    let (x, im) = (1e-3_f64, 0.01);
    let r = qa(x, Complex::new(1.5, im)).unwrap() / (8.0 * x * im / 3.0);
    assert!((r - 1.0).abs() < 1e-4);
    // Large x with absorption: q_ext tends to 2; 0 <= q_abs <= 1.
    assert!((qe(1e4_f64, Complex::new(1.2, 0.1)).unwrap() - 2.0).abs() < 1e-3);
    for x in [0.01_f64, 1.0, 30.0, 1e4] {
        let q = qa(x, Complex::new(1.1, 0.05)).unwrap();
        assert!((0.0..=1.0).contains(&q));
    }
}
