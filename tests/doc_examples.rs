//! Executable README and guide examples, with documentation consistency checks.

#[test]
fn readme_block_1() {
    use ricemath_mie::{Complex, cross_section, q_ext, size_parameter, work_len};
    let radius = 100e-9_f64; // metres
    let wavelength = 550e-9; // vacuum wavelength, metres
    let x = size_parameter(radius, wavelength, 1.0).unwrap();
    let m = Complex::new(1.5, 0.0); // sphere index relative to the medium
    let mut work = vec![Complex::default(); work_len(x).unwrap()];
    let extinction = q_ext(x, m, &mut work).unwrap();
    let area = cross_section(extinction, radius).unwrap();
    assert!(extinction.is_finite() && area > 0.0);
    println!("Q_ext = {extinction}, extinction cross section = {area} m^2");
}

#[test]
fn readme_sections_and_complete_root_function_index() {
    // Given the root exports, when reading the README, then every function has one row.
    let readme = include_str!("../README.md");
    let mut remainder = readme;
    for heading in [
        "## Install",
        "## Quick start",
        "## Functions",
        "## Errors",
        "## Number types",
        "## Accuracy",
        "## Sources",
        "## Release notes",
        "## Help",
    ] {
        let (_, after) = remainder.split_once(heading).unwrap();
        remainder = after;
    }
    let root = include_str!("../src/lib.rs");
    for line in root
        .lines()
        .skip_while(|line| !line.contains("Root-level re-exports"))
        .filter(|line| line.starts_with("pub use "))
    {
        let (_, names) = line.split_once("::").unwrap();
        for name in names
            .split(['{', '}', ',', ';', ' '])
            .filter(|name| !name.is_empty())
        {
            assert_eq!(readme.matches(&format!("| [`{name}`](#")).count(), 1);
            assert_eq!(readme.matches(&format!("### `{name}`\n")).count(), 1);
        }
    }
}

#[test]
fn package_and_repository_metadata_fit_discovery_limits() {
    // Given discovery metadata, when checked, then descriptions and lists fit their limits.
    assert!(env!("CARGO_PKG_DESCRIPTION").len() <= 200);
    let manifest = include_str!("../Cargo.toml");
    let keywords = string_array(manifest, "keywords");
    assert!(!keywords.is_empty() && keywords.len() <= 5);
    for category in string_array(manifest, "categories") {
        assert!(["science", "mathematics", "no-std"].contains(&category));
    }
    let metadata = include_str!("../docs/metadata.toml");
    let description = metadata
        .strip_prefix("description = \"")
        .unwrap()
        .split('"')
        .next()
        .unwrap();
    assert!(!description.is_empty() && description.len() <= 350);
    for (field, minimum, maximum) in [("topics", 1, 20), ("search_phrases", 10, 20)] {
        let values = string_array(metadata, field);
        assert!((minimum..=maximum).contains(&values.len()), "{field}");
        for value in values {
            assert_ne!(value, "");
            if field == "topics" {
                assert!(
                    value
                        .bytes()
                        .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'-')
                );
            }
        }
    }
}

fn string_array<'a>(source: &'a str, field: &str) -> Vec<&'a str> {
    let marker = format!("{field} = [");
    let (_, rest) = source.split_once(&marker).unwrap();
    let (array, _) = rest.split_once(']').unwrap();
    array.split('"').skip(1).step_by(2).collect()
}

#[test]
fn guide_examples_match_executable_tests() {
    // Given each guide, when extracting Rust blocks, then its executable test is identical.
    let tests = include_str!("doc_examples.rs");
    for page in [
        "mie-scattering-efficiencies",
        "asymmetry-and-radiation-pressure",
        "mie-coefficients-and-work-slices",
        "scattering-amplitudes",
        "mueller-matrix-elements",
        "phase-function-and-polarization",
        "rayleigh-small-sphere-efficiencies",
        "size-parameter-relative-index-and-cross-section",
    ] {
        let path = format!("{}/docs/guide/{page}.md", env!("CARGO_MANIFEST_DIR"));
        let guide = std::fs::read_to_string(path).unwrap();
        assert!(guide.lines().count() <= 70, "{page}");
        for heading in [
            "## Compute",
            "## Inputs",
            "## Handle errors",
            "## Accuracy",
            "## Pitfalls",
            "## Related",
        ] {
            assert!(guide.contains(heading), "{page}: {heading}");
        }
        let blocks: Vec<_> = guide.split("```rust\n").skip(1).collect();
        assert_eq!(blocks.len(), 1, "{page}");
        for (index, block) in blocks.iter().enumerate() {
            let (example, _) = block.split_once("```").unwrap();
            let name = format!("fn {}_block_{}() {{\n", page.replace('-', "_"), index + 1);
            let (_, body) = tests.split_once(&name).unwrap();
            let (body, _) = body.split_once("\n}").unwrap();
            let body = body
                .lines()
                .map(|line| line.strip_prefix("    ").unwrap_or(line))
                .collect::<Vec<_>>()
                .join("\n");
            assert_eq!(example.trim_end(), body, "{page}");
        }
    }
}

