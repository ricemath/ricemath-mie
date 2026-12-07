//! Additional release verification; independent references are generated outside Rust.
mod common;
use ricemath_mie::*;
use ricemath_mie::{
    amplitude::*, backscatter::lidar_ratio, efficiency::*, phase::*, physical::*, rayleigh::*,
};
fn call<T: Float>(name: &str, a: &[T], n: usize, part: &str) -> Result<Complex<T>, Error> {
    let x = a[0];
    let pair: Vec<_> = a.iter().copied().chain([T::ZERO; 3]).take(3).collect();
    let m = common::m(&pair);
    let mu = a.get(3).copied().unwrap_or(T::ZERO);
    let mut w = common::work(x);
    macro_rules! real {
        ($($name:ident),*) => { match name { $(stringify!($name) => return $name(x, m, &mut w).map(common::re),)* _ => {} } };
    }
    macro_rules! angle {
        ($($name:ident),*;) => { match name { $(stringify!($name) => return $name(x, m, mu, &mut w).map(common::re),)* _ => {} } };
    }
    real!(q_ext, q_sca, q_abs, q_back, asymmetry, q_pr);
    angle!(mueller_s11, mueller_s12, mueller_s33, mueller_s34, phase_function, linear_polarization;);
    real!(lidar_ratio, single_scattering_albedo, q_ext_optical_theorem);
    let value = match name {
        "terms" => T::from_f64(f64::from(u32::try_from(terms(x)?).unwrap())),
        "work_len" => T::from_f64(f64::from(u32::try_from(work_len(x)?).unwrap())),
        "amplitude_s1" => return amplitude_s1(x, m, mu, &mut w),
        "amplitude_s2" => return amplitude_s2(x, m, mu, &mut w),
        "forward_amplitude" => return forward_amplitude(x, m, &mut w),
        "back_amplitude" => return back_amplitude(x, m, &mut w),
        "coefficients" | "internal_coefficients" => {
            let mut b = w.clone();
            if name == "coefficients" {
                coefficients(x, m, &mut w, &mut b)?;
            } else {
                coefficients::internal_coefficients(x, m, &mut w, &mut b)?;
            }
            return Ok(if part == "a" || part == "c" {
                w[n - 1]
            } else {
                b[n - 1]
            });
        }
        _ => return extra(name, a),
    };
    Ok(common::re(value))
}
fn extra<T: Float>(name: &str, a: &[T]) -> Result<Complex<T>, Error> {
    let x = a[0];
    let pair: Vec<_> = a.iter().copied().chain([T::ZERO; 3]).take(3).collect();
    let m = common::m(&pair);
    let mut w = common::work(x);
    macro_rules! plain {
        ($($f:ident),*; $args:tt) => {match name {$(stringify!($f) => return $f$args.map(common::re),)* _ => {}}};
    }
    plain!(rayleigh_q_sca, rayleigh_q_abs, rayleigh_q_ext, rayleigh_q_back, rayleigh_q_ext_second_order, anomalous_diffraction_q_ext, anomalous_diffraction_q_abs; (x, m));
    plain!(size_parameter, radius_from_size_parameter, wavelength_from_size_parameter, mass_extinction_coefficient; (x, a[1], a[2]));
    plain!(cross_section, efficiency_from_cross_section, henyey_greenstein_phase, henyey_greenstein_sample; (x, a[1]));
    plain!(rayleigh_phase, rayleigh_phase_sample; (x));
    let value = match name {
        "mean_q_ext" => mean_q_ext(&[x], &[T::ONE], m, &mut w)?,
        "mean_q_sca" => mean_q_sca(&[x], &[T::ONE], m, &mut w)?,
        "mean_q_abs" => mean_q_abs(&[x], &[T::ONE], m, &mut w)?,
        "relative_index" => return relative_index(Complex::new(x, a[1]), a[2]),
        _ => panic!("unhandled function {name}"),
    };
    Ok(common::re(value))
}
macro_rules! invalids {
    ($($name:expr,$args:expr,$n:expr,$part:expr);*) => {$({let names = match $name { "size_parameter" => ["radius","wavelength","n_medium",""], "relative_index" => ["m","m","n_medium",""], "cross_section" => ["q","radius","",""], "radius_from_size_parameter" => ["x","wavelength","n_medium",""], "wavelength_from_size_parameter" => ["x","radius","n_medium",""], "efficiency_from_cross_section" => ["c","radius","",""], "mass_extinction_coefficient" => ["q_ext","radius","density",""], "henyey_greenstein_phase" => ["g","mu","",""], "henyey_greenstein_sample" => ["g","u","",""], "rayleigh_phase" => ["mu","","",""], "rayleigh_phase_sample" => ["u","","",""], "mean_q_ext" | "mean_q_sca" | "mean_q_abs" => ["x","m","m",""], _ => ["x","m","m","mu"] }; for i in 0..$args.len() { for bad in [f64::NAN, f64::INFINITY, -f64::INFINITY] { let mut args = $args.to_vec(); args[i] = T::from_f64(bad); assert!(matches!(call($name,&args,$n,$part),Err(Error::InvalidInput { name, .. }) if name == names[i]), "{} argument {i}: {bad}", $name); } let mut args = $args.to_vec(); args[i] = T::from_f64(if T::MANTISSA_DIGITS == 53 { f64::MAX } else { f64::from(f32::MAX) }); let got = call($name,&args,$n,$part); assert!(got.is_err() || got.is_ok_and(|z| z.is_finite()), "{} argument {i}: {got:?}", $name); }})*};
}
fn fresh<T: Float>(kind: &str) {
    let mut failures = Vec::new();
    let mut seen = std::collections::BTreeSet::new();
    for line in std::fs::read_to_string("tests/sverif/generated/fresh_points.tsv")
        .unwrap()
        .lines()
        .filter(|l| l.starts_with(kind))
    {
        let f: Vec<_> = line.split('\t').collect();
        let a: Vec<_> = f[2..6]
            .iter()
            .filter(|s| **s != "-")
            .map(|s| T::from_f64(common::num(s)))
            .collect();
        let n = f[6].parse().unwrap_or(0);
        if seen.insert(f[1]) {
            invalids!(f[1], &a, n, f[7]);
        }
        let got = call(f[1], &a, n, f[7]).unwrap();
        let expected = Complex::new(common::num(f[9]), common::opt(f[10]).unwrap_or(0.0));
        let error = (got.re.to_f64() - expected.re).hypot(got.im.to_f64() - expected.im);
        let bound = common::num(f[13]) * common::eps::<T>() * common::num(f[12]);
        if !common::within(error, bound) {
            failures.push(format!("{kind} {} {:?}: got {got:?}, expected {expected:?}, error {error:e}, bound {bound:e}", f[1], a));
        }
        if let Some(xr) = common::opt(f[14]) {
            let xi = common::opt(f[15]).unwrap_or(0.0);
            if !common::within(
                (got.re.to_f64() - xr).hypot(got.im.to_f64() - xi),
                bound + (xr - expected.re).hypot(xi - expected.im),
            ) {
                failures.push(format!("route X {line}: got {got:?}"));
            }
        }
    }
    common::finish(kind, &failures);
}
macro_rules! scenarios {
    ($($(#[$attr:meta])* $name:ident $body:block)*) => {$($(#[$attr])* #[test] fn $name() $body)*};
}
scenarios! {
public_error_matrix_by_reason {let m = Complex::new(1.473, 0.073); for (x, mm, arg) in [(f64::NAN, m, "x"), (f64::INFINITY, m, "x"), (-1.0, m, "x"), (1.0, Complex::new(f64::NAN, 0.0), "m"), (1.0, Complex::new(1.5, -0.1), "m")] { let mut w = common::work(1.0); for r in [q_ext(x, mm, &mut w), q_sca(x, mm, &mut w), q_abs(x, mm, &mut w)] { assert!(matches!(r, Err(Error::InvalidInput { name, .. }) if name == arg), "{x} {mm:?} {r:?}"); } } for mu in [f64::NAN, 1.5, -1.5] { let mut w = common::work(1.0); assert!(matches!(amplitude_s1(1.0, m, mu, &mut w), Err(Error::InvalidInput { name: "mu", .. })), "{mu}"); } }
fresh_points_are_generated {let text = std::fs::read_to_string("tests/sverif/generated/fresh_points.tsv").unwrap(); assert!(text.starts_with("# generator: tools/sverif/fresh_points.py")); assert!(text.contains("mpmath 1.3.0")); assert!(text.lines().filter(|l| !l.starts_with('#')).count() > 1); }
fresh_f64 {fresh::<f64>("f64"); }
fresh_f32 {fresh::<f32>("f32"); }
original_route_helpers {common::replay::<f64, _>("q_ext", |a, n, p| call("q_ext", a, n, p)); assert!(common::close(1.0_f64, 1.0, 16.0)); assert!(common::m(&[1.0, 1.5, 0.1]).is_finite()); }
extremes_and_dirty_work {for x in [ MIN_SIZE_PARAMETER, 0.137, 1.999, 100.001, MAX_SIZE_PARAMETER, ] { let m = Complex::new(1.473, 0.073); let mut w = common::work(x); let q = q_ext(x, m, &mut w).unwrap(); w.fill(Complex::new(f64::NAN, f64::INFINITY)); assert_eq!(q.to_bits(), q_ext(x, m, &mut w).unwrap().to_bits()); w.pop(); assert!(matches!( q_ext(x, m, &mut w), Err(Error::InvalidInput { name: "work", .. }) )); } for bad in [ 0.0, -1.0, f64::NAN, f64::INFINITY, -f64::INFINITY, f64::MAX, f64::MIN_POSITIVE / 2.0, ] { assert!(matches!( q_ext(bad, Complex::real(f64::NAN), &mut []), Err(Error::InvalidInput { name: "x", .. }) )); } assert!(matches!( size_parameter(f32::MAX, 1.0, 1.0), Err(Error::NoValue { .. }) )); }
subnormal_index_never_returns_nonfinite_ok {let mut w = common::work(1.0); let result = q_ext(1.0, Complex::real(f64::from_bits(1)), &mut w); assert!( result.is_err() || result.is_ok_and(f64::is_finite), "{result:?}" ); }
subnormal_coefficients_are_finite_or_error {let mut a = common::work(1.0); let mut b = a.clone(); let result = coefficients(1.0, Complex::real(f64::from_bits(1)), &mut a, &mut b); assert!( matches!(result, Err(Error::NoValue { .. })) || (result.is_ok() && a.iter().chain(&b).all(|v| v.is_finite())), "result {result:?}, a1 {:?}, b1 {:?}", a[0], b[0] ); }
fifty_fresh_physical_properties {for j in 0..50 { let x = 0.0073 + 0.137*f64::from(j); let m=Complex::new(1.473,0.073); let mut w=common::work(x); let ext=q_ext(x,m,&mut w).unwrap(); let sca=q_sca(x,m,&mut w).unwrap(); let abs=q_abs(x,m,&mut w).unwrap(); let g=asymmetry(x,m,&mut w).unwrap(); let unit=64.0*f64::EPSILON*ext.abs().max(sca); assert!(sca>=0.0 && ext+unit>=sca && abs>=-unit); assert!(common::within((abs-(ext-sca)).abs(),unit)); assert!((-1.0..=1.0).contains(&g)); assert!(common::within((q_pr(x,m,&mut w).unwrap()-(ext-g*sca)).abs(),unit)); let mu=-0.97+1.93*f64::from(j)/49.0; let a=mueller_s11(x,m,mu,&mut w).unwrap(); let b=mueller_s12(x,m,mu,&mut w).unwrap(); let c=mueller_s33(x,m,mu,&mut w).unwrap(); let d=mueller_s34(x,m,mu,&mut w).unwrap(); assert!(common::within((a*a-b*b-c*c-d*d).abs(),64.0*f64::EPSILON*a*a)); }}
ten_fresh_phase_integrals {for j in 0..10 { let x=0.137+0.213*f64::from(j); let m=Complex::new(1.473,0.073); let mut w=common::work(x); let mut phase=0.0; let mut intensity=0.0; for k in 0..=256 {let mu=-1.0+f64::from(k)/128.0; let weight=if k==0 || k==256 {1.0} else if k%2==0 {2.0} else {4.0}; phase+=weight*phase_function(x,m,mu,&mut w).unwrap(); intensity+=weight*(amplitude_s1(x,m,mu,&mut w).unwrap().norm_sqr()+amplitude_s2(x,m,mu,&mut w).unwrap().norm_sqr()); } assert!((2.0*core::f64::consts::PI*phase/384.0-1.0).abs()<1e-6); let target=x*x*q_sca(x,m,&mut w).unwrap(); assert!((intensity/384.0/target-1.0).abs()<1e-6); }}
report_and_followup_contract {let report=std::fs::read_to_string("docs/sverif/report.md").unwrap(); for line in std::fs::read_to_string("docs/sverif/dod.md").unwrap().lines().filter(|l| l.starts_with("| D")) {let id=line.split('|').nth(1).unwrap().trim(); assert!(report.lines().any(|r| r.starts_with(&format!("| {id} |")) && ["| yes |", "| no |", "| SKIPPED |"].iter().any(|status| r.contains(status))), "{id}");} let tail:Vec<_>=report.lines().last().unwrap().split_whitespace().collect(); assert_eq!(tail.len(),4); assert_eq!(tail[0],"SVERIF:"); assert!(["A","B","C","D","F"].contains(&tail[1])); assert_eq!(tail[3].len(),40); let followups=std::fs::read_to_string("docs/sverif/followups.md").unwrap(); assert!((1..=6).contains(&followups.matches("KEY_TAIL: SVERIF-FIX-").count())); for block in followups.split("KEY_TAIL:").skip(1) {assert!(block.contains("SIZE: m") && block.contains("DEPENDS_ON: none") && block.contains("CRITERIA:") && block.contains("Given") && block.contains("When") && block.contains("Then"));}}
series_domain_boundaries {for name in "q_ext q_sca q_abs q_back asymmetry q_pr amplitude_s1 amplitude_s2 mueller_s11 mueller_s12 mueller_s33 mueller_s34 phase_function linear_polarization coefficients forward_amplitude back_amplitude q_ext_optical_theorem lidar_ratio single_scattering_albedo mean_q_ext mean_q_sca mean_q_abs".split_whitespace() {for x in [MIN_SIZE_PARAMETER,MAX_SIZE_PARAMETER] {assert!(call(name,&[x,1.473,0.073,0.137],1,"a").is_ok(), "{name} {x}");} for x in [MIN_SIZE_PARAMETER/2.0,MAX_SIZE_PARAMETER*1.0001,0.0,-1.0] {assert!(matches!(call(name,&[x,1.473,0.073,0.137],1,"a"),Err(Error::InvalidInput {name:"x",..})), "{name} {x}");} assert!(call(name,&[1.0,1000.0,0.0,0.137],1,"a").is_ok(),"{name} modulus=1000"); for (re,im) in [(0.0,0.0),(-0.1,0.0),(1.5,-0.1),(1000.0001,0.0)] {assert!(matches!(call(name,&[1.0,re,im,0.137],1,"a"),Err(Error::InvalidInput {name:"m",..})), "{name} {re} {im}");}}}
angle_domain_boundaries {for name in "amplitude_s1 amplitude_s2 mueller_s11 mueller_s12 mueller_s33 mueller_s34 phase_function linear_polarization".split_whitespace() {for mu in [-1.0,1.0] {assert!(call(name,&[1.137,1.473,0.073,mu],1,"a").is_ok());} for mu in [-1.0-f64::EPSILON,1.0+f64::EPSILON] {assert!(matches!(call(name,&[1.137,1.473,0.073,mu],1,"a"),Err(Error::InvalidInput {name:"mu",..})),"{name} {mu}");}}}
doc_contract_states_precision_and_runs_examples {let mut count=0; for entry in std::fs::read_dir("src").unwrap() {let path=entry.unwrap().path(); let text=std::fs::read_to_string(&path).unwrap(); let lines:Vec<_>=text.lines().collect(); for (i,l) in lines.iter().enumerate() {if !(l.starts_with("pub fn ")||l.starts_with("pub const fn ")) {continue;} let mut j=i; while j>0 && (lines[j-1].starts_with("///")||lines[j-1].starts_with("#[")) {j-=1;} let doc=lines[j..i].join("\n"); let p=doc.find("/// # Precision").unwrap_or_else(|| panic!("{} line {}: no # Precision", path.display(), i+1)); let e=doc.find("/// # Examples").unwrap_or_else(|| panic!("{} line {}: no # Examples", path.display(), i+1)); assert!(p<e && doc[p..e].contains("f32"), "{} line {}", path.display(), i+1); let after=&doc[e..]; let fence=after.lines().find(|x| x.starts_with("/// ```")).unwrap(); assert!(fence=="/// ```" || fence=="/// ```rust", "{fence}"); count+=1;}} assert_eq!(count,44); }
}
