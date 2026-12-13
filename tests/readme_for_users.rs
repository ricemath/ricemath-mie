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
fn sections_come_in_order() {
    // Given the README, when headings are found, then they come in the page order.
    let order = [
        "## Install",
        "## Quick start",
        "## Functions",
        "## Errors",
        "## Number types",
        "## Accuracy",
        "## Sources",
        "## Release notes",
        "## Help",
    ];
    let mut previous = 0;
    for heading in order {
        let at = position(heading);
        assert!(previous <= at, "{heading} is out of order");
        previous = at;
    }
    let install = position("## Install");
    let quick = position("## Quick start");
    assert!(README[install..quick].contains("cargo add ricemath-mie"));
    assert!(!README.lines().any(|line| line == "## Other languages"));
}

#[test]
fn start_has_the_languages_line_and_the_plain_description() {
    // Given the README, when the text before Install is read, then the Languages line comes
    // first and a plain description of the library follows it.
    let intro = &README[..position("## Install")];
    assert!(intro.contains("\n**Languages:** "));
    assert!(intro.find("**Languages:**") < intro.find("This library calculates"));
    assert!(intro.contains("calculates what happens when light meets a round particle"));
}

#[test]
fn release_notes_have_dates_and_the_footer_is_present() {
    // Given the README, when it is searched, then it has dated release notes and the footer.
    let notes = &README[position("## Release notes")..];
    assert!(notes.contains("Rust 0.1.1 (2026-12-08)"));
    assert!(notes.find("Rust 0.1.1") < notes.find("Rust 0.1.0"));
    assert!(README.contains("[justanyone.com](https://justanyone.com)"));
    assert!(README.contains("Copyright (c) 2026 Kevin J. Rice. Licensed under"));
    assert!(README.contains("<!-- user-page -->"));
    assert!(!README.contains("| Progress |") && !README.contains("not yet published"));
}

#[test]
fn every_function_section_has_its_fields() {
    // Given the README, when each function section is read, then it has every field.
    let functions = README.split("\n### `").skip(1);
    let mut count = 0;
    for section in functions {
        let name = section.split('`').next().unwrap();
        let end = section.find("\n## ").unwrap_or(section.len());
        let section = &section[..end];
        for label in [
            "- **In plain words:**",
            "- **Call:**",
            "- **Inputs:**",
            "- **Result:**",
            "- **Errors:**",
            "- **Example:**",
            "- **Method:**",
        ] {
            assert!(section.contains(label), "{name}: {label}");
        }
        count += 1;
    }
    assert!(count >= 60, "{count} sections");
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
