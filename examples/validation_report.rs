//! Replay all public functions against the fixtures and write deterministic JSON.

#[path = "../tests/common/mod.rs"]
mod common;

use std::fs::File;
use std::io::{self, BufWriter, Write};

use ricemath_mie::amplitude::{back_amplitude, forward_amplitude, q_ext_optical_theorem};
use ricemath_mie::backscatter::lidar_ratio;
use ricemath_mie::coefficients::internal_coefficients;
use ricemath_mie::efficiency::{
    anomalous_diffraction_q_abs, anomalous_diffraction_q_ext, mean_q_abs, mean_q_ext, mean_q_sca,
    single_scattering_albedo,
};
use ricemath_mie::phase::{
    henyey_greenstein_phase, henyey_greenstein_sample, rayleigh_phase, rayleigh_phase_sample,
};
use ricemath_mie::physical::{
    efficiency_from_cross_section, mass_extinction_coefficient, radius_from_size_parameter,
    wavelength_from_size_parameter,
};
use ricemath_mie::rayleigh::{rayleigh_q_back, rayleigh_q_ext_second_order};
use ricemath_mie::{
    Complex, Error, Float, amplitude_s1, amplitude_s2, asymmetry, coefficients, cross_section,
    linear_polarization, mueller_s11, mueller_s12, mueller_s33, mueller_s34, phase_function, q_abs,
    q_back, q_ext, q_pr, q_sca, rayleigh_q_abs, rayleigh_q_ext, rayleigh_q_sca, relative_index,
    size_parameter, terms, work_len,
};

/// Read a required argument, reporting malformed fixture rows.
fn argument<T: Float>(args: &[T], index: usize) -> Result<T, Error> {
    args.get(index).copied().ok_or(Error::InvalidInput {
        name: "args",
        reason: "missing fixture argument",
    })
}

/// Select the coefficient of a fixture row, as in `tests/coefficients.rs`.
fn coefficient<T: Float>(args: &[T], n: usize, part: &str) -> Result<Complex<T>, Error> {
    let x = argument(args, 0)?;
    let len = terms(x).unwrap_or(0);
    let (mut a, mut b) = (vec![Complex::default(); len], vec![Complex::default(); len]);
    coefficients(x, common::m(args), &mut a, &mut b)?;
    let values = if part == "a" { a } else { b };
    n.checked_sub(1)
        .and_then(|i| values.get(i))
        .copied()
        .ok_or(Error::InvalidInput {
            name: "n",
            reason: "missing coefficient order",
        })
}

/// Evaluate functions with an angle argument.
fn angular<T: Float>(name: &str, a: &[T]) -> Result<Complex<T>, Error> {
    let x = argument(a, 0)?;
    let mu = argument(a, 3)?;
    let m = common::m(a);
    let mut work = common::work(x);
    match name {
        "amplitude_s1" => amplitude_s1(x, m, mu, &mut work),
        "amplitude_s2" => amplitude_s2(x, m, mu, &mut work),
        "mueller_s11" => mueller_s11(x, m, mu, &mut work).map(common::re),
        "mueller_s12" => mueller_s12(x, m, mu, &mut work).map(common::re),
        "mueller_s33" => mueller_s33(x, m, mu, &mut work).map(common::re),
        "mueller_s34" => mueller_s34(x, m, mu, &mut work).map(common::re),
        "phase_function" => phase_function(x, m, mu, &mut work).map(common::re),
        "linear_polarization" => linear_polarization(x, m, mu, &mut work).map(common::re),
        _ => Err(Error::InvalidInput {
            name: "function",
            reason: "unknown angular function",
        }),
    }
}

