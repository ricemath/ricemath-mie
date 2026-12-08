//! README checks for Rust users: section order, install line and no repository-work text.

const README: &str = include_str!("../README.md");

fn position(heading: &str) -> usize {
    // Match the heading as a whole line, so that "## Install" does not match a longer heading.
    let mut offset = 0;
    for line in README.split_inclusive('\n') {
        if line.trim_end() == heading {
            return offset;
        }
        offset += line.len();
    }
    panic!("missing heading: {heading}");
}

#[test]
fn first_line_is_the_crate_name() {
    // Given the README, when the first line is read, then it is the crate name heading.
    assert_eq!(README.lines().next(), Some("# ricemath-mie"));
}

#[test]
fn install_example_and_citations_come_in_order() {
    // Given the README, when headings are found, then Install, Example and Citations come in order.
    let install = position("## Install");
    let example = position("## Example");
    let citations = position("## Citations and licence");
    assert!(install < example && example < citations);
    assert!(README[install..example].contains("cargo add ricemath-mie"));
}

#[test]
fn introduction_describes_the_crate() {
    // Given the README, when the text before Install is read, then it says what the crate calculates.
    let intro = &README[..position("## Install")];
    assert!(intro.contains("calculates Mie scattering"));
}

#[test]
fn no_repository_work_text() {
    // Given the README, when it is searched, then no factory, branch, owner or publish-state text occurs.
    for text in [
        "factory-progress",
        "Factory progress",
        "dev-0",
        "Commits main..",
        "owner",
        "Nothing is published",
        "publish = false",
        "path/to/",
        "ready for the",
    ] {
        assert!(!README.contains(text), "README contains {text:?}");
    }
}

#[test]
fn other_languages_follow_the_example_with_one_header_each() {
    // Given the README, when Other languages exists, then it follows Example and has each language.
    if !README.lines().any(|line| line == "## Other languages") {
        return;
    }
    let other = position("## Other languages");
    assert!(position("## Example") < other);
    let mut previous = other;
    for (heading, document) in [
        ("### Python", "docs/python.md"),
        ("### C", "docs/c-api.md"),
        ("### WebAssembly and JavaScript", "docs/wasm.md"),
        ("### Go", "docs/go.md"),
        ("### Perl", "docs/perl.md"),
        ("### Excel (Office add-in)", "docs/excel.md"),
        ("### Excel (XLL add-in)", "docs/excel-xll.md"),
        ("### MATLAB and Octave", "docs/matlab.md"),
    ] {
        let start = position(heading);
        assert!(previous < start, "{heading} is out of order");
        let rest = &README[start + heading.len()..];
        let section = &rest[..rest.find("\n#").unwrap_or(rest.len())];
        assert!(
            section.contains("Status: complete, not yet published.")
                || section.contains("Status: partial."),
            "{heading}: status"
        );
        assert!(
            section.contains(&format!("]({document})")),
            "{heading}: link"
        );
        previous = start;
    }
}
