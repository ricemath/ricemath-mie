//! Regression coverage for the C error-kind ABI and packed status codes.

use core::ffi::CStr;
use core::ptr;

use ricemath_mie_capi as capi;

fn check_kind(code: i32, kind: i32, name: &CStr) {
    assert_eq!(capi::rm_mie_error_kind(code), kind, "code {code}");
    let actual = capi::rm_mie_error_kind_name(code);
    assert!(!actual.is_null());
    // SAFETY: the export returns a static, nul-terminated C string.
    assert_eq!(unsafe { CStr::from_ptr(actual) }, name, "code {code}");
}

#[test]
fn every_kind_has_its_exact_numeric_value_and_c_name() {
    for (kind, name) in [
        (0, c"ok"),
        (1, c"invalid_input"),
        (2, c"no_value"),
        (3, c"null_pointer"),
        (4, c"panic"),
        (5, c"unknown_error"),
        (6, c"unknown"),
        (255, c"unknown"),
    ] {
        for high_bits in [0, 256, 512, 0x7fff_ff00, i32::MIN, -256] {
            check_kind(high_bits | kind, kind, name);
        }
    }
}

#[test]
fn every_low_byte_is_preserved_and_argument_bits_are_removed() {
    for kind in 0..=255 {
        for high_bits in [0, 256, 0x7fff_ff00, i32::MIN, -256] {
            assert_eq!(capi::rm_mie_error_kind(high_bits | kind), kind);
        }
    }
}

#[test]
fn exported_status_codes_match_core_results_and_preserve_outputs()
-> Result<(), Box<dyn core::error::Error>> {
    let sentinel = f64::from_bits(0x7ff8_0000_0000_1234);
    let mut out = sentinel;
    let mut detail =
        capi::fault_of(&ricemath_mie::Error::NoValue { reason: "dirty" }, &[]).detail();
    let core_error = ricemath_mie::physical::size_parameter(1.0, 0.0, 1.0)
        .err()
        .ok_or("zero wavelength must be rejected by the core")?;
    // SAFETY: out and detail are valid, aligned, disjoint writable objects.
    let code = unsafe { capi::rm_mie_size_parameter(1.0, 0.0, 1.0, &raw mut out, &raw mut detail) };
    assert_eq!(code, 513);
    assert_eq!(
        detail,
        capi::fault_of(&core_error, &["radius", "wavelength", "n_medium"]).detail()
    );
    check_kind(code, 1, c"invalid_input");
    assert_eq!(out.to_bits(), sentinel.to_bits());

    // SAFETY: a null out is permitted for validation; detail is a valid writable object.
    let code =
        unsafe { capi::rm_mie_size_parameter(1.0, 1.0, 1.0, ptr::null_mut(), &raw mut detail) };
    assert_eq!(code, 1027);
    check_kind(code, 3, c"null_pointer");
    assert_eq!(detail.code, code);
    assert_eq!(detail.set, 0);
    assert_eq!((detail.expected, detail.found, detail.index), (0, 0, 0));
    assert_eq!(detail.expected_value.to_bits(), 0);
    assert_eq!(detail.found_value.to_bits(), 0);

    // SAFETY: out and detail are valid, aligned, disjoint writable objects.
    let code = unsafe { capi::rm_mie_size_parameter(1.0, 1.0, 1.0, &raw mut out, &raw mut detail) };
    assert_eq!(code, 0);
    check_kind(code, 0, c"ok");
    let expected: f64 = ricemath_mie::physical::size_parameter(1.0, 1.0, 1.0)?;
    assert_eq!(out.to_bits(), expected.to_bits());
    assert_eq!(detail.code, 0);
    assert_eq!(detail.set, 0);
    assert!(
        detail
            .field
            .iter()
            .chain(&detail.reason)
            .all(|byte| *byte == 0)
    );
    Ok(())
}
