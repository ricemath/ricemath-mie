//! Native fixture results, independently checked against the core API.
use ricemath_mie::{self as mie, Complex, Error, Float};
use ricemath_mie_capi::{RmMieErrorDetail, fault_of};
use ricemath_mie_wasm::{FUNCTION_NAMES, Fault, call};
use std::io::{self, Write};
use std::process::ExitCode;

type Check = Result<(), Box<dyn core::error::Error>>;
fn equal<T: core::fmt::Debug + PartialEq + Copy>(got: T, want: T, label: &str) -> Check {
    if got != want {
        return Err(format!("{label}: got {got:?}, expected {want:?}").into());
    }
    Ok(())
}
fn count(n: usize) -> f64 {
    f64::from(u32::try_from(n).unwrap_or(0))
}
#[rustfmt::skip]
fn direct<T: Float>(id: u32, args: &[f64]) -> Result<Vec<f64>, Error> {
    let original = args;
    let mut args = args.iter().copied().map(T::from_f64);
    let x = args.next().unwrap_or(T::ZERO);
    let r = args.next().unwrap_or(T::ZERO);
    let i = args.next().unwrap_or(T::ZERO);
    let mu = args.next().unwrap_or(T::ZERO);
    let m = Complex::new(r, i);
    let series = matches!(id, 0..=2 | 5..=15 | 24..=28);
    let mut work = vec![Complex::default(); if series { mie::coefficients::work_len(x).unwrap_or(0) } else { 0 }];
    macro_rules! scalar { ($e:expr) => { vec![$e?.to_f64()] }; }
    macro_rules! pair { ($e:expr) => {{ let z = $e?; vec![z.re.to_f64(), z.im.to_f64()] }}; }
    Ok(match id {
        0 => pair!(mie::amplitude::amplitude_s1(x, m, mu, &mut work)),
        1 => pair!(mie::amplitude::amplitude_s2(x, m, mu, &mut work)),
        2 => scalar!(mie::asymmetry::asymmetry(x, m, &mut work)),
        3 => {
            let n = mie::coefficients::terms(x).unwrap_or(0);
            let (mut a, mut b) = (vec![Complex::default(); n], vec![Complex::default(); n]);
            let n = mie::coefficients::coefficients(x, m, &mut a, &mut b)?;
            let mut out = vec![count(n)];
            out.extend(a.into_iter().chain(b).flat_map(|z| [z.re.to_f64(), z.im.to_f64()]));
            out
        }
        4 => scalar!(mie::physical::cross_section(x, r)),
        5 => scalar!(mie::phase::linear_polarization(x, m, mu, &mut work)),
        6 => scalar!(mie::mueller::mueller_s11(x, m, mu, &mut work)),
        7 => scalar!(mie::mueller::mueller_s12(x, m, mu, &mut work)),
        8 => scalar!(mie::mueller::mueller_s33(x, m, mu, &mut work)),
        9 => scalar!(mie::mueller::mueller_s34(x, m, mu, &mut work)),
        10 => scalar!(mie::phase::phase_function(x, m, mu, &mut work)),
        11 => scalar!(mie::efficiency::q_abs(x, m, &mut work)),
        12 => scalar!(mie::backscatter::q_back(x, m, &mut work)),
        13 => scalar!(mie::efficiency::q_ext(x, m, &mut work)),
        14 => scalar!(mie::asymmetry::q_pr(x, m, &mut work)),
        15 => scalar!(mie::efficiency::q_sca(x, m, &mut work)),
        16 => scalar!(mie::rayleigh::rayleigh_q_abs(x, m)),
        17 => scalar!(mie::rayleigh::rayleigh_q_ext(x, m)),
        18 => scalar!(mie::rayleigh::rayleigh_q_sca(x, m)),
        19 => pair!(mie::physical::relative_index(Complex::new(x, r), i)),
        20 => scalar!(mie::physical::size_parameter(x, r, i)),
        23 => {
            let n = mie::coefficients::terms(x).unwrap_or(0);
            let (mut c, mut d) = (vec![Complex::default(); n], vec![Complex::default(); n]);
            let n = mie::coefficients::internal_coefficients(x, m, &mut c, &mut d)?;
            let mut out = vec![count(n)];
            out.extend(c.into_iter().chain(d).flat_map(|z| [z.re.to_f64(), z.im.to_f64()]));
            out
        }
        24 => pair!(mie::amplitude::forward_amplitude(x, m, &mut work)),
        25 => pair!(mie::amplitude::back_amplitude(x, m, &mut work)),
        26 => scalar!(mie::amplitude::q_ext_optical_theorem(x, m, &mut work)),
        27 => scalar!(mie::backscatter::lidar_ratio(x, m, &mut work)),
        28 => scalar!(mie::efficiency::single_scattering_albedo(x, m, &mut work)),
        32 => scalar!(mie::efficiency::anomalous_diffraction_q_ext(x, m)),
        33 => scalar!(mie::efficiency::anomalous_diffraction_q_abs(x, m)),
        29..=31 => {
            let n = original.get(2).ok_or(Error::NoValue { reason: "missing count" })?.to_string().parse::<usize>().map_err(|_| Error::NoValue { reason: "invalid count" })?;
            let xs: Vec<T> = original.iter().skip(3).take(n).map(|v| T::from_f64(*v)).collect();
            let weights: Vec<T> = original.iter().skip(3+n).map(|v| T::from_f64(*v)).collect();
            let max_x = xs.iter().copied().fold(T::ZERO, Float::max);
            let mut work = vec![Complex::default(); mie::coefficients::work_len(max_x).unwrap_or(0)];
            let f = match id { 29 => mie::efficiency::mean_q_ext, 30 => mie::efficiency::mean_q_sca, _ => mie::efficiency::mean_q_abs };
            scalar!(f(&xs, &weights, Complex::new(x, r), &mut work))
        }
        34 => scalar!(mie::rayleigh::rayleigh_q_back(x, m)),
        35 => scalar!(mie::rayleigh::rayleigh_q_ext_second_order(x, m)),
        36 => scalar!(mie::phase::henyey_greenstein_phase(x, r)),
        37 => scalar!(mie::phase::henyey_greenstein_sample(x, r)),
        38 => scalar!(mie::phase::rayleigh_phase(x)),
        39 => scalar!(mie::phase::rayleigh_phase_sample(x)),
        40 => scalar!(mie::physical::radius_from_size_parameter(x, r, i)),
        41 => scalar!(mie::physical::wavelength_from_size_parameter(x, r, i)),
        42 => scalar!(mie::physical::efficiency_from_cross_section(x, r)),
        43 => scalar!(mie::physical::mass_extinction_coefficient(x, r, i)),
        21 => vec![count(mie::coefficients::terms(x)?)],
        _ => vec![count(mie::coefficients::work_len(x)?)],
    })
}
fn names(id: u32) -> &'static [&'static str] {
    match id {
        3 => &["x", "m", "a", "a_len", "b", "b_len", "out"],
        4 => &["q", "radius", "out"],
        19 => &["m", "n_medium", "out"],
        20 => &["radius", "wavelength", "n_medium", "out"],
        21 | 22 => &["x", "out"],
        16..=18 | 32..=35 => &["x", "m", "out"],
        36 => &["g", "mu", "out"],
        37 => &["g", "u", "out"],
        38 => &["mu", "out"],
        39 => &["u", "out"],
        40 => &["x", "wavelength", "n_medium", "out"],
        41 => &["x", "radius", "n_medium", "out"],
        42 => &["c", "radius", "out"],
        43 => &["q_ext", "radius", "density", "out"],
        29..=31 => &["xs", "weights", "m", "work", "out"],
        0 | 1 | 5..=10 => &["x", "m", "mu", "work", "work_len", "out"],
        _ => &["x", "m", "work", "work_len", "out"],
    }
}
fn field(d: &RmMieErrorDetail) -> String {
    d.field
        .iter()
        .take_while(|c| **c != 0)
        .map(|c| char::from(c.to_ne_bytes()[0]))
        .collect()
}
fn hex(values: &[f64]) -> String {
    values
        .iter()
        .map(|v| format!("{:016x}", v.to_bits()))
        .collect::<Vec<_>>()
        .join(",")
}
#[rustfmt::skip]
fn check_row<T: Float>(columns: &[&str], fields: &[&str], at: &str, out: &mut impl Write) -> Check {
    equal(fields.len(), columns.len(), "column count")?;
    let get = |name| -> Result<&str, Box<dyn core::error::Error>> {
        let index = columns.iter().position(|c| *c == name).ok_or("missing column")?;
        Ok(*fields.get(index).ok_or("missing field")?)
    };
    let name = get("function")?;
    let id = u32::try_from(FUNCTION_NAMES.iter().position(|n| n.to_bytes() == name.as_bytes()).ok_or("unknown function")?)?;
    let args = ["a1", "a2", "a3", "a4"].into_iter().map(get).collect::<Result<Vec<_>, _>>()?
        .into_iter().filter(|s| *s != "-").map(str::parse::<f64>).collect::<Result<Vec<_>, _>>()?;
    let mut got = Vec::new();
    let dispatched = call::<T>(id, &args, &mut got);
    let reference = direct::<T>(id, &args);
    let (code, detail) = match (dispatched, reference) {
        (Ok(()), Ok(want)) => {
            equal(hex(&got).as_str(), hex(&want).as_str(), "dispatcher/core bits")?;
            equal(get("error")?, "-", "expected fixture error")?;
            (0, "-".to_owned())
        }
        (Err(Fault::Core(d)), Err(e)) => {
            equal(*d, fault_of(&e, names(id)).detail(), "dispatcher/core detail")?;
            equal(get("error")?, format!("InvalidInput:{}", field(&d)).as_str(), "fixture error field")?;
            (d.code, field(&d))
        }
        (a, b) => return Err(format!("dispatcher/core mismatch: {a:?}, {b:?}").into()),
    };
    let selection = if id == 3 { format!("{}:{}", get("n")?, get("part")?) } else { "-".to_owned() };
    let results = if code != 0 { "-".to_owned() } else if id == 3 {
        let n: usize = get("n")?.parse()?;
        let terms = got.len().saturating_sub(1) / 4;
        let offset = 1 + 2 * (n.checked_sub(1).ok_or("zero coefficient order")? + if get("part")? == "b" { terms } else { 0 });
        hex(&[*got.first().ok_or("missing count")?, *got.get(offset).ok_or("coefficient re")?, *got.get(offset + 1).ok_or("coefficient im")?])
    } else { hex(&got) };
    let precision = if T::MANTISSA_DIGITS == 53 { "f64" } else { "f32" };
    writeln!(out, "R\t{precision}\t{name}\t{at}\t{}\t{selection}\t{code}\t{results}\t{detail}", hex(&args))?;
    Ok(())
}
fn table<T: Float>(
    file: &str,
    text: &str,
    expected: usize,
    out: &mut impl Write,
) -> Result<usize, Box<dyn core::error::Error>> {
    let mut lines = text
        .lines()
        .enumerate()
        .filter(|(_, l)| !l.starts_with('#'));
    let (_, header) = lines.next().ok_or("missing header")?;
    let columns: Vec<_> = header.split('\t').collect();
    let mut failures = 0;
    let mut count = 0;
    for (line, row) in lines {
        count += 1;
        let fields: Vec<_> = row.split('\t').collect();
        let at = format!("{file}:{}", line + 1);
        let check = check_row::<T>(&columns, &fields, &at, out);
        // Collect failures so every failing fixture is identified.
        if let Err(e) = check {
            writeln!(io::stderr().lock(), "{at}: {e}")?;
            failures += 1;
        }
    }
    equal(count, expected, &format!("{file}: fixture count"))?;
    if failures > 0 {
        return Err(format!("{file}: {failures} failed rows").into());
    }
    Ok(count)
}
#[rustfmt::skip]
fn extended<T: Float>(out: &mut impl Write) -> Check {
    let precision = if T::MANTISSA_DIGITS == 53 { "f64" } else { "f32" };
    let suffix = if precision == "f64" { "" } else { "_f32" };
    let mut count_rows = 0;
    for family in ["edge_amplitudes", "lidar_ratio", "size_distribution", "anomalous_diffraction", "internal_coefficients", "rayleigh_more", "physical_more", "phase_sampling"] {
        let file = format!("{family}{suffix}.tsv");
        let text = std::fs::read_to_string(format!("tests/data/{file}"))?;
        for (line, row) in text.lines().enumerate().filter(|(_, r)| !r.starts_with('#') && !r.is_empty()) {
            let c: Vec<_> = row.split('\t').collect();
            let get = |i| c.get(i).copied().ok_or("missing fixture field");
            let name = get(0)?;
            if name == "function" { continue; }
            let id = u32::try_from(FUNCTION_NAMES.iter().position(|n| n.to_bytes() == name.as_bytes()).ok_or("unknown function")?)?;
            let list = |v: &str| -> Result<Vec<f64>, Box<dyn core::error::Error>> {
                if v.is_empty() || v == "-" { return Ok(Vec::new()); }
                Ok(v.split(',').map(str::parse).collect::<Result<_, _>>()?)
            };
            let args = if family == "size_distribution" {
                if get(10)? == "work" { continue; } // Caller workspace is not an Excel argument.
                let (xs, weights) = (list(get(1)?)?, list(get(2)?)?);
                if id == 28 { vec![*xs.first().ok_or("missing node")?, get(3)?.parse()?, get(4)?.parse()?] }
                else { [vec![get(3)?.parse()?, get(4)?.parse()?, count(xs.len())], xs, weights].concat() }
            } else if family == "phase_sampling" {
                let skip = usize::from(name.starts_with("rayleigh_"));
                (1 + skip..=2).map(|k| Ok(get(k)?.parse()?)).collect::<Result<Vec<f64>, Box<dyn core::error::Error>>>()?
            } else if matches!(family, "rayleigh_more" | "physical_more") {
                (1..=3).map(get).collect::<Result<Vec<_>, _>>()?.into_iter().filter(|v| *v != "-").map(str::parse::<f64>).collect::<Result<Vec<_>, _>>()?
            } else { vec![get(1)?.parse()?, get(2)?.parse()?, get(3)?.parse()?] };
            let mut got = Vec::new();
            let (code, detail) = match (call::<T>(id, &args, &mut got), direct::<T>(id, &args)) {
                (Ok(()), Ok(want)) => { equal(hex(&got).as_str(), hex(&want).as_str(), "extended core bits")?; (0, "-".to_owned()) }
                (Err(Fault::Core(d)), Err(e)) => { equal(*d, fault_of(&e, names(id)).detail(), "extended core error")?; (d.code, if field(&d).is_empty() { "-".to_owned() } else { field(&d) }) }
                (a,b) => return Err(format!("{file}:{line}: {a:?} / {b:?}").into()),
            };
            let result = if code == 0 { hex(&got) } else { "-".to_owned() };
            writeln!(out, "R\t{precision}\t{}\t{file}:{}\t{}\t-\t{code}\t{result}\t{detail}", get(0)?, line+1, hex(&args))?;
            count_rows += 1;
        }
    }
    writeln!(out, "END {count_rows}")?;
    Ok(())
}
fn run() -> Check {
    if std::env::args().any(|a| a == "--excel") {
        return extended::<f64>(&mut io::stdout().lock());
    }
    if std::env::args().any(|a| a == "--sverif") {
        let text = include_str!("../../tests/sverif/generated/fresh_points.tsv");
        let mut lines = text.lines().filter(|line| !line.starts_with('#'));
        let columns: Vec<_> = lines.next().ok_or("missing header")?.split('\t').collect();
        let mut out = io::stdout().lock();
        let mut count = 0;
        for line in lines
            .filter(|line| line.starts_with("f64\tq_ext\t"))
            .take(10)
        {
            let fields: Vec<_> = line.split('\t').collect();
            check_row::<f64>(&columns, &fields, "sverif", &mut out)?;
            count += 1;
        }
        equal(count, 10, "fresh tuples")?;
        writeln!(out, "END {count}")?;
        return Ok(());
    }
    // Check the added export without changing the shared fixture stream.
    for x in [2_f64.powi(-20), 2.0, 100.0] {
        let args = [x, 1.5, 0.01];
        let mut got = Vec::new();
        call::<f64>(23, &args, &mut got).map_err(|e| format!("{e:?}"))?;
        equal(
            hex(&got).as_str(),
            hex(&direct::<f64>(23, &args)?).as_str(),
            "internal f64 bits",
        )?;
        call::<f32>(23, &args, &mut got).map_err(|e| format!("{e:?}"))?;
        equal(
            hex(&got).as_str(),
            hex(&direct::<f32>(23, &args)?).as_str(),
            "internal f32 bits",
        )?;
    }
    let mut out = io::stdout().lock();
    let a = table::<f64>(
        "values.tsv",
        include_str!("../../tests/fixtures/values.tsv"),
        8230,
        &mut out,
    );
    let b = table::<f32>(
        "values_f32.tsv",
        include_str!("../../tests/fixtures/values_f32.tsv"),
        7845,
        &mut out,
    );
    writeln!(out, "END {}", a? + b?)?;
    Ok(())
}
fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            let _ = writeln!(io::stderr().lock(), "fixture results failed: {e}");
            ExitCode::FAILURE
        }
    }
}
