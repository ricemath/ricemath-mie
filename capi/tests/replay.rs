//! Replay the generated inputs through the core and the exported C ABI.
use core::ptr::null_mut;
use ricemath_mie::{Complex, Error};
use ricemath_mie_capi::{self as c, RmMieErrorDetail, error_code, fault_of};
use std::collections::BTreeMap;

trait Bits: Clone {
    fn bits(&self) -> Vec<u64>;
}
impl Bits for f64 {
    fn bits(&self) -> Vec<u64> {
        vec![self.to_bits()]
    }
}
impl Bits for f32 {
    fn bits(&self) -> Vec<u64> {
        vec![u64::from(self.to_bits())]
    }
}
impl Bits for usize {
    fn bits(&self) -> Vec<u64> {
        self.to_ne_bytes().into_iter().map(u64::from).collect()
    }
}
impl<T: Bits> Bits for Complex<T> {
    fn bits(&self) -> Vec<u64> {
        [self.re.bits(), self.im.bits()].concat()
    }
}
impl<T: Bits> Bits for (Vec<Complex<T>>, Vec<Complex<T>>, usize) {
    fn bits(&self) -> Vec<u64> {
        self.0
            .iter()
            .chain(&self.1)
            .flat_map(Bits::bits)
            .chain(self.2.bits())
            .collect()
    }
}
fn detail(dirty: bool) -> RmMieErrorDetail {
    let k = u8::from(dirty);
    RmMieErrorDetail {
        code: i32::from(k),
        set: u32::from(k),
        expected: u64::from(k),
        found: u64::from(k),
        index: u64::from(k),
        expected_value: f64::from(k),
        found_value: f64::from(k),
        field: [core::ffi::c_char::from_ne_bytes([k]); 32],
        reason: [core::ffi::c_char::from_ne_bytes([k]); 128],
    }
}
fn same_detail(left: RmMieErrorDetail, right: RmMieErrorDetail) -> bool {
    left == right
        && left.expected_value.to_bits() == right.expected_value.to_bits()
        && left.found_value.to_bits() == right.found_value.to_bits()
}
fn check<O: Bits>(
    result: &Result<O, Error>,
    marker: &O,
    names: &[&str],
    error: &str,
    mut call: impl FnMut(&mut O, *mut RmMieErrorDetail) -> i32,
) -> bool {
    let mut out = marker.clone();
    let mut d = detail(true);
    let code = call(&mut out, &raw mut d);
    match result {
        Ok(value) => {
            code == 0 && error == "-" && out.bits() == value.bits() && same_detail(d, detail(false))
        }
        Err(e) => {
            let want = error.strip_prefix("InvalidInput:");
            let expected_code = want
                .and_then(|name| names.iter().position(|n| *n == name))
                .and_then(|k| i32::try_from(k + 1).ok())
                .map(|k| 1 + 256 * k);
            let field: Vec<u8> = d
                .field
                .iter()
                .take_while(|v| **v != 0)
                .map(|v| v.to_ne_bytes()[0])
                .collect();
            let mut fresh = marker.clone();
            let null_code = call(&mut fresh, null_mut());
            code == error_code(e, names)
                && Some(code) == expected_code
                && out.bits() == marker.bits()
                && fresh.bits() == marker.bits()
                && null_code == code
                && same_detail(d, fault_of(e, names).detail())
                && want.is_some_and(|name| field == name.as_bytes())
        }
    }
}

