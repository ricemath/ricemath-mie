//! The Fortran page shows plain usage first, then a separate uncertainty section with both calls.

use std::fs;

#[test]
fn fortran_page_documents_both_call_forms() {
    let page = fs::read_to_string("fortran/README.md").expect("fortran/README.md");
    let section = page.find("## Uncertainty").expect("uncertainty section");
    let first_word = page.to_lowercase().find("uncertain");
    assert_eq!(
        first_word,
        Some(section + 3),
        "uncertainty wording only in its own section"
    );
    assert!(page.find("### size_parameter").expect("plain usage") < section);
    let body = &page[section..];
    assert!(body.contains("! plain call"));
    assert!(body.contains("! call with uncertainty"));
    assert!(body.contains("mie_note_text"));
    assert!(body.contains("The plain calls do not change"));
}

#[test]
fn fortran_module_binds_every_propagate_export() {
    let module = fs::read_to_string("fortran/src/ricemath_mie_uncertain.f90").expect("module");
    let header = fs::read_to_string("capi/include/ricemath_mie_uncertain.h").expect("header");
    for line in header.lines().filter(|l| l.contains("_propagate(")) {
        let name = line
            .split('(')
            .next()
            .unwrap()
            .split_whitespace()
            .last()
            .unwrap();
        assert!(
            module.contains(&format!("name=\"{name}\"")),
            "{name} not bound"
        );
    }
}