/// Evaluate one fixture row without changing the arithmetic of the public functions.
fn evaluate<T: Float>(name: &str, a: &[T], n: usize, part: &str) -> Result<Complex<T>, Error> {
    let x = argument(a, 0)?;
    if name.ends_with("_batch") {
        let mut out = [Ok(T::ZERO)];
        let batch = match name {
            "rayleigh_q_sca_batch" => ricemath_mie::rayleigh_q_sca_batch,
            "rayleigh_q_abs_batch" => ricemath_mie::rayleigh_q_abs_batch,
            _ => ricemath_mie::rayleigh_q_ext_batch,
        };
        assert_eq!(batch(&[x], &[common::m(a)], &mut out), Ok(()));
        return out.first().copied().unwrap_or(Ok(T::NAN)).map(common::re);
    }
    let as_t = |v: usize| {
        let count = u32::try_from(v).map_err(|_| Error::NoValue {
            reason: "count exceeds u32",
        })?;
        Ok(common::re(T::from_f64(f64::from(count))))
    };
    match name {
        "terms" => terms(x).and_then(as_t),
        "work_len" => work_len(x).and_then(as_t),
        "coefficients" => coefficient(a, n, part),
        "size_parameter" => size_parameter(x, argument(a, 1)?, argument(a, 2)?).map(common::re),
        "relative_index" => relative_index(Complex::new(x, argument(a, 1)?), argument(a, 2)?),
        "cross_section" => cross_section(x, argument(a, 1)?).map(common::re),
        "asymmetry" => asymmetry(x, common::m(a), &mut common::work(x)).map(common::re),
        "q_pr" => q_pr(x, common::m(a), &mut common::work(x)).map(common::re),
        "q_back" => q_back(x, common::m(a), &mut common::work(x)).map(common::re),
        "q_ext" => q_ext(x, common::m(a), &mut common::work(x)).map(common::re),
        "q_sca" => q_sca(x, common::m(a), &mut common::work(x)).map(common::re),
        "q_abs" => q_abs(x, common::m(a), &mut common::work(x)).map(common::re),
        "rayleigh_q_sca" => rayleigh_q_sca(x, common::m(a)).map(common::re),
        "rayleigh_q_abs" => rayleigh_q_abs(x, common::m(a)).map(common::re),
        "rayleigh_q_ext" => rayleigh_q_ext(x, common::m(a)).map(common::re),
        _ => angular(name, a),
    }
}

/// Module declaration order in `src/lib.rs`, then function definition order.
fn reports<T: Float>() -> Vec<(&'static str, common::Report)> {
    let mut all: Vec<(&'static str, common::Report)> = [
        "amplitude_s1",
        "amplitude_s2",
        "asymmetry",
        "q_pr",
        "q_back",
        "terms",
        "work_len",
        "coefficients",
        "q_ext",
        "q_sca",
        "q_abs",
        "mueller_s11",
        "mueller_s12",
        "mueller_s33",
        "mueller_s34",
        "phase_function",
        "linear_polarization",
        "size_parameter",
        "relative_index",
        "cross_section",
        "rayleigh_q_sca",
        "rayleigh_q_abs",
        "rayleigh_q_ext",
        "rayleigh_q_sca_batch",
        "rayleigh_q_abs_batch",
        "rayleigh_q_ext_batch",
    ]
    .into_iter()
    .map(|name| {
        (
            name,
            common::replay::<T, _>(name.trim_end_matches("_batch"), |a, n, p| {
                evaluate(name, a, n, p)
            }),
        )
    })
    .collect();
    all.extend(extra::<T>());
    all
}

/// The tab-separated columns of a fixture row (a missing column reads as empty text).
struct Cols<'a>(Vec<&'a str>);

impl<'a> Cols<'a> {
    fn at(&self, i: usize) -> &'a str {
        self.0.get(i).copied().unwrap_or("")
    }
}

/// The result of one fixture row of the later functions.
struct Row {
    is_error: bool,
    has_x: bool,
    /// Error of route O in units of `eps * scale` (0 for an error row).
    units: f64,
}

/// A value row: check `err <= k * eps * scale` as the test of the function does.
fn value_row<T: Float>(line: &str, err: f64, scale: f64, k: f64, has_x: bool) -> Row {
    let unit = T::EPSILON.to_f64() * scale;
    assert!(
        err <= k * unit,
        "{line}: error {err:e}, bound {:e}",
        k * unit
    );
    Row {
        is_error: false,
        has_x,
        units: if unit > 0.0 { err / unit } else { 0.0 },
    }
}

/// An error row: the result must be the named `InvalidInput`, or `NoValue` for `NoValue`.
fn error_row<V: core::fmt::Debug>(line: &str, got: &Result<V, Error>, want: &str) -> Row {
    let ok = match got {
        Err(Error::InvalidInput { name, .. }) => *name == want,
        Err(Error::NoValue { .. }) => want == "NoValue",
        _ => false,
    };
    assert!(ok, "{line}: expected {want}, got {got:?}");
    Row {
        is_error: true,
        has_x: false,
        units: 0.0,
    }
}

/// An error row where any `InvalidInput` or `NoValue` is accepted.
fn any_error_row<V: core::fmt::Debug>(line: &str, got: &Result<V, Error>) -> Row {
    assert!(
        matches!(got, Err(Error::InvalidInput { .. } | Error::NoValue { .. })),
        "{line}: {got:?}"
    );
    Row {
        is_error: true,
        has_x: false,
        units: 0.0,
    }
}

