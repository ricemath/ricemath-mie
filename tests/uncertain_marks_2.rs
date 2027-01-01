//! Regression checks for the three mean-efficiency uncertainty marks.
#![cfg(test)]

#[test]
fn named_functions_have_completed_uncertainty_marks() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("docs/number-forms").is_dir() {
        eprintln!("number-form lists are absent in the unpacked package");
        return;
    }
    for (module, name) in [
        ("efficiency", "mean_q_ext"),
        ("efficiency", "mean_q_sca"),
        ("efficiency", "mean_q_abs"),
    ] {
        let text = std::fs::read_to_string(root.join(format!("docs/number-forms/{module}.tsv")))
            .expect("module number-form list");
        let headings: Vec<_> = text.lines().next().unwrap().split('\t').collect();
        let reason = headings.iter().position(|h| *h == "reason").unwrap();
        let row = text
            .lines()
            .skip(1)
            .find(|line| line.split('\t').next() == Some(name))
            .unwrap_or_else(|| panic!("{module}::{name} is absent"));
        assert!(
            !row.split('\t').nth(reason).unwrap().contains("to do"),
            "{module}::{name}"
        );
    }
}
