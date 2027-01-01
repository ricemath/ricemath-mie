//! Coverage check: each public Rust function is in the Ada package or in the reasoned list below.
//! Given the Rust function list and the Ada declarations, When they are compared, Then a Rust function
//! with no Ada name and no reason fails, and a reason for a function that Ada now has fails (stale).
use std::collections::BTreeSet;
use std::fs;

/// Names of the public free functions at column 0 of `src/*.rs` and `src/batch/*.rs`.
fn rust_functions() -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for dir in ["src", "src/batch"] {
        for entry in fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            if path.extension().and_then(|e| e.to_str()) != Some("rs") {
                continue;
            }
            for line in fs::read_to_string(&path).unwrap().lines() {
                if let Some(rest) = line.strip_prefix("pub fn ") {
                    let name: String = rest
                        .chars()
                        .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
                        .collect();
                    out.insert(name);
                }
            }
        }
    }
    out
}

/// Lower-case names of the procedures and functions declared in one Ada specification.
fn ada_names(file: &str) -> BTreeSet<String> {
    let text = fs::read_to_string(format!("ada/src/{file}")).unwrap();
    let mut out = BTreeSet::new();
    for line in text.lines() {
        let t = line.trim_start().to_ascii_lowercase();
        for kw in ["procedure ", "function "] {
            if let Some(rest) = t.strip_prefix(kw) {
                let name: String = rest
                    .chars()
                    .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
                    .collect();
                out.insert(name);
            }
        }
    }
    out
}

fn all_ada_names() -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for entry in fs::read_dir("ada/src").unwrap() {
        let name = entry.unwrap().file_name().into_string().unwrap();
        if std::path::Path::new(&name)
            .extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case("ads"))
        {
            out.extend(ada_names(&name));
        }
    }
    out
}

/// True when Ada has the function, by name or through the Rayleigh overloads for measured inputs.
fn in_ada(name: &str, ada: &BTreeSet<String>, rayleigh: &BTreeSet<String>, measured: bool) -> bool {
    if ada.contains(name) {
        return true;
    }
    // `rayleigh_q_x`, `rayleigh_q_x_u` and `rayleigh_q_x_propagate` are `Q_X` of `Ricemath_Mie.Rayleigh`;
    // the measured overloads (`U.Measured`) cover the `_u` form and the correlated `_propagate` form.
    // `anomalous_diffraction_q_ext` and `anomalous_diffraction_q_abs` are `Q_Ext` and `Q_Abs`
    // of `Ricemath_Mie.Anomalous_Diffraction` (plain calls and `Measured` overloads).
    if let Some(rest) = name.strip_prefix("anomalous_diffraction_q_") {
        if rest == "ext" || rest == "abs" {
            let anomalous = ada_names("ricemath_mie-anomalous_diffraction.ads");
            return anomalous.contains(&format!("q_{rest}"));
        }
        return false;
    }
    if let Some(rest) = name.strip_prefix("rayleigh_q_") {
        let (base, uncertain) = match rest
            .strip_suffix("_u")
            .or_else(|| rest.strip_suffix("_propagate"))
        {
            Some(b) => (b, true),
            None => (rest, false),
        };
        if base.ends_with("_batch") {
            return false;
        }
        return rayleigh.contains(&format!("q_{base}")) && (!uncertain || measured);
    }
    false
}