#[test]
fn asymmetry_and_radiation_pressure_block_1() {
    use ricemath_mie::{Complex, asymmetry, q_pr, work_len};
    let x = 1.0_f64; // dimensionless size parameter
    let m = Complex::new(1.5, 0.01); // dimensionless relative refractive index
    let mut work = vec![Complex::default(); work_len(x).unwrap()];
    let g = asymmetry(x, m, &mut work).unwrap();
    let pressure = q_pr(x, m, &mut work).unwrap();
    assert!((-1.0..=1.0).contains(&g) && pressure.is_finite());
    println!("g={g}, Q_pr={pressure} (both dimensionless)");
}

#[test]
fn mie_coefficients_and_work_slices_block_1() {
    use ricemath_mie::{Complex, coefficients, q_sca, terms, work_len};
    let x = 1.0_f64; // dimensionless size parameter
    let m = Complex::new(1.5, 0.0); // dimensionless relative refractive index
    let n = terms(x).unwrap();
    let mut a = vec![Complex::default(); n];
    let mut b = vec![Complex::default(); n];
    let count = coefficients(x, m, &mut a, &mut b).unwrap();
    let mut work = vec![Complex::default(); work_len(x).unwrap()];
    let scattering = q_sca(x, m, &mut work).unwrap();
    assert_eq!(count, n);
    assert!(a[0].is_finite() && b[0].is_finite() && scattering.is_finite());
    println!(
        "terms={count}, a_1={:?}, b_1={:?}, Q_sca={scattering}",
        a[0], b[0]
    );
}

#[test]
fn mie_scattering_efficiencies_block_1() {
    use ricemath_mie::{Complex, q_abs, q_back, q_ext, q_sca, work_len};
    let x = 1.0_f64; // dimensionless size parameter
    let m = Complex::new(1.5, 0.01); // dimensionless relative refractive index
    let mut work = vec![Complex::default(); work_len(x).unwrap()];
    let extinction = q_ext(x, m, &mut work).unwrap();
    let scattering = q_sca(x, m, &mut work).unwrap();
    let absorption = q_abs(x, m, &mut work).unwrap();
    let backscatter = q_back(x, m, &mut work).unwrap();
    assert!(extinction.is_finite() && scattering.is_finite());
    assert!(absorption.is_finite() && backscatter.is_finite());
    println!("Q_ext={extinction}, Q_sca={scattering}, Q_abs={absorption}, Q_back={backscatter}");
}

#[test]
fn scattering_amplitudes_block_1() {
    use ricemath_mie::{Complex, amplitude_s1, amplitude_s2, work_len};
    let x = 1.0_f64; // dimensionless size parameter
    let m = Complex::new(1.5, 0.01); // dimensionless relative refractive index
    let mu = 0.0; // cos(theta), dimensionless; theta = pi/2 radians
    let mut work = vec![Complex::default(); work_len(x).unwrap()];
    let s1 = amplitude_s1(x, m, mu, &mut work).unwrap();
    let s2 = amplitude_s2(x, m, mu, &mut work).unwrap();
    assert!(s1.is_finite() && s2.is_finite());
    println!("S1={s1:?}, S2={s2:?} (dimensionless complex amplitudes)");
}

#[test]
fn readme_and_guide_links_resolve_and_index_covers_tasks() {
    // Given README guide links, when checked, then each has a page and an index entry.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let readme = std::fs::read_to_string(root.join("README.md")).unwrap();
    let index = std::fs::read_to_string(root.join("docs/guide/index.md")).unwrap();
    assert!(index.contains("## Which function do I need?"));
    let base = "https://github.com/ricemath/ricemath-mie/blob/main/";
    for tail in readme.split(&format!("]({base}docs/guide/")).skip(1) {
        let (page, _) = tail.split_once(')').unwrap();
        if page != "index.md" {
            assert!(index.contains(&format!("]({page})")), "{page}");
        }
    }
    // Given the README, when following links, then each is a `#` link to a heading or an
    // absolute link to a file of the repository that exists.
    for tail in readme.split("](").skip(1) {
        let (link, _) = tail.split_once(')').unwrap();
        if let Some(anchor) = link.strip_prefix('#') {
            assert!(!anchor.is_empty());
        } else if let Some(path) = link.strip_prefix(base) {
            assert!(root.join(path.split('#').next().unwrap()).exists(), "{link}");
        } else {
            assert!(link.starts_with("https://"), "{link}");
        }
    }
    // Given every guide, when following links, then targets stay in the repo and exist.
    // Given README and every guide, when following links, then targets stay in the repo and exist.
    let mut pages = Vec::new();
    pages.extend(
        std::fs::read_dir(root.join("docs/guide"))
            .unwrap()
            .map(|entry| entry.unwrap().path())
            .filter(|path| path.extension().is_some_and(|ext| ext == "md")),
    );
    for page in pages {
        let source = std::fs::read_to_string(&page).unwrap();
        for tail in source.split("](").skip(1) {
            let (link, _) = tail.split_once(')').unwrap();
            let target = link.split('#').next().unwrap();
            let path = if target.is_empty() {
                page.clone()
            } else {
                page.parent().unwrap().join(target)
            };
            let resolved = path
                .canonicalize()
                .unwrap_or_else(|error| panic!("{}: {link}: {error}", page.display()));
            assert!(resolved.starts_with(root), "{}: {link}", page.display());
        }
    }
}

