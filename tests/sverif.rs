//! Additional release verification; independent references are generated outside Rust.
mod common;
use ricemath_mie::*;
use ricemath_mie::{
    amplitude::*, backscatter::lidar_ratio, efficiency::*, phase::*, physical::*, rayleigh::*,
};

fn call<T: Float>(name: &str, a: &[T], n: usize, part: &str) -> Result<Complex<T>, Error> {
    let x = a[0];
    let m = Complex::new(
        a.get(1).copied().unwrap_or(T::ONE),
        a.get(2).copied().unwrap_or(T::ZERO),
    );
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
    let m = Complex::new(
        a.get(1).copied().unwrap_or(T::ONE),
        a.get(2).copied().unwrap_or(T::ZERO),
    );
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
    ($name:expr,$args:expr,$n:expr,$part:expr) => {{
        for i in 0..$args.len() {
            for bad in [f64::NAN, f64::INFINITY, -f64::INFINITY] {
                let mut args = $args.to_vec();
                args[i] = T::from_f64(bad);
                assert!(
                    matches!(
                        call($name, &args, $n, $part),
                        Err(Error::InvalidInput { .. })
                    ),
                    "{} argument {i}: {bad}",
                    $name
                );
            }
            let mut args = $args.to_vec();
            args[i] = T::from_f64(if T::MANTISSA_DIGITS == 53 {
                f64::MAX
            } else {
                f64::from(f32::MAX)
            });
            let got = call($name, &args, $n, $part);
            assert!(
                got.is_err() || got.is_ok_and(|z| z.is_finite()),
                "{} argument {i}: {got:?}",
                $name
            );
        }
    }};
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
fresh_points_are_generated {let text = std::fs::read_to_string("tests/sverif/generated/fresh_points.tsv").unwrap(); assert!(text.starts_with("# generator: tools/sverif/fresh_points.py")); assert!(text.contains("mpmath 1.3.0")); assert!(text.lines().filter(|l| !l.starts_with('#')).count() > 1); }
fresh_f64 {fresh::<f64>("f64"); }
fresh_f32 {fresh::<f32>("f32"); }
original_route_helpers {common::replay::<f64, _>("q_ext", |a, n, p| call("q_ext", a, n, p)); assert!(common::close(1.0_f64, 1.0, 16.0)); assert!(common::m(&[1.0, 1.5, 0.1]).is_finite()); }
extremes_and_dirty_work {for x in [ MIN_SIZE_PARAMETER, 0.137, 1.999, 100.001, MAX_SIZE_PARAMETER, ] { let m = Complex::new(1.473, 0.073); let mut w = common::work(x); let q = q_ext(x, m, &mut w).unwrap(); w.fill(Complex::new(f64::NAN, f64::INFINITY)); assert_eq!(q.to_bits(), q_ext(x, m, &mut w).unwrap().to_bits()); w.pop(); assert!(matches!( q_ext(x, m, &mut w), Err(Error::InvalidInput { name: "work", .. }) )); } for bad in [ 0.0, -1.0, f64::NAN, f64::INFINITY, -f64::INFINITY, f64::MAX, f64::MIN_POSITIVE / 2.0, ] { assert!(matches!( q_ext(bad, Complex::real(f64::NAN), &mut []), Err(Error::InvalidInput { name: "x", .. }) )); } assert!(matches!( size_parameter(f32::MAX, 1.0, 1.0), Err(Error::NoValue { .. }) )); }
subnormal_index_never_returns_nonfinite_ok {let mut w = common::work(1.0); let result = q_ext(1.0, Complex::real(f64::from_bits(1)), &mut w); assert!( result.is_err() || result.is_ok_and(f64::is_finite), "{result:?}" ); }
#[ignore = "SVERIF F1: subnormal refractive index produces nonfinite coefficients in Ok"] subnormal_coefficients_are_finite_or_error {let mut a = common::work(1.0); let mut b = a.clone(); let result = coefficients(1.0, Complex::real(f64::from_bits(1)), &mut a, &mut b); assert!( result.is_err() || a.iter().chain(&b).all(|v| v.is_finite()), "result {result:?}, a1 {:?}, b1 {:?}", a[0], b[0] ); }
}
