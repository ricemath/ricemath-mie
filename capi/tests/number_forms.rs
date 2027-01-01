//! The number forms of the C library: edge cases and the coverage of docs/number-forms.tsv.

use ricemath_mie_capi::{
    RM_MIE_INVALID_INPUT, RM_MIE_NO_VALUE, RmMieErrorDetail, RmRatio, rm_mie_cross_section_f32,
    rm_mie_error_kind, rm_mie_mass_extinction_coefficient_i64, rm_mie_size_parameter,
    rm_mie_size_parameter_i64, rm_mie_size_parameter_ratio,
};

const TWO_53: i64 = 9_007_199_254_740_992;

fn detail() -> RmMieErrorDetail {
    // SAFETY: the struct holds only numbers and arrays of numbers; zero is a valid value.
    unsafe { core::mem::zeroed() }
}

#[test]
fn an_integer_above_2_pow_53_is_an_error_and_2_pow_53_is_exact() {
    let (mut out, mut d) = (0.0_f64, detail());
    // SAFETY: the pointers are valid for one write.
    let code = unsafe { rm_mie_size_parameter_i64(TWO_53 + 1, 1, 1, &raw mut out, &raw mut d) };
    assert_eq!(rm_mie_error_kind(code), RM_MIE_INVALID_INPUT);
    let mut plain = 0.0_f64;
    // SAFETY: as above.
    let ok = unsafe { rm_mie_size_parameter_i64(TWO_53, 1, 1, &raw mut out, &raw mut d) };
    // SAFETY: as above; 2^53 is exact in `f64`.
    let ok_plain = unsafe {
        rm_mie_size_parameter(
            9_007_199_254_740_992.0,
            1.0,
            1.0,
            &raw mut plain,
            &raw mut d,
        )
    };
    assert_eq!((ok, ok_plain), (0, 0));
    assert_eq!(out, plain);
}

#[test]
fn a_ratio_with_denominator_0_is_an_error() {
    let (mut out, mut d) = (0.0_f64, detail());
    let zero = RmRatio { num: 1, den: 0 };
    let one = RmRatio { num: 1, den: 1 };
    // SAFETY: the pointers are valid for one write.
    let code = unsafe { rm_mie_size_parameter_ratio(one, zero, one, &raw mut out, &raw mut d) };
    assert_eq!(rm_mie_error_kind(code), RM_MIE_INVALID_INPUT);
    assert_eq!(code >> 8, 2, "the error names the second input");
}

#[test]
fn a_result_above_the_range_of_f32_is_an_error() {
    let (mut out, mut d) = (0.0_f32, detail());
    // SAFETY: the pointers are valid for one write.
    let code = unsafe { rm_mie_cross_section_f32(3.0e38, 3.0e38, &raw mut out, &raw mut d) };
    assert_ne!(code, 0);
    assert_eq!(out, 0.0, "an output is written only on code 0");
}

#[test]
fn an_exact_result_that_does_not_fit_in_a_ratio_is_an_error() {
    let (mut out, mut d) = (RmRatio { num: 0, den: 1 }, detail());
    // SAFETY: the pointers are valid for one write.
    let code =
        unsafe { rm_mie_mass_extinction_coefficient_i64(i64::MAX, 1, 1, &raw mut out, &raw mut d) };
    assert_ne!(code, 0);
    assert!([RM_MIE_NO_VALUE, RM_MIE_INVALID_INPUT].contains(&rm_mie_error_kind(code)));
    assert_eq!(out, RmRatio { num: 0, den: 1 });
}

/// The functions that have no ratio and integer form in C, each with the reason of the page.
const WITHOUT: [&str; 3] = ["mean_q_ext", "mean_q_sca", "mean_q_abs"];

#[test]
fn each_form_of_the_list_is_in_the_header_or_the_page_says_why_not() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let read =
        |p: &str| std::fs::read_to_string(root.join(p)).unwrap_or_else(|e| panic!("read {p}: {e}"));
    let (list, header, page) = (
        read("docs/number-forms.tsv"),
        read("capi/include/ricemath_mie.h"),
        read("docs/c-api.md"),
    );
    let mut checked = 0;
    for line in list.lines().skip(1) {
        let c: Vec<&str> = line.split('\t').collect();
        let (name, f32_col, ratio, integer) = (c[1], c[3], c[5], c[6]);
        let plain = format!("int32_t rm_mie_{name}(");
        if !header.contains(&plain) {
            continue; // no plain C function: the forms of the other libraries are not in this list
        }
        let has = |suffix: &str| header.contains(&format!("int32_t rm_mie_{name}_{suffix}("));
        for (col, suffix) in [(f32_col, "f32"), (ratio, "ratio"), (integer, "i64")] {
            let wanted = col != "-" && !(suffix == "i64" && integer == "no");
            if !wanted {
                continue;
            }
            checked += 1;
            if !has(suffix) {
                assert!(
                    WITHOUT.contains(&name) && page.contains(&format!("`rm_mie_{name}`")),
                    "{name}: the form {suffix} is missing and the page does not say why"
                );
            }
        }
    }
    assert!(checked > 100, "the test read the list");
}