// A shape spells the arguments once, shared by the core and C calls.
macro_rules! invoke {
    ($core:path, $c:ident, $a:ident, $error:ident, plain, $mark:expr, [$($name:literal => $arg:expr),+]) => {{
        let got = $core($($arg),+);
        check(&got, &$mark, &[$($name,)+ "out"], $error, |out, d| {
            // SAFETY: out and optional detail are live, aligned, disjoint locals.
            unsafe { c::$c($($arg,)+ out, d) }
        })
    }};
    ($core:path, $c:ident, $a:ident, $error:ident, work, $mark:expr, [$($name:literal => $arg:expr),+]) => {{
        let len = ricemath_mie::coefficients::work_len($a[0]).unwrap_or(1);
        let mut work = vec![Complex::default(); len];
        let got = $core($($arg,)+ &mut work);
        check(&got, &$mark, &[$($name,)+ "work", "work_len", "out"], $error, |out, d| {
            let mut work = vec![Complex::default(); len];
            // SAFETY: the work slice, output and optional detail are valid and disjoint.
            unsafe { c::$c($($arg,)+ work.as_mut_ptr(), len, out, d) }
        })
    }};
}
macro_rules! dispatch {
    ($core:path, $c:ident, $a:ident, $e:ident, count) => {
        invoke!($core, $c, $a, $e, plain, usize::MAX, ["x" => $a[0]])
    };
    ($core:path, $c:ident, $a:ident, $e:ident, physical3) => {
        invoke!($core, $c, $a, $e, plain, 123.0, ["radius" => $a[0], "wavelength" => $a[1], "n_medium" => $a[2]])
    };
    ($core:path, $c:ident, $a:ident, $e:ident, physical2) => {
        invoke!($core, $c, $a, $e, plain, 123.0, ["q" => $a[0], "radius" => $a[1]])
    };
    ($core:path, $c:ident, $a:ident, $e:ident, index) => {
        invoke!($core, $c, $a, $e, plain, Complex::new(123.0, -456.0), ["m" => Complex::new($a[0], $a[1]), "n_medium" => $a[2]])
    };
    ($core:path, $c:ident, $a:ident, $e:ident, rayleigh) => {
        invoke!($core, $c, $a, $e, plain, 123.0, ["x" => $a[0], "m" => Complex::new($a[1], $a[2])])
    };
    ($core:path, $c:ident, $a:ident, $e:ident, series) => {
        invoke!($core, $c, $a, $e, work, 123.0, ["x" => $a[0], "m" => Complex::new($a[1], $a[2])])
    };
    ($core:path, $c:ident, $a:ident, $e:ident, angular) => {
        invoke!($core, $c, $a, $e, work, 123.0, ["x" => $a[0], "m" => Complex::new($a[1], $a[2]), "mu" => $a[3]])
    };
    ($core:path, $c:ident, $a:ident, $e:ident, amplitude) => {
        invoke!($core, $c, $a, $e, work, Complex::new(123.0, -456.0), ["x" => $a[0], "m" => Complex::new($a[1], $a[2]), "mu" => $a[3]])
    };
}
// Every case owns fresh outputs, work, and optional details on each call.
#[derive(Clone, Copy)]
struct Boundary {
    args: [f64; 4],
    short: Option<usize>,
    extra: usize,
    null: Option<usize>,
    zero: bool,
}
fn boundary_cases(shape: &str) -> Vec<Boundary> {
    use ricemath_mie::{MAX_INDEX_MODULUS, MAX_SIZE_PARAMETER, MIN_SIZE_PARAMETER};
    let base = Boundary {
        args: [2.0, 1.5, 0.01, 0.25],
        short: None,
        extra: 0,
        null: None,
        zero: false,
    };
    let mut cases = vec![base];
    if !matches!(shape, "physical2" | "physical3" | "index") {
        for x in [
            f64::NAN,
            f64::INFINITY,
            f64::NEG_INFINITY,
            0.0,
            MIN_SIZE_PARAMETER / 2.0,
            MIN_SIZE_PARAMETER,
            MAX_SIZE_PARAMETER,
            MAX_SIZE_PARAMETER * 2.0,
        ] {
            cases.push(Boundary {
                args: [x, 1.5, 0.01, 0.25],
                ..base
            });
        }
    }
    if !matches!(shape, "physical2" | "physical3" | "count") {
        for (re, im) in [
            (f64::NAN, 0.0),
            (1.5, -0.01),
            (-1.0, 0.0),
            (0.0, 0.0),
            (MAX_INDEX_MODULUS, 0.0),
            (1001.0, 0.0),
        ] {
            cases.push(Boundary {
                args: [2.0, re, im, 0.25],
                ..base
            });
        }
    }
    if matches!(shape, "angular" | "amplitude") {
        for mu in [-1.0, 1.0, -1.000_000_1, 1.000_000_1, f64::NAN] {
            cases.push(Boundary {
                args: [2.0, 1.5, 0.01, mu],
                ..base
            });
        }
    }
    let pointers: &[usize] = match shape {
        "count" => &[1],
        "physical3" => &[3],
        "physical2" | "index" | "rayleigh" => &[2],
        "series" => &[2, 4],
        "coefficients" => &[2, 4, 6],
        _ => &[3, 5],
    };
    if matches!(shape, "series" | "angular" | "amplitude" | "coefficients") {
        cases.push(Boundary {
            short: Some(0),
            ..base
        });
        cases.push(Boundary { extra: 5, ..base });
        if shape == "coefficients" {
            cases.push(Boundary {
                short: Some(1),
                ..base
            });
        }
    }
    for &k in pointers {
        for zero in [false, true] {
            cases.push(Boundary {
                null: Some(k),
                zero,
                ..base
            });
        }
    }
    cases
}
fn boundary_ptr<T>(value: *mut T, k: usize, case: Boundary) -> *mut T {
    if case.null == Some(k) {
        null_mut()
    } else {
        value
    }
}
fn boundary_check<O: Bits>(
    result: &Result<O, Error>,
    marker: &O,
    names: &[&str],
    case: Boundary,
    mut call: impl FnMut(&mut O, *mut RmMieErrorDetail) -> i32,
) {
    let mut expected = result
        .as_ref()
        .err()
        .map_or_else(|| detail(false), |e| fault_of(e, names).detail());
    if let Some(k) = case.null {
        expected = detail(false);
        expected.code = i32::try_from(k + 1).map_or(-1, |v| 3 + 256 * v);
        for (slot, byte) in expected
            .field
            .iter_mut()
            .zip(names.get(k).copied().unwrap_or_default().bytes())
        {
            *slot = core::ffi::c_char::from_ne_bytes([byte]);
        }
        for (slot, byte) in expected.reason.iter_mut().zip(b"the pointer is null") {
            *slot = core::ffi::c_char::from_ne_bytes([*byte]);
        }
    }
    for with_detail in [true, false] {
        let mut out = marker.clone();
        let mut d = detail(true);
        let code = call(&mut out, if with_detail { &raw mut d } else { null_mut() });
        assert_eq!(code, expected.code, "{names:?} {:?}", case.args);
        if code == 0 {
            assert_eq!(Some(out.bits()), result.as_ref().ok().map(Bits::bits));
        } else {
            assert_eq!(out.bits(), marker.bits());
        }
        if with_detail {
            assert!(same_detail(d, expected), "{names:?}: {d:?} != {expected:?}");
        }
    }
}
macro_rules! boundary {
    ($core:path, $c:ident, $shape:ident) => {{
        let cases = boundary_cases(stringify!($shape));
        for case in &cases {
            let a = case.args.map(<T as ricemath_mie::Float>::from_f64);
            let n = ricemath_mie::terms(a[0]).unwrap_or(1);
            let len = ricemath_mie::work_len(a[0]).unwrap_or(1);
            let _lengths = [0, 1].map(|k| if case.zero { 0 } else {
                (if stringify!($shape) == "coefficients" { n } else { len }) + case.extra - usize::from(case.short == Some(k))
            });
            boundary!(@shape $core, $c, $shape, a, _lengths, case);
        }
        cases.len()
    }};
    (@run $got:expr, $mark:expr, $names:expr, $case:ident, $out:ident, $d:ident, $call:expr) => {{
        let got = $got;
        boundary_check(&got, &$mark, $names, *$case, |$out, $d| {
            // SAFETY: all non-null pointers refer to disjoint live locals of the stated lengths.
            unsafe { $call }
        });
    }};
    (@plain $core:path, $c:ident, $a:ident, $l:ident, $s:ident, $mark:expr, [$($name:literal => $arg:expr),+]) => {
        boundary!(@run $core($($arg),+), $mark, &[$($name,)+ "out"], $s, out, d,
            c::$c($($arg,)+ boundary_ptr(out, [$($name),+].len(), *$s), d))
    };
    (@shape $core:path, $c:ident, count, $a:ident, $l:ident, $s:ident) => { boundary!(@plain $core, $c, $a, $l, $s, usize::MAX, ["x" => $a[0]]) };
    (@shape $core:path, $c:ident, physical3, $a:ident, $l:ident, $s:ident) => { boundary!(@plain $core, $c, $a, $l, $s, 123.0, ["radius" => $a[0], "wavelength" => $a[1], "n_medium" => $a[2]]) };
    (@shape $core:path, $c:ident, physical2, $a:ident, $l:ident, $s:ident) => { boundary!(@plain $core, $c, $a, $l, $s, 123.0, ["q" => $a[0], "radius" => $a[1]]) };
    (@shape $core:path, $c:ident, index, $a:ident, $l:ident, $s:ident) => { boundary!(@plain $core, $c, $a, $l, $s, Complex::new(123.0, -456.0), ["m" => Complex::new($a[1], $a[2]), "n_medium" => $a[0]]) };
    (@shape $core:path, $c:ident, rayleigh, $a:ident, $l:ident, $s:ident) => { boundary!(@plain $core, $c, $a, $l, $s, 123.0, ["x" => $a[0], "m" => Complex::new($a[1], $a[2])]) };
    (@shape $core:path, $c:ident, series, $a:ident, $l:ident, $s:ident) => { boundary!(@work $core, $c, $a, $l, $s, 123.0, []) };
    (@shape $core:path, $c:ident, angular, $a:ident, $l:ident, $s:ident) => { boundary!(@work $core, $c, $a, $l, $s, 123.0, ["mu" => $a[3]]) };
    (@shape $core:path, $c:ident, amplitude, $a:ident, $l:ident, $s:ident) => { boundary!(@work $core, $c, $a, $l, $s, Complex::new(123.0, -456.0), ["mu" => $a[3]]) };
    (@work $core:path, $c:ident, $a:ident, $l:ident, $s:ident, $mark:expr, [$($name:literal => $arg:expr),*]) => {{
        let names = &["x", "m", $($name,)* "work", "work_len", "out"];
        let mut work = vec![Complex::default(); $l[0]];
        let got = $core($a[0], Complex::new($a[1], $a[2]), $($arg,)* &mut work);
        boundary_check(&got, &$mark, names, *$s, |out, d| {
            let mut work = vec![Complex::default(); $l[0]];
            // SAFETY: non-null pointers are live disjoint allocations, including zero-length slices.
            unsafe { c::$c($a[0], Complex::new($a[1], $a[2]), $($arg,)* boundary_ptr(work.as_mut_ptr(), names.len()-3, *$s), $l[0], boundary_ptr(out, names.len()-1, *$s), d) }
        });
    }};
    (@shape $core:path, $c:ident, coefficients, $a:ident, $l:ident, $s:ident) => {{
        let marker = (vec![Complex::new(123.0, -456.0); $l[0]], vec![Complex::new(123.0, -456.0); $l[1]], usize::MAX);
        let mut core = marker.clone();
        let got = $core($a[0], Complex::new($a[1], $a[2]), &mut core.0, &mut core.1).map(|n| { core.2 = n; core });
        boundary!(@run got, marker, &["x", "m", "a", "a_len", "b", "b_len", "out"], $s, out, d,
            c::$c($a[0], Complex::new($a[1], $a[2]), boundary_ptr(out.0.as_mut_ptr(), 2, *$s), $l[0], boundary_ptr(out.1.as_mut_ptr(), 4, *$s), $l[1], boundary_ptr(&raw mut out.2, 6, *$s), d));
    }};
}

