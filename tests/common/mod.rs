//! The fixture reader and the replay helper, shared by every test file (`mod common;`).
//!
//! [`replay`] runs one function over all its rows of `tests/fixtures/values.tsv` (f64) or
//! `values_f32.tsv` (f32). The rules of the routes O and X are written in the header of each
//! fixture file and in the doc of [`replay`]. The helper collects every failed check and
//! panics at the end with the text `failed rows` and the list. `tests/replay_guard.rs` proves
//! that the helper rejects wrong results.
//!
//! A function under test is given as a closure `|args, n, part|`: `args` holds the numeric
//! arguments of the row in the order of the signature (the columns `a1` to `a4` that are not
//! `-`; for the Mie functions `x`, `m_re`, `m_im` and `mu`), `n` the column `n` (0 when it is
//! `-`) and `part` the column `part` (`a`, `b` or `-`). The closure returns a
//! `Result<Complex<T>, Error>`; a function with a real value gives it with [`re`]. Example:
//! `|a, _, _| q_ext(a[0], common::m(a), &mut common::work(a[0])).map(common::re)`.
//!
//! Shared helpers also serve the validation report example.

use std::fs;
use std::io::Write;
use std::path::PathBuf;

use ricemath_mie::{Complex, Error, Float};

/// One fixture file: the column names and the data rows (the header lines `#` are skipped).
#[derive(Debug)]
pub(crate) struct Table {
    pub(crate) name: String,
    pub(crate) columns: Vec<String>,
    pub(crate) rows: Vec<Vec<String>>,
}

impl Table {
    /// Reads `tests/fixtures/values.tsv` (f64) or `values_f32.tsv` (f32).
    pub(crate) fn read<T: Float>() -> Self {
        if T::MANTISSA_DIGITS == 53 {
            Self::read_file("values.tsv")
        } else {
            Self::read_file("values_f32.tsv")
        }
    }

    /// Reads `tests/fixtures/<name>`.
    pub(crate) fn read_file(name: &str) -> Self {
        let path: PathBuf = [env!("CARGO_MANIFEST_DIR"), "tests", "fixtures", name]
            .iter()
            .collect();
        let text = fs::read_to_string(&path);
        assert!(text.is_ok(), "{}: {text:?}", path.display());
        let text = text.unwrap_or_default();
        let mut lines = text.lines().filter(|l| !l.starts_with('#'));
        let header = lines.next();
        assert!(header.is_some(), "{name}: no column line");
        let columns: Vec<String> = header
            .unwrap_or_default()
            .split('\t')
            .map(str::to_string)
            .collect();
        let rows: Vec<Vec<String>> = lines
            .map(|l| {
                let f: Vec<String> = l.split('\t').map(str::to_string).collect();
                assert_eq!(f.len(), columns.len(), "{name}: bad row {l:?}");
                f
            })
            .collect();
        Self {
            name: name.to_string(),
            columns,
            rows,
        }
    }

    /// The index of a column.
    pub(crate) fn col(&self, column: &str) -> usize {
        let index = self.columns.iter().position(|c| c == column);
        assert!(index.is_some(), "{}: no column {column}", self.name);
        index.unwrap_or_default()
    }
}

/// A number field (`nan`, `inf`, `-inf` and shortest round-trip decimal text).
pub(crate) fn num(field: &str) -> f64 {
    let value = field.parse();
    assert!(value.is_ok(), "bad number {field:?}: {value:?}");
    value.unwrap_or_default()
}

/// An optional number field (`-` is none).
pub(crate) fn opt(field: &str) -> Option<f64> {
    (field != "-").then(|| num(field))
}

/// `err <= bound` (false for NaN): the form of every bound check of the helper.
pub(crate) fn within(err: f64, bound: f64) -> bool {
    err <= bound
}

/// The machine epsilon of `T` as `f64`.
pub(crate) fn eps<T: Float>() -> f64 {
    T::EPSILON.to_f64()
}

/// Panics with the list of failures, if there is one.
pub(crate) fn finish(file: &str, failures: &[String]) {
    assert!(
        failures.is_empty(),
        "{file}: {} failed rows:\n{}",
        failures.len(),
        failures.join("\n")
    );
}

/// A real value as a complex value with the imaginary part 0.
pub(crate) fn re<T: Float>(v: T) -> Complex<T> {
    Complex::new(v, T::ZERO)
}

/// The refractive index of a Mie row.
pub(crate) fn m<T: Float>(args: &[T]) -> Complex<T> {
    assert!(args.len() >= 3, "index arguments missing");
    Complex::new(
        args.get(1).copied().unwrap_or(T::NAN),
        args.get(2).copied().unwrap_or(T::NAN),
    )
}

/// A work slice of `work_len(x)` elements (empty when `x` is not valid: the function must
/// then return the error of `x` before it looks at the slice).
pub(crate) fn work<T: Float>(x: T) -> Vec<Complex<T>> {
    vec![Complex::default(); ricemath_mie::work_len(x).unwrap_or(0)]
}

