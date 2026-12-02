//! Concurrent fixture replay with caller-owned buffers and error details.
use ricemath_mie::Complex;
use ricemath_mie_capi::{self as c, RmMieErrorDetail};

fn dirty_detail() -> RmMieErrorDetail {
    RmMieErrorDetail {
        code: -1,
        set: 1,
        expected: 1,
        found: 1,
        index: 1,
        expected_value: 1.0,
        found_value: 1.0,
        field: [1; 32],
        reason: [1; 128],
    }
}
macro_rules! threaded {
    ($test:ident, $t:ty, $file:literal, $q:ident, $g:ident, $s:ident, $p:ident, $coeff:ident) => {
        mod $test {
            use super::*;
            type T = $t;
            type Row = (String, [T; 4], bool);
            fn compute((name, a, short): &Row) -> (i32, Vec<u64>, RmMieErrorDetail) {
                let n = ricemath_mie::terms(a[0]).unwrap_or(1);
                let len = ricemath_mie::work_len(a[0]).unwrap_or(1) - usize::from(*short);
                let mut work = vec![Complex::default(); len];
                let mut scalar: T = 123.0;
                let mut complex = Complex::<T>::new(123.0, -456.0);
                let mut aa = vec![complex; n];
                let mut bb = aa.clone();
                let mut count = usize::MAX;
                let mut d = dirty_detail();
                let m = Complex::new(a[1], a[2]);
                let wp = work.as_mut_ptr();
                let dp = &raw mut d;
                // SAFETY: every call owns disjoint aligned buffers, outputs and detail of the declared sizes.
                let code = unsafe {
                    match name.as_str() {
                        "asymmetry" => c::$g(a[0], m, wp, len, &raw mut scalar, dp),
                        "amplitude_s1" => c::$s(a[0], m, a[3], wp, len, &raw mut complex, dp),
                        "phase_function" => c::$p(a[0], m, a[3], wp, len, &raw mut scalar, dp),
                        "coefficients" => c::$coeff(
                            a[0],
                            m,
                            aa.as_mut_ptr(),
                            n,
                            bb.as_mut_ptr(),
                            n,
                            &raw mut count,
                            dp,
                        ),
                        _ => c::$q(a[0], m, wp, len, &raw mut scalar, dp),
                    }
                };
                let mut bits = vec![
                    u64::from(scalar.to_bits()),
                    u64::from(complex.re.to_bits()),
                    u64::from(complex.im.to_bits()),
                ];
                bits.extend(
                    aa.iter()
                        .chain(&bb)
                        .flat_map(|v| [u64::from(v.re.to_bits()), u64::from(v.im.to_bits())]),
                );
                bits.extend(count.to_ne_bytes().map(u64::from));
                bits.extend([d.expected_value.to_bits(), d.found_value.to_bits()]);
                (code, bits, d)
            }
            fn rows() -> Vec<Row> {
                let mut lines = include_str!(concat!("../../tests/fixtures/", $file))
                    .lines()
                    .filter(|l| !l.starts_with('#'));
                let columns: Vec<_> = lines.next().unwrap().split('\t').collect();
                let col = |name| columns.iter().position(|c| *c == name).unwrap();
                let mut rows = Vec::new();
                for line in lines {
                    let row: Vec<_> = line.split('\t').collect();
                    let name = *row.get(col("function")).unwrap();
                    if !matches!(
                        name,
                        "q_ext" | "asymmetry" | "amplitude_s1" | "phase_function" | "coefficients"
                    ) {
                        continue;
                    }
                    let args = ["a1", "a2", "a3", "a4"].map(|key| {
                        let text = *row.get(col(key)).unwrap();
                        if text == "-" {
                            0.0
                        } else {
                            text.parse::<T>().unwrap()
                        }
                    });
                    if args[0] <= 100.0 {
                        rows.push((name.to_owned(), args, false));
                    }
                }
                for name in [
                    "q_ext",
                    "asymmetry",
                    "amplitude_s1",
                    "phase_function",
                    "coefficients",
                ] {
                    rows.push((name.to_owned(), [0.0, 1.5, 0.01, 0.25], false));
                    rows.push((name.to_owned(), [2.0, -1.0, 0.0, 0.25], false));
                    if name != "coefficients" {
                        rows.push((name.to_owned(), [2.0, 1.5, 0.01, 0.25], true));
                    }
                }
                rows
            }
            #[test]
            fn independent_buffers() {
                let rows = rows();
                let baseline: Vec<_> = rows.iter().map(compute).collect();
                assert!(baseline.iter().any(|r| r.0 == 0));
                for code in [257, 513, 769, 1025] {
                    assert!(baseline.iter().any(|r| r.0 == code));
                }
                std::thread::scope(|scope| {
                    for start in 0..4 {
                        let rows = &rows;
                        let baseline = &baseline;
                        scope.spawn(move || {
                            for round in 0..3 {
                                for offset in 0..rows.len() {
                                    let k = (start + offset) % rows.len();
                                    assert_eq!(
                                        compute(&rows[k]),
                                        baseline[k],
                                        "thread {start} round {round} row {k}"
                                    );
                                }
                            }
                        });
                    }
                });
                println!(
                    "{}: {} rows, {} concurrent calls",
                    stringify!($test),
                    rows.len(),
                    rows.len() * 12
                );
            }
        }
    };
}
threaded!(
    threads_f64,
    f64,
    "values.tsv",
    rm_mie_q_ext,
    rm_mie_asymmetry,
    rm_mie_amplitude_s1,
    rm_mie_phase_function,
    rm_mie_coefficients
);
threaded!(
    threads_f32,
    f32,
    "values_f32.tsv",
    rm_mie_q_ext_f32,
    rm_mie_asymmetry_f32,
    rm_mie_amplitude_s1_f32,
    rm_mie_phase_function_f32,
    rm_mie_coefficients_f32
);
