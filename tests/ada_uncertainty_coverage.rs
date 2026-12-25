//! Tests of `tools/ada_uncertainty_coverage.py` on small copies of the header and the Ada spec.
//!
//! Given a header with the three forms of one function and an Ada spec with none, the program lists
//! the function once and exits 0; with --check it exits 1; when the spec has the form it exits 0.

use std::fs;
use std::path::PathBuf;
use std::process::Command;

fn setup(tag: &str, ada_spec: &str) -> (PathBuf, PathBuf) {
    let base = std::env::temp_dir().join(format!("rm_cov_{}_{}", tag, std::process::id()));
    let inc = base.join("include");
    let ada = base.join("ada");
    fs::create_dir_all(&inc).unwrap();
    fs::create_dir_all(&ada).unwrap();
    fs::write(
        inc.join("t.h"),
        "int32_t rm_mie_foo_u(rm_measured a, rm_measured_out *o);\n\
         int32_t rm_mie_foo_f32_u(rm_measured_f32 a, rm_measured_out_f32 *o);\n\
         int32_t rm_mie_foo_propagate(const double *v, double *o);\n\
         int32_t rm_mie_bar_propagate(const double *v, double *o);\n",
    )
    .unwrap();
    fs::write(ada.join("ricemath_mie-t.ads"), ada_spec).unwrap();
    (inc, ada)
}

fn run(inc: &PathBuf, ada: &PathBuf, check: bool) -> (i32, String) {
    let mut cmd = Command::new("python3");
    cmd.arg("-I").arg(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tools/ada_uncertainty_coverage.py"
    ));
    if check {
        cmd.arg("--check");
    }
    cmd.arg("--include-dir").arg(inc).arg("--ada-dir").arg(ada);
    let out = cmd.output().expect("python3 runs");
    (
        out.status.code().unwrap(),
        String::from_utf8(out.stdout).unwrap(),
    )
}

#[test]
fn missing_forms_are_listed_once_and_sorted() {
    let (inc, ada) = setup("list", "package T is\n procedure Foo (A : Real);\nend T;\n");
    let (code, out) = run(&inc, &ada, false);
    assert_eq!(code, 0);
    assert_eq!(out, "bar\nfoo\n");
}

#[test]
fn check_mode_fails_on_a_missing_form_and_passes_when_complete() {
    let (inc, ada) = setup(
        "check",
        "package T is\n procedure Foo (A : Real);\nend T;\n",
    );
    let (code, out) = run(&inc, &ada, true);
    assert_eq!(code, 1);
    assert_eq!(out, "bar\nfoo\n");
    let spec = "package T is\n procedure Foo (A : U.Measured; R : out Output);\n\
                procedure Bar\n   (A : U.Measured;\n    R : out Output);\nend T;\n";
    let (inc, ada) = setup("full", spec);
    let (code, out) = run(&inc, &ada, true);
    assert_eq!((code, out.as_str()), (0, ""));
}

#[test]
fn first_half_of_the_missing_list_has_forms() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let inc = root.join("capi/include");
    let ada = root.join("ada");
    let (code, out) = run(&inc, &ada, false);
    assert_eq!(code, 0);
    for name in [
        "cross_section",
        "efficiency_from_cross_section",
        "henyey_greenstein_phase",
        "henyey_greenstein_sample",
    ] {
        assert!(!out.lines().any(|l| l == name), "{name} still missing");
    }
}
