//! scratch
use ricemath_mie::*;
#[test] fn p(){ for (x,re,im) in [(0.5f64,1.33,0.0),(3.0,1.5,0.1),(10.0,1.2,0.01),(25.0,2.0,0.5),(0.1,1.01,0.3),(7.7,1.9,1.0)] {
 let v = efficiency::anomalous_diffraction_q_ext(x, Complex::new(re,im)).unwrap(); println!("B {x} {:x}", v.to_bits()); } }
