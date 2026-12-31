//! Pin the plain API. Regenerate explicitly with:
//! `nice -n 10 cargo test --offline --locked -j 2 --test plain_api_unchanged emit_plain_baseline -- --ignored --nocapture | python3 -I tools/oracle/gen_plain_api.py`
//! The test reads sources and prints candidate data; only the generator writes the baseline.
use ricemath_mie::{
    Complex, Float, amplitude, asymmetry, backscatter, coefficients, efficiency, mueller, phase,
    physical, rayleigh,
};
use std::{
    collections::BTreeMap,
    fs,
    io::{self, Write},
    path::Path,
};

type Check = Result<(), Box<dyn core::error::Error>>;

fn exports(text: &str, rows: &mut BTreeMap<String, String>) -> Check {
    for tail in text.split("pub use ").skip(1) {
        let statement = tail.split(';').next().ok_or("export")?;
        if let Some((prefix, names)) = statement.split_once('{') {
            for name in names
                .trim_end_matches('}')
                .split(',')
                .map(str::trim)
                .filter(|n| !n.is_empty())
            {
                rows.insert(
                    format!("export|{prefix}{name}"),
                    format!("pub use {prefix}{name};"),
                );
            }
        } else {
            rows.insert(
                format!("export|{statement}"),
                format!("pub use {statement};"),
            );
        }
    }
    Ok(())
}

fn qualified_name(module: &str, name: &str, before: &[&str], indented: bool) -> String {
    let parent = before.iter().rev().find_map(|line| {
        line.strip_prefix("pub mod ")
            .and_then(|text| text.split_whitespace().next())
    });
    match (indented, parent) {
        (true, Some(parent)) => format!("{module}::{parent}::{name}"),
        _ => format!("{module}::{name}"),
    }
}

fn signatures() -> Result<BTreeMap<String, String>, Box<dyn core::error::Error>> {
    let mut rows = BTreeMap::new();
    for entry in fs::read_dir(Path::new(env!("CARGO_MANIFEST_DIR")).join("src"))? {
        let path = entry?.path();
        if path.extension().is_none_or(|e| e != "rs") {
            continue;
        }
        let module = path
            .file_stem()
            .and_then(|s| s.to_str())
            .ok_or("module name")?;
        let source = fs::read_to_string(&path)?;
        let source = source.split("\n#[cfg(test)]").next().ok_or("source")?;
        let source = if module == "float" {
            source.split("pub(crate) fn").next().ok_or("trait")?
        } else {
            source
        };
        let lines: Vec<_> = source
            .lines()
            .filter(|l| !l.trim_start().starts_with("//"))
            .collect();
        let text = lines.join("\n");
        for (i, line) in lines.iter().enumerate() {
            let line = line.trim();
            let start = if module == "float" {
                line.starts_with("fn ")
            } else {
                line.starts_with("pub fn ") || line.starts_with("pub const fn ")
            };
            if !start {
                continue;
            }
            let tail = lines.iter().skip(i).copied().collect::<Vec<_>>().join(" ");
            let signature = tail
                .split(['{', ';'])
                .next()
                .ok_or("signature")?
                .split_whitespace()
                .collect::<Vec<_>>()
                .join(" ");
            let name = signature
                .split("fn ")
                .nth(1)
                .ok_or("function")?
                .split(['<', '('])
                .next()
                .ok_or("name")?;
            let name = qualified_name(
                module,
                name,
                lines.get(..i).ok_or("prefix")?,
                lines
                    .get(i)
                    .is_some_and(|line| line.starts_with("    pub ")),
            );
            rows.insert(format!("rust|{name}"), signature);
        }
        if module == "lib" {
            exports(&text, &mut rows)?;
        }
    }
    let header = fs::read_to_string("capi/include/ricemath_mie.h")?;
    for line in header
        .lines()
        .filter(|l| l.contains("rm_mie_") && l.ends_with(");"))
    {
        let name = line
            .split('(')
            .next()
            .ok_or("C signature")?
            .split_whitespace()
            .last()
            .ok_or("C name")?
            .trim_start_matches('*');
        rows.insert(
            format!("c|{name}"),
            line.split_whitespace().collect::<Vec<_>>().join(" "),
        );
    }
    Ok(rows)
}

