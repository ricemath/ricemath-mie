//! Link check of the README and the guide pages: it follows links to files outside the package, so it runs in
//! the repository only (it is not in the package `include` of `Cargo.toml`).
#![cfg(test)]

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
