//! Internal fields: fixture routes O/X and surface continuity route P.
//! Continuity: c psi(mx) = m(psi(x)-b xi(x));
//! d psi(mx) = psi(x)-a xi(x), with the analogous derivative equations.
use ricemath_mie::coefficients::{coefficients, internal_coefficients, terms};
use ricemath_mie::{Complex, Error, Float};

#[test]
fn matched_medium() {
    matched::<f32>();
    matched::<f64>();
}

fn matched<T: Float>() {
    let mut c = [Complex::real(T::ZERO); 150];
    let mut d = c;
    for x in [0.001, 0.1, 1.0, 10.0, 100.0] {
        let n =
            internal_coefficients(T::from_f64(x), Complex::real(T::ONE), &mut c, &mut d).unwrap();
        for y in c[..n].iter().chain(&d[..n]) {
            assert!((*y - Complex::real(T::ONE)).abs().to_f64() <= 64.0 * T::EPSILON.to_f64());
        }
    }
}

fn replay<T: Float>(input: &str) {
    let zero = Complex::real(T::ZERO);
    for line in input.lines().filter(|s| !s.starts_with('#')) {
        let r: Vec<_> = line.split('\t').collect();
        let val = |i: usize| T::from_f64(r[i].parse().unwrap());
        let (x, m) = (val(1), Complex::new(val(2), val(3)));
        let (mut c, mut d) = (vec![zero; 150], vec![zero; 150]);
        if r[5] == "c" {
            c.clear();
        }
        if r[5] == "d" {
            d.clear();
        }
        let result = internal_coefficients(x, m, &mut c, &mut d);
        if r[5] == "NoValue" {
            assert!(
                matches!(result, Err(Error::NoValue { .. })),
                "{line}: {result:?}"
            );
        } else if r[5] != "-" {
            assert!(matches!(result, Err(Error::InvalidInput { name, .. }) if name == r[5]));
        } else {
            assert_eq!(result, terms(x));
            let n = r[4].parse::<usize>().unwrap() - 1;
            let number = |i: usize| r[i].parse::<f64>().unwrap();
            for (y, i) in [(c[n], 6), (d[n], 8)] {
                let oracle = Complex::new(number(i), number(i + 1));
                let cross = Complex::new(number(i + 4), number(i + 5));
                let y = Complex::new(y.re.to_f64(), y.im.to_f64());
                assert!(
                    (y - oracle).abs() <= number(14) * T::EPSILON.to_f64() * number(15),
                    "{line}: {y:?}"
                );
                assert!((cross - oracle).abs() <= 1e-6 * number(15), "{line}");
            }
        }
    }
}

#[test]
fn replay_f64() {
    replay::<f64>(include_str!("data/internal_coefficients.tsv"));
}
#[test]
fn replay_f32() {
    replay::<f32>(include_str!("data/internal_coefficients_f32.tsv"));
}

#[test]
fn rayleigh_and_surface_continuity() {
    for m in [
        Complex::real(1.33),
        Complex::new(1.5, 0.01),
        Complex::new(0.2, 3.0),
    ] {
        let mut c = [Complex::real(0.0_f64); 40];
        let (mut d, mut a, mut b) = (c, c, c);
        internal_coefficients(0.001, m, &mut c, &mut d).unwrap();
        assert!((d[0] - Complex::real(3.0) / (m * m + Complex::real(2.0))).abs() < 1e-4);
        for x in [1.0, 3.0, 10.0] {
            let nm = internal_coefficients(x, m, &mut c, &mut d).unwrap();
            coefficients(x, m, &mut a, &mut b).unwrap();
            // Upward recurrence suffices for the first orders at x >= 1.
            let z = m.scale(x);
            let mut pm0 = Complex::new(z.re.sin() * z.im.cosh(), z.re.cos() * z.im.sinh());
            let mut pm =
                pm0 / z - Complex::new(z.re.cos() * z.im.cosh(), -z.re.sin() * z.im.sinh());
            let (mut p0, mut p, mut h0, mut h) = (
                x.sin(),
                x.sin() / x - x.cos(),
                x.cos(),
                x.cos() / x + x.sin(),
            );
            for n in 1..=3 {
                let nt = f64::from(n);
                let i = usize::try_from(n - 1).unwrap();
                let xi = Complex::new(p, -h);
                let dx = Complex::new(p0, -h0) - xi.scale(nt / x);
                let dp = p0 - nt / x * p;
                let dpm = pm0 - (pm / z).scale(nt);
                for (left, right) in [
                    (c[i] * pm, (Complex::real(p) - b[i] * xi) * m),
                    (d[i] * pm, Complex::real(p) - a[i] * xi),
                    (c[i] * dpm, Complex::real(dp) - b[i] * dx),
                    (d[i] * dpm, (Complex::real(dp) - a[i] * dx) * m),
                ] {
                    assert!(
                        (left - right).abs()
                            <= 1e3 * f64::EPSILON * left.abs().max(right.abs()).max(1.0)
                    );
                }
                (pm0, pm) = (pm, (pm / z).scale(2.0 * nt + 1.0) - pm0);
                (p0, p) = (p, (2.0 * nt + 1.0) / x * p - p0);
                (h0, h) = (h, (2.0 * nt + 1.0) / x * h - h0);
            }
            assert!(
                c[nm..]
                    .iter()
                    .chain(&d[nm..])
                    .all(|y| *y == Complex::real(0.0))
            );
        }
    }
}