fn scalar_rows<T: Float>(
    kind: &str,
    bits: impl Fn(T) -> String,
    rows: &mut BTreeMap<String, String>,
) -> Check {
    for (point, x) in [0.125, 0.75, 2.5].into_iter().enumerate() {
        let x = T::from_f64(x);
        let m = Complex::new(T::from_f64(1.5), T::from_f64(0.125));
        let mu = T::from_f64(0.25);
        let mut work = vec![Complex::default(); coefficients::work_len(x)?];
        macro_rules! scalar {
            ($($function:path => ($($arg:expr),*)),* $(,)?) => {
                $(rows.insert(
                    format!("bits|{}|{kind}|{point}", stringify!($function)),
                    bits($function($($arg),*)?),
                );)*
            };
        }
        macro_rules! complex {
            ($($function:path => ($($arg:expr),*)),* $(,)?) => {
                $(let value = $function($($arg),*)?;
                rows.insert(
                    format!("bits|{}|{kind}|{point}", stringify!($function)),
                    format!("{},{}", bits(value.re), bits(value.im)),
                );)*
            };
        }
        rows.insert(
            format!("bits|asymmetry::asymmetry|{kind}|{point}"),
            bits(asymmetry(x, m, &mut work)?),
        );
        scalar!(
            efficiency::q_ext => (x, m, &mut work),
            efficiency::q_sca => (x, m, &mut work),
            efficiency::q_abs => (x, m, &mut work),
            efficiency::single_scattering_albedo => (x, m, &mut work),
            asymmetry::q_pr => (x, m, &mut work),
            backscatter::q_back => (x, m, &mut work),
            backscatter::lidar_ratio => (x, m, &mut work),
            amplitude::q_ext_optical_theorem => (x, m, &mut work),
            mueller::mueller_s11 => (x, m, mu, &mut work),
            mueller::mueller_s12 => (x, m, mu, &mut work),
            mueller::mueller_s33 => (x, m, mu, &mut work),
            mueller::mueller_s34 => (x, m, mu, &mut work),
            phase::phase_function => (x, m, mu, &mut work),
            phase::linear_polarization => (x, m, mu, &mut work),
            rayleigh::rayleigh_q_sca => (x, m),
            rayleigh::rayleigh_q_abs => (x, m),
            rayleigh::rayleigh_q_ext => (x, m),
            rayleigh::rayleigh_q_back => (x, m),
            rayleigh::rayleigh_q_ext_second_order => (x, m),
            efficiency::anomalous_diffraction_q_ext => (x, m),
            efficiency::anomalous_diffraction_q_abs => (x, m),
            physical::size_parameter => (x, T::ONE, T::ONE),
            physical::cross_section => (x, T::ONE),
            physical::radius_from_size_parameter => (x, T::ONE, T::ONE),
            physical::wavelength_from_size_parameter => (x, T::ONE, T::ONE),
            physical::efficiency_from_cross_section => (x, T::ONE),
            physical::mass_extinction_coefficient => (x, T::ONE, T::ONE),
            phase::henyey_greenstein_phase => (mu, x / T::from_f64(4.0)),
            phase::henyey_greenstein_sample => (mu, x / T::from_f64(4.0)),
            phase::rayleigh_phase => (x / T::from_f64(4.0)),
            phase::rayleigh_phase_sample => (x / T::from_f64(4.0)),
        );
        complex!(
            amplitude::forward_amplitude => (x, m, &mut work),
            amplitude::back_amplitude => (x, m, &mut work),
            amplitude::amplitude_s1 => (x, m, mu, &mut work),
            amplitude::amplitude_s2 => (x, m, mu, &mut work),
            physical::relative_index => (m, x),
        );
    }
    Ok(())
}

