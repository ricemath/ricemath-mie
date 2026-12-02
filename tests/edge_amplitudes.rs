//! Independent edge-amplitude replay and angular identities.

use ricemath_mie::amplitude::{
    amplitude_s1, amplitude_s2, back_amplitude, forward_amplitude, q_ext_optical_theorem,
};
use ricemath_mie::coefficients::work_len;
use ricemath_mie::{Complex, Error, Float};

fn replay<T: Float>(data: &str) {
    for (line_no, line) in data.lines().enumerate() {
        if line.starts_with('#') || line.trim().is_empty() {
            continue;
        }
        let r: Vec<_> = line.split('\t').collect();
        let name = r[0];
        let parse = |i: usize| {
            if r[i] == "nan" {
                T::NAN
            } else if r[i] == "inf" {
                T::from_f64(f64::INFINITY)
            } else {
                T::from_f64(r[i].parse::<f64>().unwrap())
            }
        };
        let x = parse(1);
        let m = Complex::new(parse(2), parse(3));
        let mut work = vec![
            Complex::default();
            if r[4] == "work" {
                0
            } else {
                work_len(x).unwrap_or(0)
            }
        ];
        let got = match name {
            "forward_amplitude" => {
                forward_amplitude(x, m, &mut work).map(|v| (v.re.to_f64(), v.im.to_f64()))
            }
            "back_amplitude" => {
                back_amplitude(x, m, &mut work).map(|v| (v.re.to_f64(), v.im.to_f64()))
            }
            _ => q_ext_optical_theorem(x, m, &mut work).map(|v| (v.to_f64(), 0.0)),
        };
        if r[4] == "-" {
            let (re, im) = got.unwrap();
            let ore: f64 = r[5].parse().unwrap();
            let oim: f64 = if r[6] == "-" {
                0.0
            } else {
                r[6].parse().unwrap()
            };
            let scale: f64 = r[7].parse().unwrap();
            let k: f64 = r[8].parse().unwrap();
            let eps = if size_of::<T>() == 4 {
                f64::from(f32::EPSILON)
            } else {
                f64::EPSILON
            };
            assert!(
                (re - ore).hypot(im - oim) <= k * eps * scale,
                "{} line {}: {re}+{im}i vs {ore}+{oim}i",
                name,
                line_no + 1
            );
        } else {
            assert!(
                matches!(got, Err(Error::InvalidInput { name, .. }) if name == r[4]),
                "line {}: {got:?}",
                line_no + 1
            );
        }
    }
}

#[test]
fn replay_f64() {
    replay::<f64>(include_str!("data/edge_amplitudes.tsv"));
}
#[test]
fn replay_f32() {
    replay::<f32>(include_str!("data/edge_amplitudes_f32.tsv"));
}

#[test]
fn route_p_edge_identities() {
    for x in [0.5, 5.0, 50.0] {
        for m in [Complex::new(1.33, 0.0), Complex::new(0.2, 3.0)] {
            let mut w = vec![Complex::default(); work_len(x).unwrap()];
            let f = forward_amplitude(x, m, &mut w).unwrap();
            let s = amplitude_s1(x, m, 1.0, &mut w).unwrap();
            let s2 = amplitude_s2(x, m, 1.0, &mut w).unwrap();
            let eps = 64.0 * f64::EPSILON * f.abs();
            assert!((f - s).abs() <= eps && (f - s2).abs() <= eps);
            let b = back_amplitude(x, m, &mut w).unwrap();
            let sb = amplitude_s1(x, m, -1.0, &mut w).unwrap();
            assert!(
                (b - sb).abs() <= 256.0 * f64::EPSILON * b.abs().max(1e-300),
                "x={x} m={m:?} b={b:?} sb={sb:?} diff={} scale={}",
                (b - sb).abs(),
                b.abs()
            );
            let qe = q_ext_optical_theorem(x, m, &mut w).unwrap();
            let q = ricemath_mie::q_ext(x, m, &mut w).unwrap();
            assert!((qe - q).abs() <= 64.0 * f64::EPSILON * q.abs());
            let qb = ricemath_mie::q_back(x, m, &mut w).unwrap();
            assert!(
                (4.0 * b.norm_sqr() / (x * x) - qb).abs()
                    <= 64.0 * f64::EPSILON * qb.abs().max(1e-300)
            );
        }
    }
}