#[test]
fn mueller_matrix_elements_block_1() {
    use ricemath_mie::{Complex, mueller_s11, mueller_s12, mueller_s33, mueller_s34, work_len};
    let x = 1.0_f64; // dimensionless size parameter
    let m = Complex::new(1.5, 0.01); // dimensionless relative refractive index
    let mu = 0.0; // right-angle scattering
    let mut work = vec![Complex::default(); work_len(x).unwrap()];
    let s11 = mueller_s11(x, m, mu, &mut work).unwrap();
    let s12 = mueller_s12(x, m, mu, &mut work).unwrap();
    let s33 = mueller_s33(x, m, mu, &mut work).unwrap();
    let s34 = mueller_s34(x, m, mu, &mut work).unwrap();
    assert!(s11 > 0.0 && s12.is_finite() && s33.is_finite() && s34.is_finite());
    println!("S11={s11}, S12={s12}, S33={s33}, S34={s34}");
}

#[test]
fn phase_function_and_polarization_block_1() {
    use ricemath_mie::{Complex, linear_polarization, phase_function, work_len};
    let x = 1.0_f64; // dimensionless size parameter
    let m = Complex::new(1.5, 0.01); // dimensionless relative refractive index
    let mu = 0.0; // right-angle scattering
    let mut work = vec![Complex::default(); work_len(x).unwrap()];
    let phase = phase_function(x, m, mu, &mut work).unwrap();
    let polarization = linear_polarization(x, m, mu, &mut work).unwrap();
    assert!(phase > 0.0 && (-1.0..=1.0).contains(&polarization));
    println!("phase={phase} sr^-1, linear polarization={polarization}");
}

#[test]
fn rayleigh_small_sphere_efficiencies_block_1() {
    use ricemath_mie::{Complex, rayleigh_q_abs, rayleigh_q_ext, rayleigh_q_sca};
    let x = 0.01_f64; // dimensionless size parameter
    let m = Complex::new(1.5, 0.01); // dimensionless relative refractive index
    let scattering = rayleigh_q_sca(x, m).unwrap();
    let absorption = rayleigh_q_abs(x, m).unwrap();
    let extinction = rayleigh_q_ext(x, m).unwrap();
    assert!(scattering > 0.0 && absorption > 0.0);
    assert_eq!(extinction, scattering + absorption);
    println!("Rayleigh Q_sca={scattering}, Q_abs={absorption}, Q_ext={extinction}");
}

#[test]
fn size_parameter_relative_index_and_cross_section_block_1() {
    use ricemath_mie::{Complex, cross_section, q_ext, relative_index, size_parameter, work_len};
    let radius = 100e-9_f64; // metres
    let wavelength = 550e-9; // vacuum wavelength, metres
    let n_medium = 1.33; // dimensionless real medium index
    let x = size_parameter(radius, wavelength, n_medium).unwrap();
    let m = relative_index(Complex::new(1.5, 0.01), n_medium).unwrap();
    let mut work = vec![Complex::default(); work_len(x).unwrap()];
    let efficiency = q_ext(x, m, &mut work).unwrap();
    let area = cross_section(efficiency, radius).unwrap();
    assert!(area > 0.0 && area.is_finite());
    println!("x={x}, m={m:?}, extinction cross section={area} m^2");
}

#[test]
fn readme_examples_run_and_give_the_printed_result() {
    // Given each README example, when its tested copy runs, then the code is the same as the
    // README block and the output is the block after it. Results are never typed by hand.
    let readme = include_str!("../README.md");
    let this_file = include_str!("doc_examples.rs");
    for (heading, index, run) in EXAMPLES {
        let start = readme.find(&format!("\n{heading}\n")).unwrap_or_else(|| panic!("{heading}"));
        let rest = &readme[start + 1..];
        let end = rest[heading.len()..]
            .find("\n#")
            .map_or(rest.len(), |at| at + heading.len());
        let section = &rest[..end];
        let blocks = fenced_blocks(section);
        // The printed result is the text block; its example is the block before it.
        let at_text = blocks
            .iter()
            .enumerate()
            .filter(|(_, (lang, _))| lang == "text")
            .nth(*index)
            .unwrap()
            .0;
        let (code_lang, code) = &blocks[at_text - 1];
        let (out_lang, printed) = &blocks[at_text];
        assert_eq!((code_lang.as_str(), out_lang.as_str()), ("rust", "text"), "{heading}");
        let mut lines: Vec<String> = code.lines().map(str::to_string).collect();
        let last = lines.pop().unwrap();
        let call = last.strip_prefix("println!(").unwrap().strip_suffix(");").unwrap();
        lines.push(format!("format!({call})"));
        // Find the tested copy in this file and compare it line by line.
        let first = lines[0].as_str();
        let at = this_file.find(&format!("\n    {first}\n")).unwrap_or_else(|| panic!("{heading}"));
        let copy: Vec<&str> = this_file[at + 1..]
            .lines()
            .take(lines.len())
            .map(|line| line.strip_prefix("    ").unwrap_or(line))
            .collect();
        assert_eq!(copy, lines.iter().map(String::as_str).collect::<Vec<_>>(), "{heading}");
        assert_eq!(run(), printed.trim_end(), "{heading}");
    }
}

