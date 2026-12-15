//! README layout checks for the narrow crates.io column.

const README: &str = include_str!("../README.md");

/// Return each README line with the info string of the fenced block that holds it.
fn lines() -> Vec<(Option<&'static str>, &'static str)> {
    let mut fence = None;
    let mut found = Vec::new();
    for line in README.lines() {
        if let Some(info) = line.strip_prefix("```") {
            fence = if fence.is_some() { None } else { Some(info) };
        } else {
            found.push((fence, line));
        }
    }
    found
}

#[test]
fn tables_have_fewer_than_four_columns() {
    // Given the README, when every table row is listed, then none has four or more columns.
    for (fence, line) in lines() {
        if fence.is_none() && line.starts_with('|') {
            let columns = line.replace("\\|", "").matches('|').count() - 1;
            assert!(columns < 4, "{line}");
        }
    }
}

#[test]
fn input_list_items_keep_name_type_unit_meaning_and_limits() {
    // Given a former input table row, when the README is read, then one list item has its texts.
    let item = "- `x`: type `T`; unit dimensionless; dimensionless size parameter; \
                finite, from `2^-20` to `1e4`, inclusive.";
    assert!(README.lines().any(|line| line == item));
}

#[test]
fn rust_code_lines_are_at_most_72_characters() {
    // Given each Rust block or signature, when its lines are measured, then none exceeds 72.
    let mut measured = 0;
    for (fence, line) in lines() {
        if fence.is_some_and(|info| info.starts_with("rust")) {
            measured += 1;
            assert!(line.chars().count() <= 72, "{line}");
        }
    }
    assert!(measured > 0);
}
