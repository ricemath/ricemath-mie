//! The C release ships both headers: archive staging, symbol inventory, page order and scope.
use ricemath_mie_capi::*;
use std::fs;

fn read(path: &str) -> String {
    fs::read_to_string(format!("{}/../{path}", env!("CARGO_MANIFEST_DIR"))).unwrap_or_default()
}

/// Names of the `rm_mie_*` functions declared in a header.
fn declared(header: &str) -> Vec<String> {
    let mut v: Vec<String> = Vec::new();
    for line in header.lines() {
        if !(line.starts_with("int32_t ") || line.starts_with("const char *")) {
            continue;
        }
        if let Some(rest) = line.split("rm_mie_").nth(1) {
            let name = rest.split('(').next().unwrap_or("");
            v.push(format!("rm_mie_{name}"));
        }
    }
    v.sort();
    v
}

#[test]
fn workflow_stages_and_checks_both_headers() {
    let w = read(".github/workflows/c-release.yml");
    assert!(w.contains("LIB_HEADER: ricemath_mie.h"));
    assert!(w.contains("LIB_HEADER_UNCERTAIN: ricemath_mie_uncertain.h"));
    assert!(w.contains("cp capi/include/\"$LIB_HEADER_UNCERTAIN\" \"$package/include/\""));
    assert!(w.contains("grep -q \"include/$LIB_HEADER_UNCERTAIN\" listing.txt"));
    assert!(w.contains("capi/tests/measured.c"));
    assert!(w.contains("capi/tests/smoke.c"));
}

#[test]
fn headers_match_scope_and_each_other() {
    let plain = declared(&read("capi/include/ricemath_mie.h"));
    let unc = declared(&read("capi/include/ricemath_mie_uncertain.h"));
    let lib =
        read("capi/src/lib.rs") + &read("capi/src/measured.rs") + &read("capi/src/uncertain.rs");
    assert!(!plain.is_empty() && !unc.is_empty());
    for p in &plain {
        assert!(!unc.contains(p), "{p} declared in both headers");
        assert!(lib.contains(p.as_str()), "plain {p} has no export");
    }
    assert!(unc.contains(&"rm_mie_note_text".to_string()));
    for u in unc.iter().filter(|n| *n != "rm_mie_note_text") {
        assert!(
            u.ends_with("_u") || u.ends_with("_f32_u") || u.ends_with("_propagate"),
            "{u}"
        );
    }
    // Every measured name pairs with a plain function (or the plain f64 form) and an export.
    let scope = read("docs/uncertainty-scope.md");
    let mut stems = 0;
    for u in unc.iter().filter(|n| n.ends_with("_u")) {
        let stem = u.trim_end_matches("_f32_u").trim_end_matches("_u");
        let plain_name = if u.ends_with("_f32_u") {
            format!("{stem}_f32")
        } else {
            stem.to_string()
        };
        assert!(plain.contains(&plain_name), "no plain call for {u}");
        let fn_name = stem.trim_start_matches("rm_mie_");
        assert!(
            scope.contains(&format!("::{fn_name}`")),
            "{fn_name} is not in the scope document"
        );
        stems += 1;
        assert!(
            unc.contains(&format!("{stem}_propagate")),
            "{stem} has no _propagate"
        );
    }
    assert_eq!(
        stems,
        unc.iter().filter(|n| n.ends_with("_propagate")).count() * 2
    );
    // Every unc export is defined in the library sources.
    for u in &unc {
        let has = lib.contains(&format!("fn {u}"))
            || lib.contains(&format!("{u},"))
            || lib.contains(u.as_str());
        assert!(has, "{u} has no export");
    }
}

#[test]
fn binding_inventories_read_only_the_plain_header() {
    let gate = read("tools/gate.sh");
    for line in gate
        .lines()
        .filter(|l| l.contains("grep -oE") && l.contains("ricemath_mie"))
    {
        assert!(line.contains("capi/include/ricemath_mie.h"), "{line}");
    }
    assert!(!gate.contains("capi/include/ricemath_mie_uncertain.h | tr"));
}

#[test]
fn page_keeps_plain_part_first_and_new_section_last() {
    let page = read("docs/c-api.md");
    let at = page
        .find("\n## Numbers with an uncertainty\n")
        .expect("section");
    let foot = page
        .find("\n## Technical notes\n")
        .expect("technical notes");
    assert!(at < foot);
    let plain_part = &page[..at];
    assert!(plain_part.contains("## Help") && !plain_part.contains("## Technical notes"));
    let section = &page[at..foot];
    for word in [
        "std_dev",
        "note",
        "near_limit",
        "unavailable",
        "_propagate",
        "rm_mie_note_text",
    ] {
        assert!(section.contains(word), "{word}");
    }
    let side = section
        .find("| Plain call | Measured call |")
        .expect("table");
    let low = section
        .rfind("rm_mie_size_parameter_propagate")
        .expect("lower level");
    assert!(side < low);
    assert!(section.contains("standard deviation"));
    assert!(section.contains("same units"));
    assert!(page.trim_end().ends_with("<!-- user-page -->"));
}

#[test]
fn unavailable_status_leaves_output_unchanged() {
    let m = RmMeasuredComplex {
        re: RmMeasured {
            value: 1.5_f32,
            std_dev: 3e37,
        },
        im: RmMeasured {
            value: 0.1_f32,
            std_dev: 0.0,
        },
    };
    let n = RmMeasured {
        value: 0.01_f32,
        std_dev: 0.0,
    };
    let s = RmMeasuredOut {
        value: 7.0_f32,
        std_dev: 8.0,
        note: 9,
    };
    let mut o = RmMeasuredComplexOut { re: s, im: s };
    // SAFETY: `o` is a valid output slot and a null detail is allowed.
    let st = unsafe { rm_mie_relative_index_f32_u(m, n, &raw mut o, core::ptr::null_mut()) };
    assert_eq!(st & 255, 8);
    assert!(
        o.re.value.to_bits() == 7.0_f32.to_bits()
            && o.re.note == 9
            && o.im.value.to_bits() == 7.0_f32.to_bits()
            && o.im.note == 9
    );
}