/// Reads the fenced blocks of a section: (language, text), with a list indent of two removed.
fn fenced_blocks(section: &str) -> Vec<(String, String)> {
    let mut blocks = Vec::new();
    let mut open: Option<(String, Vec<&str>)> = None;
    for line in section.lines() {
        let trimmed = line.trim_start();
        if let Some(info) = trimmed.strip_prefix("```") {
            match open.take() {
                Some((lang, text)) => blocks.push((lang, text.join("\n"))),
                None => open = Some((info.to_string(), Vec::new())),
            }
        } else if let Some((_, text)) = open.as_mut() {
            text.push(line.strip_prefix("  ").unwrap_or(line));
        }
    }
    blocks.retain(|(lang, _)| lang == "rust" || lang == "text");
    blocks
}

// BEGIN GENERATED EXAMPLES (tested copies of the README examples; the README prints their output)

fn example_terms() -> String {
    use ricemath_mie::{terms};
    let x = 10.0_f64; // size parameter
    format!("terms = {}", terms(x).unwrap())
}

fn example_work_len() -> String {
    use ricemath_mie::{work_len};
    let x = 10.0_f64; // size parameter
    format!("work_len = {}", work_len(x).unwrap())
}

fn example_coefficients() -> String {
    use ricemath_mie::{Complex, coefficients, terms};
    let x = 1.0_f64; // size parameter
    let m = Complex::new(1.5, 0.0);
    let n = terms(x).unwrap();
    let mut a = vec![Complex::default(); n];
    let mut b = vec![Complex::default(); n];
    let written = coefficients(x, m, &mut a, &mut b).unwrap();
    format!("terms = {}, a_1 = {:?}", written, a[0])
}

fn example_internal_coefficients() -> String {
    use ricemath_mie::{Complex, terms};
    use ricemath_mie::coefficients::internal_coefficients;
    let x = 1.0_f64; // size parameter
    let m = Complex::new(1.5, 0.0);
    let n = terms(x).unwrap();
    let mut c = vec![Complex::default(); n];
    let mut d = vec![Complex::default(); n];
    let written = internal_coefficients(x, m, &mut c, &mut d).unwrap();
    format!("terms = {}, c_1 = {:?}", written, c[0])
}

fn example_q_ext() -> String {
    use ricemath_mie::{Complex, q_ext, work_len};
    let x = 1.0_f64; // size parameter, dimensionless
    let m = Complex::new(1.5, 0.01); // relative refractive index
    let mut work = vec![Complex::default(); work_len(x).unwrap()];
    format!("q_ext = {}", q_ext(x, m, &mut work).unwrap())
}

fn example_q_sca() -> String {
    use ricemath_mie::{Complex, q_sca, work_len};
    let x = 1.0_f64; // size parameter, dimensionless
    let m = Complex::new(1.5, 0.01); // relative refractive index
    let mut work = vec![Complex::default(); work_len(x).unwrap()];
    format!("q_sca = {}", q_sca(x, m, &mut work).unwrap())
}

fn example_q_abs() -> String {
    use ricemath_mie::{Complex, q_abs, work_len};
    let x = 1.0_f64; // size parameter, dimensionless
    let m = Complex::new(1.5, 0.01); // relative refractive index
    let mut work = vec![Complex::default(); work_len(x).unwrap()];
    format!("q_abs = {}", q_abs(x, m, &mut work).unwrap())
}

fn example_q_back() -> String {
    use ricemath_mie::{Complex, q_back, work_len};
    let x = 1.0_f64; // size parameter, dimensionless
    let m = Complex::new(1.5, 0.01); // relative refractive index
    let mut work = vec![Complex::default(); work_len(x).unwrap()];
    format!("q_back = {}", q_back(x, m, &mut work).unwrap())
}

fn example_q_pr() -> String {
    use ricemath_mie::{Complex, q_pr, work_len};
    let x = 1.0_f64; // size parameter, dimensionless
    let m = Complex::new(1.5, 0.01); // relative refractive index
    let mut work = vec![Complex::default(); work_len(x).unwrap()];
    format!("q_pr = {}", q_pr(x, m, &mut work).unwrap())
}

fn example_asymmetry() -> String {
    use ricemath_mie::{Complex, asymmetry, work_len};
    let x = 1.0_f64; // size parameter, dimensionless
    let m = Complex::new(1.5, 0.01); // relative refractive index
    let mut work = vec![Complex::default(); work_len(x).unwrap()];
    format!("asymmetry = {}", asymmetry(x, m, &mut work).unwrap())
}

fn example_lidar_ratio() -> String {
    use ricemath_mie::{Complex, work_len};
    use ricemath_mie::backscatter::lidar_ratio;
    let x = 1.0_f64; // size parameter, dimensionless
    let m = Complex::new(1.5, 0.01); // relative refractive index
    let mut work = vec![Complex::default(); work_len(x).unwrap()];
    format!("lidar_ratio = {}", lidar_ratio(x, m, &mut work).unwrap())
}

fn example_single_scattering_albedo() -> String {
    use ricemath_mie::{Complex, work_len};
    use ricemath_mie::efficiency::single_scattering_albedo;
    let x = 1.0_f64; // size parameter, dimensionless
    let m = Complex::new(1.5, 0.01); // relative refractive index
    let mut work = vec![Complex::default(); work_len(x).unwrap()];
    format!("single_scattering_albedo = {}", single_scattering_albedo(x, m, &mut work).unwrap())
}

