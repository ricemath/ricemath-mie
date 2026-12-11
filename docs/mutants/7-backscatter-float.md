Mutants not caught before this row: 16; killed by this row: 0; listed as equivalent: 16.

# Mutants of backscatter, float, coefficients, amplitude, bessel and efficiency

Scope: `src/backscatter.rs`, `src/float.rs`, `src/coefficients.rs`, `src/amplitude.rs`, `src/bessel.rs`,
`src/efficiency.rs` (cargo-mutants 27.1.0, list of commit 04ef7f7bf1). The full run of the six files has 674
mutants and did not finish in the time of this row, so the changes were applied by hand, one at a time, and
checked against `cargo test --offline`. Lines are given as in the list; `src/float.rs` and
`src/coefficients.rs` have the same functions at the same places. `tests/mutants_7_backscatter_float.rs`
pins the anomalous diffraction limit for a real index to its closed form.

## Equivalent mutants

| Location | Mutation | Why no test can see it |
|---|---|---|
| `src/amplitude.rs:146` (`back_amplitude`) | `* sign` to `/ sign` | `sign` is exactly `1` or `-1`, and IEEE division by `±1` gives the same bits as multiplication. |
| `src/backscatter.rs:87` (`q_back`) | `==` to `!=` | The sign of every term flips, so `back` becomes `-back` exactly and `norm_sqr` is unchanged. |
| `src/backscatter.rs:89` (`q_back`) | `+` to `-` | From the start value 0, `back - t` is `-(sum)` exactly, and only `norm_sqr` is read. |
| `src/backscatter.rs:96` (`q_back`) | `c * sign` to `c / sign` | `sign` is exactly `±1`, so the bits are equal. |
| `src/backscatter.rs:151` (`lidar_ratio`) | `==` to `!=` | `back` becomes `-back` exactly, and only `back.norm_sqr()` is read. |
| `src/backscatter.rs:152` (`lidar_ratio`) | `+` to `-` (col 21) | `back` becomes `-back` exactly, and only `back.norm_sqr()` is read. |
| `src/backscatter.rs:152` (`lidar_ratio`) | `*` to `/` (col 39) | `sign` is exactly `±1`, so the bits are equal. |
| `src/bessel.rs:73` (`exact_f64`) | `\|` to `^` | The exponent field is shifted left by 52 and `mantissa` is masked to 52 bits, so no bit is set in both. |
| `src/coefficients.rs:295` (`fill_work`) | `2 * n` to `2 + n` | `n_max >= 3`, so `2 + n <= 2 n`; a work slice that is too short then fails at `b.get_mut(..n)` before `fill` writes, with the same `InvalidInput` value as `check_len`. |
| `src/coefficients.rs:319` (`fill`) | `<` to `<=` | `n_max >= floor(x) + 3`, so `n_up == n_max` does not occur; if it did, `log_derivative_real` has an empty index range (`n_low + 1 > n_max`) and writes nothing. |
| `src/efficiency.rs:474` (`anomalous_diffraction_q_ext`) | delete `-` | Only `ada_k(w).re` is used, and `K(conj w) = conj K(w)`, so the real part is the same; the bits were equal at six inputs. |
| `src/float.rs:90` (`recurrence_index`) | `\|` to `^` | `bits & mask` has 52 bits, and the added bit is bit 52, so no bit is set in both. |
| `src/float.rs:112` (`narrow_f64`) | `\|` to `^` | `0x7f80_0000` and `payload` (below `2^23`) share no bit. |
| `src/float.rs:118` (`narrow_f64`) | `\|` to `^` | `fraction` is below `2^52` and the added bit is bit 52. |
| `src/float.rs:119` (`narrow_f64`) | `<` to `<=` | At exponent `-126` the subnormal branch uses shift 29, the same shift and result (`0x0080_0000` plus the rounded fraction) as the normal branch. |
| `src/float.rs:126` (`narrow_f64`) | `\|` to `^` | `sign` is bit 31 only, and `magnitude` is below `2^31`. |

## Timeout

| Location | Mutation | Iteration limit |
|---|---|---|
| `src/float.rs:91` (`recurrence_index`) | `1075 - exponent` to `1075 / exponent` | For `v >= 1` the shift becomes 1 and the index about `2^51`. Callers that size a slice (`n_max` in `fill_work`) stop with `InvalidInput` from `check_len`. The loop of `log_derivative_real` (`src/bessel.rs:124`, range up to `start_index`) has no other limit, so with this mutant it runs for a very long time. The real code bounds `start_index` through `MAX_SIZE_PARAMETER`. No change was made in this row; the location is reported. |
