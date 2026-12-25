ok tests/ada_uncertainty_coverage.rs
//! Tests of `tools/ada_uncertainty_coverage.py` on small copies of the header and the Ada spec.
//!
//! Given a header with the three forms of one function and an Ada spec with none, the program lists
//! the function once and exits 0; with --check it exits 1; when the spec has the form it exits 0.

mod tool_present;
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
    let out = cmd.output().unwrap();
    (
        out.status.code().unwrap(),
        String::from_utf8(out.stdout).unwrap(),
    )
}

#[test]
fn missing_forms_are_listed_once_and_sorted() {
    if !tool_present::tool_present("python3", "--version") {
        return;
    }
    let (inc, ada) = setup("list", "package T is\n procedure Foo (A : Real);\nend T;\n");
    let (code, out) = run(&inc, &ada, false);
    assert_eq!(code, 0);
    assert_eq!(out, "bar\nfoo\n");
}

#[test]
fn check_mode_fails_on_a_missing_form_and_passes_when_complete() {
    if !tool_present::tool_present("python3", "--version") {
        return;
    }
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
    if !tool_present::tool_present("python3", "--version") {
        return;
    }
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

#[test]
fn no_ada_form_is_missing_and_check_passes() {
    if !tool_present::tool_present("python3", "--version") {
        return;
    }
    // Given the repository, When the program runs with --check, Then it exits 0 and lists no name.
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let (code, out) = run(&root.join("capi/include"), &root.join("ada"), true);
    assert_eq!((code, out.as_str()), (0, ""));
}

#[test]
fn each_exception_has_a_real_reason() {
    // Given the reasoned list, Then each reason is not empty and is not "not written yet".
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let text = fs::read_to_string(root.join("tools/ada_uncertainty_coverage.py")).unwrap();
    let start = text.find("REASONED = {").unwrap() + "REASONED = ".len();
    let end = start
        + text[start..]
            .find("\n}")
            .map_or(text[start..].find('}').unwrap() + 1, |i| i + 2);
    let body = &text[start..end];
    let header = fs::read_to_string(root.join("capi/include/ricemath_mie_uncertain.h")).unwrap();
    for line in body.lines().skip(1) {
        let t = line.trim();
        if t.is_empty() || t == "}" || t.starts_with('#') {
            continue;
        }
        let name = t.split('"').nth(1).unwrap();
        let reason = t.split('"').nth(3).unwrap_or("");
        assert!(
            header.contains(&format!("rm_mie_{name}")),
            "{name} not in the header"
        );
        assert!(!reason.trim().is_empty(), "{name} has no reason");
        assert!(!reason.to_lowercase().contains("not written yet"), "{name}");
    }
}

#[test]
fn second_half_has_forms() {
    if !tool_present::tool_present("python3", "--version") {
        return;
    }
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let (code, out) = run(&root.join("capi/include"), &root.join("ada"), false);
    assert_eq!(code, 0);
    for name in ["anomalous_diffraction_q_ext", "anomalous_diffraction_q_abs"] {
        assert!(!out.lines().any(|l| l == name), "{name} still missing");
    }
}