fn example_mean_q_ext() -> String {
    use ricemath_mie::{Complex, work_len};
    use ricemath_mie::efficiency::mean_q_ext;
    let xs = [0.5_f64, 1.0, 1.5]; // size parameters
    let weights = [1.0, 2.0, 1.0]; // relative weights
    let m = Complex::new(1.5, 0.01);
    let mut work = vec![Complex::default(); work_len(1.5_f64).unwrap()];
    format!("mean_q_ext = {}", mean_q_ext(&xs, &weights, m, &mut work).unwrap())
}

fn example_mean_q_sca() -> String {
    use ricemath_mie::{Complex, work_len};
    use ricemath_mie::efficiency::mean_q_sca;
    let xs = [0.5_f64, 1.0, 1.5]; // size parameters
    let weights = [1.0, 2.0, 1.0]; // relative weights
    let m = Complex::new(1.5, 0.01);
    let mut work = vec![Complex::default(); work_len(1.5_f64).unwrap()];
    format!("mean_q_sca = {}", mean_q_sca(&xs, &weights, m, &mut work).unwrap())
}

fn example_mean_q_abs() -> String {
    use ricemath_mie::{Complex, work_len};
    use ricemath_mie::efficiency::mean_q_abs;
    let xs = [0.5_f64, 1.0, 1.5]; // size parameters
    let weights = [1.0, 2.0, 1.0]; // relative weights
    let m = Complex::new(1.5, 0.01);
    let mut work = vec![Complex::default(); work_len(1.5_f64).unwrap()];
    format!("mean_q_abs = {}", mean_q_abs(&xs, &weights, m, &mut work).unwrap())
}

fn example_amplitude_s1() -> String {
    use ricemath_mie::{Complex, amplitude_s1, work_len};
    let x = 1.0_f64; // size parameter, dimensionless
    let m = Complex::new(1.5, 0.01); // relative refractive index
    let mut work = vec![Complex::default(); work_len(x).unwrap()];
    let mu = 0.0; // cosine of the scattering angle: 90 degrees
    format!("amplitude_s1 = {:?}", amplitude_s1(x, m, mu, &mut work).unwrap())
}

fn example_amplitude_s2() -> String {
    use ricemath_mie::{Complex, amplitude_s2, work_len};
    let x = 1.0_f64; // size parameter, dimensionless
    let m = Complex::new(1.5, 0.01); // relative refractive index
    let mut work = vec![Complex::default(); work_len(x).unwrap()];
    let mu = 0.0; // cosine of the scattering angle: 90 degrees
    format!("amplitude_s2 = {:?}", amplitude_s2(x, m, mu, &mut work).unwrap())
}

fn example_forward_amplitude() -> String {
    use ricemath_mie::{Complex, work_len};
    use ricemath_mie::amplitude::forward_amplitude;
    let x = 1.0_f64; // size parameter, dimensionless
    let m = Complex::new(1.5, 0.01); // relative refractive index
    let mut work = vec![Complex::default(); work_len(x).unwrap()];
    format!("forward_amplitude = {:?}", forward_amplitude(x, m, &mut work).unwrap())
}

fn example_back_amplitude() -> String {
    use ricemath_mie::{Complex, work_len};
    use ricemath_mie::amplitude::back_amplitude;
    let x = 1.0_f64; // size parameter, dimensionless
    let m = Complex::new(1.5, 0.01); // relative refractive index
    let mut work = vec![Complex::default(); work_len(x).unwrap()];
    format!("back_amplitude = {:?}", back_amplitude(x, m, &mut work).unwrap())
}

fn example_q_ext_optical_theorem() -> String {
    use ricemath_mie::{Complex, work_len};
    use ricemath_mie::amplitude::q_ext_optical_theorem;
    let x = 1.0_f64; // size parameter, dimensionless
    let m = Complex::new(1.5, 0.01); // relative refractive index
    let mut work = vec![Complex::default(); work_len(x).unwrap()];
    format!("q_ext_optical_theorem = {}", q_ext_optical_theorem(x, m, &mut work).unwrap())
}

fn example_mueller_s11() -> String {
    use ricemath_mie::{Complex, mueller_s11, work_len};
    let x = 1.0_f64; // size parameter, dimensionless
    let m = Complex::new(1.5, 0.01); // relative refractive index
    let mut work = vec![Complex::default(); work_len(x).unwrap()];
    let mu = 0.0; // cosine of the scattering angle: 90 degrees
    format!("mueller_s11 = {}", mueller_s11(x, m, mu, &mut work).unwrap())
}

fn example_mueller_s12() -> String {
    use ricemath_mie::{Complex, mueller_s12, work_len};
    let x = 1.0_f64; // size parameter, dimensionless
    let m = Complex::new(1.5, 0.01); // relative refractive index
    let mut work = vec![Complex::default(); work_len(x).unwrap()];
    let mu = 0.0; // cosine of the scattering angle: 90 degrees
    format!("mueller_s12 = {}", mueller_s12(x, m, mu, &mut work).unwrap())
}

fn example_mueller_s33() -> String {
    use ricemath_mie::{Complex, mueller_s33, work_len};
    let x = 1.0_f64; // size parameter, dimensionless
    let m = Complex::new(1.5, 0.01); // relative refractive index
    let mut work = vec![Complex::default(); work_len(x).unwrap()];
    let mu = 0.0; // cosine of the scattering angle: 90 degrees
    format!("mueller_s33 = {}", mueller_s33(x, m, mu, &mut work).unwrap())
}

