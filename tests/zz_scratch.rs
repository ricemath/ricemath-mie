use ricemath_mie::efficiency::anomalous_diffraction_q_ext;
use ricemath_mie::Complex;
#[test]
fn p() {
    for (x, re, im) in [(0.5_f64, 0.5_f64, 0.0_f64), (0.5, 0.5, 0.0), (0.5, 1.5, 0.0), (0.25, 1.0, 1.0), (0.5,1.4,0.3),(0.25,0.0,1.0),(0.125,1.0,2.0),(0.25,3.0,0.0),(0.125,5.0,0.0)] {
        if let Ok(q) = anomalous_diffraction_q_ext(x, Complex::new(re, im)) { println!("R {x} {re} {im} {:#x}", q.to_bits()); }
    }
}