/// Functions that Ada does not have, each with a reason. A name here that Ada has fails the test.
const REASONS: &[(&str, &str)] = &[
    (
        "mean_q_ext_u",
        "not exported; the C and Ada uncertainty forms come with their own task",
    ),
    (
        "mean_q_sca_u",
        "not exported; the C and Ada uncertainty forms come with their own task",
    ),
    (
        "mean_q_abs_u",
        "not exported; the C and Ada uncertainty forms come with their own task",
    ),
    (
        "forward_amplitude_u",
        "not exported; the C and Ada uncertainty forms come with their own task",
    ),
    (
        "back_amplitude_u",
        "not exported; the C and Ada uncertainty forms come with their own task",
    ),
    (
        "q_ext_optical_theorem_u",
        "not exported; the C and Ada uncertainty forms come with their own task",
    ),
    (
        "amplitude_s1_u",
        "not exported; the C and Ada uncertainty forms come with their own task",
    ),
    (
        "amplitude_s2_u",
        "not exported; the C and Ada uncertainty forms come with their own task",
    ),
    (
        "asymmetry_u",
        "not exported; the C and Ada uncertainty forms come with their own task",
    ),
    (
        "q_pr_u",
        "not exported; the C and Ada uncertainty forms come with their own task",
    ),
    (
        "q_back_u",
        "not exported; the C and Ada uncertainty forms come with their own task",
    ),
    (
        "lidar_ratio_u",
        "not exported; the C and Ada uncertainty forms come with their own task",
    ),
    (
        "q_ext_u",
        "not exported; the C and Ada uncertainty forms come with their own task",
    ),
    (
        "q_sca_u",
        "not exported; the C and Ada uncertainty forms come with their own task",
    ),
    (
        "q_abs_u",
        "not exported; the C and Ada uncertainty forms come with their own task",
    ),
    (
        "single_scattering_albedo_u",
        "not exported; the C and Ada uncertainty forms come with their own task",
    ),
    (
        "mueller_s11_u",
        "not exported; the C and Ada uncertainty forms come with their own task",
    ),
    (
        "mueller_s12_u",
        "not exported; the C and Ada uncertainty forms come with their own task",
    ),
    (
        "mueller_s33_u",
        "not exported; the C and Ada uncertainty forms come with their own task",
    ),
    (
        "mueller_s34_u",
        "not exported; the C and Ada uncertainty forms come with their own task",
    ),
    (
        "phase_function_u",
        "not exported; the C and Ada uncertainty forms come with their own task",
    ),
    (
        "linear_polarization_u",
        "not exported; the C and Ada uncertainty forms come with their own task",
    ),
    (
        "batch_kernel",
        "internal hook of the batch module for tests; not an API of a language port",
    ),
    (
        "anomalous_diffraction_q_ext_u",
        "uncertain form of a function that Ada lacks",
    ),
    (
        "anomalous_diffraction_q_abs_u",
        "uncertain form of a function that Ada lacks",
    ),
    (
        "anomalous_diffraction_q_ext_propagate",
        "uncertain form of a function that Ada lacks",
    ),
    (
        "anomalous_diffraction_q_abs_propagate",
        "uncertain form of a function that Ada lacks",
    ),
    (
        "rayleigh_q_sca_batch",
        "batch kernels need the Rust slice SIMD path; Ada loops over the plain call",
    ),
    (
        "rayleigh_q_abs_batch",
        "batch kernels need the Rust slice SIMD path; Ada loops over the plain call",
    ),
    (
        "rayleigh_q_ext_batch",
        "batch kernels need the Rust slice SIMD path; Ada loops over the plain call",
    ),
    (
        "size_parameter_u",
        "Ada uncertainty forms of the physical helpers are not offered yet (see CHANGELOG)",
    ),
    (
        "size_parameter_propagate",
        "Ada uncertainty forms of the physical helpers are not offered yet",
    ),
    (
        "relative_index_u",
        "Ada uncertainty forms of the physical helpers are not offered yet",
    ),
    (
        "relative_index_propagate",
        "Ada uncertainty forms of the physical helpers are not offered yet",
    ),
    (
        "cross_section_u",
        "Ada uncertainty forms of the physical helpers are not offered yet",
    ),
    (
        "cross_section_propagate",
        "Ada uncertainty forms of the physical helpers are not offered yet",
    ),
    (
        "radius_from_size_parameter_u",
        "Ada uncertainty forms of the physical helpers are not offered yet",
    ),
    (
        "radius_from_size_parameter_propagate",
        "Ada uncertainty forms of the physical helpers are not offered yet",
    ),
    (
        "wavelength_from_size_parameter_u",
        "Ada uncertainty forms of the physical helpers are not offered yet",
    ),
    (
        "wavelength_from_size_parameter_propagate",
        "Ada uncertainty forms of the physical helpers are not offered yet",
    ),
    (
        "efficiency_from_cross_section_u",
        "Ada uncertainty forms of the physical helpers are not offered yet",
    ),
    (
        "efficiency_from_cross_section_propagate",
        "Ada uncertainty forms of the physical helpers are not offered yet",
    ),
    (
        "mass_extinction_coefficient_u",
        "Ada uncertainty forms of the physical helpers are not offered yet",
    ),
    (
        "mass_extinction_coefficient_propagate",
        "Ada uncertainty forms of the physical helpers are not offered yet",
    ),
    (
        "henyey_greenstein_phase_u",
        "Ada uncertainty forms of the sampling functions are not offered yet",
    ),
    (
        "henyey_greenstein_phase_propagate",
        "Ada uncertainty forms of the sampling functions are not offered yet",
    ),
    (
        "henyey_greenstein_sample_u",
        "Ada uncertainty forms of the sampling functions are not offered yet",
    ),
    (
        "henyey_greenstein_sample_propagate",
        "Ada uncertainty forms of the sampling functions are not offered yet",
    ),
    (
        "rayleigh_phase_u",
        "Ada uncertainty forms of the sampling functions are not offered yet",
    ),
    (
        "rayleigh_phase_propagate",
        "Ada uncertainty forms of the sampling functions are not offered yet",
    ),
    (
        "rayleigh_phase_sample_u",
        "Ada uncertainty forms of the sampling functions are not offered yet",
    ),
    (
        "rayleigh_phase_sample_propagate",
        "Ada uncertainty forms of the sampling functions are not offered yet",
    ),
];

fn missing() -> Vec<String> {
    let ada = all_ada_names();
    let rayleigh = ada_names("ricemath_mie-rayleigh.ads");
    let rayleigh_text = fs::read_to_string("ada/src/ricemath_mie-rayleigh.ads").unwrap();
    let measured = rayleigh_text.contains("U.Measured");
    rust_functions()
        .into_iter()
        .filter(|n| !in_ada(n, &ada, &rayleigh, measured))
        .collect()
}

#[test]
fn every_rust_function_is_in_ada_or_has_a_reason() {
    let reasons: BTreeSet<&str> = REASONS.iter().map(|(n, _)| *n).collect();
    let unexplained: Vec<String> = missing()
        .into_iter()
        .filter(|n| !reasons.contains(n.as_str()))
        .collect();
    assert!(
        unexplained.is_empty(),
        "Rust functions with no Ada name and no reason: {unexplained:?}"
    );
}

#[test]
fn no_reason_is_stale() {
    let missing: BTreeSet<String> = missing().into_iter().collect();
    let rust = rust_functions();
    for (name, reason) in REASONS {
        assert!(!reason.is_empty(), "{name}: empty reason");
        assert!(
            rust.contains(*name),
            "{name} is not a Rust function any more"
        );
        assert!(
            missing.contains(*name),
            "{name} is in Ada now: remove its reason"
        );
    }
}

#[test]
fn the_three_physical_functions_are_in_ada() {
    let ada = ada_names("ricemath_mie-physical.ads");
    for n in [
        "size_parameter",
        "efficiency_from_cross_section",
        "mass_extinction_coefficient",
    ] {
        assert!(ada.contains(n), "{n} missing in Ada");
    }
}