fn example_mueller_s34() -> String {
    use ricemath_mie::{Complex, mueller_s34, work_len};
    let x = 1.0_f64; // size parameter, dimensionless
    let m = Complex::new(1.5, 0.01); // relative refractive index
    let mut work = vec![Complex::default(); work_len(x).unwrap()];
    let mu = 0.0; // cosine of the scattering angle: 90 degrees
    format!("mueller_s34 = {}", mueller_s34(x, m, mu, &mut work).unwrap())
}

fn example_phase_function() -> String {
    use ricemath_mie::{Complex, phase_function, work_len};
    let x = 1.0_f64; // size parameter, dimensionless
    let m = Complex::new(1.5, 0.01); // relative refractive index
    let mut work = vec![Complex::default(); work_len(x).unwrap()];
    let mu = 0.0; // cosine of the scattering angle: 90 degrees
    format!("phase_function = {}", phase_function(x, m, mu, &mut work).unwrap())
}

fn example_linear_polarization() -> String {
    use ricemath_mie::{Complex, linear_polarization, work_len};
    let x = 1.0_f64; // size parameter, dimensionless
    let m = Complex::new(1.5, 0.01); // relative refractive index
    let mut work = vec![Complex::default(); work_len(x).unwrap()];
    let mu = 0.0; // cosine of the scattering angle: 90 degrees
    format!("linear_polarization = {}", linear_polarization(x, m, mu, &mut work).unwrap())
}

fn example_henyey_greenstein_phase() -> String {
    use ricemath_mie::phase::henyey_greenstein_phase;
    let g = 0.5_f64; // mean cosine of the scattering angle
    let mu = 1.0; // forward direction
    format!("phase = {}", henyey_greenstein_phase(g, mu).unwrap())
}

fn example_henyey_greenstein_sample() -> String {
    use ricemath_mie::phase::henyey_greenstein_sample;
    let g = 0.5_f64;
    let u = 0.25; // uniform number in [0, 1]
    format!("mu = {}", henyey_greenstein_sample(g, u).unwrap())
}

fn example_rayleigh_phase() -> String {
    use ricemath_mie::phase::rayleigh_phase;
    let mu = 0.0_f64; // cosine of the scattering angle
    format!("phase = {}", rayleigh_phase(mu).unwrap())
}

fn example_rayleigh_phase_sample() -> String {
    use ricemath_mie::phase::rayleigh_phase_sample;
    let u = 0.25_f64; // uniform number in [0, 1]
    format!("mu = {}", rayleigh_phase_sample(u).unwrap())
}

fn example_rayleigh_q_sca() -> String {
    use ricemath_mie::{Complex, rayleigh_q_sca};
    let x = 0.01_f64; // size parameter
    let m = Complex::new(1.5, 0.01); // relative refractive index
    format!("rayleigh_q_sca = {}", rayleigh_q_sca(x, m).unwrap())
}

fn example_rayleigh_q_abs() -> String {
    use ricemath_mie::{Complex, rayleigh_q_abs};
    let x = 0.01_f64; // size parameter
    let m = Complex::new(1.5, 0.01); // relative refractive index
    format!("rayleigh_q_abs = {}", rayleigh_q_abs(x, m).unwrap())
}

fn example_rayleigh_q_ext() -> String {
    use ricemath_mie::{Complex, rayleigh_q_ext};
    let x = 0.01_f64; // size parameter
    let m = Complex::new(1.5, 0.01); // relative refractive index
    format!("rayleigh_q_ext = {}", rayleigh_q_ext(x, m).unwrap())
}

fn example_rayleigh_q_back() -> String {
    use ricemath_mie::{Complex};
    use ricemath_mie::rayleigh::rayleigh_q_back;
    let x = 0.01_f64; // size parameter
    let m = Complex::new(1.5, 0.01); // relative refractive index
    format!("rayleigh_q_back = {}", rayleigh_q_back(x, m).unwrap())
}

fn example_rayleigh_q_ext_second_order() -> String {
    use ricemath_mie::{Complex};
    use ricemath_mie::rayleigh::rayleigh_q_ext_second_order;
    let x = 0.01_f64; // size parameter
    let m = Complex::new(1.5, 0.01); // relative refractive index
    format!("rayleigh_q_ext_second_order = {}", rayleigh_q_ext_second_order(x, m).unwrap())
}

fn example_anomalous_diffraction_q_ext() -> String {
    use ricemath_mie::{Complex};
    use ricemath_mie::efficiency::anomalous_diffraction_q_ext;
    let x = 20.0_f64; // size parameter
    let m = Complex::new(1.05, 0.01); // relative refractive index
    format!("anomalous_diffraction_q_ext = {}", anomalous_diffraction_q_ext(x, m).unwrap())
}

fn example_anomalous_diffraction_q_abs() -> String {
    use ricemath_mie::{Complex};
    use ricemath_mie::efficiency::anomalous_diffraction_q_abs;
    let x = 20.0_f64; // size parameter
    let m = Complex::new(1.05, 0.01); // relative refractive index
    format!("anomalous_diffraction_q_abs = {}", anomalous_diffraction_q_abs(x, m).unwrap())
}

fn example_size_parameter() -> String {
    use ricemath_mie::{size_parameter};
    let radius = 100e-9_f64; // metres
    let wavelength = 550e-9; // vacuum wavelength, metres
    format!("x = {}", size_parameter(radius, wavelength, 1.0).unwrap())
}

