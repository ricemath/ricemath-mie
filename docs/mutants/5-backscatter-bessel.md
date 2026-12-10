Not caught before this row: 21. Killed by this row: 5. Listed as equivalent: 16.

# Mutants 5: backscatter, bessel, float, coefficients, amplitude, efficiency

Source of the list: cargo-mutants 27.1.0 at commit ee748ccded. A run of cargo-mutants 27.1.0 with the tests
of this row tested all 674 mutants of the six files (in parts, with `--iterate`). It reports 16 MISSED
mutants, which are the 16 of the table "Equivalent", and 4 TIMEOUT mutants, which are in the last table.

## Killed

The test `points_off_the_positive_half_axes_run_the_complex_steps` in the `#[cfg(test)]` module of
`src/bessel.rs` compares the bits of `log_derivative` with the complex steps for `z = (+-0, +-0)` and
`z = (+-0, -v)`. These points must use the complex steps from the first order.

| Location | Mutation | Failing case |
| --- | --- | --- |
| src/bessel.rs:95 (`Axis::of`) | `>` to `==` | `z = (+0, +0)` uses the real-axis steps: `(inf, +0)` instead of NaN |
| src/bessel.rs:95 (`Axis::of`) | `>` to `>=` | `z = (+0, +0)` uses the real-axis steps: `(inf, +0)` instead of NaN |
| src/bessel.rs:97 (`Axis::of`) | `>` to `<` | `z = (+0, -0.001)` uses the imaginary-axis steps: `re = +0` instead of `-0` |
| src/bessel.rs:97 (`Axis::of`) | `>` to `==` | `z = (+0, +0)` uses the imaginary-axis steps: `(+0, -inf)` instead of NaN |
| src/bessel.rs:97 (`Axis::of`) | `>` to `>=` | `z = (+0, +0)` uses the imaginary-axis steps: `(+0, -inf)` instead of NaN |

## Equivalent

| Location | Mutation | Why no test can see it |
| --- | --- | --- |
| src/amplitude.rs:146 (`back_amplitude`) | `*` to `/` | `sign` is exactly `+1` or `-1`, so `x / sign` and `x * sign` are the same IEEE value. |
| src/backscatter.rs:87 (`q_back`) | `==` to `!=` | This changes the sign of every term, so `back` becomes `-back` exactly, and `back.norm_sqr()` does not change. |
| src/backscatter.rs:89 (`q_back`) | `+` to `-` | The sum starts at zero, so `0 - t1 - t2 ...` is exactly `-(0 + t1 + t2 ...)` (IEEE rounding is symmetric about zero), and `norm_sqr` does not change. |
| src/backscatter.rs:96 (`q_back`) | `*` to `/` | `sign` is exactly `+1` or `-1`, so `c / sign` and `c * sign` are the same value. |
| src/backscatter.rs:151 (`lidar_ratio`) | `==` to `!=` | This changes the sign of every backscatter term only, so `back` becomes `-back` exactly, and `back.norm_sqr()` does not change (`s_ext` does not use `sign`). |
| src/backscatter.rs:152 (`lidar_ratio`) | `+` to `-` | The sum starts at zero, so the result is exactly `-back`, and `back.norm_sqr()` does not change. |
| src/backscatter.rs:152 (`lidar_ratio`) | `*` to `/` | `sign` is exactly `+1` or `-1`, so `c / sign` and `c * sign` are the same value. |
| src/bessel.rs:73 (`exact_f64`) | `\|` to `^` | `mantissa` is masked to bits 0 to 51 and the exponent is shifted to bits 52 and up, so the bits do not overlap and `\|` equals `^`. |
| src/coefficients.rs:295 (`fill_work`) | `*` to `+` | `n_max >= 3`, so `n + 2 < 2 n`; a slice that is accepted only by the mutant fails at `b.get_mut(..n)` with the same `"work"` error. |
| src/coefficients.rs:319 (`fill`) | `<` to `<=` | `n_max(x) = floor(x + 8 cbrt(x) + 3) > floor(x) = n_up`, so `n_up == n_max` cannot occur. |
| src/efficiency.rs:474 (`anomalous_diffraction_q_ext`) | delete `-` | This uses `conj(w)` instead of `w`; `ada_k` uses only `+ - * /`, `exp` of the real part and the odd `sin` and even `cos` of the imaginary part, so `ada_k(conj w) = conj(ada_k(w))` bit for bit, and its real part does not change. |
| src/float.rs:90 (`recurrence_index`) | `\|` to `^` | The fraction is masked to bits 0 to 51 and the hidden bit is bit 52, so the bits do not overlap. |
| src/float.rs:112 (`narrow_f64`) | `\|` to `^` | `payload` is `fraction >> 29`, which is 23 bits or less, so it does not overlap `0x7f80_0000`. |
| src/float.rs:118 (`narrow_f64`) | `\|` to `^` | `fraction` is masked to bits 0 to 51 and the hidden bit is bit 52, so the bits do not overlap. |
| src/float.rs:119 (`narrow_f64`) | `<` to `<=` | At `exponent == -126` both branches give the same value: the subnormal shift `-(-126) - 97 = 29` equals the normal shift, and the normal exponent field `(-126 + 126) << 23` is 0. |
| src/float.rs:126 (`narrow_f64`) | `\|` to `^` | `magnitude` is at most `0x7fff_ffff` (the largest value comes from rounding up to `0x7f80_0000`), so it does not overlap the sign bit 31. |

## Mutants with a test run over 120 seconds

| Location | Mutation | Has the loop an iteration limit? |
| --- | --- | --- |
| src/float.rs:90 (`recurrence_index`) | `&` to `^` | No practical limit. The flipped fraction bits make the index very large (for example about `2^26` at `v = 1e5`), and the `for n in (1..=start_index(..)).rev()` loops of `src/bessel.rs` and the `n_max` series use this index as their upper end. The range is finite, so the loop stops, but nothing caps it. |
| src/float.rs:90 (`recurrence_index`) | `&` to `\|` | No practical limit. The exponent bits stay in the significand, so the index grows very large in the same way, and the same loops use it as their upper end without a cap. |
| src/float.rs:91 (`recurrence_index`) | `-` to `/` | No practical limit. `1075 / exponent` is 1 for every exponent from 538 to 1075, so the index is about `2^51` for `v >= 1`, and the loops have no cap. For `v = 0` (exponent 0), the division by zero panics. |
| src/bessel.rs:15 (`start_index`) | first `+` to `*` | No practical limit. The start index becomes the product of `max(n_max, ceil(\|z\|))` and `ceil(8 cbrt(\|z\|))` (plus 16), and the downward loops of `src/bessel.rs` run to this index without a cap. |

This last mutant is not in the list of 3 above the 120 second limit; a run with an automatic limit of 20
seconds reports it as TIMEOUT.

No loop has an iteration limit of its own; each one stops only at the end of its range. This row does not
change the code (see the answer of the row).
