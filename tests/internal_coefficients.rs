//! Internal fields: fixture routes O/X and surface continuity route P.
//! Continuity: c psi(mx) = m(psi(x)-b xi(x));
//! d psi(mx) = psi(x)-a xi(x), with the analogous derivative equations.
use ricemath_mie::coefficients::{coefficients, internal_coefficients, terms};
use ricemath_mie::{Complex, Error, Float};

#[test]
fn matched_medium() {
    let mut c = [Complex::real(0.0_f64); 150];
    let mut d = c;
    for x in [0.001, 0.1, 1.0, 10.0, 100.0] {
        let n = internal_coefficients(x, Complex::real(1.0), &mut c, &mut d).unwrap();
        for y in c[..n].iter().chain(&d[..n]) {
            assert!((*y - Complex::real(1.0)).abs() <= 64.0 * f64::EPSILON);
        }
    }
}
