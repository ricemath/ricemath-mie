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
                    assert_eq!(result.map(bits), expected.map(bits));
                }
            }
            let mut out = [Ok(T::NAN)];
            assert_eq!(batch(&[x], &[m], &mut out), Ok(()));
            out.first().copied().unwrap_or(Ok(T::NAN)).map(common::re)
        });
        assert!(report.rows > 0 && report.x_rows > 0 && report.error_rows > 0);
        let m = Complex::real(T::from_f64(1.5));
        // Given one bad lane, when evaluated, then later lanes still run.
        for bad in [T::NAN, T::from_f64(f64::INFINITY), -T::ONE] {
            let mut xs: [T; 65] = core::array::from_fn(|i| {
                T::from_f64(f64::from(u16::try_from(i).unwrap_or(0)) + 1.0)
            });
            if let Some(x) = xs.get_mut(32) {
                *x = bad;
            }
            let mut out = [Ok(T::ZERO); 65];
            assert_eq!(batch(&xs, &[m; 65], &mut out), Ok(()));
            for (x, result) in xs.iter().zip(out) {
                assert_eq!(result.map(bits), scalar(*x, m).map(bits));
            }
        }
        // Given either shorter or longer slices, then no output is written.
        for (nx, nm, no) in (0..4)
            .flat_map(|nx| (0..4).flat_map(move |nm| (0..4).map(move |no| (nx, nm, no))))
            .filter(|(nx, nm, no)| nx != nm || nx != no)
        {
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
    assert!(["scalar", "avx2", "neon"].contains(&batch_kernel()));
    assert!(common::close(1.0_f64, 1.0, 0.0));
    assert_eq!(common::work(f64::NAN), []);
    fixtures::<f64>(f64::to_bits);
}
#[test]
fn fixture_bits_f32() {
    fixtures::<f32>(|v| u64::from(v.to_bits()));
}

// Given a processor with AVX2 or NEON and the feature, when the batch runs with each kernel, then every
// result has the bits of the scalar function. Forced scalar must also pass.
#[cfg(feature = "simd")]
fn both_kernels<T: Float>(bits: fn(T) -> u64) {
    let steps = [
        0.0,
        0.3,
        1.0,
        core::f64::consts::SQRT_2,
        2.5,
        7.0,
        40.0,
        999.0,
        1000.0,
        2000.0,
    ];
    let mut inputs = Vec::new();
    for (i, re) in steps.iter().enumerate() {
        for im in steps.iter().rev() {
            let x = [1e-3, 0.5, 2.0, 1e150, 0.0, -1.0, f64::NAN, 1e-300][i % 8];
            inputs.push((
                T::from_f64(x),
                Complex::new(T::from_f64(*re), T::from_f64(*im)),
            ));
        }
    }
    inputs.push((
        T::from_f64(0.1),
        Complex::new(T::ZERO, T::from_f64(2.0_f64.sqrt())),
    ));
    let xs: Vec<T> = inputs.iter().map(|p| p.0).collect();
    let ms: Vec<Complex<T>> = inputs.iter().map(|p| p.1).collect();
    for (name, scalar, batch) in functions::<T>() {
        for force in [true, false] {
            ricemath_mie::batch::test_hook::force_scalar_kernel(force);
            for len in [0, 1, 2, 3, 4, 5, 7, 8, 9, xs.len()] {
                let mut out = vec![Ok(T::NAN); len];
                assert_eq!(batch(&xs[..len], &ms[..len], &mut out), Ok(()), "{name}");
                for ((x, m), got) in xs.iter().zip(&ms).zip(out) {
                    assert_eq!(got.map(bits), scalar(*x, *m).map(bits), "{name} {x} {m:?}");
                }
            }
        }
    }
    ricemath_mie::batch::test_hook::force_scalar_kernel(false);
}

#[cfg(feature = "simd")]
#[test]
fn kernels_equal_bits() {
    both_kernels::<f64>(f64::to_bits);
    both_kernels::<f32>(|v| u64::from(v.to_bits()));
    ricemath_mie::batch::test_hook::force_scalar_kernel(true);
    assert_eq!(batch_kernel(), "scalar");
    ricemath_mie::batch::test_hook::force_scalar_kernel(false);
    // Given ARM64 and simd, when dispatch is enabled, then NEON is selected.
    #[cfg(target_arch = "aarch64")]
    assert_eq!(batch_kernel(), "neon");
    #[cfg(all(target_arch = "x86_64", feature = "std"))]
    if std::arch::is_x86_feature_detected!("avx2") {
        assert_eq!(batch_kernel(), "avx2");
    }
}

