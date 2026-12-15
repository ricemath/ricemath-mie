//! AVX2 kernels: 4 lanes of `f64` or 8 lanes of `f32`. Each lane does the operations of the
//! scalar code in the same order, with no fused multiply-add. Input checks stay scalar.
use core::arch::x86_64::{
    __m256, __m256d, _CMP_GE_OQ, _mm256_add_pd, _mm256_add_ps, _mm256_andnot_pd, _mm256_andnot_ps,
    _mm256_blendv_pd, _mm256_blendv_ps, _mm256_cmp_pd, _mm256_cmp_ps, _mm256_div_pd, _mm256_div_ps,
    _mm256_mul_pd, _mm256_mul_ps, _mm256_set1_pd, _mm256_set1_ps, _mm256_sub_pd, _mm256_sub_ps,
};

use super::Op;
use crate::error::{check_m, check_positive, value};
use crate::{Complex, Error, Float};

macro_rules! kernel {
    ($name:ident, $t:ty, $v:ty, $n:literal, $set1:ident, $add:ident, $sub:ident, $mul:ident,
     $div:ident, $andnot:ident, $blend:ident, $cmp:ident) => {
        #[target_feature(enable = "avx2")]
        fn $name(op: Op, x: [$t; $n], re: [$t; $n], im: [$t; $n]) -> [$t; $n] {
            let load = |a: [$t; $n]| {
                // SAFETY: an array of `$n` floats has the size and the layout of the vector.
                unsafe { core::mem::transmute::<[$t; $n], $v>(a) }
            };
            let (x, re, im) = (load(x), load(re), load(im));
            let c = |v: f64| $set1(<$t as Float>::from_f64(v));
            let (one, two) = (c(1.0), c(2.0));
            let sign = c(-0.0);
            let m2re = $sub($mul(re, re), $mul(im, im));
            let m2im = $add($mul(re, im), $mul(im, re));
            let (pre, pim) = ($sub(m2re, one), m2im);
            let (qre, qim) = ($add(m2re, two), m2im);
            // q.re.abs() >= q.im.abs() selects the first branch of the scalar division.
            let wide = $cmp::<_CMP_GE_OQ>($andnot(sign, qre), $andnot(sign, qim));
            let r1 = $div(qim, qre);
            let d1 = $add(qre, $mul(qim, r1));
            let re1 = $div($add(pre, $mul(pim, r1)), d1);
            let im1 = $div($sub(pim, $mul(pre, r1)), d1);
            let r2 = $div(qre, qim);
            let d2 = $add($mul(qre, r2), qim);
            let re2 = $div($add($mul(pre, r2), pim), d2);
            let im2 = $div($sub($mul(pim, r2), pre), d2);
            let kre = $blend(re2, re1, wide);
            let kim = $blend(im2, im1, wide);
            let norm = $add($mul(kre, kre), $mul(kim, kim));
            let xx = $mul(x, x);
            let sca = $mul($mul($mul(c(8.0 / 3.0), xx), xx), norm);
            let abs = $mul($mul(c(4.0), x), kim);
            let result = match op {
                Op::Sca => sca,
                Op::Abs => abs,
                Op::Ext => $add(sca, abs),
            };
            // SAFETY: the vector has the size and the layout of an array of `$n` floats.
            unsafe { core::mem::transmute::<$v, [$t; $n]>(result) }
        }
    };
}

kernel!(
    k64,
    f64,
    __m256d,
    4,
    _mm256_set1_pd,
    _mm256_add_pd,
    _mm256_sub_pd,
    _mm256_mul_pd,
    _mm256_div_pd,
    _mm256_andnot_pd,
    _mm256_blendv_pd,
    _mm256_cmp_pd
);
kernel!(
    k32,
    f32,
    __m256,
    8,
    _mm256_set1_ps,
    _mm256_add_ps,
    _mm256_sub_ps,
    _mm256_mul_ps,
    _mm256_div_ps,
    _mm256_andnot_ps,
    _mm256_blendv_ps,
    _mm256_cmp_ps
);

/// Convert an array of `T` to an array of the float type `U` of the same size.
fn cast<T: Float, U: Copy, const N: usize>(a: [T; N]) -> [U; N] {
    // SAFETY: the callers pick `U` with `size_of::<U>() == size_of::<T>()`, and `Float` is
    // sealed to `f32` and `f64`, so both arrays are plain floats of one size.
    unsafe { core::mem::transmute_copy::<[T; N], [U; N]>(&a) }
}

/// Fill one full chunk. A lane with an input error gets 1 in the vector and its error in the output.
fn chunk<T: Float, const N: usize>(
    xs: &[T],
    ms: &[Complex<T>],
    out: &mut [Result<T, Error>],
    kernel: impl Fn([T; N], [T; N], [T; N]) -> [T; N],
) {
    let (mut x, mut re, mut im) = ([T::ONE; N], [T::ONE; N], [T::ONE; N]);
    let mut bad = [None; N];
    for (i, (&xv, &mv)) in xs.iter().zip(ms).enumerate() {
        match check_positive("x", xv).and_then(|()| check_m(mv)) {
            Ok(()) => {
                for (slot, v) in [(&mut x, xv), (&mut re, mv.re), (&mut im, mv.im)] {
                    if let Some(s) = slot.get_mut(i) {
                        *s = v;
                    }
                }
            }
            Err(e) => {
                if let Some(s) = bad.get_mut(i) {
                    *s = Some(e);
                }
            }
        }
    }
    let values = kernel(x, re, im);
    for ((slot, v), e) in out.iter_mut().zip(values).zip(bad) {
        *slot = e.map_or_else(|| value(v), Err);
    }
}

/// Run the kernel over the full chunks; the rest of the slices uses the scalar function.
/// The caller checked that AVX2 is present and that `T` is `f32` or `f64`.
pub(super) fn run<T: Float>(
    op: Op,
    xs: &[T],
    ms: &[Complex<T>],
    out: &mut [Result<T, Error>],
    lane: fn(T, Complex<T>) -> Result<T, Error>,
) {
    let n = if size_of::<T>() == 8 { 4 } else { 8 };
    let full = xs.len() / n * n;
    let heads = xs
        .chunks_exact(n)
        .zip(ms.chunks_exact(n))
        .zip(out.chunks_exact_mut(n));
    for ((xs, ms), out) in heads {
        if n == 4 {
            chunk::<T, 4>(xs, ms, out, |x, re, im| {
                // SAFETY: the dispatcher found AVX2 on this processor.
                cast(unsafe { k64(op, cast(x), cast(re), cast(im)) })
            });
        } else {
            chunk::<T, 8>(xs, ms, out, |x, re, im| {
                // SAFETY: the dispatcher found AVX2 on this processor.
                cast(unsafe { k32(op, cast(x), cast(re), cast(im)) })
            });
        }
    }
    for ((x, m), slot) in xs.iter().zip(ms).zip(out).skip(full) {
        *slot = lane(*x, *m);
    }
}
