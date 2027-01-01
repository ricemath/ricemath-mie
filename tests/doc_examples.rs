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
        "## Accuracy",
        "## Sources",
        "## Numbers with an uncertainty",
        "## Number types",
        "## Release notes",
        "## Help",
    ] {
        let (_, after) = remainder.split_once(heading).unwrap();
        remainder = after;
    }
    let root = include_str!("../src/lib.rs");
    // The tool writes the documentation of the generated forms from the plain function.
    let generated = generated_names();
    for line in root
        .lines()
        .skip_while(|line| !line.contains("Root-level re-exports"))
        .filter(|line| line.starts_with("pub use "))
    {
        let (_, names) = line.split_once("::").unwrap();
        for name in names
            .split(['{', '}', ',', ';', ' '])
            .filter(|name| !name.is_empty() && !generated.contains(*name))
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

/// The names of the public functions that `src/generated/` declares.
fn generated_names() -> std::collections::HashSet<String> {
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/generated");
    let mut names = std::collections::HashSet::new();
    for entry in std::fs::read_dir(folder).into_iter().flatten().flatten() {
        let text = std::fs::read_to_string(entry.path()).unwrap_or_default();
        for line in text.lines() {
            if let Some(rest) = line.strip_prefix("pub fn ") {
                names.insert(rest.split(['(', '<']).next().unwrap_or("").to_string());
            }
        }
    }
    names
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

    let rustc = std::env::var("RUSTC").unwrap_or_else(|_| "rustc".to_string());
    if !rustc_builds_for_this_program(&rustc) {
        return;
    }

    let searched = library_folders();
    let (mut crates, mut libm) = (Vec::new(), Vec::new());
    for folder in &searched {
        find_rlibs(folder, "libricemath_mie-", &mut crates);
        find_rlibs(folder, "liblibm-", &mut libm);
        // The shared number crate is a dependency of the library: its folder is a search path too.
        find_rlibs(folder, "libricemath_core-", &mut libm);
    }
    crates.sort_by_key(|path| std::fs::metadata(path).and_then(|m| m.modified()).ok());
    let Some(library) = crates.last() else {
        panic!("no libricemath_mie library under {searched:?}");
    };

    let work = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("readme_examples");
    std::fs::create_dir_all(&work).unwrap();
    let (file, program) = (work.join("all.rs"), work.join("all_examples"));
    std::fs::write(&file, source).unwrap();
    if !tool_present::tool_present("cc", "--version") {
        return;
    }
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
fn worked_examples_print_the_shown_result() {
    // Given the worked examples page, when each Rust block runs, then it prints the shown result.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let path = root.join("docs/pages/examples.md");
    if !path.exists() {
        eprintln!("skipped: docs/pages is not present in the unpacked crate");
        return;
    }
    let page = std::fs::read_to_string(path).unwrap();
    let blocks = worked_example_blocks(&page);
    assert!(blocks.len() >= 3, "{} Rust examples", blocks.len());
    let source = worked_example_program(&blocks);
    run_worked_example_program(source, &blocks);
}

fn worked_example_blocks(page: &str) -> Vec<(&str, &str)> {
    page.split("\n```rust\n")
        .skip(1)
        .map(|tail| {
            let (code, rest) = tail.split_once("\n```\n").unwrap();
            let rest = rest.strip_prefix("\n```text\n").unwrap();
            let (shown, _) = rest.split_once("\n```").unwrap();
            (code, shown)
        })
        .collect()
}

fn worked_example_program(blocks: &[(&str, &str)]) -> String {
    use core::fmt::Write as _;
    let mut source = String::new();
    let mut calls = String::new();
    for (index, (code, _)) in blocks.iter().enumerate() {
        writeln!(source, "mod e{index} {{\npub fn run() {{\n{code}\n}}\n}}").unwrap();
        writeln!(calls, "    println!(\"@@{index}\"); e{index}::run();").unwrap();
    }
    writeln!(source, "fn main() {{\n{calls}}}").unwrap();
    source
}

fn run_worked_example_program(source: String, blocks: &[(&str, &str)]) {
    let rustc = std::env::var("RUSTC").unwrap_or_else(|_| "rustc".to_string());
    if !rustc_builds_for_this_program(&rustc) {
        return;
    }
    let searched = library_folders();
    let mut crates = Vec::new();
    let mut dependencies = Vec::new();
    for folder in &searched {
        find_rlibs(folder, "libricemath_mie-", &mut crates);
        find_rlibs(folder, "liblibm-", &mut dependencies);
        find_rlibs(folder, "libricemath_core-", &mut dependencies);
    }
    crates.sort_by_key(|path| std::fs::metadata(path).and_then(|m| m.modified()).ok());
    let library = crates
        .last()
        .unwrap_or_else(|| panic!("no ricemath_mie library found under {searched:?}"));
    let work = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("worked_examples");
    std::fs::create_dir_all(&work).unwrap();
    let file = work.join("examples.rs");
    let program = work.join("examples");
    std::fs::write(&file, source).unwrap();
    let mut command = std::process::Command::new(rustc);
    command
        .args(["--edition", "2024", "-A", "warnings", "--extern"])
        .arg(format!("ricemath_mie={}", library.display()));
    let mut seen = Vec::new();
    for path in &dependencies {
        let dir = path.parent().unwrap();
        if !seen.contains(&dir) {
            seen.push(dir);
            command
                .arg("-L")
                .arg(format!("dependency={}", dir.display()));
        }
    }
    assert!(
        command
            .arg("-o")
            .arg(&program)
            .arg(&file)
            .status()
            .unwrap()
            .success()
    );
    let output = std::process::Command::new(program).output().unwrap();
    assert!(output.status.success(), "worked example failed");
    let text = String::from_utf8(output.stdout).unwrap();
    let printed = split_example_output(&text);
    assert_eq!(printed.len(), blocks.len());
    for (index, ((code, shown), got)) in blocks.iter().zip(&printed).enumerate() {
        assert_eq!(shown, got, "worked example {index} differs:\n{code}");
    }
}

fn split_example_output(text: &str) -> Vec<String> {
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
    printed
}

/// Whether the examples built by `rustc` run on this program's processor and system. A skip
/// prints one line; in the gate (`RICEMATH_REPO_TESTS=1`) a skip is a failure.
fn rustc_builds_for_this_program(rustc: &str) -> bool {
    // Given a rustc for another processor or system, when the examples would be built, then skip.
    let version = String::from_utf8(
        std::process::Command::new(rustc)
            .arg("-vV")
            .output()
            .unwrap_or_else(|error| panic!("rustc -vV does not run: {error}"))
            .stdout,
    )
    .unwrap_or_else(|error| panic!("rustc -vV prints no UTF-8: {error}"));
    let host = rustc_host(&version).unwrap_or_else(|message| panic!("{message}"));
    if host_runs_program(host, std::env::consts::ARCH, std::env::consts::OS) {
        return true;
    }
    println!(
        "skipped: rustc builds for {host}; this program runs on {} {}",
        std::env::consts::ARCH,
        std::env::consts::OS
    );
    assert_ne!(
        std::env::var("RICEMATH_REPO_TESTS").as_deref(),
        Ok("1"),
        "the examples were skipped in the gate"
    );
    false
}

/// The folders searched for the library: the profile folder above this test program (the one
/// that holds `deps` or `build`), then `CARGO_TARGET_DIR` when it is set.
fn library_folders() -> Vec<std::path::PathBuf> {
    let exe = std::env::current_exe().unwrap_or_else(|error| panic!("test program path: {error}"));
    let mut folders = Vec::new();
    if let Some(profile) = exe
        .ancestors()
        .skip(1)
        .find(|path| path.join("deps").is_dir() || path.join("build").is_dir())
    {
        folders.push(profile.to_path_buf());
    }
    if let Some(dir) = std::env::var_os("CARGO_TARGET_DIR") {
        folders.push(std::path::PathBuf::from(dir));
    }
    folders
}

/// The host triple from the `host:` line of `rustc -vV` text; an error when there is none.
fn rustc_host(version: &str) -> Result<&str, String> {
    version
        .lines()
        .find_map(|line| line.strip_prefix("host:"))
        .map(str::trim)
        .ok_or_else(|| "rustc -vV prints no host line".to_string())
}

/// Whether a program built for `arch` and `os` (`std::env::consts`) runs where `host` (a target
/// triple such as `x86_64-unknown-linux-gnu`) is the compiler's host.
fn host_runs_program(host: &str, arch: &str, os: &str) -> bool {
    let parts: Vec<&str> = host.split('-').collect();
    let host_arch = parts.first().copied().unwrap_or("");
    let host_os = match parts.get(2).copied().unwrap_or("") {
        "darwin" => "macos",
        other => other,
    };
    host_arch == arch && host_os == os
}

#[test]
fn rustc_host_line_names_the_build_target() {
    // Given rustc -vV text, when its host line is read, then the triple is returned, and a text
    // with no host line is an error.
    let version = "rustc 1.90.0\nbinary: rustc\nhost: x86_64-unknown-linux-gnu\nrelease: 1.90.0\n";
    assert_eq!(rustc_host(version), Ok("x86_64-unknown-linux-gnu"));
    assert!(rustc_host("rustc 1.90.0\nbinary: rustc\n").is_err());
}

#[test]
fn foreign_rustc_host_skips_the_examples() {
    // Given a rustc host and this program's processor and system, when compared, then they run
    // together only when both match, with darwin read as macos.
    assert!(host_runs_program(
        "x86_64-unknown-linux-gnu",
        "x86_64",
        "linux"
    ));
    assert!(!host_runs_program(
        "x86_64-unknown-linux-gnu",
        "aarch64",
        "linux"
    ));
    assert!(host_runs_program(
        "aarch64-apple-darwin",
        "aarch64",
        "macos"
    ));
    assert!(!host_runs_program(
        "aarch64-apple-darwin",
        "x86_64",
        "linux"
    ));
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