/// Replay the rows of one function in a data file; `f` gets the tab-separated columns.
fn tally<T: Float>(
    f64_data: &str,
    f32_data: &str,
    name: &str,
    f: impl Fn(&str, &Cols<'_>) -> Row,
) -> common::Report {
    let data = if T::MANTISSA_DIGITS == 53 {
        f64_data
    } else {
        f32_data
    };
    let mut report = common::Report::default();
    for line in data
        .lines()
        .filter(|l| !l.starts_with('#') && !l.trim().is_empty())
    {
        let c = Cols(line.split('\t').collect());
        if c.at(0) != name || c.0.len() < 5 {
            continue;
        }
        let row = f(line, &c);
        report.rows += 1;
        report.error_rows += usize::from(row.is_error);
        report.x_rows += usize::from(row.has_x);
        report.worst = report.worst.max(row.units);
    }
    assert!(report.rows > 0, "no rows of {name}");
    report
}

/// A number field, including `nan` and `inf`.
fn num<T: Float>(s: &str) -> T {
    T::from_f64(common::num(s))
}

fn edge<T: Float>(name: &str) -> common::Report {
    tally::<T>(
        include_str!("../tests/data/edge_amplitudes.tsv"),
        include_str!("../tests/data/edge_amplitudes_f32.tsv"),
        name,
        |line, r| {
            let x = num::<T>(r.at(1));
            let m = Complex::new(num::<T>(r.at(2)), num::<T>(r.at(3)));
            let mut work = vec![
                Complex::default();
                if r.at(4) == "work" {
                    0
                } else {
                    work_len(x).unwrap_or(0)
                }
            ];
            let got = match name {
                "forward_amplitude" => forward_amplitude(x, m, &mut work),
                "back_amplitude" => back_amplitude(x, m, &mut work),
                _ => q_ext_optical_theorem(x, m, &mut work).map(common::re),
            };
            if r.at(4) != "-" {
                return error_row(line, &got, r.at(4));
            }
            let g = got.unwrap_or_default();
            let o = (common::num(r.at(5)), common::opt(r.at(6)).unwrap_or(0.0));
            let err = (g.re.to_f64() - o.0).hypot(g.im.to_f64() - o.1);
            value_row::<T>(line, err, common::num(r.at(7)), common::num(r.at(8)), false)
        },
    )
}

fn lidar<T: Float>() -> common::Report {
    tally::<T>(
        include_str!("../tests/data/lidar_ratio.tsv"),
        include_str!("../tests/data/lidar_ratio_f32.tsv"),
        "lidar_ratio",
        |line, c| {
            let (x, m) = (
                num::<T>(c.at(1)),
                Complex::new(num::<T>(c.at(2)), num::<T>(c.at(3))),
            );
            let got = if c.at(4) == "InvalidInput:work" {
                let mut short = vec![Complex::default(); work_len(x).unwrap_or(1) - 1];
                lidar_ratio(x, m, &mut short)
            } else if c.at(4) == "InvalidInput:x" {
                lidar_ratio(x, m, &mut [])
            } else {
                lidar_ratio(x, m, &mut common::work(x))
            };
            if c.at(4) != "-" {
                return any_error_row(line, &got);
            }
            let err = (got.unwrap_or(T::NAN).to_f64() - common::num(c.at(5))).abs();
            value_row::<T>(
                line,
                err,
                common::num(c.at(6)),
                common::num(c.at(7)),
                c.at(8) != "-",
            )
        },
    )
}

fn internal<T: Float>() -> common::Report {
    tally::<T>(
        include_str!("../tests/data/internal_coefficients.tsv"),
        include_str!("../tests/data/internal_coefficients_f32.tsv"),
        "internal_coefficients",
        |line, r| {
            let zero = Complex::real(T::ZERO);
            let (x, m) = (
                num::<T>(r.at(1)),
                Complex::new(num::<T>(r.at(2)), num::<T>(r.at(3))),
            );
            let (mut c, mut d) = (vec![zero; 150], vec![zero; 150]);
            if r.at(5) == "c" {
                c.clear();
            }
            if r.at(5) == "d" {
                d.clear();
            }
            let got = internal_coefficients(x, m, &mut c, &mut d);
            if r.at(5) != "-" {
                return error_row(line, &got, r.at(5));
            }
            assert_eq!(got, terms(x), "{line}");
            let n = r.at(4).parse::<usize>().unwrap_or(1) - 1;
            let k: f64 = common::num(r.at(14));
            let scale: f64 = common::num(r.at(15));
            let mut units = 0.0_f64;
            for (y, i) in [(c.get(n), 6), (d.get(n), 8)] {
                let y = y.copied().unwrap_or(zero);
                let o = (common::num(r.at(i)), common::num(r.at(i + 1)));
                let err = (y.re.to_f64() - o.0).hypot(y.im.to_f64() - o.1);
                units = units.max(value_row::<T>(line, err, scale, k, true).units);
            }
            Row {
                is_error: false,
                has_x: true,
                units,
            }
        },
    )
}

fn anomalous<T: Float>(name: &str) -> common::Report {
    tally::<T>(
        include_str!("../tests/data/anomalous_diffraction.tsv"),
        include_str!("../tests/data/anomalous_diffraction_f32.tsv"),
        name,
        |line, c| {
            let (x, m) = (
                num::<T>(c.at(1)),
                Complex::new(num::<T>(c.at(2)), num::<T>(c.at(3))),
            );
            let got = if name.ends_with("q_ext") {
                anomalous_diffraction_q_ext(x, m)
            } else {
                anomalous_diffraction_q_abs(x, m)
            };
            if c.at(8) != "-" {
                return error_row(line, &got, c.at(8));
            }
            let err = (got.unwrap_or(T::NAN).to_f64() - common::num(c.at(4))).abs();
            value_row::<T>(
                line,
                err,
                common::num(c.at(6)),
                common::num(c.at(7)),
                c.at(5) != "-",
            )
        },
    )
}

fn distribution<T: Float>(name: &str) -> common::Report {
    tally::<T>(
        include_str!("../tests/data/size_distribution.tsv"),
        include_str!("../tests/data/size_distribution_f32.tsv"),
        name,
        |line, c| {
            let list = |s: &str| s.split_terminator(',').map(num::<T>).collect::<Vec<T>>();
            let (xs, ws) = (list(c.at(1)), list(c.at(2)));
            let m = Complex::new(num::<T>(c.at(3)), num::<T>(c.at(4)));
            let mut work = vec![Complex::default(); c.at(5).parse().unwrap_or(0)];
            let got = match name {
                "single_scattering_albedo" => {
                    single_scattering_albedo(xs.first().copied().unwrap_or(T::NAN), m, &mut work)
                }
                "mean_q_ext" => mean_q_ext(&xs, &ws, m, &mut work),
                "mean_q_sca" => mean_q_sca(&xs, &ws, m, &mut work),
                _ => mean_q_abs(&xs, &ws, m, &mut work),
            };
            if c.at(10) != "-" {
                return error_row(line, &got, c.at(10));
            }
            let err = (got.unwrap_or(T::NAN).to_f64() - common::num(c.at(6))).abs();
            value_row::<T>(line, err, common::num(c.at(8)), common::num(c.at(9)), true)
        },
    )
}

fn phase<T: Float>(name: &str) -> common::Report {
    tally::<T>(
        include_str!("../tests/data/phase_sampling.tsv"),
        include_str!("../tests/data/phase_sampling_f32.tsv"),
        name,
        |line, c| {
            let (a, b) = (num::<T>(c.at(1)), num::<T>(c.at(2)));
            let got = match name {
                "henyey_greenstein_phase" => henyey_greenstein_phase(a, b),
                "henyey_greenstein_sample" => henyey_greenstein_sample(a, b),
                "rayleigh_phase" => rayleigh_phase(b),
                _ => rayleigh_phase_sample(b),
            };
            if c.at(7) != "-" {
                return error_row(line, &got, c.at(7));
            }
            let o: f64 = common::num(c.at(3));
            let err = (got.unwrap_or(T::NAN).to_f64() - o).abs();
            value_row::<T>(line, err, o.abs().max(1.0), common::num(c.at(6)), true)
        },
    )
}

fn physical<T: Float>(name: &str) -> common::Report {
    tally::<T>(
        include_str!("../tests/data/physical_more.tsv"),
        include_str!("../tests/data/physical_more_f32.tsv"),
        name,
        |line, r| {
            let val = |i: usize| num::<T>(r.at(i));
            let got = match name {
                "radius_from_size_parameter" => radius_from_size_parameter(val(1), val(2), val(3)),
                "wavelength_from_size_parameter" => {
                    wavelength_from_size_parameter(val(1), val(2), val(3))
                }
                "efficiency_from_cross_section" => efficiency_from_cross_section(val(1), val(2)),
                _ => mass_extinction_coefficient(val(1), val(2), val(3)),
            };
            if r.at(4) != "-" {
                return error_row(line, &got, r.at(4));
            }
            let err = (got.unwrap_or(T::NAN).to_f64() - common::num(r.at(5))).abs();
            value_row::<T>(line, err, common::num(r.at(6)), common::num(r.at(7)), false)
        },
    )
}

fn rayleigh_more<T: Float>(name: &str) -> common::Report {
    tally::<T>(
        include_str!("../tests/data/rayleigh_more.tsv"),
        include_str!("../tests/data/rayleigh_more_f32.tsv"),
        name,
        |line, c| {
            let (x, m) = (
                num::<T>(c.at(1)),
                Complex::new(num::<T>(c.at(2)), num::<T>(c.at(3))),
            );
            let got = if name == "rayleigh_q_back" {
                rayleigh_q_back(x, m)
            } else {
                rayleigh_q_ext_second_order(x, m)
            };
            if c.at(4) != "-" {
                return error_row(line, &got, c.at(4).trim_start_matches("InvalidInput:"));
            }
            let err = (got.unwrap_or(T::NAN).to_f64() - common::num(c.at(5))).abs();
            value_row::<T>(line, err, common::num(c.at(6)), common::num(c.at(7)), false)
        },
    )
}

/// The functions that came after the first release, in the order of their source files.
fn extra<T: Float>() -> Vec<(&'static str, common::Report)> {
    vec![
        ("back_amplitude", edge::<T>("back_amplitude")),
        ("forward_amplitude", edge::<T>("forward_amplitude")),
        ("q_ext_optical_theorem", edge::<T>("q_ext_optical_theorem")),
        ("lidar_ratio", lidar::<T>()),
        ("internal_coefficients", internal::<T>()),
        (
            "anomalous_diffraction_q_abs",
            anomalous::<T>("anomalous_diffraction_q_abs"),
        ),
        (
            "anomalous_diffraction_q_ext",
            anomalous::<T>("anomalous_diffraction_q_ext"),
        ),
        ("mean_q_abs", distribution::<T>("mean_q_abs")),
        ("mean_q_ext", distribution::<T>("mean_q_ext")),
        ("mean_q_sca", distribution::<T>("mean_q_sca")),
        (
            "single_scattering_albedo",
            distribution::<T>("single_scattering_albedo"),
        ),
        (
            "henyey_greenstein_phase",
            phase::<T>("henyey_greenstein_phase"),
        ),
        (
            "henyey_greenstein_sample",
            phase::<T>("henyey_greenstein_sample"),
        ),
        ("rayleigh_phase", phase::<T>("rayleigh_phase")),
        ("rayleigh_phase_sample", phase::<T>("rayleigh_phase_sample")),
        (
            "efficiency_from_cross_section",
            physical::<T>("efficiency_from_cross_section"),
        ),
        (
            "mass_extinction_coefficient",
            physical::<T>("mass_extinction_coefficient"),
        ),
        (
            "radius_from_size_parameter",
            physical::<T>("radius_from_size_parameter"),
        ),
        (
            "wavelength_from_size_parameter",
            physical::<T>("wavelength_from_size_parameter"),
        ),
        ("rayleigh_q_back", rayleigh_more::<T>("rayleigh_q_back")),
        (
            "rayleigh_q_ext_second_order",
            rayleigh_more::<T>("rayleigh_q_ext_second_order"),
        ),
    ]
}

fn main() -> io::Result<()> {
    let path = std::env::args_os().nth(1).ok_or_else(|| {
        io::Error::new(
            io::ErrorKind::InvalidInput,
            "usage: validation_report <output.json>",
        )
    })?;
    // Complete every replay before creating the output: a failed row panics.
    let (f64_reports, f32_reports) = (reports::<f64>(), reports::<f32>());
    let mut out = BufWriter::new(File::create(path)?);
    writeln!(out, "[")?;
    for (i, ((name, r64), (name32, r32))) in f64_reports.iter().zip(&f32_reports).enumerate() {
        assert_eq!(name, name32);
        for (kind, r) in [("f64", r64), ("f32", r32)] {
            let comma = if i == f64_reports.len() - 1 && kind == "f32" {
                ""
            } else {
                ","
            };
            writeln!(
                out,
                "  {{\"name\":\"{name}\",\"type\":\"{kind}\",\"rows\":{},\"error_rows\":{},\"x_rows\":{},\"worst\":{:.3e}}}{comma}",
                r.rows, r.error_rows, r.x_rows, r.worst
            )?;
        }
    }
    writeln!(out, "]")?;
    out.flush()
}
