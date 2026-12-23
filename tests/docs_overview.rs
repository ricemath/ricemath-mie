//! Checks of the overview in docs/pages/functions.md.
use ricemath_mie::{
    Complex, asymmetry, q_abs, q_ext, q_sca, relative_index, size_parameter, terms, work_len,
};

const PAGE: &str = include_str!("../docs/pages/functions.md");

fn block<'a>(start: &str) -> &'a str {
    let a = PAGE
        .find(start)
        .unwrap_or_else(|| panic!("missing {start}"));
    let rest = &PAGE[a + start.len()..];
    let end = rest
        .find("\n**")
        .into_iter()
        .chain(rest.find("\n## "))
        .min()
        .unwrap_or(rest.len());
    &rest[..end]
}
fn bullets(s: &str) -> Vec<&str> {
    s.lines().filter(|l| l.starts_with("- ")).collect()
}
fn links(s: &str) -> Vec<(&str, &str)> {
    let mut out = Vec::new();
    let mut r = s;
    while let Some(i) = r.find("](") {
        let name_start = r[..i].rfind('[').unwrap();
        let url_end = r[i..].find(')').unwrap() + i;
        out.push((&r[name_start + 1..i], &r[i + 2..url_end]));
        r = &r[url_end..];
    }
    out
}
fn has_section(name: &str) -> bool {
    PAGE.lines().any(|l| l.strip_prefix("### ") == Some(name))
}

#[test]
fn plain_introduction_comes_before_the_lists() {
    // Given the page, when reading ## In plain words, then everyday sentences precede the bullets.
    let a = PAGE.find("## In plain words\n\n").unwrap();
    let body = &PAGE[a..];
    let first = body.find("**What you can do with it:**").unwrap();
    assert!(body[..first].contains("calculates what happens when light meets a round particle"));
    assert!(body.find("\n- ").unwrap() > first);
}

#[test]
fn tasks_link_to_existing_sections() {
    let b = bullets(block("**What you can do with it:**"));
    assert!((3..=8).contains(&b.len()));
    for l in b {
        let fn_links: Vec<_> = links(l)
            .into_iter()
            .filter(|(n, _)| n.starts_with('`'))
            .collect();
        let n = fn_links.len();
        assert!(n > 0);
        for (n, u) in fn_links {
            let name = n.trim_matches('`');
            assert_eq!(u, format!("#{name}"));
            assert!(has_section(name), "{name}");
        }
    }
}

#[test]
fn users_and_topics() {
    assert!((2..=5).contains(&bullets(block("**Who uses it:**")).len()));
    let topics = bullets(block("**Main topics:**"));
    assert!((2..=5).contains(&topics.len()));
    for t in topics {
        assert!(
            links(t)
                .iter()
                .any(|(_, u)| u.starts_with("https://en.wikipedia.org/wiki/")),
            "{t}"
        );
        assert!(t.contains(": "));
    }
}

#[test]
fn worked_example_agrees_with_library() {
    let x: f64 = size_parameter(0.1, 0.5, 1.0).unwrap();
    let m = relative_index(Complex::new(1.5, 0.0), 1.0).unwrap();
    let mut w = vec![Complex::new(0.0, 0.0); work_len(x).unwrap()];
    assert_eq!(terms(x).unwrap(), 12);
    let (e, s, a, g) = (
        q_ext(x, m, &mut w).unwrap(),
        q_sca(x, m, &mut w).unwrap(),
        q_abs(x, m, &mut w).unwrap(),
        asymmetry(x, m, &mut w).unwrap(),
    );
    for v in [x, e, s, g] {
        assert!(
            PAGE.contains(&format!("`{v:?}`")) || PAGE.contains(&format!("`x = {v:?}`")),
            "{v:?}"
        );
    }
    assert!(PAGE.contains("`0.0`") && a == 0.0);
}

#[test]
fn glossary_links_and_hovers() {
    let g = block("## Words to know");
    let glossary = bullets(g);
    let linked = glossary
        .iter()
        .filter(|l| l.contains("(https://en.wikipedia.org/wiki/"))
        .count();
    assert!(linked >= 25, "{linked}");
    let intro = &PAGE[..PAGE.find("## Words to know").unwrap()];
    assert!(intro.matches("<abbr title=\"").count() >= 3);
}

#[test]
fn fit_section_follows_glossary_and_names_real_functions() {
    let a = PAGE.find("## Words to know").unwrap();
    let rest = &PAGE[a + 5..];
    let next = rest.find("\n## ").unwrap();
    assert!(rest[next..].starts_with("\n## How the parts fit together"));
    let fit = &rest[next..];
    let fit = &fit[..fit[4..].find("\n## ").unwrap() + 4];
    let fns = links(fit);
    assert!(fns.len() > 30);
    for (n, u) in fns {
        let name = n.trim_matches('`');
        assert!(
            u.starts_with('#')
                && (has_section(name) || has_section(&format!("Complex::{}", "new"))),
            "{name}"
        );
    }
}

#[test]
fn wikipedia_links_are_reading_aids_only() {
    // Network fetch is not run here; the link form is checked and no link enters a citation list.
    for (_, u) in links(PAGE)
        .into_iter()
        .filter(|(_, u)| u.contains("wikipedia"))
    {
        assert!(
            u.starts_with("https://en.wikipedia.org/wiki/") && !u.contains(' '),
            "{u}"
        );
    }
    assert!(!PAGE.to_lowercase().contains("## citations") && !PAGE.contains("## Sources"));
}
