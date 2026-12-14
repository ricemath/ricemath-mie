//! Replay all public functions against the fixtures and write deterministic JSON.

#[path = "../tests/common/mod.rs"]
mod common;

use std::fs::File;
use std::io::{self, BufWriter, Write};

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

/// Replay a batch lane using the scalar reference key and independent oracle bounds.
fn batch_report<T: Float>(name: &str) -> common::Report {
    common::replay::<T, _>(name, |a, _, _| {
        let mut out = [Ok(T::ZERO)];
        let batch = match name {
            "rayleigh_q_sca" => ricemath_mie::rayleigh_q_sca_batch,
            "rayleigh_q_abs" => ricemath_mie::rayleigh_q_abs_batch,
            _ => ricemath_mie::rayleigh_q_ext_batch,
        };
        assert_eq!(batch(&[argument(a, 0)?], &[common::m(a)], &mut out), Ok(()));
        out.first().copied().unwrap_or(Ok(T::NAN)).map(common::re)
    })
}

/// Module declaration order in `src/lib.rs`, then function definition order.
fn reports<T: Float>() -> [(&'static str, common::Report); 26] {
    [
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
    .map(|name| {
        (
            name,
            if let Some(scalar) = name.strip_suffix("_batch") {
                batch_report::<T>(scalar)
            } else {
                common::replay::<T, _>(name, |a, n, p| evaluate(name, a, n, p))
            },
        )
    })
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
