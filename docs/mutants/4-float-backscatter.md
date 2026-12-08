Mutants not caught before this row: 11; killed by this row: 0; listed as equivalent: 11.

# Mutants of float, backscatter, coefficients, efficiency and phase

Scope: `src/float.rs`, `src/backscatter.rs`, `src/coefficients.rs`, `src/efficiency.rs`, `src/phase.rs`
(cargo-mutants 27.1.0, list of commit 84aa54a9dc). In this row's work tree, `cargo mutants` could not be
started, so the mutants were applied by hand: all 11 mutations were put into the code together, every
test of `cargo test --offline` passed, and then the code was restored. Each one is also equivalent by the
code fact in the table.

`tests/mutants_4_float_backscatter.rs` pins the behaviour that a user can see at these places (the binary32
bits at the normal/subnormal limit and of negative values, the `work` error of `q_back` for a short slice,
the zero of the anomalous diffraction extinction at `m = 1`, the centre and the symmetry of the Rayleigh
phase sample). These tests pass with the real code and with each mutant, as an equivalent mutant requires.

## Equivalent mutants

| Location | Mutation | Why the result is the same |
|---|---|---|
| `src/backscatter.rs:87` (`q_back`) | `==` to `!=` | It negates every term of the sum, so the sum is negated exactly and `norm_sqr` of the sum keeps its bits. |
| `src/backscatter.rs:96` (`q_back`) | `*` to `/` | `sign` is exactly `1` or `-1`, and `c * sign` and `c / sign` are the same exact value. |
| `src/coefficients.rs:295` (`fill_work`) | `*` to `+` | `n_max` is at least 3 (the `+ 3` of the rule), so `2 + n` accepts a slice only when it is at least `n + 2`, and a slice shorter than `2 n` is then rejected by `b.get_mut(..n)` with the same `Error::InvalidInput` (`"work"`, same reason) before any write. |
| `src/coefficients.rs:319` (`fill`) | `<` to `<=` | `n_max = floor(x + 8 cbrt(x) + 3)` is always above `n_up = floor(x)` for `x` at most `1e4`, and at `n_up == n_max` the call writes nothing because every index of its loop is past `b.len()`. |
| `src/efficiency.rs:474` (`anomalous_diffraction_q_ext`) | delete `-` | It gives the conjugate `w`; `ada_k` uses only conjugate-symmetric steps (products, Smith division, `exp` of the real part, odd `sin`, even `cos`), so `ada_k(conj w)` is `conj(ada_k(w))` bit for bit and its real part is unchanged. |
| `src/float.rs:90` (`recurrence_index`) | `\|` to `^` | The masked fraction has no bit 52, so OR and XOR with `1 << 52` give the same bits. |
| `src/float.rs:112` (`narrow_f64`) | `\|` to `^` (col 21) | `payload = fraction >> 29` is below `2^23`, so it shares no bit with `0x7f80_0000`. |
| `src/float.rs:118` (`narrow_f64`) | `\|` to `^` | The fraction is masked to 52 bits, so it shares no bit with `1 << 52`. |
| `src/float.rs:119` (`narrow_f64`) | `<` to `<=` | At `exponent == -126` the subnormal branch shifts by `126 - 97 = 29` and the normal branch adds `0 << 23` to the same `rounded_significand(significand, 29)`, so both give the same bits. |
| `src/float.rs:126` (`narrow_f64`) | `\|` to `^` | `magnitude` is at most `0x7fff_ffff`, so it shares no bit with the sign bit `1 << 31`. |
| `src/phase.rs:378` (`rayleigh_phase_sample`) | `<` to `<=` | The function returns early when `q == 0`, so `q` is never zero at this comparison. |

## Mutants with a test run over 120 seconds

| Location | Mutation | Has the loop an iteration limit? |
|---|---|---|
| `src/float.rs:91` (`recurrence_index`) | `-` to `/` | No practical limit. `1075 / exponent` is 1 for every exponent from 538 to 1075, so `floor(x)` or `n_max` of an `x` near 1 becomes an index near `2^52`; the downward loops of `src/bessel.rs` (`log_derivative_real`, `start_index`) then run up to about `2^52` steps. The range ends, but too late to see, and an exponent of 0 (input 0) divides by zero. The real code has no such fault; no code is changed in this row. |