macro_rules! replay {
    ($($name:ident: $core:path, $c64:ident, $c32:ident, $shape:ident;)+) => {
        replay!(@inputs input_checks_f64, f64; $($core, $c64, $shape;)+);
        replay!(@inputs input_checks_f32, f32; $($core, $c32, $shape;)+);
        replay!(@suite replay_f64, f64, "values.tsv", 8230, 1542; $($name: $core, $c64, $shape;)+);
        replay!(@suite replay_f32, f32, "values_f32.tsv", 7845, 1275; $($name: $core, $c32, $shape;)+);
    };
    (@inputs $test:ident, $t:ty; $($core:path, $c:ident, $shape:ident;)+) => {
        #[test]
        fn $test() {
            type T = $t;
            let started = std::time::Instant::now();
            let count = 0 $(+ boundary!($core, $c, $shape))+;
            println!("{}: {count} cases, {} C calls, {:?}", stringify!($test), count * 2, started.elapsed());
        }
    };
    (@suite $test:ident, $t:ty, $file:literal, $rows:literal, $coeffs:literal;
        $($name:ident: $core:path, $c:ident, $shape:ident;)+) => {
        #[test]
        fn $test() {
            type T = $t;
            let started = std::time::Instant::now();
            let mut lines = include_str!(concat!("../../tests/fixtures/", $file))
                .lines().filter(|line| !line.starts_with('#'));
            let columns: Vec<_> = lines.next().unwrap().split('\t').collect();
            let col = |name| columns.iter().position(|c| *c == name).unwrap();
            let mut counts = BTreeMap::new();
            let mut errors = BTreeMap::new();
            let mut failures = Vec::new();
            let mut cache = None;
            for line in lines {
                let row: Vec<_> = line.split('\t').collect();
                let function = row[col("function")];
                let error = row[col("error")];
                *counts.entry(function).or_insert(0) += 1;
                if error != "-" { *errors.entry(error).or_insert(0) += 1; }
                let a: Vec<T> = ["a1", "a2", "a3", "a4"].iter()
                    .filter_map(|name| (row[col(name)] != "-").then(|| row[col(name)].parse::<f64>().unwrap()))
                    .map(<T as ricemath_mie::Float>::from_f64).collect();
                let valid = match function {
                    $(stringify!($name) => replay!(@row $core, $c, a, error, $shape, row, col, cache),)+
                    _ => false,
                };
                if !valid {
                    failures.push(format!("{} {function} args={a:?} n={} part={}", $file, row[col("n")], row[col("part")]));
                }
            }
            assert_eq!(counts.values().sum::<usize>(), $rows);
            assert_eq!(counts.len(), 23);
            $(assert!(counts.contains_key(stringify!($name)));)+
            assert_eq!(counts.get("coefficients"), Some(&$coeffs));
            assert_eq!(errors.values().sum::<usize>(), 261);
            assert_eq!(errors, BTreeMap::from([
                ("InvalidInput:x", 114), ("InvalidInput:m", 111), ("InvalidInput:mu", 24),
                ("InvalidInput:n_medium", 4), ("InvalidInput:radius", 4),
                ("InvalidInput:q", 2), ("InvalidInput:wavelength", 2),
            ]));
            println!("{}: {} rows, 261 errors, {} coefficients, 23 functions, {:?}", $file, $rows, $coeffs, started.elapsed());
            assert!(failures.is_empty(), "{} differences:\n{}", failures.len(), failures.iter().take(20).cloned().collect::<Vec<_>>().join("\n"));
        }
    };
    (@row $core:path, $c:ident, $a:ident, $e:ident, coefficients, $row:ident, $col:ident, $cache:ident) => {{
        let key = $a.clone();
        if $cache.as_ref().is_none_or(|(old, _, _, _)| *old != key) {
            let len = ricemath_mie::coefficients::terms($a[0]).unwrap_or(1);
            let marker = (vec![Complex::new(123.0, -456.0); len], vec![Complex::new(123.0, -456.0); len], usize::MAX);
            let mut core = marker.clone();
            let got = $core($a[0], Complex::new($a[1], $a[2]), &mut core.0, &mut core.1)
                .map(|n| { core.2 = n; core.clone() });
            let mut c_value = marker.clone();
            let valid = check(&got, &marker, &["x", "m", "a", "a_len", "b", "b_len", "out"], $e, |out, d| {
                // SAFETY: both coefficient slices, count and optional detail are valid and disjoint.
                let code = unsafe { c::$c($a[0], Complex::new($a[1], $a[2]), out.0.as_mut_ptr(), len, out.1.as_mut_ptr(), len, &raw mut out.2, d) };
                c_value = out.clone();
                code
            });
            $cache = Some((key, core, c_value, valid));
        }
        let (_, core, c_value, valid) = $cache.as_ref().unwrap();
        if $e == "-" {
            let n = $row[$col("n")].parse::<usize>().unwrap() - 1;
            let (left, right) = if $row[$col("part")] == "a" { (&core.0, &c_value.0) } else { (&core.1, &c_value.1) };
            *valid && left[n].bits() == right[n].bits() && core.2 == c_value.2
        } else { *valid }
    }};
    (@row $core:path, $c:ident, $a:ident, $e:ident, $shape:ident, $row:ident, $col:ident, $cache:ident) => {
        dispatch!($core, $c, $a, $e, $shape)
    };
}

