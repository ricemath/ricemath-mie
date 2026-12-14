//! AVX2 Rayleigh lanes. No fused operations or horizontal reductions are used.
use crate::error::{check_m, check_positive, value};
use crate::{BatchError, Complex, Error, Float};
use core::arch::x86_64::{
    _CMP_GE_OQ, _mm256_add_pd, _mm256_add_ps, _mm256_andnot_pd, _mm256_andnot_ps, _mm256_blendv_pd,
    _mm256_blendv_ps, _mm256_cmp_pd, _mm256_cmp_ps, _mm256_div_pd, _mm256_div_ps, _mm256_loadu_pd,
    _mm256_loadu_ps, _mm256_mul_pd, _mm256_mul_ps, _mm256_set1_pd, _mm256_set1_ps,
    _mm256_storeu_pd, _mm256_storeu_ps, _mm256_sub_pd, _mm256_sub_ps,
};

pub(crate) fn batch<T: Float>(
    xs: &[T],
    ms: &[Complex<T>],
    out: &mut [Result<T, Error>],
    kind: u8,
) -> Result<(), BatchError> {
    for (name, actual) in [("m", ms.len()), ("out", out.len())] {
        if actual != xs.len() {
            return Err(BatchError::LengthMismatch {
                name,
                expected: xs.len(),
                actual,
            });
        }
    }
    // Float is sealed to f32/f64; the significand width identifies T exactly.
    macro_rules! typed {
        ($t:ty, $run:ident) => {{
            // SAFETY: T is $t, so layout, alignment and initialized length are unchanged.
            let xs = unsafe { core::slice::from_raw_parts(xs.as_ptr().cast::<$t>(), xs.len()) };
            // SAFETY: Complex<T> is Complex<$t>; the shared borrow and length are retained.
            let ms =
                // SAFETY: The checked type preserves layout, borrow and length.
                unsafe { core::slice::from_raw_parts(ms.as_ptr().cast::<Complex<$t>>(), ms.len()) };
            // SAFETY: T is $t, including inside Result. The exclusive borrow is retained.
            let out = unsafe {
                core::slice::from_raw_parts_mut(
                    out.as_mut_ptr().cast::<Result<$t, Error>>(),
                    out.len(),
                )
            };
            // SAFETY: The sole caller checks AVX2 at runtime; all lengths were checked above.
            unsafe { $run(xs, ms, out, kind) };
        }};
    }
    if T::MANTISSA_DIGITS == 24 {
        typed!(f32, run32);
    } else {
        typed!(f64, run64);
    }
    Ok(())
}

// The macro keeps both precisions in the same operation order as Complex and Rayleigh.
macro_rules! kernel {
    ($run:ident, $t:ty, $n:literal, $load:ident, $store:ident, $set:ident,
     $add:ident, $sub:ident, $mul:ident, $div:ident, $and:ident, $cmp:ident, $blend:ident) => {
        #[target_feature(enable = "avx2")]
        unsafe fn $run(xs: &[$t], ms: &[Complex<$t>], out: &mut [Result<$t, Error>], kind: u8) {
            let mut xc = xs.chunks_exact($n);
            let mut mc = ms.chunks_exact($n);
            let mut oc = out.chunks_exact_mut($n);
            for ((xs, ms), out) in xc.by_ref().zip(mc.by_ref()).zip(oc.by_ref()) {
                let mut x = [0.0; $n];
                let mut re = [0.0; $n];
                let mut im = [0.0; $n];
                for ((((&a, &m), x), re), im) in
                    xs.iter().zip(ms).zip(&mut x).zip(&mut re).zip(&mut im)
                {
                    *x = a;
                    *re = m.re;
                    *im = m.im;
                }
                // SAFETY: Each array contains exactly the number of lanes loaded.
                let x = unsafe { $load(x.as_ptr()) };
                // SAFETY: re contains a full vector; unaligned loads accept its alignment.
                let re = unsafe { $load(re.as_ptr()) };
                // SAFETY: im contains a full vector; unaligned loads accept its alignment.
                let im = unsafe { $load(im.as_ptr()) };
                let one = $set(1.0);
                let two = $set(2.0);
                let mr = $sub($mul(re, re), $mul(im, im));
                let mi = $add($mul(re, im), $mul(im, re));
                let pr = $sub(mr, one);
                let qr = $add(mr, two);
                let signless = $set(-0.0);
                // andnot clears only the sign bit, including for signed zero.
                let mask = $cmp::<_CMP_GE_OQ>($and(signless, qr), $and(signless, mi));
                let r1 = $div(mi, qr);
                let d1 = $add(qr, $mul(mi, r1));
                let kr1 = $div($add(pr, $mul(mi, r1)), d1);
                let ki1 = $div($sub(mi, $mul(pr, r1)), d1);
                let r2 = $div(qr, mi);
                let d2 = $add($mul(qr, r2), mi);
                let kr2 = $div($add($mul(pr, r2), mi), d2);
                let ki2 = $div($sub($mul(mi, r2), pr), d2);
                let kr = $blend(kr2, kr1, mask);
                let ki = $blend(ki2, ki1, mask);
                let xx = $mul(x, x);
                let norm = $add($mul(kr, kr), $mul(ki, ki));
                let sca = $mul(
                    $mul($mul($set(<$t as Float>::from_f64(8.0 / 3.0)), xx), xx),
                    norm,
                );
                let abs = $mul($mul($set(4.0), x), ki);
                let result = match kind {
                    0 => sca,
                    1 => abs,
                    _ => $add(sca, abs),
                };
                let mut values = [0.0; $n];
                // SAFETY: values has room for all vector lanes and is exclusively borrowed.
                unsafe { $store(values.as_mut_ptr(), result) };
                for (((&x, &m), &v), output) in xs.iter().zip(ms).zip(&values).zip(out) {
                    *output = check_positive("x", x)
                        .and_then(|()| check_m(m))
                        .and_then(|()| value(v));
                }
            }
            for ((&x, &m), output) in xc
                .remainder()
                .iter()
                .zip(mc.remainder())
                .zip(oc.into_remainder())
            {
                *output = match kind {
                    0 => crate::rayleigh_q_sca(x, m),
                    1 => crate::rayleigh_q_abs(x, m),
                    _ => crate::rayleigh_q_ext(x, m),
                };
            }
        }
    };
}
kernel!(
    run64,
    f64,
    4,
    _mm256_loadu_pd,
    _mm256_storeu_pd,
    _mm256_set1_pd,
    _mm256_add_pd,
    _mm256_sub_pd,
    _mm256_mul_pd,
    _mm256_div_pd,
    _mm256_andnot_pd,
    _mm256_cmp_pd,
    _mm256_blendv_pd
);
kernel!(
    run32,
    f32,
    8,
    _mm256_loadu_ps,
    _mm256_storeu_ps,
    _mm256_set1_ps,
    _mm256_add_ps,
    _mm256_sub_ps,
    _mm256_mul_ps,
    _mm256_div_ps,
    _mm256_andnot_ps,
    _mm256_cmp_ps,
    _mm256_blendv_ps
);
