//! The COBOL page shows plain usage first, then a separate uncertainty section; the copybook has
//! one -U entry for each propagate export, and the gate builds and runs the programs.

use std::fs;

#[test]
fn cobol_page_documents_both_call_forms() {
    let page = fs::read_to_string("cobol/README.md").unwrap();
    let section = page.find("## Uncertainty").unwrap();
    let first_word = page.to_lowercase().find("uncertain");
    assert!(
        first_word.is_some_and(|p| p > section),
        "uncertainty wording only in its own section"
    );
    assert!(page.find("### size_parameter").unwrap() < section);
    let body = &page[section..];
    assert!(body.contains("*> plain call"));
    assert!(body.contains("*> call with uncertainty"));
    assert!(body.contains("rm_mie_note_text"));
    assert!(body.contains("The plain calls do not change"));
}

#[test]
fn cobol_copybook_has_a_u_entry_for_every_propagate_export() {
    let copy = fs::read_to_string("cobol/copy/RMUNCERT.cpy").unwrap();
    let header = fs::read_to_string("capi/include/ricemath_mie_uncertain.h").unwrap();
    let mut n = 0;
    for line in header.lines().filter(|l| l.contains("_propagate(")) {
        let name = line
            .split('(')
            .next()
            .unwrap()
            .split_whitespace()
            .last()
            .unwrap();
        assert!(
            copy.contains(&format!("\"{name}\"")),
            "{name} lacks a -U entry"
        );
        let item = name
            .trim_start_matches("rm_mie_")
            .trim_end_matches("_propagate")
            .replace('_', "-")
            .to_uppercase();
        assert!(
            copy.contains(&format!("RM-{item}-U ")),
            "RM-{item}-U missing"
        );
        n += 1;
    }
    assert_eq!(n, 18);
}

#[test]
fn gate_builds_the_cobol_uncertainty_programs() {
    let gate = fs::read_to_string("tools/gate.sh").unwrap();
    assert!(gate.contains("test/uncertainty"));
    assert!(gate.contains("example/uncertain"));
    let test = fs::read_to_string("cobol/test/uncertainty.cob").unwrap();
    assert!(test.contains("uncertain_reference.tsv"));
    assert!(test.contains("rm_mie_note_text"));
}