/// The numeric arguments of a row, in the order of the signature: `a1` to `a4` (each one only
/// when its field is not `-`), as `T` (exact: every grid value is an f32 value).
pub(crate) fn args<T: Float>(t: &Table, r: &[String]) -> Vec<T> {
    ["a1", "a2", "a3", "a4"]
        .iter()
        .filter_map(|c| opt(field(r, t.col(c))).map(T::from_f64))
        .collect()
}

/// What a replay did. A test compares the counts with the numbers of the fixture.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Report {
    /// The rows of the function.
    pub(crate) rows: usize,
    /// The rows that must give an error (`InvalidInput`).
    pub(crate) error_rows: usize,
    /// The rows with a route X value.
    pub(crate) x_rows: usize,
    /// The largest error of route O, in units of `eps * scale` of its row (the bound is `k`).
    pub(crate) worst: f64,
}

/// Replays every row of `function` through `f(args, n, part)`.
///
/// - Column `error`: `InvalidInput:<name>` must give `Error::InvalidInput` with that name.
/// - Route O, other rows: `|y - o| <= k * eps * scale`, where `|y - o|` is the modulus of
///   the complex difference (`o_im` is `-` for a real function: then only the real parts
///   are compared).
/// - Route X: `|y - x| <= k * eps * scale + |x - o|` where the row has an `x_re`.
pub(crate) fn replay<T: Float, F: Fn(&[T], usize, &str) -> Result<Complex<T>, Error>>(
    function: &str,
    f: F,
) -> Report {
    let t = Table::read::<T>();
    let (cf, cn, cp, ce) = (t.col("function"), t.col("n"), t.col("part"), t.col("error"));
    let (cre, cim, cs, ck) = (t.col("o_re"), t.col("o_im"), t.col("scale"), t.col("k"));
    let (cxr, cxi) = (t.col("x_re"), t.col("x_im"));
    let mut report = Report::default();
    let mut failures = Vec::new();
    for r in t.rows.iter().filter(|r| field(r, cf) == function) {
        report.rows += 1;
        let a = args::<T>(&t, r);
        let order = field(r, cn);
        let n = if order == "-" {
            0
        } else {
            let n = order.parse::<usize>();
            assert!(n.is_ok(), "bad order {order:?}");
            n.unwrap_or_default()
        };
        let at = format!(
            "{} {function} args={:?} n={} part={}",
            t.name,
            a,
            field(r, cn),
            field(r, cp)
        );
        let got = f(&a, n, field(r, cp));
        let error = field(r, ce);
        if error != "-" {
            report.error_rows += 1;
            let want = error.strip_prefix("InvalidInput:").unwrap_or(error);
            if !matches!(got, Err(Error::InvalidInput { name, .. }) if name == want) {
                failures.push(format!("{at}: expected {error}, got {got:?}"));
            }
            continue;
        }
        let complex = field(r, cim) != "-";
        let o = (num(field(r, cre)), opt(field(r, cim)).unwrap_or(0.0));
        let y = match got {
            Ok(y) => (y.re.to_f64(), if complex { y.im.to_f64() } else { 0.0 }),
            Err(err) => {
                failures.push(format!("{at}: expected {o:?}, got the error {err:?}"));
                continue;
            }
        };
        let err = (y.0 - o.0).hypot(y.1 - o.1);
        let unit = eps::<T>() * num(field(r, cs));
        let bound = num(field(r, ck)) * unit;
        if unit > 0.0 {
            report.worst = report.worst.max(err / unit);
        }
        if !within(err, bound) {
            failures.push(format!(
                "{at}: route O: got {y:?}, oracle {o:?}, error {err:e}, bound {bound:e}"
            ));
        }
        if let Some(xr) = opt(field(r, cxr)) {
            report.x_rows += 1;
            let x = (xr, opt(field(r, cxi)).unwrap_or(0.0));
            let dxo = (x.0 - o.0).hypot(x.1 - o.1);
            if !within((y.0 - x.0).hypot(y.1 - x.1), bound + dxo) {
                failures.push(format!("{at}: route X: got {y:?}, scipy {x:?}"));
            }
        }
    }
    assert!(report.rows > 0, "{}: no rows of {function}", t.name);
    finish(&t.name, &failures);
    let written = writeln!(
        std::io::stderr().lock(),
        "{} {function}: {report:?}",
        t.name
    );
    assert!(
        written.is_ok(),
        "failed writing replay diagnostics: {written:?}"
    );
    report
}

/// `|a - b| <= k * eps * |b|` in the type `T` (a helper for the route P tests).
#[cfg(test)]
pub(crate) fn close<T: Float>(a: T, b: T, k: f64) -> bool {
    within(
        (a.to_f64() - b.to_f64()).abs(),
        k * eps::<T>() * b.to_f64().abs(),
    )
}

/// A checked field lookup for a fixture row.
fn field(row: &[String], index: usize) -> &str {
    let value = row.get(index);
    assert!(value.is_some(), "missing field {index}");
    value.map_or("", String::as_str)
}
