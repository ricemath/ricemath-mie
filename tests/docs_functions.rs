ok tests/docs_functions.rs
//! Given/When/Then checks for the function guide; no network or new dependencies.
mod tool_present;
use std::{path::Path, process::Command};

const PAGE: &str = include_str!("../docs/pages/functions.md");

fn sections() -> Vec<(&'static str, &'static str)> {
    sections_of(PAGE)
}

/// The sections that existed before the uncertain forms: their contracts are pinned.
fn plain_sections() -> Vec<(&'static str, &'static str)> {
    sections_of(
        PAGE.split("\n## Numbers with an uncertainty")
            .next()
            .unwrap(),
    )
}

fn sections_of(page: &'static str) -> Vec<(&'static str, &'static str)> {
    page.split("\n### ")
        .skip(1)
        .map(|s| {
            let (name, body) = s.split_once('\n').unwrap();
            (name, body.split("\n## ").next().unwrap())
        })
        .collect()
}

fn field<'a>(body: &'a str, label: &str) -> &'a str {
    let marker = format!("**{label}:**");
    body.split_once(&marker)
        .unwrap_or_else(|| panic!("missing {label}"))
        .1
        .split("**")
        .next()
        .unwrap()
        .split("\n---")
        .next()
        .unwrap()
        .trim()
}

fn anchor(name: &str) -> String {
    name.replace(':', "").to_lowercase()
}

#[test]
fn preserve_function_contracts_and_translations() {
    // Given the original contracts, when additions are ignored, then every field is unchanged.
    let mut hash = 0xcbf2_9ce4_8422_2325_u64;
    for (name, body) in plain_sections() {
        for value in core::iter::once(name).chain(
            [
                "In plain words",
                "Inputs",
                "Result",
                "It fails when",
                "Method",
            ]
            .map(|label| field(body, label)),
        ) {
            for byte in value
                .split_whitespace()
                .collect::<Vec<_>>()
                .join(" ")
                .bytes()
                .chain(*b"\n")
            {
                hash = (hash ^ u64::from(byte)).wrapping_mul(0x100_0000_01b3);
            }
        }
    }
    assert_eq!(hash, 0xd373_85a6_6004_2e08, "a public contract changed");
    if !tool_present::tool_present("python3", "--version") {
        return;
    }
    // The existing checker compares all language pages with the shared plain paragraphs.
    let output = Command::new("python3")
        .args(["-I", "tools/check_pages.py"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stdout)
    );
}

#[test]
fn explain_every_result_and_method() {
    // Given each function, when reading after its plain paragraph, then detail and fit precede inputs.
    for (name, body) in sections() {
        let plain = body.find("**In plain words:**").unwrap();
        let detail = body
            .find("**More detail:**")
            .unwrap_or_else(|| panic!("{name}: detail"));
        let fit = body
            .find("**How it fits:**")
            .unwrap_or_else(|| panic!("{name}: fit"));
        let inputs = body.find("**Inputs:**").unwrap();
        assert!(plain < detail && detail < fit && fit < inputs, "{name}");
        let text = field(body, "More detail");
        let sentences: Vec<_> = text.lines().filter(|l| !l.trim().is_empty()).collect();
        assert!((2..=6).contains(&sentences.len()), "{name}: {text}");
        assert!(sentences.iter().all(|l| l.ends_with('.')), "{name}");
        assert!(
            text.contains("https://en.wikipedia.org/wiki/"),
            "{name}: method link"
        );
    }
}

#[test]
fn connect_related_functions() {
    // Given every fit paragraph, when following its links, then another function exists at each target.
    let sections = sections();
    for (name, body) in &sections {
        let fit = field(body, "How it fits");
        assert!((1..=3).contains(&fit.lines().count()), "{name}");
        let targets: Vec<_> = fit
            .split("](#")
            .skip(1)
            .map(|s| s.split(')').next().unwrap())
            .collect();
        assert!(!targets.is_empty(), "{name}");
        for target in targets {
            assert!(
                sections
                    .iter()
                    .any(|(other, _)| other != name && anchor(other) == target),
                "{name}: broken or self link {target}"
            );
        }
    }
}

