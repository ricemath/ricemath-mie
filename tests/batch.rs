//! Batch fixture replays and scalar bit parity.
mod common;

use ricemath_mie::{
    BatchError, Complex, Error, Float, batch_kernel, rayleigh_q_abs, rayleigh_q_abs_batch,
    rayleigh_q_ext, rayleigh_q_ext_batch, rayleigh_q_sca, rayleigh_q_sca_batch,
};

type Scalar<T> = fn(T, Complex<T>) -> Result<T, Error>;
type Batch<T> = fn(&[T], &[Complex<T>], &mut [Result<T, Error>]) -> Result<(), BatchError>;

fn functions<T: Float>() -> [(&'static str, Scalar<T>, Batch<T>); 3] {
    [
        ("rayleigh_q_sca", rayleigh_q_sca, rayleigh_q_sca_batch),
        ("rayleigh_q_abs", rayleigh_q_abs, rayleigh_q_abs_batch),
        ("rayleigh_q_ext", rayleigh_q_ext, rayleigh_q_ext_batch),
    ]
}

trait Bits: Float {
    fn bits(self) -> u64;
}
impl Bits for f64 {
    fn bits(self) -> u64 {
        self.to_bits()
    }
}
impl Bits for f32 {
    fn bits(self) -> u64 {
        u64::from(self.to_bits())
    }
}

fn same<T: Bits>(actual: Result<T, Error>, expected: Result<T, Error>) {
    assert_eq!(actual.map(Bits::bits), expected.map(Bits::bits));
}

fn fixtures<T: Bits>() {
    let table = common::Table::read::<T>();
    for (name, scalar, batch) in functions::<T>() {
        // Given oracle rows, when replayed through a batch, then routes O and X hold.
        let report = common::replay::<T, _>(name, |a, _, _| {
            let x = a.first().copied().unwrap_or(T::NAN);
            let m = common::m(a);
            let mut out = [Ok(T::ZERO)];
            assert_eq!(batch(&[x], &[m], &mut out), Ok(()));
            let result = out.first().copied().unwrap_or(Ok(T::NAN));
            same(result, scalar(x, m));
            result.map(common::re)
        });
        assert!(report.rows > 0 && report.x_rows > 0 && report.error_rows > 0);
        let rows: Vec<_> = table
            .rows
            .iter()
            .filter(|row| row.first().is_some_and(|f| f == name))
            .map(|row| common::args::<T>(&table, row))
            .collect();
        // Given chunk boundaries, when all fixture rows are cycled, then each lane keeps its bits.
        for len in [0, 1, 63, 64, 65, 200] {
            for offset in (0..rows.len()).step_by(len.max(1)) {
                let args: Vec<_> = rows.iter().cycle().skip(offset).take(len).collect();
                let xs: Vec<_> = args
                    .iter()
                    .map(|a| a.first().copied().unwrap_or(T::NAN))
                    .collect();
                let ms: Vec<_> = args.iter().map(|a| common::m(a)).collect();
                let mut out = vec![Ok(T::NAN); len];
                assert_eq!(batch(&xs, &ms, &mut out), Ok(()));
                for ((x, m), result) in xs.iter().zip(&ms).zip(out) {
                    same(result, scalar(*x, *m));
                }
            }
        }
    }
}

fn errors<T: Bits>() {
    for (_, scalar, batch) in functions::<T>() {
        let m = Complex::real(T::from_f64(1.5));
        // Given one bad lane, when evaluated, then later lanes still run.
        for bad in [
            T::NAN,
            T::from_f64(f64::INFINITY),
            -T::ONE,
            T::from_f64(if T::MANTISSA_DIGITS == 24 {
                f64::from(f32::MAX)
            } else {
                f64::MAX
            }),
        ] {
            let mut xs = [T::ONE; 65];
            if let Some(x) = xs.get_mut(32) {
                *x = bad;
            }
            let mut out = [Ok(T::ZERO); 65];
            assert_eq!(batch(&xs, &[m; 65], &mut out), Ok(()));
            for (x, result) in xs.iter().zip(out) {
                same(result, scalar(*x, m));
            }
        }
        // Given either shorter or longer slices, then no output is written.
        for (nx, nm, no) in [
            (2, 1, 2),
            (2, 3, 2),
            (2, 2, 1),
            (2, 2, 3),
            (0, 1, 0),
            (0, 0, 1),
            (2, 1, 1),
        ] {
            let mut out = vec![Ok(T::from_f64(7.0)); no];
            let expected = if nm == nx {
                BatchError::LengthMismatch {
                    name: "out",
                    expected: nx,
                    actual: no,
                }
            } else {
                BatchError::LengthMismatch {
                    name: "m",
                    expected: nx,
                    actual: nm,
                }
            };
            assert_eq!(
                batch(&vec![T::NAN; nx], &vec![m; nm], &mut out),
                Err(expected)
            );
            assert_eq!(out, vec![Ok(T::from_f64(7.0)); no]);
        }
    }
}

#[test]
fn fixture_bits_f64() {
    fixtures::<f64>();
}
#[test]
fn fixture_bits_f32() {
    fixtures::<f32>();
}
#[test]
fn isolated_errors_and_lengths() {
    errors::<f64>();
    errors::<f32>();
}
#[test]
fn scalar_backend_and_helpers() {
    assert_eq!(batch_kernel(), "scalar");
    assert!(common::close(1.0_f64, 1.0, 0.0));
    assert_eq!(common::work(f64::NAN), []);
}
