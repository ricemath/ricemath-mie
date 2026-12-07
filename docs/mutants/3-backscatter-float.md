Mutants not caught before this row: 13; killed by this row: 3; listed as equivalent: 10.

# Mutants of backscatter, float, coefficients and amplitude

Scope: `src/backscatter.rs`, `src/float.rs`, `src/coefficients.rs`, `src/amplitude.rs` (cargo-mutants 27.1.0,
list of commit 047b8dbf51). In this row's work tree, `cargo mutants` could not run, so the mutants were
applied by hand one at a time. Each mutant was run against `cargo test --offline` and then undone.

## Killed by this row

Tests: `tests/mutants_3_backscatter_float.rs`, through the public `<f32 as Float>::from_f64`.

| Location | Mutation | Test that fails |
|---|---|---|
| `src/float.rs:111` (`narrow_f64`) | `>>` to `<<` | `nan_payload_keeps_its_high_bits_and_gets_the_quiet_bit` |
| `src/float.rs:112` (`narrow_f64`) | `\|` to `&` (col 31) | `nan_payload_keeps_its_high_bits_and_gets_the_quiet_bit` |
| `src/float.rs:115` (`narrow_f64`) | `<` to `<=` | `values_at_the_flush_limit_round_to_nearest_even` |

## Equivalent mutants

| Location | Mutation | Why no test can see it |
|---|---|---|
| `src/amplitude.rs:146` (`back_amplitude`) | `* sign` to `/ sign` | `sign` is exactly `1` or `-1`, and IEEE division by `±1` gives the same bits as multiplication by `±1`. |
| `src/backscatter.rs:87` (`q_back`) | `==` to `!=` | Swapping the sign negates every term, so `back` becomes `-back` exactly (round to nearest is symmetric), and `norm_sqr` is unchanged. |
| `src/backscatter.rs:89` (`q_back`) | `back + term` to `back - term` | From the start value 0, `back - t` gives `-(sum of t)` exactly at each step, and `norm_sqr` of the negated sum is the same. |
| `src/backscatter.rs:96` (`q_back`) | `c * sign` to `c / sign` | `sign` is exactly `±1`, so dividing gives the same bits as multiplying. |
| `src/backscatter.rs:151` (`lidar_ratio`) | `==` to `!=` | Only `back` uses `sign`; it becomes `-back` exactly, and only `back.norm_sqr()` is read. |
| `src/backscatter.rs:152` (`lidar_ratio`) | `back + ...` to `back - ...` | The sum becomes `-back` exactly, and only `back.norm_sqr()` is read. |
| `src/backscatter.rs:152` (`lidar_ratio`) | `c * sign` to `c / sign` | `sign` is exactly `±1`, so dividing gives the same bits as multiplying. |
| `src/coefficients.rs:295` (`fill_work`) | `2 * n` to `2 + n` | `n_max >= 3` for every valid `x` (`floor(x + 8 x^(1/3) + 3)`), so `2 + n <= 2 n`. A slice that is too short then fails at `b.get_mut(..n)` before `fill` writes anything, with the same `InvalidInput { name: "work", reason }` value that `check_len` returns. |
| `src/coefficients.rs:319` (`fill`) | `<` to `<=` | When `n_up == n_max`, `log_derivative_real(x, n_max, b)` loops only over `n > n_max`, where `out.get_mut(n - 1)` is `None`, so it writes nothing to `b`. |
| `src/float.rs:119` (`narrow_f64`) | `<` to `<=` | At `exponent == -126` the subnormal branch shifts by `126 - 97 = 29`, and the normal branch adds `(0 << 23)` to `rounded_significand(significand, 29)`, so both branches give the same bits. |

## Timeout (over 120 s)

| Location | Mutation | Iteration limit |
|---|---|---|
| `src/float.rs:91` (`recurrence_index`) | `1075 - exponent` to `1075 / exponent` | No fixed iteration limit stops it. The unit test `recurrence_bounds_truncate_exactly` fails on it: `0.0` divides by zero, and `1.0` gives `2^51`. In the other tests the mutant makes `n_max` and `work_len` near `2^51`. A `work` allocation of that size, and the loop of `bessel::log_derivative_real` up to `start_index`, are bounded only by that huge value, so the run never ends in practice. |
