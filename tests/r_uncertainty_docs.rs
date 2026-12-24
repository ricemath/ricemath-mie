//! The R page shows a plain call first, then a separate uncertainty section; the R package
//! binds every `_propagate` export and keeps a plain fast path.

use std::fs;

#[test]
fn r_page_documents_both_call_forms() {
    let page = fs::read_to_string("r/README.md").unwrap();
    let section = page.find("## Uncertainty").unwrap();
    let first_word = page.to_lowercase().find("uncertain");
    assert_eq!(
        first_word,
        Some(section + 3),
        "uncertainty wording only in its own section"
    );
    assert!(page.find("## Quick start").unwrap() < section);
    let body = &page[section..];
    assert!(body.contains("The plain calls do not change"));
    assert!(body.contains("| Call | Result |"));
}

#[test]
fn r_glue_binds_every_propagate_export() {
    let glue = fs::read_to_string("r/src/glue.c").unwrap();
    let header = fs::read_to_string("capi/include/ricemath_mie_uncertain.h").unwrap();
    let mut count = 0;
    for line in header.lines().filter(|l| l.contains("_propagate(")) {
        let name = line
            .split('(')
            .next()
            .unwrap()
            .split_whitespace()
            .last()
            .unwrap();
        assert!(glue.contains(&format!("{name},")), "{name} not bound");
        count += 1;
    }
    assert!(count >= 18);
}

#[test]
fn r_wrappers_keep_the_plain_path_and_add_no_imports() {
    let functions = fs::read_to_string("r/R/functions.R").unwrap();
    let desc = fs::read_to_string("r/DESCRIPTION").unwrap();
    assert!(!desc.contains("Imports"));
    for name in [
        "size_parameter",
        "relative_index",
        "rayleigh_q_ext",
        "anomalous_diffraction_q_abs",
    ] {
        let head = format!("{name} <- function(");
        let at = functions.find(&head).unwrap();
        let body = &functions[at..];
        let first_lines: Vec<&str> = body.lines().take(3).collect();
        assert!(
            first_lines[1].contains("is.object("),
            "{name}: fast-path check first"
        );
        assert!(
            first_lines[2].contains(".Call(C_rmr_"),
            "{name}: plain call kept"
        );
    }
    for name in ["mean_q_ext", "mean_q_sca", "mean_q_abs"] {
        let at = functions.find(&format!("{name} <- function(")).unwrap();
        assert!(
            functions[at..]
                .lines()
                .nth(1)
                .unwrap()
                .contains(".rm_plain_only")
        );
    }
}
