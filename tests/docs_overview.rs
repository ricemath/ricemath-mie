//! Overview page checks.
use ricemath_mie::*;
#[test]
fn print_it() {
    let x: f64 = size_parameter(0.1, 0.5, 1.0).unwrap();
    let m = relative_index(Complex::new(1.5, 0.0), 1.0).unwrap();
    let mut w = vec![Complex::new(0.0, 0.0); work_len(x).unwrap()];
    println!("X {:?} N {} QE {:?} QS {:?} QA {:?} Q {:?}", x, terms(x).unwrap(), q_ext(x, m, &mut w).unwrap(), q_sca(x, m, &mut w).unwrap(), q_abs(x, m, &mut w).unwrap(), asymmetry(x, m, &mut w));
}
