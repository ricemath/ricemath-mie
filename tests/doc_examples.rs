//! Executable README and guide examples, with documentation consistency checks.

mod tool_present;

#[test]
fn readme_sections_and_complete_root_function_index() {
    // Given the root exports, when reading the README, then every function has one index row
    // and one section.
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
            assert_eq!(
                readme.matches(&format!("| [`{name}`](#{name}) |")).count(),
                1,
                "{name}: index row"
            );
            assert_eq!(
                readme.matches(&format!("\n### `{name}`\n")).count(),
                1,
                "{name}: section"
            );
        }
    }
}

/// Collect the library files below `dir` whose names start with `prefix`.
fn find_rlibs(dir: &std::path::Path, prefix: &str, found: &mut Vec<std::path::PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().into_owned();
        if path.is_dir() {
            if name != "incremental"
                && name != ".fingerprint"
                && !name.contains("wasm32")
                && !name.contains("thumbv")
                && !name.contains("windows-gnu")
            {
                find_rlibs(&path, prefix, found);
            }
        } else if name.starts_with(prefix)
            && path
                .extension()
                .is_some_and(|ext| ext.eq_ignore_ascii_case("rlib"))
        {
            found.push(path);
        }
    }
}

#[test]
fn readme_examples_print_the_shown_result() {
    // Given each README example, when it is compiled and run, then it prints the block after it.
    use core::fmt::Write as _;
    let readme = include_str!("../README.md");
    let mut blocks: Vec<(&str, &str)> = Vec::new();
    for tail in readme.split("\n```rust\n").skip(1) {
        let (code, rest) = tail.split_once("\n```\n").unwrap();
        let rest = rest.strip_prefix("\n```text\n").unwrap();
        let (shown, _) = rest.split_once("\n```").unwrap();
        blocks.push((code, shown));
    }
    assert!(blocks.len() >= 50, "{} examples", blocks.len());
    let mut source = String::new();
    let mut calls = String::new();
    for (index, (code, _)) in blocks.iter().enumerate() {
        let function = if code.contains("fn main()") {
            code.replace("fn main()", "pub fn run()")
        } else {
            format!("pub fn run() {{\n{code}\n}}")
        };
        writeln!(source, "mod e{index} {{\n{function}\n}}").unwrap();
        writeln!(calls, "    println!(\"@@{index}\");\n    e{index}::run();").unwrap();
    }
    writeln!(source, "fn main() {{\n{calls}}}").unwrap();

    // Find the crate library and its dependency in the target folder.
    let exe = std::env::current_exe().unwrap();
    let target = exe
        .ancestors()
        .find(|path| path.file_name().is_some_and(|name| name == "target"))
        .map_or_else(
            || std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("target"),
            std::path::Path::to_path_buf,
        );
    let (mut crates, mut libm) = (Vec::new(), Vec::new());
    find_rlibs(&target, "libricemath_mie-", &mut crates);
    find_rlibs(&target, "liblibm-", &mut libm);
    // The shared number crate is a dependency of the library: its folder is a search path too.
    find_rlibs(&target, "libricemath_core-", &mut libm);
    crates.sort_by_key(|path| std::fs::metadata(path).and_then(|m| m.modified()).ok());
    let library = crates.last().unwrap();

    let work = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("readme_examples");
    std::fs::create_dir_all(&work).unwrap();
    let (file, program) = (work.join("all.rs"), work.join("all_examples"));
    std::fs::write(&file, source).unwrap();
    if !tool_present::tool_present("cc", "--version") {
        return;
    }
    let rustc = std::env::var("RUSTC").unwrap_or_else(|_| "rustc".to_string());
    let mut command = std::process::Command::new(rustc);
    command
        .args(["--edition", "2024", "-A", "warnings", "--extern"])
        .arg(format!("ricemath_mie={}", library.display()));
    let mut seen = Vec::new();
    for path in &libm {
        let dir = path.parent().unwrap();
        if !seen.contains(&dir) {
            seen.push(dir);
            command
                .arg("-L")
                .arg(format!("dependency={}", dir.display()));
        }
    }
    let status = command.arg("-o").arg(&program).arg(&file).status().unwrap();
    assert!(status.success(), "the README examples do not compile");
    let output = std::process::Command::new(&program).output().unwrap();
    assert!(output.status.success(), "an example failed");
    let text = String::from_utf8(output.stdout).unwrap();
    let mut printed: Vec<String> = Vec::new();
    for line in text.lines() {
        if line.starts_with("@@") {
            printed.push(String::new());
        } else {
            let last = printed.last_mut().unwrap();
            if !last.is_empty() {
                last.push('\n');
            }
            last.push_str(line);
        }
    }
    assert_eq!(printed.len(), blocks.len());
    for (index, ((code, shown), got)) in blocks.iter().zip(&printed).enumerate() {
        assert_eq!(shown, got, "example {index} prints another result:\n{code}");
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
    // Given README task links, when checked, then each has a page and an index entry.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let readme = std::fs::read_to_string(root.join("README.md")).unwrap();
    let index = std::fs::read_to_string(root.join("docs/guide/index.md")).unwrap();
    assert!(index.contains("## Which function do I need?"));
    for tail in readme.split("](docs/guide/").skip(1) {
        let (page, _) = tail.split_once(')').unwrap();
        if page != "index.md" {
            assert!(index.contains(&format!("]({page})")), "{page}");
        }
    }
    // Given README and every guide, when following links, then targets stay in the repo and exist.
    let mut pages = vec![root.join("README.md")];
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
            if link.starts_with("https://") {
                continue; // an absolute link to the project page
            }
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
