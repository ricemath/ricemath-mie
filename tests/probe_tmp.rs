//! probe
use ricemath_mie::*;
use ricemath_mie::{amplitude::*, efficiency::*, rayleigh::*};
fn w(x: f64) -> Vec<Complex<f64>> { vec![Complex::new(0.0,0.0); work_len(x).unwrap()] }
#[test] fn probe() {
  let m = Complex::new(1.473, 0.073);
  for x in [2f64.powi(-20), 1e-4, 1e-3] { let mut wk=w(x);
    let s=q_sca(x,m,&mut wk).unwrap(); let a=q_abs(x,m,&mut wk).unwrap();
    println!("D4.10 x={x:e} rel_sca={:e} rel_abs={:e} bound={:e}", (s/rayleigh_q_sca(x,m).unwrap()-1.0).abs(), (a/rayleigh_q_abs(x,m).unwrap()-1.0).abs(), 1e-3*x*x); }
  for (x1,x2) in [(1e-4,1e-1),(1e-5,1e-2)] { let mut wk=w(x2);
    let ss=(q_sca(x2,m,&mut wk).unwrap()/q_sca(x1,m,&mut wk).unwrap()).log10()/(x2/x1).log10();
    let sa=(q_abs(x2,m,&mut wk).unwrap()/q_abs(x1,m,&mut wk).unwrap()).log10()/(x2/x1).log10();
    println!("D4.11 {x1:e}-{x2:e} slope sca {ss} abs {sa}"); }
  for x in [1e3, 1e4] { let mut wk=w(x); println!("D4.12 x={x} qext={}", q_ext(x,Complex::new(1.33,0.01),&mut wk).unwrap()); }
  for x in [0.137,0.999,1.0,1.001,1.999,2.0,2.001,99.99,100.0,100.01,999.9,1000.0,1000.1,7.3,33.3] { let x2=x*(1.0+1e-9); let mut wk=w(x2);
    let a=q_ext(x,m,&mut wk).unwrap(); let b=q_ext(x2,m,&mut wk).unwrap(); println!("D3.13 x={x} rel={:e} terms {} {}", ((b-a)/a).abs(), terms(x).unwrap(), terms(x2).unwrap()); }
  let s2=2f64.sqrt(); println!("D3.15 {:?} {:?}", rayleigh_q_sca(0.1,Complex::new(0.0,s2)), rayleigh_q_ext(0.1,Complex::new(0.0,s2)));
  for mu in [0.3, 0.77] { let x=3.137; let mut wk=w(x); let p1=amplitude_s1(x,m,mu,&mut wk).unwrap(); let n1=amplitude_s1(x,m,-mu,&mut wk).unwrap(); let p2=amplitude_s2(x,m,mu,&mut wk).unwrap(); let n2=amplitude_s2(x,m,-mu,&mut wk).unwrap();
    println!("D4.15 mu={mu} s1+ {p1:?} s1- {n1:?} s2+ {p2:?} s2- {n2:?}"); }
}
