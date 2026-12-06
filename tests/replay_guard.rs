//! The replay helper accepts the oracle and rejects wrong results: each `should_panic` test
//! gives the helper a broken result and expects the panic with the list of failed rows. The
//! accept tests feed the helper the fixture values themselves (no function of the crate), so
//! they prove that the bounds of the fixtures hold for exact data, for every function of the
//! plan.

mod common;

use std::collections::HashMap;

use common::{Table, opt};
use ricemath_mie::coefficients::{coefficients, terms};
use ricemath_mie::{Complex, Error, Float};

fn coefficient(args: &[f64], n: usize, part: &str) -> Result<Complex<f64>, Error> {
    let len = terms(args[0]).unwrap_or(0);
    let (mut a, mut b) = (vec![Complex::default(); len], vec![Complex::default(); len]);
    coefficients(args[0], common::m(args), &mut a, &mut b)?;
    Ok(if part == "a" { a[n - 1] } else { b[n - 1] })
}

#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_a_value_off_by_a_small_factor() {
    common::replay::<f64, _>("coefficients", |a, n, p| {
        coefficient(a, n, p).map(|v| v.scale(1.0 + 1e-12))
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_an_f32_value_off_by_a_small_factor() {
    common::replay::<f32, _>("coefficients", |a, n, p| {
        let len = terms(a[0]).unwrap_or(0);
        let (mut va, mut vb) = (vec![Complex::default(); len], vec![Complex::default(); len]);
        coefficients(a[0], common::m(a), &mut va, &mut vb)?;
        let v = if p == "a" { va[n - 1] } else { vb[n - 1] };
        Ok(v.scale(1.0 + 1e-5))
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_a_conjugate_convention() {
    common::replay::<f64, _>("coefficients", |a, n, p| {
        coefficient(a, n, p).map(Complex::conj)
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_a_missing_input_check() {
    common::replay::<f64, _>("coefficients", |a, n, p| {
        let x = if a[0].is_finite() && a[0] > 0.0 {
            a[0].clamp(1e-6, 1e4)
        } else {
            1.0
        };
        coefficient(&[x, a[1], a[2]], n.max(1), p)
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_a_wrong_error_name() {
    common::replay::<f64, _>("terms", |a, _, _| {
        let out = terms(a[0]).map(|n| common::re(f64::from(u32::try_from(n).unwrap())));
        out.map_err(|_| Error::InvalidInput {
            name: "m",
            reason: "test",
        })
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_an_error_where_there_is_a_value() {
    common::replay::<f64, _>("coefficients", |a, n, p| {
        if a[0] > 1000.0 {
            Err(Error::NoValue { reason: "test" })
        } else {
            coefficient(a, n, p)
        }
    });
}

/// The integer part of a finite nonnegative recurrence bound below 2^24.
fn recurrence_index(value: f64) -> usize {
    assert!((0.0..16_777_216.0).contains(&value));
    let bits = value.to_bits();
    let exponent = u32::try_from((bits >> 52) & 0x7ff).unwrap();
    let significand = (bits & ((1_u64 << 52) - 1)) | (1_u64 << 52);
    usize::try_from(significand.checked_shr(1075 - exponent).unwrap_or(0)).unwrap()
}

/// The textbook method with the upward recurrence of `psi_n` loses about
/// `log10(chi_n / psi_n)` digits above `n = x`: the fixture rows of a small sphere reject it.
#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_the_upward_recurrence_of_psi() {
    common::replay::<f64, _>("coefficients", |args, n, part| {
        coefficient(args, n, part)?;
        let (x, m) = (args[0], common::m(args));
        let z = m.scale(x);
        let mut d = Complex::real(0.0);
        let mut dn = Complex::real(0.0);
        for k in (1..=n + 40 + 2 * recurrence_index(z.abs())).rev() {
            if k == n {
                dn = d;
            }
            let kz = Complex::real(f64::from(u32::try_from(k).unwrap())) / z;
            d = kz - Complex::real(1.0) / (d + kz);
        }
        let (mut p0, mut p1) = (x.sin(), x.sin() / x - x.cos());
        let (mut c0, mut c1) = (x.cos(), x.cos() / x + x.sin());
        for k in 2..=n {
            let f = f64::from(u32::try_from(2 * k - 1).unwrap()) / x;
            (p0, p1) = (p1, f * p1 - p0);
            (c0, c1) = (c1, f * c1 - c0);
        }
        let (xi, xim) = (Complex::new(p1, -c1), Complex::new(p0, -c0));
        let nx = Complex::real(f64::from(u32::try_from(n).unwrap()) / x);
        let g = if part == "a" {
            dn / m + nx
        } else {
            m * dn + nx
        };
        Ok((g.scale(p1) - Complex::real(p0)) / (g * xi - xim))
    });
}

/// The fixture result of each row, by (function, n, part, bits of the arguments).
type Key = (String, String, String, Vec<u64>);

struct Oracle {
    map: HashMap<Key, Result<(f64, f64), String>>,
}

impl Oracle {
    fn new<T: Float>() -> Self {
        let t = Table::read::<T>();
        let (f, n, p, e) = (t.col("function"), t.col("n"), t.col("part"), t.col("error"));
        let (ore, oim) = (t.col("o_re"), t.col("o_im"));
        let mut map = HashMap::new();
        for r in &t.rows {
            let key: Vec<u64> = common::args::<T>(&t, r)
                .iter()
                .map(|v| v.to_f64().to_bits())
                .collect();
            let want = match opt(&r[ore]) {
                Some(v) => Ok((v, opt(&r[oim]).unwrap_or(0.0))),
                None => Err(r[e].clone()),
            };
            map.insert((r[f].clone(), r[n].clone(), r[p].clone(), key), want);
        }
        Self { map }
    }

    fn get<T: Float>(
        &self,
        function: &str,
        args: &[T],
        n: usize,
        part: &str,
    ) -> Result<Complex<T>, Error> {
        let ns = if n == 0 {
            "-".to_string()
        } else {
            n.to_string()
        };
        let key = (
            function.to_string(),
            ns,
            part.to_string(),
            args.iter().map(|v| v.to_f64().to_bits()).collect(),
        );
        match self.map.get(&key) {
            Some(Ok((re, im))) => Ok(Complex::new(T::from_f64(*re), T::from_f64(*im))),
            Some(Err(e)) => Err(Error::InvalidInput {
                name: Box::leak(
                    e.trim_start_matches("InvalidInput:")
                        .to_string()
                        .into_boxed_str(),
                ),
                reason: "fixture",
            }),
            None => panic!("no fixture row {key:?}"),
        }
    }
}

fn helpers_accept_the_oracle<T: Float>() -> (usize, usize) {
    let oracle = Oracle::new::<T>();
    let t = Table::read::<T>();
    let fcol = t.col("function");
    let mut names: Vec<String> = t.rows.iter().map(|r| r[fcol].clone()).collect();
    names.sort();
    names.dedup();
    let mut rows = 0;
    for function in &names {
        let r = common::replay::<T, _>(function, |a, n, p| oracle.get(function, a, n, p));
        rows += r.rows;
        // The fixture holds the oracle as f64 values; the rounding to f32 is half a unit.
        assert!(r.worst <= 0.5, "{function}: {}", r.worst);
    }
    (names.len(), rows)
}

#[test]
fn helpers_accept_the_f64_oracle() {
    let (functions, rows) = helpers_accept_the_oracle::<f64>();
    assert_eq!(functions, 23);
    assert_eq!(rows, Table::read::<f64>().rows.len());
}

#[test]
fn helpers_accept_the_f32_oracle() {
    let (functions, rows) = helpers_accept_the_oracle::<f32>();
    assert_eq!(functions, 23);
    assert_eq!(rows, Table::read::<f32>().rows.len());
}

/// A row of the f32 file holds f32 values: the arguments round-trip through f32.
#[test]
fn f32_arguments_are_f32_values() {
    let t = Table::read::<f32>();
    for c in ["a1", "a2", "a3", "a4"] {
        let i = t.col(c);
        for r in &t.rows {
            if let Some(v) = opt(&r[i]) {
                assert!(
                    v.is_nan() || f32::from_f64(v).to_f64().to_bits() == v.to_bits(),
                    "{c} {v}"
                );
            }
        }
    }
}

/// Shared helpers are compiled separately for each integration test target.
#[test]
fn replay_helpers_check_bounds_and_work_lengths() {
    assert!(common::close(1.0_f64, 1.0, 0.0));
    assert!(!common::close(f64::NAN, 1.0, 4.0));
    assert!(!common::close(1.0_f64 + 8.0 * f64::EPSILON, 1.0, 4.0));
    assert_eq!(common::re(1.0_f64), Complex::new(1.0, 0.0));
    assert_eq!(common::work(f64::NAN), []);
    assert_eq!(
        common::work(1.0_f64).len(),
        ricemath_mie::work_len(1.0_f64).unwrap()
    );
}

#[test]
fn recurrence_index_truncates_finite_bounds() {
    for (input, expected) in [(0.0, 0), (0.75, 0), (1.75, 1), (10_000_000.75, 10_000_000)] {
        assert_eq!(recurrence_index(input), expected);
    }
    for invalid in [-1.0, f64::NAN, f64::INFINITY, 16_777_216.0] {
        assert!(std::panic::catch_unwind(|| recurrence_index(invalid)).is_err());
    }
}
