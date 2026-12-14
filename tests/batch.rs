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

fn same<T: Float>(actual: Result<T, Error>, expected: Result<T, Error>, bits: fn(T) -> u64) {
    assert_eq!(actual.map(bits), expected.map(bits));
}

fn fixtures<T: Float>(bits: fn(T) -> u64) {
    for (name, scalar, batch) in functions::<T>() {
        // Given each oracle row and chunk boundary, then O, X and scalar bits hold.
        let report = common::replay::<T, _>(name, |a, _, _| {
            let x = a.first().copied().unwrap_or(T::NAN);
            let m = common::m(a);
            let expected = scalar(x, m);
            for len in [0, 1, 63, 64, 65, 200] {
                let mut out = vec![Ok(T::NAN); len];
                assert_eq!(batch(&vec![x; len], &vec![m; len], &mut out), Ok(()));
                for result in out {
                    same(result, expected, bits);
                }
            }
            let mut out = [Ok(T::NAN)];
            assert_eq!(batch(&[x], &[m], &mut out), Ok(()));
            out.first().copied().unwrap_or(Ok(T::NAN)).map(common::re)
        });
        assert!(report.rows > 0 && report.x_rows > 0 && report.error_rows > 0);
    }
}

fn errors<T: Float>(bits: fn(T) -> u64) {
    for (_, scalar, batch) in functions::<T>() {
        let m = Complex::real(T::from_f64(1.5));
        // Given one bad lane, when evaluated, then later lanes still run.
        for bad in [
            T::NAN,
            T::from_f64(f64::INFINITY),
            -T::ONE,
            T::from_f64(f64::MAX).min(T::from_f64(f32::MAX.into())),
        ] {
            let mut xs = [T::ONE; 65];
            if let Some(x) = xs.get_mut(32) {
                *x = bad;
            }
            let mut out = [Ok(T::ZERO); 65];
            assert_eq!(batch(&xs, &[m; 65], &mut out), Ok(()));
            for (x, result) in xs.iter().zip(out) {
                same(result, scalar(*x, m), bits);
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
            let (name, actual) = if nm == nx { ("out", no) } else { ("m", nm) };
            let expected = BatchError::LengthMismatch {
                name,
                expected: nx,
                actual,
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
    fixtures::<f64>(f64::to_bits);
}
#[test]
fn fixture_bits_f32() {
    fixtures::<f32>(|v| u64::from(v.to_bits()));
}
#[test]
fn isolated_errors_and_lengths() {
    errors::<f64>(f64::to_bits);
    errors::<f32>(|v| u64::from(v.to_bits()));
}
#[test]
fn scalar_backend_and_helpers() {
    assert_eq!(batch_kernel(), "scalar");
    assert!(common::close(1.0_f64, 1.0, 0.0));
    assert_eq!(common::work(f64::NAN), []);
}