#[test]
fn complete_terminology_coverage() {
    // Given added numerical vocabulary, when the glossary is read, then definitions and reading links exist.
    let glossary = PAGE
        .split_once("## Words to know\n")
        .unwrap()
        .1
        .split("\n## ")
        .next()
        .unwrap();
    for term in [
        "Logarithmic derivative",
        "Riccati-Bessel functions",
        "Multipole",
        "Optical theorem",
        "Cumulative distribution",
        "Inverse transform sampling",
        "Taylor series",
        "Cancellation",
        "Overflow",
        "Underflow",
        "NaN",
        "Hypotenuse",
        "Round to nearest, ties to even",
        "Batch",
        "Lane",
        "SIMD",
    ] {
        let entry = glossary
            .lines()
            .find(|line| line.contains(&format!("[{term}]")))
            .unwrap_or_else(|| panic!("missing glossary definition: {term}"));
        assert!(entry.contains("https://en.wikipedia.org/wiki/"), "{term}");
        assert!(entry.contains(":** "), "{term}");
    }
    assert!(PAGE.contains("<abbr title=\""));
}

#[test]
fn safe_self_contained_drawings() {
    if !tool_present::tool_present("python3", "--version") {
        return;
    }
    // Given the drawings, when parsed as XML, then accessibility and local-only content are enforced.
    let script = r"
import xml.etree.ElementTree as ET
from pathlib import Path
images = list(Path('docs/images').glob('*.svg'))
assert 1 <= len(images) <= 4
for path in images:
    assert path.stat().st_size <= 40 * 1024
    text = path.read_text()
    assert '<!DOCTYPE' not in text and '<!ENTITY' not in text
    root = ET.fromstring(text)
    assert root.tag == '{http://www.w3.org/2000/svg}svg'
    assert root.attrib.get('role') == 'img'
    ids = {e.get('id'): e for e in root.iter() if e.get('id')}
    assert all(i in ids for i in root.attrib['aria-labelledby'].split())
    for tag in ('title', 'desc'):
        assert any(e.tag.endswith('}' + tag) and (e.text or '').strip() for e in root)
    for e in root.iter():
        tag = e.tag.rsplit('}', 1)[-1]
        assert tag in {'svg', 'title', 'desc', 'rect', 'g', 'text', 'path', 'circle', 'line', 'polyline'}
        for key, value in e.attrib.items():
            assert not key.lower().startswith('on')
            assert not key.endswith('href') and 'url(' not in value and '@' not in value
        if tag == 'text':
            assert float(e.attrib['font-size']) >= 12
    assert 'illustration, not to scale' in text
print('SVG XML, accessibility, size and self-containment: OK')
";
    let output = Command::new("python3")
        .args(["-I", "-c", script])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn readable_and_accurate_illustrations() {
    // Given the diagram, when embedded on either page theme, then its opaque canvas preserves contrast.
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let images = std::fs::read_dir(root.join("docs/images")).unwrap();
    for entry in images {
        let path = entry.unwrap().path();
        if path.extension().is_some_and(|ext| ext == "svg") {
            let svg = std::fs::read_to_string(&path).unwrap();
            assert!(svg.contains("fill=\"#ffffff\""));
            assert!(svg.contains("fill=\"#172b4d\""));
            let name = path.file_name().unwrap().to_str().unwrap();
            let link = format!("](../images/{name})");
            let reference = PAGE.lines().find(|line| line.contains(&link)).unwrap();
            assert!(reference.starts_with("![") && reference.find(']').unwrap() > 35);
        }
    }
}

#[test]
fn documentation_consistency() {
    // Given the guide, when all local section links are followed, then every destination exists.
    let anchors: Vec<_> = PAGE
        .lines()
        .filter(|line| line.starts_with("##"))
        .map(|line| anchor(line.trim_start_matches('#').trim()).replace(' ', "-"))
        .collect();
    for target in PAGE
        .split("](#")
        .skip(1)
        .map(|s| s.split(')').next().unwrap())
    {
        assert!(anchors.iter().any(|a| a == target), "broken link: {target}");
    }
}
