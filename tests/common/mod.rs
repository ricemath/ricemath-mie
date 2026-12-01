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
//! Items here are used by some test files and not by others. A test file whose build fires
//! `dead_code` puts `#[expect(dead_code, reason = "...")]` on its `mod common;` line.

use std::fs;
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
        let text = fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        let mut lines = text.lines().filter(|l| !l.starts_with('#'));
        let columns: Vec<String> = lines
            .next()
            .unwrap_or_else(|| panic!("{name}: no column line"))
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
        self.columns
            .iter()
            .position(|c| c == column)
            .unwrap_or_else(|| panic!("{}: no column {column}", self.name))
    }
}

/// A number field (`nan`, `inf`, `-inf` and shortest round-trip decimal text).
pub(crate) fn num(field: &str) -> f64 {
    field
        .parse()
        .unwrap_or_else(|e| panic!("bad number {field:?}: {e}"))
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

/// The refractive index of a Mie row: `Complex::new(args[1], args[2])`.
pub(crate) fn m<T: Float>(args: &[T]) -> Complex<T> {
    Complex::new(args[1], args[2])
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
        .filter_map(|c| opt(&r[t.col(c)]).map(T::from_f64))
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
    for r in t.rows.iter().filter(|r| r[cf] == function) {
        report.rows += 1;
        let a = args::<T>(&t, r);
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "lint standard v1 baseline: refactory clears it"
        )]
        let n = opt(&r[cn]).map_or(0, |v| v as usize);
        let at = format!(
            "{} {function} args={:?} n={} part={}",
            t.name, a, r[cn], r[cp]
        );
        let got = f(&a, n, &r[cp]);
        let error = r[ce].as_str();
        if error != "-" {
            report.error_rows += 1;
            let want = error.strip_prefix("InvalidInput:").unwrap_or(error);
            if !matches!(got, Err(Error::InvalidInput { name, .. }) if name == want) {
                failures.push(format!("{at}: expected {error}, got {got:?}"));
            }
            continue;
        }
        let complex = r[cim] != "-";
        let o = (num(&r[cre]), opt(&r[cim]).unwrap_or(0.0));
        let y = match got {
            Ok(y) => (y.re.to_f64(), if complex { y.im.to_f64() } else { 0.0 }),
            Err(err) => {
                failures.push(format!("{at}: expected {o:?}, got the error {err:?}"));
                continue;
            }
        };
        let err = (y.0 - o.0).hypot(y.1 - o.1);
        let unit = eps::<T>() * num(&r[cs]);
        let bound = num(&r[ck]) * unit;
        if unit > 0.0 {
            report.worst = report.worst.max(err / unit);
        }
        if !within(err, bound) {
            failures.push(format!(
                "{at}: route O: got {y:?}, oracle {o:?}, error {err:e}, bound {bound:e}"
            ));
        }
        if let Some(xr) = opt(&r[cxr]) {
            report.x_rows += 1;
            let x = (xr, opt(&r[cxi]).unwrap_or(0.0));
            let dxo = (x.0 - o.0).hypot(x.1 - o.1);
            if !within((y.0 - x.0).hypot(y.1 - x.1), bound + dxo) {
                failures.push(format!("{at}: route X: got {y:?}, scipy {x:?}"));
            }
        }
    }
    assert!(report.rows > 0, "{}: no rows of {function}", t.name);
    finish(&t.name, &failures);
    eprintln!("{} {function}: {report:?}", t.name);
    report
}

/// `|a - b| <= k * eps * |b|` in the type `T` (a helper for the route P tests).
pub(crate) fn close<T: Float>(a: T, b: T, k: f64) -> bool {
    within(
        (a.to_f64() - b.to_f64()).abs(),
        k * eps::<T>() * b.to_f64().abs(),
    )
}
