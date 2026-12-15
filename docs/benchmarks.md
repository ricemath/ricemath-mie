# Rayleigh batch measurements

Processor family: Intel Xeon E5 v4 (Broadwell), x86-64, AVX2.
Compiler: rustc 1.100.1 (20ddd0171 2026-11-25).
The measured kernel is `avx2`. These results do not measure NEON.

Repeat from the repository root:

```sh
nice -n 10 cargo test --offline --locked -j 2 --release --features simd --bench batch -- --ignored --nocapture --test-threads=1
```

The program measures all three batch functions in both precisions.
It uses varying valid sizes and complex indices.
Each column uses the same inputs and writes the same result buffer.
Allocation and result checks are outside the timer.
The scalar loop calls the scalar function for each element.
The scalar batch uses the public batch function with the scalar kernel forced.
The SIMD batch uses the public batch function with normal kernel selection.
Each value is the median of seven samples after a warm-up call.
Each sample processes at least 300,000 elements in complete batches.
Times include input checks and output writes. Lower values are better.
The program checks that both batch outputs have the scalar result bits.
A processor without a SIMD kernel cannot run this measurement.

Measurements are pending.
