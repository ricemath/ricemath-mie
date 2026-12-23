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

| Function | Type | Elements | Scalar loop (ns/element) | Scalar batch (ns/element) | SIMD batch (ns/element) |
|---|---|---|---|---|---|
| rayleigh_q_sca_batch | f32 | 64 | 57.96 | 75.50 | 58.54 |
| rayleigh_q_sca_batch | f32 | 1000 | 69.31 | 58.68 | 57.08 |
| rayleigh_q_sca_batch | f32 | 100000 | 77.36 | 77.73 | 49.75 |
| rayleigh_q_abs_batch | f32 | 64 | 51.68 | 44.93 | 37.78 |
| rayleigh_q_abs_batch | f32 | 1000 | 48.17 | 52.59 | 30.48 |
| rayleigh_q_abs_batch | f32 | 100000 | 43.31 | 56.49 | 45.68 |
| rayleigh_q_ext_batch | f32 | 64 | 62.17 | 66.38 | 46.14 |
| rayleigh_q_ext_batch | f32 | 1000 | 56.74 | 52.48 | 39.94 |
| rayleigh_q_ext_batch | f32 | 100000 | 53.42 | 60.71 | 29.59 |
| rayleigh_q_sca_batch | f64 | 64 | 32.15 | 33.59 | 43.65 |
| rayleigh_q_sca_batch | f64 | 1000 | 30.78 | 33.57 | 49.11 |
| rayleigh_q_sca_batch | f64 | 100000 | 49.68 | 56.44 | 47.73 |
| rayleigh_q_abs_batch | f64 | 64 | 62.94 | 50.95 | 51.39 |
| rayleigh_q_abs_batch | f64 | 1000 | 55.72 | 61.55 | 62.78 |
| rayleigh_q_abs_batch | f64 | 100000 | 58.11 | 65.41 | 54.11 |
| rayleigh_q_ext_batch | f64 | 64 | 45.05 | 44.75 | 47.31 |
| rayleigh_q_ext_batch | f64 | 1000 | 39.55 | 50.87 | 53.73 |
| rayleigh_q_ext_batch | f64 | 100000 | 47.90 | 60.72 | 68.54 |

The gain is smaller than the SIMD lane count might suggest.
The fastest SIMD case here is about 1.81 times the scalar loop speed.
Some SIMD cases are slower than the scalar loop or the scalar batch.
For example, `f64` extinction at 100,000 elements takes 68.54 ns per element
with SIMD and 47.90 ns per element with the scalar loop.
Input checks and result handling still cost time.
Processor load, clock changes, and cache state can change these times.
These measurements do not promise a speed gain for every input or processor.

The normal gate runs the report format and README tests in `benches/batch.rs`.
It does not run the timing test. Run the command above to measure again.

## Plain efficiency calls

The three primary scalar efficiencies are `q_ext`, `q_sca`, and `q_abs`.
They are selected as the core extinction, scattering, and absorption entry points;
no caller telemetry is available to rank actual use.

Repeat from the repository root:

```sh
nice -n 10 cargo test --offline --locked -j 2 --release --bench plain_calls -- --ignored --nocapture --test-threads=1
```

Baseline: the library sources of the head before uncertainty support, version 0.1.2,
with source fingerprint SHA-256 `d1f0cee773ce7e377b8dc6436345ca1777d2e4291d046408f19830cf191272cf`,
with rustc 1.100.1 (20ddd0171 2026-11-25). The benchmark changes no library code and adds no dependency. The fingerprint hashes
sorted src/**/*.rs paths, a NUL separator, and each file's bytes in order.
Inputs are `x = 1`, `m = 1.5 + 0.125i`, in both precisions. Each number is the
median of seven samples of 10,000 calls, after one warm-up call. The timer includes
input checks, coefficient calculation, and result handling. Work allocation is
outside the timer. Inputs, scratch slices, and results pass through `black_box`.
These timings describe this run; clock and load changes affect later measurements.

| Function | Type | Median ns/call |
|---|---|---:|
| q_ext | f64 | 1692.84 |
| q_sca | f64 | 1596.54 |
| q_abs | f64 | 1599.95 |
| q_ext | f32 | 1633.38 |
| q_sca | f32 | 1946.72 |
| q_abs | f32 | 2080.83 |