fn example_relative_index() -> String {
    use ricemath_mie::{Complex, relative_index};
    let particle = Complex::new(1.5, 0.01);
    let n_medium = 1.33_f64;
    format!("m = {:?}", relative_index(particle, n_medium).unwrap())
}

fn example_cross_section() -> String {
    use ricemath_mie::{cross_section};
    let q = 2.0_f64; // efficiency
    let radius = 100e-9; // metres
    format!("area = {} m^2", cross_section(q, radius).unwrap())
}

fn example_radius_from_size_parameter() -> String {
    use ricemath_mie::physical::radius_from_size_parameter;
    let x = 1.14_f64;
    let wavelength = 550e-9; // metres
    format!("radius = {} m", radius_from_size_parameter(x, wavelength, 1.0).unwrap())
}

fn example_wavelength_from_size_parameter() -> String {
    use ricemath_mie::physical::wavelength_from_size_parameter;
    let x = 1.14_f64;
    let radius = 100e-9; // metres
    format!("wavelength = {} m", wavelength_from_size_parameter(x, radius, 1.0).unwrap())
}

fn example_efficiency_from_cross_section() -> String {
    use ricemath_mie::physical::efficiency_from_cross_section;
    let area = 6.28e-14_f64; // square metres
    let radius = 100e-9; // metres
    format!("q = {}", efficiency_from_cross_section(area, radius).unwrap())
}

fn example_mass_extinction_coefficient() -> String {
    use ricemath_mie::physical::mass_extinction_coefficient;
    let q = 2.0_f64;
    let radius = 100e-9; // metres
    let density = 2000.0; // kg per cubic metre
    format!("coefficient = {} m^2/kg", mass_extinction_coefficient(q, radius, density).unwrap())
}

fn example_Complex__new() -> String {
    use ricemath_mie::{Complex};
    let z = Complex::new(1.5_f64, 0.01);
    format!("{z:?}")
}

fn example_Complex__real() -> String {
    use ricemath_mie::{Complex};
    let z = Complex::real(2.5_f64);
    format!("{z:?}")
}

fn example_Complex__conj() -> String {
    use ricemath_mie::{Complex};
    let z = Complex::new(3.0_f64, 4.0);
    format!("{:?}", z.conj())
}

fn example_Complex__norm_sqr() -> String {
    use ricemath_mie::{Complex};
    let z = Complex::new(3.0_f64, 4.0);
    format!("{}", z.norm_sqr())
}

fn example_Complex__abs() -> String {
    use ricemath_mie::{Complex};
    let z = Complex::new(3.0_f64, 4.0);
    format!("{}", z.abs())
}

fn example_Complex__scale() -> String {
    use ricemath_mie::{Complex};
    let z = Complex::new(3.0_f64, 4.0);
    format!("{:?}", z.scale(2.0))
}

fn example_Complex__is_finite() -> String {
    use ricemath_mie::{Complex};
    let z = Complex::new(3.0_f64, 4.0);
    format!("{}", z.is_finite())
}

fn example_Float__from_f64() -> String {
    use ricemath_mie::{Float};
    let v = <f32 as Float>::from_f64(0.1);
    format!("{v:?}")
}

fn example_Float__to_f64() -> String {
    use ricemath_mie::{Float};
    let v = Float::to_f64(0.1_f32);
    format!("{v:?}")
}

fn example_Float__abs() -> String {
    use ricemath_mie::{Float};
    let v = Float::abs(-2.5_f64);
    format!("{v:?}")
}

fn example_Float__min() -> String {
    use ricemath_mie::{Float};
    let v = Float::min(3.0_f64, 4.0);
    format!("{v:?}")
}

fn example_Float__max() -> String {
    use ricemath_mie::{Float};
    let v = Float::max(3.0_f64, 4.0);
    format!("{v:?}")
}

fn example_Float__sqrt() -> String {
    use ricemath_mie::{Float};
    let v = Float::sqrt(2.0_f64);
    format!("{v:?}")
}

fn example_Float__cbrt() -> String {
    use ricemath_mie::{Float};
    let v = Float::cbrt(-8.0_f64);
    format!("{v:?}")
}

fn example_Float__sin() -> String {
    use ricemath_mie::{Float};
    let v = Float::sin(1.0_f64);
    format!("{v:?}")
}

fn example_Float__cos() -> String {
    use ricemath_mie::{Float};
    let v = Float::cos(1.0_f64);
    format!("{v:?}")
}

fn example_Float__hypot() -> String {
    use ricemath_mie::{Float};
    let v = Float::hypot(3.0_f64, 4.0);
    format!("{v:?}")
}

fn example_Float__is_nan() -> String {
    use ricemath_mie::{Float};
    let v = Float::is_nan(f64::NAN);
    format!("{v:?}")
}

fn example_Float__is_finite() -> String {
    use ricemath_mie::{Float};
    let v = Float::is_finite(f64::INFINITY);
    format!("{v:?}")
}

fn example_quick_result() -> String {
    use ricemath_mie::{Complex, cross_section, q_ext, size_parameter, work_len};
    let radius = 100e-9_f64; // metres
    let wavelength = 550e-9; // vacuum wavelength, metres
    let x = size_parameter(radius, wavelength, 1.0).unwrap();
    let m = Complex::new(1.5, 0.0); // sphere index relative to the medium
    let mut work = vec![Complex::default(); work_len(x).unwrap()];
    let extinction = q_ext(x, m, &mut work).unwrap();
    let area = cross_section(extinction, radius).unwrap();
    assert!(extinction.is_finite() && area > 0.0);
    format!("Q_ext = {extinction}, extinction cross section = {area} m^2")
}

