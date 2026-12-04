//! Replay all public functions against the fixtures and write deterministic JSON.

// The replay helper is test code: here it is built as part of an example, so the test
// exemptions of `tools/lint/clippy.toml` do not apply to it.
#![expect(
    clippy::indexing_slicing,
    reason = "lint standard v1 baseline: refactory clears it"
)]

#[path = "../tests/common/mod.rs"]
#[expect(
    dead_code,
    clippy::panic,
    clippy::print_stderr,
    reason = "lint standard v1 baseline: refactory clears it"
)]
mod common;

use std::fs::File;
use std::io::{self, BufWriter, Write};

use ricemath_mie::{
    Complex, Error, Float, amplitude_s1, amplitude_s2, asymmetry, coefficients, cross_section,
    linear_polarization, mueller_s11, mueller_s12, mueller_s33, mueller_s34, phase_function, q_abs,
    q_back, q_ext, q_pr, q_sca, rayleigh_q_abs, rayleigh_q_ext, rayleigh_q_sca, relative_index,
    size_parameter, terms, work_len,
};

/// Select the coefficient of a fixture row, as in `tests/coefficients.rs`.
fn coefficient<T: Float>(args: &[T], n: usize, part: &str) -> Result<Complex<T>, Error> {
    let len = terms(args[0]).unwrap_or(0);
    let (mut a, mut b) = (vec![Complex::default(); len], vec![Complex::default(); len]);
    coefficients(args[0], common::m(args), &mut a, &mut b)?;
    Ok(if part == "a" { a[n - 1] } else { b[n - 1] })
}

/// Module declaration order in `src/lib.rs`, then function definition order.
#[expect(
    clippy::too_many_lines,
    reason = "lint standard v1 baseline: refactory clears it"
)]
fn reports<T: Float>() -> [(&'static str, common::Report); 23] {
    #[expect(
        clippy::cast_precision_loss,
        reason = "lint standard v1 baseline: refactory clears it"
    )]
    let as_t = |v: usize| common::re(T::from_f64(v as f64));
    [
        (
            "amplitude_s1",
            common::replay::<T, _>("amplitude_s1", |a, _, _| {
                amplitude_s1(a[0], common::m(a), a[3], &mut common::work(a[0]))
            }),
        ),
        (
            "amplitude_s2",
            common::replay::<T, _>("amplitude_s2", |a, _, _| {
                amplitude_s2(a[0], common::m(a), a[3], &mut common::work(a[0]))
            }),
        ),
        (
            "asymmetry",
            common::replay::<T, _>("asymmetry", |a, _, _| {
                asymmetry(a[0], common::m(a), &mut common::work(a[0])).map(common::re)
            }),
        ),
        (
            "q_pr",
            common::replay::<T, _>("q_pr", |a, _, _| {
                q_pr(a[0], common::m(a), &mut common::work(a[0])).map(common::re)
            }),
        ),
        (
            "q_back",
            common::replay::<T, _>("q_back", |a, _, _| {
                q_back(a[0], common::m(a), &mut common::work(a[0])).map(common::re)
            }),
        ),
        (
            "terms",
            common::replay::<T, _>("terms", |a, _, _| terms(a[0]).map(as_t)),
        ),
        (
            "work_len",
            common::replay::<T, _>("work_len", |a, _, _| work_len(a[0]).map(as_t)),
        ),
        (
            "coefficients",
            common::replay::<T, _>("coefficients", coefficient),
        ),
        (
            "q_ext",
            common::replay::<T, _>("q_ext", |a, _, _| {
                q_ext(a[0], common::m(a), &mut common::work(a[0])).map(common::re)
            }),
        ),
        (
            "q_sca",
            common::replay::<T, _>("q_sca", |a, _, _| {
                q_sca(a[0], common::m(a), &mut common::work(a[0])).map(common::re)
            }),
        ),
        (
            "q_abs",
            common::replay::<T, _>("q_abs", |a, _, _| {
                q_abs(a[0], common::m(a), &mut common::work(a[0])).map(common::re)
            }),
        ),
        (
            "mueller_s11",
            common::replay::<T, _>("mueller_s11", |a, _, _| {
                mueller_s11(a[0], common::m(a), a[3], &mut common::work(a[0])).map(common::re)
            }),
        ),
        (
            "mueller_s12",
            common::replay::<T, _>("mueller_s12", |a, _, _| {
                mueller_s12(a[0], common::m(a), a[3], &mut common::work(a[0])).map(common::re)
            }),
        ),
        (
            "mueller_s33",
            common::replay::<T, _>("mueller_s33", |a, _, _| {
                mueller_s33(a[0], common::m(a), a[3], &mut common::work(a[0])).map(common::re)
            }),
        ),
        (
            "mueller_s34",
            common::replay::<T, _>("mueller_s34", |a, _, _| {
                mueller_s34(a[0], common::m(a), a[3], &mut common::work(a[0])).map(common::re)
            }),
        ),
        (
            "phase_function",
            common::replay::<T, _>("phase_function", |a, _, _| {
                phase_function(a[0], common::m(a), a[3], &mut common::work(a[0])).map(common::re)
            }),
        ),
        (
            "linear_polarization",
            common::replay::<T, _>("linear_polarization", |a, _, _| {
                linear_polarization(a[0], common::m(a), a[3], &mut common::work(a[0]))
                    .map(common::re)
            }),
        ),
        (
            "size_parameter",
            common::replay::<T, _>("size_parameter", |a, _, _| {
                size_parameter(a[0], a[1], a[2]).map(common::re)
            }),
        ),
        (
            "relative_index",
            common::replay::<T, _>("relative_index", |a, _, _| {
                relative_index(Complex::new(a[0], a[1]), a[2])
            }),
        ),
        (
            "cross_section",
            common::replay::<T, _>("cross_section", |a, _, _| {
                cross_section(a[0], a[1]).map(common::re)
            }),
        ),
        (
            "rayleigh_q_sca",
            common::replay::<T, _>("rayleigh_q_sca", |a, _, _| {
                rayleigh_q_sca(a[0], common::m(a)).map(common::re)
            }),
        ),
        (
            "rayleigh_q_abs",
            common::replay::<T, _>("rayleigh_q_abs", |a, _, _| {
                rayleigh_q_abs(a[0], common::m(a)).map(common::re)
            }),
        ),
        (
            "rayleigh_q_ext",
            common::replay::<T, _>("rayleigh_q_ext", |a, _, _| {
                rayleigh_q_ext(a[0], common::m(a)).map(common::re)
            }),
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
            let comma = if i == 22 && kind == "f32" { "" } else { "," };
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
