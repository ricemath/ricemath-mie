11 mutants not caught before this row, 1 killed by this row, 10 listed as equivalent.

Killed: `ada_k` in `src/efficiency.rs`, `<` to `<=` at `|w|^2 = 0.25`, by `tests/mutants_2_backscatter_efficiency.rs`.

| Location | Mutation | Reason |
|---|---|---|
| `src/backscatter.rs` `q_back`, `n % 2 == 0` | `==` to `!=` | It flips the sign of every term, so the sum changes sign and `norm_sqr` of the sum is the same. |
| `src/backscatter.rs` `q_back`, `back + term` | `+` to `-` | It gives the negative of the sum, and `norm_sqr` of the negative is the same. |
| `src/backscatter.rs` `q_back`, `c * sign` | `*` to `/` | `sign` is exactly 1 or -1, so `c / sign` is bit equal to `c * sign`. |
| `src/backscatter.rs` `lidar_ratio`, `n % 2 == 0` | `==` to `!=` | It flips the sign of every term in `back`, and only `back.norm_sqr()` is used. |
| `src/backscatter.rs` `lidar_ratio`, `back + term` | `+` to `-` | It gives the negative of `back`, and `norm_sqr` is the same. |
| `src/backscatter.rs` `lidar_ratio`, `c * sign` | `*` to `/` | `sign` is exactly 1 or -1, so the quotient is bit equal to the product. |
| `src/amplitude.rs` `back_amplitude`, `* sign` | `*` to `/` | `sign` is exactly 1 or -1, so the quotient is bit equal to the product. |
| `src/coefficients.rs` `fill`, `n_up < n_max` | `<` to `<=` | `n_up` is `floor(x)` and `n_max` is `floor(x + 8 x^(1/3) + 3)`, so `n_up == n_max` never happens. |
| `src/efficiency.rs` `anomalous_diffraction_q_ext`, `-(s * (m.re - 1))` | delete `-` | It replaces `w` by its complex conjugate, and `Re K(conj w) = Re K(w)`. |
| `src/phase.rs` `rayleigh_phase_sample`, `q < 0` | `<` to `<=` | The case `q == 0` returns earlier, so the two tests give the same result for each reached `q`. |