fn helper_rows<T: Float>(
    kind: &str,
    bits: impl Fn(T) -> String,
    rows: &mut BTreeMap<String, String>,
) -> Check {
    for (point, input) in [0.125, 0.75, 2.5].into_iter().enumerate() {
        let x = T::from_f64(input);
        let z = Complex::new(x, T::HALF);
        let values = [
            ("float::from_f64", vec![T::from_f64(input)]),
            ("float::abs", vec![Float::abs(-x)]),
            ("float::min", vec![Float::min(x, T::ONE)]),
            ("float::max", vec![Float::max(x, T::ONE)]),
            ("float::sqrt", vec![Float::sqrt(x)]),
            ("float::cbrt", vec![Float::cbrt(x)]),
            ("float::sin", vec![Float::sin(x)]),
            ("float::cos", vec![Float::cos(x)]),
            ("float::hypot", vec![Float::hypot(x, T::HALF)]),
            ("complex::new", vec![z.re, z.im]),
            (
                "complex::real",
                vec![Complex::real(x).re, Complex::real(x).im],
            ),
            ("complex::conj", vec![z.conj().re, z.conj().im]),
            ("complex::norm_sqr", vec![z.norm_sqr()]),
            ("complex::abs", vec![z.abs()]),
            ("complex::scale", vec![z.scale(x).re, z.scale(x).im]),
        ];
        for (name, values) in values {
            let value = values.into_iter().map(&bits).collect::<Vec<_>>().join(",");
            rows.insert(format!("bits|{name}|{kind}|{point}"), value);
        }
        rows.insert(
            format!("bits|float::to_f64|{kind}|{point}"),
            format!("{:016x}", x.to_f64().to_bits()),
        );
        rows.insert(
            format!("integer|coefficients::terms|{kind}|{point}"),
            coefficients::terms(x)?.to_string(),
        );
        rows.insert(
            format!("integer|coefficients::work_len|{kind}|{point}"),
            coefficients::work_len(x)?.to_string(),
        );
        rows.insert(
            format!("bool|float::is_finite|{kind}|{point}"),
            Float::is_finite(x).to_string(),
        );
        rows.insert(
            format!("bool|float::is_nan|{kind}|{point}"),
            Float::is_nan(x).to_string(),
        );
        rows.insert(
            format!("bool|complex::is_finite|{kind}|{point}"),
            z.is_finite().to_string(),
        );
    }
    Ok(())
}

fn mean_rows<T: Float>(
    kind: &str,
    bits: impl Fn(T) -> String,
    rows: &mut BTreeMap<String, String>,
) -> Check {
    for (point, input) in [0.125, 0.75, 2.5].into_iter().enumerate() {
        let x = T::from_f64(input);
        let xs = [x, T::TWO * x];
        let weights = [T::from_f64(0.25), T::from_f64(0.75)];
        let m = Complex::new(T::from_f64(1.5), T::from_f64(0.125));
        let mut work = vec![Complex::default(); coefficients::work_len(T::TWO * x)?];
        let values = [
            (
                "mean_q_ext",
                efficiency::mean_q_ext(&xs, &weights, m, &mut work)?,
            ),
            (
                "mean_q_sca",
                efficiency::mean_q_sca(&xs, &weights, m, &mut work)?,
            ),
            (
                "mean_q_abs",
                efficiency::mean_q_abs(&xs, &weights, m, &mut work)?,
            ),
        ];
        for (name, value) in values {
            rows.insert(
                format!("bits|efficiency::{name}|{kind}|{point}"),
                bits(value),
            );
        }
    }
    Ok(())
}

fn current() -> Result<BTreeMap<String, String>, Box<dyn core::error::Error>> {
    let mut rows = signatures()?;
    macro_rules! collect {
        ($function:ident) => {
            $function::<f64>("f64", |v| format!("{:016x}", v.to_bits()), &mut rows)?;
            $function::<f32>("f32", |v| format!("{:08x}", v.to_bits()), &mut rows)?;
        };
    }
    collect!(helper_rows);
    collect!(mean_rows);
    collect!(scalar_rows);

    Ok(rows)
}

