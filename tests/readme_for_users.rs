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
    // Given the README, when headings are found, then the sections come in the planned order.
    let mut previous = 0;
    for heading in [
        "## Install",
        "## Quick start",
        "## Functions",
        "## Errors",
        "## Accuracy",
        "## Sources",
        "## Numbers with an uncertainty",
        "## Number types",
        "## Release notes",
        "## Help",
    ] {
        let at = position(heading);
        assert!(previous < at, "{heading} is out of order");
        previous = at;
    }
    let install = position("## Install");
    assert!(README[install..].contains("cargo add ricemath-mie"));
}

#[test]
fn languages_line_and_description_come_before_install() {
    // Given the README, when the text before Install is read, then it has the Languages line
    // and the plain description, in that order.
    let intro = &README[..position("## Install")];
    let languages = intro.find("**Languages:** ").unwrap();
    let plain = intro
        .find("calculates what happens when light meets a round particle")
        .unwrap();
    assert!(languages < plain);
    assert!(intro.contains("calculates Mie scattering"));
}

#[test]
fn other_languages_section_is_gone() {
    // Given the README, when it is searched, then the old Other languages section does not exist.
    assert!(!README.lines().any(|line| line == "## Other languages"));
}

#[test]
fn release_notes_have_dates_and_the_footer_has_the_licence() {
    // Given the README, when it is searched, then it has dated release notes and the footer.
    let notes = &README[position("## Release notes")..position("## Help")];
    assert!(notes.contains("Rust 0.1.2 (2026-12-14)"));
    assert!(notes.contains("Rust 0.1.1 (2026-12-08)"));
    assert!(notes.contains("Rust 0.1.0 (2026-12-08)"));
    assert!(notes.find("0.1.1").unwrap() < notes.find("0.1.0").unwrap());
    assert!(README.contains("https://justanyone.com"));
    assert!(README.contains("Copyright (c) 2026 Kevin J. Rice"));
    assert!(README.contains("MIT licence"));
    assert!(README.trim_end().ends_with("<!-- user-page -->"));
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
        "PLAN.md",
        "mutants",
        "fixture",
    ] {
        assert!(!README.contains(text), "README contains {text:?}");
    }
}

#[test]
fn every_link_is_absolute_or_inside_the_page() {
    // Given the README, when its links are read, then each is an absolute URL or a # link.
    for tail in README.split("](").skip(1) {
        let (link, _) = tail.split_once(')').unwrap();
        assert!(
            link.starts_with("https://github.com/ricemath/ricemath-mie/")
                || link.starts_with("https://justanyone.com")
                || link.starts_with('#'),
            "link {link:?}"
        );
    }
}
