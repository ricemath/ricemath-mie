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
            for len in [0, 1, 3, 4, 5, 7, 8, 9, 63, 64, 65, 200] {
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
    let expected = if cfg!(all(
        feature = "simd",
        feature = "std",
        target_arch = "x86_64"
    )) && std::env::var_os("RICEMATH_MIE_FORCE_SCALAR").is_none()
        && avx2_available()
    {
        "avx2"
    } else {
        "scalar"
    };
    assert_eq!(batch_kernel(), expected);
    assert!(common::close(1.0_f64, 1.0, 0.0));
    assert_eq!(common::work(f64::NAN), []);
    fixtures::<f64>(f64::to_bits);
}
#[test]
fn fixture_bits_f32() {
    fixtures::<f32>(|v| u64::from(v.to_bits()));
}

fn avx2_available() -> bool {
    #[cfg(target_arch = "x86_64")]
    {
        std::is_x86_feature_detected!("avx2")
    }
    #[cfg(not(target_arch = "x86_64"))]
    {
        false
    }
}

fn mixed_lanes<T: Float>(bits: fn(T) -> u64) {
    // Given mixed Smith branches and extreme inputs, when batched, then scalar bits/errors hold.
    let xs = [
        0.01,
        1.0,
        1e-300,
        1e-40,
        1e100,
        1e300,
        -0.0,
        -1.0,
        f64::NAN,
        f64::INFINITY,
        f64::MIN_POSITIVE,
        1e-20,
        1e10,
    ];
    let indices = [
        (1.5, 0.0),
        (0.1, 1.4),
        (0.0, 1.5),
        (1.0, -0.0),
        (0.0, 2.0_f64.sqrt()),
        (0.0, 0.0),
        (-1.0, 0.0),
        (1001.0, 0.0),
        (f64::NAN, 0.0),
        (1.0, f64::INFINITY),
        (0.75, 0.2),
    ];
    for (_, scalar, batch) in functions::<T>() {
        for offset in 0..indices.len() {
            let inputs: Vec<_> = xs
                .iter()
                .copied()
                .cycle()
                .take(257)
                .map(T::from_f64)
                .collect();
            let ms: Vec<_> = indices
                .iter()
                .cycle()
                .skip(offset)
                .take(inputs.len())
                .map(|&(re, im)| Complex::new(T::from_f64(re), T::from_f64(im)))
                .collect();
            let mut out = vec![Ok(T::ZERO); inputs.len()];
            assert_eq!(batch(&inputs, &ms, &mut out), Ok(()));
            for ((x, m), result) in inputs.into_iter().zip(ms).zip(out) {
                assert_eq!(result.map(bits), scalar(x, m).map(bits));
            }
        }
    }
}

#[test]
fn mixed_lane_bits_f64() {
    mixed_lanes::<f64>(f64::to_bits);
}
#[test]
fn mixed_lane_bits_f32() {
    mixed_lanes::<f32>(|v| u64::from(v.to_bits()));
}
