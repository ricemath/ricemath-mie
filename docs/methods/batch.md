# Methods: batch

## `batch_kernel`

What: the name of the batch kernel that runs on this machine.

Steps: with the `simd` feature, return the name that `crate::simd::kernel_name()` gives (`"avx2"` with `std` on a
processor with AVX2, `"neon"` on ARM64, else `"scalar"`); without the feature return `"scalar"`.

Range and errors: none; the function cannot fail.

Source: definition of a status helper. No formula.

## `force_scalar_kernel`

What: a test hook that makes the batch functions use the scalar kernel.

Steps: store the flag in `crate::simd::force_scalar(on)`. It changes no result bit: the scalar and the vector
kernels give the same bits.

Range and errors: none.

Source: definition of a test helper. No formula.