fn compare(pinned: &str, actual: &BTreeMap<String, String>) -> Result<(), String> {
    let mut count = 0;
    for line in pinned
        .lines()
        .filter(|l| !l.starts_with('#') && !l.is_empty())
    {
        let (key, value) = line
            .split_once(" = ")
            .ok_or_else(|| format!("bad pin: {line}"))?;
        if actual.get(key).is_none_or(|found| found != value) {
            return Err(format!(
                "plain API changed or missing: {key}; pinned {value}; found {:?}",
                actual.get(key)
            ));
        }
        count += 1;
    }
    if count == 0 {
        return Err("empty plain API baseline".into());
    }
    Ok(())
}

#[test]
fn plain_signatures_and_result_bits_are_unchanged() -> Check {
    // Given the baseline, when calls and source signatures are read, then every old entry agrees.
    let pinned = fs::read_to_string("tests/data/plain_api.txt")?;
    compare(&pinned, &current()?)?;
    Ok(())
}

#[test]
fn changed_or_missing_pin_names_the_function() {
    // Given changed or missing entries, when compared, then failures name the function; additions pass.
    let baseline = "bits|physical::size_parameter|f64|0 = 1234";
    let key = "bits|physical::size_parameter|f64|0".to_owned();
    let mut rows = BTreeMap::from([(key.clone(), "1234".to_owned())]);
    rows.insert("new_function".into(), "allowed".into());
    assert!(compare(baseline, &rows).is_ok());
    rows.insert(key.clone(), "1235".into());
    assert!(compare(baseline, &rows).is_err_and(|e| e.contains("size_parameter")));
    rows.remove(&key);
    assert!(compare(baseline, &rows).is_err_and(|e| e.contains("size_parameter")));
    for prefix in ["rust", "c"] {
        let pin = format!("{prefix}|size_parameter = old signature");
        assert!(compare(&pin, &rows).is_err_and(|e| e.contains("size_parameter")));
    }
}

#[test]
fn uncertainty_table_covers_public_functions() -> Check {
    // Given the scope table, when compared with src, then every public function has a classification.
    let table = fs::read_to_string("docs/uncertainty-scope.md")?;
    for key in signatures()?.keys().filter(|k| k.starts_with("rust|")) {
        let name = key.trim_start_matches("rust|");
        // The uncertain forms and the module `uncertain` are additions, not plain functions.
        if name.starts_with("uncertain::")
            || ["_u_f32", "_u", "_propagate"]
                .iter()
                .any(|s| name.ends_with(s))
        {
            continue;
        }
        let prefix = format!("| `{name}` | ");
        let row = table
            .lines()
            .find(|l| l.starts_with(&prefix))
            .ok_or_else(|| format!("missing scope: {name}"))?;
        assert!(
            row.contains("| In scope |") || row.contains("| Out: "),
            "{name}"
        );
    }
    Ok(())
}

#[test]
#[ignore = "explicit baseline generator; emits candidate rows without writing files"]
fn emit_plain_baseline() -> Check {
    let mut out = io::stdout().lock();
    for (key, value) in current()? {
        writeln!(out, "PIN {key} = {value}")?;
    }
    Ok(())
}

// not here: error_kind: C boundary function, gives a code; checked by the C tests
// not here: error_kind_name: C boundary function, gives a text
// not here: note_text: C boundary function, gives a text
// not here: version: C boundary function, gives a text

/// All ricemath libraries use one `libm` version; another one makes two libraries unusable together.
#[test]
fn libm_version_is_exact() -> Check {
    let text = fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml"))?;
    let line = text
        .lines()
        .find(|l| l.trim_start().starts_with("libm"))
        .ok_or("no libm line")?;
    assert!(line.contains("\"=0.2.16\""), "libm is not pinned: {line}");
    assert!(!line.contains("force-soft-floats"), "force-soft-floats set");
    Ok(())
}
