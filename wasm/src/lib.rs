#[cfg(test)]
mod tests {
    use super::*;
    fn check<T: Float>() {
        let (x, m, mu) = (T::from_f64(2.0), Complex::new(T::from_f64(1.5), T::from_f64(0.01)), T::from_f64(0.25));
        let mut work = vec![Complex::default(); mie::work_len(x).unwrap()];
        let mut expected: Vec<Vec<f64>> = Vec::new();
        macro_rules! scalar { ($e:expr) => { expected.push(vec![$e.unwrap().to_f64()]) }; }
        macro_rules! complex { ($e:expr) => { { let v = $e.unwrap(); expected.push(vec![v.re.to_f64(), v.im.to_f64()]); } }; }
        complex!(mie::amplitude_s1(x, m, mu, &mut work));
        complex!(mie::amplitude_s2(x, m, mu, &mut work));
        scalar!(mie::asymmetry(x, m, &mut work));
        let n = mie::terms(x).unwrap();
        let (mut a, mut b) = (vec![Complex::default(); n], vec![Complex::default(); n]);
        assert_eq!(mie::coefficients(x, m, &mut a, &mut b), Ok(n));
        let mut co = vec![f64::from(u32::try_from(n).unwrap())];
        for v in a.iter().chain(&b) { co.extend([v.re.to_f64(), v.im.to_f64()]); }
        expected.push(co);
        scalar!(mie::cross_section(T::from_f64(3.9), T::from_f64(0.5)));
        scalar!(mie::linear_polarization(x, m, mu, &mut work));
        scalar!(mie::mueller_s11(x, m, mu, &mut work));
        scalar!(mie::mueller_s12(x, m, mu, &mut work));
        scalar!(mie::mueller_s33(x, m, mu, &mut work));
        scalar!(mie::mueller_s34(x, m, mu, &mut work));
        scalar!(mie::phase_function(x, m, mu, &mut work));
        scalar!(mie::q_abs(x, m, &mut work));
        scalar!(mie::q_back(x, m, &mut work));
        scalar!(mie::q_ext(x, m, &mut work));
        scalar!(mie::q_pr(x, m, &mut work));
        scalar!(mie::q_sca(x, m, &mut work));
        scalar!(mie::rayleigh_q_abs(x, m));
        scalar!(mie::rayleigh_q_ext(x, m));
        scalar!(mie::rayleigh_q_sca(x, m));
        complex!(mie::relative_index(Complex::new(T::from_f64(1.33), T::ZERO), T::from_f64(1.33)));
        scalar!(mie::size_parameter(T::from_f64(0.5), T::from_f64(0.55), T::ONE));
        expected.push(vec![f64::from(u32::try_from(mie::terms(x).unwrap()).unwrap())]);
        expected.push(vec![f64::from(u32::try_from(mie::work_len(x).unwrap()).unwrap())]);
        for (id, want) in (0..23).zip(expected) {
            let args: &[f64] = match id { 4 => &[3.9, 0.5], 19 => &[1.33, 0.0, 1.33], 20 => &[0.5, 0.55, 1.0], 21|22 => &[2.0], 0|1|5..=10 => &[2.0, 1.5, 0.01, 0.25], _ => &[2.0, 1.5, 0.01] };
            let mut got = vec![99.0];
            assert!(call::<T>(id, args, &mut got).is_ok(), "{id}");
            assert_eq!(got.iter().map(|v| v.to_bits()).collect::<Vec<_>>(), want.iter().map(|v| v.to_bits()).collect::<Vec<_>>(), "{id}");
            STATE.with(|s| s.borrow_mut().args = args.to_vec());
            assert_eq!(run::<T>(id), 0);
            STATE.with(|s| { let s = s.borrow(); assert_eq!(s.detail, EMPTY_DETAIL); assert_eq!(s.out, got); });
        }
    }
    #[test]
    fn all_functions_both_types() { check::<f64>(); check::<f32>(); }
    #[test]
    fn failures_and_reset() {
        let mut detail = EMPTY_DETAIL;
        let (mut work, mut out) = ([Complex::default(); 1], 0.0);
        // SAFETY: work, out and detail are valid, writable and disjoint locals.
        assert_eq!(unsafe { ricemath_mie_capi::rm_mie_q_ext(2e4, Complex::new(1.5, 0.01), work.as_mut_ptr(), work.len(), &raw mut out, &raw mut detail) }, 257);
        for (id, args, code) in [(13, vec![2e4, 1.5, 0.01], 257), (0, vec![2.0, 1.5, 0.01, 1.5], 769), (3, vec![2e4, 1.5, 0.01], 257), (23, vec![], 100), (13, vec![2.0, 1.5, 0.01, 0.25], 100), (21, vec![], 100)] {
            STATE.with(|s| { let mut s = s.borrow_mut(); s.args = args; s.out.push(9.0); });
            assert_eq!(run::<f64>(id), code);
            STATE.with(|s| { let s = s.borrow(); assert!(s.out.is_empty()); assert_eq!(s.detail.code, code); if code == 257 { assert_eq!(s.detail, detail); } if code == 100 { assert_ne!(s.detail.reason[0], 0); } });
        }
        let p = args_ptr(3);
        STATE.with(|s| { let s = s.borrow(); assert_eq!(p, s.args.as_ptr().cast_mut()); assert_eq!(s.args, vec![0.0; 3]); });
    }
    #[test]
    fn names_and_version() {
        let source = include_str!("../../tests/fixtures.rs");
        let plan: Vec<_> = source.lines().skip_while(|l| !l.starts_with("const PLAN:")).skip(1).take_while(|l| !l.starts_with("];")).map(|l| l.trim().trim_end_matches(',').trim_matches('"')).collect();
        assert_eq!(FUNCTION_NAMES.map(|n| n.to_str().unwrap()).as_slice(), plan);
        assert_eq!(kind_name(100), c"bad_call".as_ptr());
        assert_eq!(rm_mie_wasm_function_count(), 23);
        assert_eq!(rm_mie_wasm_function_name(23), 0);
        // SAFETY: both C API pointers refer to static, terminated strings.
        unsafe { assert_eq!(core::ffi::CStr::from_ptr(kind_name(100)), c"bad_call"); assert_eq!(core::ffi::CStr::from_ptr(ricemath_mie_capi::rm_mie_version()).to_str().unwrap(), mie::VERSION); }
    }
}