fn example_quick_error() -> String {
    use ricemath_mie::{Complex, q_ext};
    let m = Complex::new(1.5, 0.0);
    let mut work = [Complex::default(); 4];
    // A size parameter of 0.0 is below the lower limit.
    let result = q_ext(0.0_f64, m, &mut work);
    format!("{}", result.unwrap_err())
}

const EXAMPLES: &[(&str, usize, fn() -> String)] = &[
    ("### `terms`", 0, example_terms),
    ("### `work_len`", 0, example_work_len),
    ("### `coefficients`", 0, example_coefficients),
    ("### `internal_coefficients`", 0, example_internal_coefficients),
    ("### `q_ext`", 0, example_q_ext),
    ("### `q_sca`", 0, example_q_sca),
    ("### `q_abs`", 0, example_q_abs),
    ("### `q_back`", 0, example_q_back),
    ("### `q_pr`", 0, example_q_pr),
    ("### `asymmetry`", 0, example_asymmetry),
    ("### `lidar_ratio`", 0, example_lidar_ratio),
    ("### `single_scattering_albedo`", 0, example_single_scattering_albedo),
    ("### `mean_q_ext`", 0, example_mean_q_ext),
    ("### `mean_q_sca`", 0, example_mean_q_sca),
    ("### `mean_q_abs`", 0, example_mean_q_abs),
    ("### `amplitude_s1`", 0, example_amplitude_s1),
    ("### `amplitude_s2`", 0, example_amplitude_s2),
    ("### `forward_amplitude`", 0, example_forward_amplitude),
    ("### `back_amplitude`", 0, example_back_amplitude),
    ("### `q_ext_optical_theorem`", 0, example_q_ext_optical_theorem),
    ("### `mueller_s11`", 0, example_mueller_s11),
    ("### `mueller_s12`", 0, example_mueller_s12),
    ("### `mueller_s33`", 0, example_mueller_s33),
    ("### `mueller_s34`", 0, example_mueller_s34),
    ("### `phase_function`", 0, example_phase_function),
    ("### `linear_polarization`", 0, example_linear_polarization),
    ("### `henyey_greenstein_phase`", 0, example_henyey_greenstein_phase),
    ("### `henyey_greenstein_sample`", 0, example_henyey_greenstein_sample),
    ("### `rayleigh_phase`", 0, example_rayleigh_phase),
    ("### `rayleigh_phase_sample`", 0, example_rayleigh_phase_sample),
    ("### `rayleigh_q_sca`", 0, example_rayleigh_q_sca),
    ("### `rayleigh_q_abs`", 0, example_rayleigh_q_abs),
    ("### `rayleigh_q_ext`", 0, example_rayleigh_q_ext),
    ("### `rayleigh_q_back`", 0, example_rayleigh_q_back),
    ("### `rayleigh_q_ext_second_order`", 0, example_rayleigh_q_ext_second_order),
    ("### `anomalous_diffraction_q_ext`", 0, example_anomalous_diffraction_q_ext),
    ("### `anomalous_diffraction_q_abs`", 0, example_anomalous_diffraction_q_abs),
    ("### `size_parameter`", 0, example_size_parameter),
    ("### `relative_index`", 0, example_relative_index),
    ("### `cross_section`", 0, example_cross_section),
    ("### `radius_from_size_parameter`", 0, example_radius_from_size_parameter),
    ("### `wavelength_from_size_parameter`", 0, example_wavelength_from_size_parameter),
    ("### `efficiency_from_cross_section`", 0, example_efficiency_from_cross_section),
    ("### `mass_extinction_coefficient`", 0, example_mass_extinction_coefficient),
    ("### `Complex::new`", 0, example_Complex__new),
    ("### `Complex::real`", 0, example_Complex__real),
    ("### `Complex::conj`", 0, example_Complex__conj),
    ("### `Complex::norm_sqr`", 0, example_Complex__norm_sqr),
    ("### `Complex::abs`", 0, example_Complex__abs),
    ("### `Complex::scale`", 0, example_Complex__scale),
    ("### `Complex::is_finite`", 0, example_Complex__is_finite),
    ("### `Float::from_f64`", 0, example_Float__from_f64),
    ("### `Float::to_f64`", 0, example_Float__to_f64),
    ("### `Float::abs`", 0, example_Float__abs),
    ("### `Float::min`", 0, example_Float__min),
    ("### `Float::max`", 0, example_Float__max),
    ("### `Float::sqrt`", 0, example_Float__sqrt),
    ("### `Float::cbrt`", 0, example_Float__cbrt),
    ("### `Float::sin`", 0, example_Float__sin),
    ("### `Float::cos`", 0, example_Float__cos),
    ("### `Float::hypot`", 0, example_Float__hypot),
    ("### `Float::is_nan`", 0, example_Float__is_nan),
    ("### `Float::is_finite`", 0, example_Float__is_finite),
    ("## Quick start", 0, example_quick_result),
    ("## Quick start", 1, example_quick_error),
];

// END GENERATED EXAMPLES