replay! {
    terms: ricemath_mie::coefficients::terms, rm_mie_terms, rm_mie_terms_f32, count;
    work_len: ricemath_mie::coefficients::work_len, rm_mie_work_len, rm_mie_work_len_f32, count;
    coefficients: ricemath_mie::coefficients::coefficients, rm_mie_coefficients, rm_mie_coefficients_f32, coefficients;
    size_parameter: ricemath_mie::physical::size_parameter, rm_mie_size_parameter, rm_mie_size_parameter_f32, physical3;
    relative_index: ricemath_mie::physical::relative_index, rm_mie_relative_index, rm_mie_relative_index_f32, index;
    cross_section: ricemath_mie::physical::cross_section, rm_mie_cross_section, rm_mie_cross_section_f32, physical2;
    rayleigh_q_sca: ricemath_mie::rayleigh::rayleigh_q_sca, rm_mie_rayleigh_q_sca, rm_mie_rayleigh_q_sca_f32, rayleigh;
    rayleigh_q_abs: ricemath_mie::rayleigh::rayleigh_q_abs, rm_mie_rayleigh_q_abs, rm_mie_rayleigh_q_abs_f32, rayleigh;
    rayleigh_q_ext: ricemath_mie::rayleigh::rayleigh_q_ext, rm_mie_rayleigh_q_ext, rm_mie_rayleigh_q_ext_f32, rayleigh;
    q_ext: ricemath_mie::efficiency::q_ext, rm_mie_q_ext, rm_mie_q_ext_f32, series;
    q_sca: ricemath_mie::efficiency::q_sca, rm_mie_q_sca, rm_mie_q_sca_f32, series;
    q_abs: ricemath_mie::efficiency::q_abs, rm_mie_q_abs, rm_mie_q_abs_f32, series;
    asymmetry: ricemath_mie::asymmetry::asymmetry, rm_mie_asymmetry, rm_mie_asymmetry_f32, series;
    q_pr: ricemath_mie::asymmetry::q_pr, rm_mie_q_pr, rm_mie_q_pr_f32, series;
    q_back: ricemath_mie::backscatter::q_back, rm_mie_q_back, rm_mie_q_back_f32, series;
    amplitude_s1: ricemath_mie::amplitude::amplitude_s1, rm_mie_amplitude_s1, rm_mie_amplitude_s1_f32, amplitude;
    amplitude_s2: ricemath_mie::amplitude::amplitude_s2, rm_mie_amplitude_s2, rm_mie_amplitude_s2_f32, amplitude;
    mueller_s11: ricemath_mie::mueller::mueller_s11, rm_mie_mueller_s11, rm_mie_mueller_s11_f32, angular;
    mueller_s12: ricemath_mie::mueller::mueller_s12, rm_mie_mueller_s12, rm_mie_mueller_s12_f32, angular;
    mueller_s33: ricemath_mie::mueller::mueller_s33, rm_mie_mueller_s33, rm_mie_mueller_s33_f32, angular;
    mueller_s34: ricemath_mie::mueller::mueller_s34, rm_mie_mueller_s34, rm_mie_mueller_s34_f32, angular;
    phase_function: ricemath_mie::phase::phase_function, rm_mie_phase_function, rm_mie_phase_function_f32, angular;
    linear_polarization: ricemath_mie::phase::linear_polarization, rm_mie_linear_polarization, rm_mie_linear_polarization_f32, angular;
}

#[test]
fn ten_fresh_core_bits() {
    let mut count = 0;
    for line in include_str!("../../tests/sverif/generated/fresh_points.tsv")
        .lines()
        .filter(|line| line.starts_with("f64\tq_ext\t"))
        .take(10)
    {
        let fields: Vec<_> = line.split('\t').collect();
        let x: f64 = fields[2].parse().unwrap();
        let m = Complex::new(fields[3].parse().unwrap(), fields[4].parse().unwrap());
        let mut work = vec![Complex::default(); ricemath_mie::work_len(x).unwrap()];
        let expected = ricemath_mie::q_ext(x, m, &mut work).unwrap();
        let mut out = -1.0;
        let mut d = detail(true);
        // SAFETY: work, out and detail are live, aligned and disjoint locals.
        let code = unsafe {
            c::rm_mie_q_ext(
                x,
                m,
                work.as_mut_ptr(),
                work.len(),
                &raw mut out,
                &raw mut d,
            )
        };
        assert_eq!(code, 0);
        assert_eq!(out.to_bits(), expected.to_bits());
        assert!(same_detail(d, detail(false)));
        count += 1;
    }
    assert_eq!(count, 10);
}
