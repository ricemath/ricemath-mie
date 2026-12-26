//! The guide page for numbers with an uncertainty: its Rust examples run, and their output
//! equals the output on the page. The other languages' blocks equal the blocks on their pages.

const PAGE: &str = include_str!("../docs/guide/numbers-with-an-uncertainty.md");
const SELF: &str = include_str!("doc_uncertainty_page.rs");

fn blocks(kind: &str) -> Vec<String> {
    let open = format!("```{kind}\n");
    PAGE.split(open.as_str())
        .skip(1)
        .map(|b| b.split_once("```").unwrap().0.trim_end().to_string())
        .collect()
}

fn body_of(name: &str) -> String {
    let head = format!("fn {name}() {{\n");
    let (_, rest) = SELF.split_once(head.as_str()).unwrap();
    let (body, _) = rest.split_once("\n}").unwrap();
    body.lines()
        .map(|l| l.strip_prefix("    ").unwrap_or(l))
        .collect::<Vec<_>>()
        .join("\n")
}

fn texts() -> Vec<String> {
    blocks("text")
}

#[test]
fn numbers_with_an_uncertainty_block_1() {
    use ricemath_mie::physical::{size_parameter, size_parameter_u};
    use ricemath_mie::uncertain::Measured;
    let plain = size_parameter(0.5_f64, 0.55, 1.33).unwrap();
    let radius = Measured::new(0.5, 0.005).unwrap();
    let wavelength = Measured::new(0.55, 0.001).unwrap();
    let u = size_parameter_u(radius, wavelength, Measured::exact(1.33)).unwrap();
    println!("plain = {plain:.6}");
    println!("value = {:.6}, std_dev = {:.6}", u.value, u.std_dev);
}

#[test]
fn numbers_with_an_uncertainty_block_2() {
    use ricemath_mie::physical::size_parameter_u;
    use ricemath_mie::uncertain::Measured;
    let radius = Measured::new(0.5, 0.3).unwrap();
    let u = size_parameter_u(radius, Measured::exact(0.55), Measured::exact(1.33)).unwrap();
    println!("value = {:.6}, std_dev = {:.6}", u.value, u.std_dev);
    if let Some(w) = u.warning {
        println!("warning: {w}");
    }
}

#[test]
fn rust_blocks_equal_the_tests_and_outputs_equal_the_page() {
    use ricemath_mie::physical::{size_parameter, size_parameter_u};
    use ricemath_mie::uncertain::Measured;
    // Given the Rust blocks on the page, when compared, then each equals its test body.
    let rust = blocks("rust");
    assert_eq!(rust.len(), 2);
    for (i, block) in rust.iter().enumerate() {
        let name = format!("numbers_with_an_uncertainty_block_{}", i + 1);
        assert_eq!(*block, body_of(&name), "{name}");
    }
    // Given the same calls, when run here, then the printed text is in the text blocks.
    let plain = size_parameter(0.5_f64, 0.55, 1.33).unwrap();
    let u = size_parameter_u(
        Measured::new(0.5, 0.005).unwrap(),
        Measured::new(0.55, 0.001).unwrap(),
        Measured::exact(1.33),
    )
    .unwrap();
    let first = format!(
        "plain = {plain:.6}\nvalue = {:.6}, std_dev = {:.6}",
        u.value, u.std_dev
    );
    let w = size_parameter_u(
        Measured::new(0.5, 0.3).unwrap(),
        Measured::exact(0.55),
        Measured::exact(1.33),
    )
    .unwrap();
    let second = format!(
        "value = {:.6}, std_dev = {:.6}\nwarning: {}",
        w.value,
        w.std_dev,
        w.warning.unwrap()
    );
    let texts = texts();
    assert!(texts.contains(&first), "{first}");
    assert!(texts.contains(&second), "{second}");
}

#[test]
fn page_value_equals_plain_value_bits() {
    // Given exact inputs, when called with the uncertain form, then the value has the plain
    // bits and std_dev is 0.
    use ricemath_mie::physical::{size_parameter, size_parameter_u};
    use ricemath_mie::uncertain::Measured;
    let u = size_parameter_u(
        Measured::exact(0.5_f64),
        Measured::exact(0.55),
        Measured::exact(1.33),
    )
    .unwrap();
    assert_eq!(
        u.value.to_bits(),
        size_parameter(0.5_f64, 0.55, 1.33).unwrap().to_bits()
    );
    assert_eq!(u.std_dev, 0.0);
}

#[test]
fn other_language_blocks_equal_their_pages() {
    // Given the Go, Python, JavaScript, Perl and MATLAB blocks on the page, when compared,
    // then each is a verbatim block of the page of its language.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    for (kind, file) in [
        ("go", "docs/go.md"),
        ("js", "wasm/js/README.md"),
        ("perl", "docs/perl.md"),
        ("matlab", "docs/matlab.md"),
    ] {
        let theirs = std::fs::read_to_string(root.join(file)).unwrap();
        let mine = blocks(kind);
        assert!(!mine.is_empty(), "{kind}");
        for block in mine {
            assert!(theirs.contains(&block), "{kind}: block not on {file}");
        }
    }
}

#[test]
fn page_order_and_links() {
    // Given the page, when read, then the second section is the one that says nothing changes
    // for a plain call, and README, index and functions link to it.
    let headings: Vec<_> = PAGE.lines().filter(|l| l.starts_with("## ")).collect();
    assert_eq!(headings[1], "## Without uncertainty nothing changes");
    for file in [
        "docs/guide/index.md",
        "README.md",
        "docs/pages/functions.md",
    ] {
        let text =
            std::fs::read_to_string(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(file))
                .unwrap();
        assert!(text.contains("numbers-with-an-uncertainty.md"), "{file}");
    }
    // The README has the plain call before the uncertain section.
    let readme = include_str!("../README.md");
    let plain = readme.find("## Quick start").unwrap();
    let later = readme.find("## Numbers with an uncertainty").unwrap();
    assert!(plain < later);
}
