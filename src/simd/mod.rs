//! Run-time selected SIMD kernels of the batch functions. The scalar kernels are the reference:
//! a lane has the bits of the scalar function. Kernels use AVX2 with `std` or ARM64 NEON.
use core::sync::atomic::{AtomicBool, Ordering};

use crate::{Complex, Error, Float};

#[cfg(target_arch = "aarch64")]
mod aarch64;
#[cfg(all(target_arch = "x86_64", feature = "std"))]
mod x86_64;

/// The function that a kernel computes.
#[derive(Clone, Copy)]
pub(crate) enum Op {
    Sca,
    Abs,
    Ext,
}

static FORCE_SCALAR: AtomicBool = AtomicBool::new(false);

/// Force the scalar kernel (test hook).
pub(crate) fn force_scalar(on: bool) {
    FORCE_SCALAR.store(on, Ordering::Relaxed);
}

#[cfg(all(target_arch = "x86_64", feature = "std"))]
fn avx2() -> bool {
    !FORCE_SCALAR.load(Ordering::Relaxed) && std::arch::is_x86_feature_detected!("avx2")
}

#[cfg(not(all(target_arch = "x86_64", feature = "std")))]
fn avx2() -> bool {
    false
}

/// The name of the kernel that the next batch call uses.
pub(crate) fn kernel_name() -> &'static str {
    if FORCE_SCALAR.load(Ordering::Relaxed) {
        return "scalar";
    }
    if cfg!(target_arch = "aarch64") {
        "neon"
    } else if avx2() {
        "avx2"
    } else {
        "scalar"
    }
}

/// Evaluate a batch of equal length slices with the SIMD kernel. Returns false when no kernel
/// applies; no output is written then.
pub(crate) fn run<T: Float>(
    op: Op,
    xs: &[T],
    ms: &[Complex<T>],
    out: &mut [Result<T, Error>],
    lane: fn(T, Complex<T>) -> Result<T, Error>,
) -> bool {
    if kernel_name() == "scalar" || !matches!(size_of::<T>(), 4 | 8) {
        return false;
    }
    #[cfg(all(target_arch = "x86_64", feature = "std"))]
    {
        x86_64::run(op, xs, ms, out, lane);
        true
    }
    #[cfg(target_arch = "aarch64")]
    {
        aarch64::run(op, xs, ms, out, lane);
        true
    }
    #[cfg(not(any(target_arch = "aarch64", all(target_arch = "x86_64", feature = "std"))))]
    {
        let _ = (op, xs, ms, out, lane);
        false
    }
}
