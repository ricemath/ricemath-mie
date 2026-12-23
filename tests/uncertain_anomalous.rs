//! Gradient of the anomalous diffraction `_propagate` forms against central differences, both
//! sides of the series switch, and the plain-value bit rule.
use ricemath_mie::Complex;
use ricemath_mie::efficiency::*;

fn check(
    f: fn(f64, Complex<f64>) -> Result<f64, ricemath_mie::Error>,
    p: fn(
        [f64; 3],
        [f64; 3],
        Option<&[[f64; 3]; 3]>,
    ) -> Result<
        ricemath_mie::uncertain::Propagated<f64, 3>,
        ricemath_mie::uncertain::UncertainError,
    >,
) {
    for v in [
        [10.0, 1.05, 0.01],
        [0.3, 1.02, 0.05],
        [200.0, 1.3, 0.2],
        [0.01, 1.0, 0.0],
        [5.0, 1.1, 0.4],
    ] {
        let g = p(v, [0.0; 3], None).unwrap();
        assert_eq!(
            g.output.value.to_bits(),
            f(v[0], Complex::new(v[1], v[2])).unwrap().to_bits()
        );
        for i in 0..3 {
            let h = 1e-6 * v[i].max(1e-2);
            let (mut a, mut b) = (v, v);
            a[i] += h;
            b[i] -= h;
            if b[i] < 0.0 {
                continue;
            }
            let d = (f(a[0], Complex::new(a[1], a[2])).unwrap()
                - f(b[0], Complex::new(b[1], b[2])).unwrap())
                / (2.0 * h);
            assert!(
                (d - g.gradient[i]).abs() <= 1e-5 * d.abs().max(1.0),
                "{v:?} {i}: {d} vs {}",
                g.gradient[i]
            );
        }
    }
}

#[test]
fn ext_gradient_matches_differences() {
    check(
        anomalous_diffraction_q_ext,
        anomalous_diffraction_q_ext_propagate,
    );
}

#[test]
fn abs_gradient_matches_differences() {
    check(
        anomalous_diffraction_q_abs,
        anomalous_diffraction_q_abs_propagate,
    );
}
