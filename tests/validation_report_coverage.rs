//! Every documented function is in `docs/validation-report.json` or in `NOT_IN_REPORT`.
//!
//! Given the function sections of `docs/pages/functions.md`, when they are compared with the
//! report, then each one is in the report or in the list with a reason, and no name is in both.

const REPORT: &str = include_str!("../docs/validation-report.json");
const PAGE: &str = include_str!("../docs/pages/functions.md");
const README: &str = include_str!("../README.md");

/// Functions with a section on the page and no reference rows in the report.
/// The `_u` and `_propagate` variants and the `Complex::` and `Float::` methods are not
/// listed: they are not scored against reference rows and are tested in their own files.
const NOT_IN_REPORT: &[(&str, &str)] = &[(
    "batch_kernel",
    "returns the name of a kernel; no reference rows, checked by tests/batch.rs",
)];

fn report_names() -> Vec<&'static str> {
    let mut names: Vec<&str> = REPORT
        .lines()
        .filter_map(|l| l.split("\"name\":\"").nth(1))
        .filter_map(|l| l.split('"').next())
        .collect();
    names.dedup();
    names
}

fn documented() -> Vec<&'static str> {
    PAGE.lines()
        .filter_map(|l| l.strip_prefix("### "))
        .map(str::trim)
        .filter(|n| !n.contains("::") && !n.ends_with("_u") && !n.ends_with("_propagate"))
        .collect()
}

#[test]
fn each_documented_function_is_in_the_report_or_listed_with_a_reason() {
    let (report, listed) = (report_names(), NOT_IN_REPORT);
    let docs = documented();
    assert!(docs.len() > 40, "page headings not found: {}", docs.len());
    for name in docs {
        let in_list = listed.iter().any(|(n, _)| *n == name);
        assert!(
            report.contains(&name) || in_list,
            "{name} is neither in the report nor in NOT_IN_REPORT"
        );
    }
}

#[test]
fn a_name_in_both_places_is_an_error() {
    let report = report_names();
    for (name, reason) in NOT_IN_REPORT {
        assert!(!reason.is_empty(), "{name}: no reason");
        assert!(
            !report.contains(name),
            "{name} is in the report and in NOT_IN_REPORT"
        );
    }
}

#[test]
fn readme_count_of_report_functions_is_true() {
    let report = report_names();
    let line = README
        .lines()
        .find(|l| l.contains("[The validation report]"))
        .unwrap_or_default();
    assert!(
        line.contains(&format!("covers {} functions", report.len())),
        "{line}"
    );
    assert!(
        line.contains(&format!("{} entries", REPORT.matches("\"name\"").count())),
        "{line}"
    );
}
