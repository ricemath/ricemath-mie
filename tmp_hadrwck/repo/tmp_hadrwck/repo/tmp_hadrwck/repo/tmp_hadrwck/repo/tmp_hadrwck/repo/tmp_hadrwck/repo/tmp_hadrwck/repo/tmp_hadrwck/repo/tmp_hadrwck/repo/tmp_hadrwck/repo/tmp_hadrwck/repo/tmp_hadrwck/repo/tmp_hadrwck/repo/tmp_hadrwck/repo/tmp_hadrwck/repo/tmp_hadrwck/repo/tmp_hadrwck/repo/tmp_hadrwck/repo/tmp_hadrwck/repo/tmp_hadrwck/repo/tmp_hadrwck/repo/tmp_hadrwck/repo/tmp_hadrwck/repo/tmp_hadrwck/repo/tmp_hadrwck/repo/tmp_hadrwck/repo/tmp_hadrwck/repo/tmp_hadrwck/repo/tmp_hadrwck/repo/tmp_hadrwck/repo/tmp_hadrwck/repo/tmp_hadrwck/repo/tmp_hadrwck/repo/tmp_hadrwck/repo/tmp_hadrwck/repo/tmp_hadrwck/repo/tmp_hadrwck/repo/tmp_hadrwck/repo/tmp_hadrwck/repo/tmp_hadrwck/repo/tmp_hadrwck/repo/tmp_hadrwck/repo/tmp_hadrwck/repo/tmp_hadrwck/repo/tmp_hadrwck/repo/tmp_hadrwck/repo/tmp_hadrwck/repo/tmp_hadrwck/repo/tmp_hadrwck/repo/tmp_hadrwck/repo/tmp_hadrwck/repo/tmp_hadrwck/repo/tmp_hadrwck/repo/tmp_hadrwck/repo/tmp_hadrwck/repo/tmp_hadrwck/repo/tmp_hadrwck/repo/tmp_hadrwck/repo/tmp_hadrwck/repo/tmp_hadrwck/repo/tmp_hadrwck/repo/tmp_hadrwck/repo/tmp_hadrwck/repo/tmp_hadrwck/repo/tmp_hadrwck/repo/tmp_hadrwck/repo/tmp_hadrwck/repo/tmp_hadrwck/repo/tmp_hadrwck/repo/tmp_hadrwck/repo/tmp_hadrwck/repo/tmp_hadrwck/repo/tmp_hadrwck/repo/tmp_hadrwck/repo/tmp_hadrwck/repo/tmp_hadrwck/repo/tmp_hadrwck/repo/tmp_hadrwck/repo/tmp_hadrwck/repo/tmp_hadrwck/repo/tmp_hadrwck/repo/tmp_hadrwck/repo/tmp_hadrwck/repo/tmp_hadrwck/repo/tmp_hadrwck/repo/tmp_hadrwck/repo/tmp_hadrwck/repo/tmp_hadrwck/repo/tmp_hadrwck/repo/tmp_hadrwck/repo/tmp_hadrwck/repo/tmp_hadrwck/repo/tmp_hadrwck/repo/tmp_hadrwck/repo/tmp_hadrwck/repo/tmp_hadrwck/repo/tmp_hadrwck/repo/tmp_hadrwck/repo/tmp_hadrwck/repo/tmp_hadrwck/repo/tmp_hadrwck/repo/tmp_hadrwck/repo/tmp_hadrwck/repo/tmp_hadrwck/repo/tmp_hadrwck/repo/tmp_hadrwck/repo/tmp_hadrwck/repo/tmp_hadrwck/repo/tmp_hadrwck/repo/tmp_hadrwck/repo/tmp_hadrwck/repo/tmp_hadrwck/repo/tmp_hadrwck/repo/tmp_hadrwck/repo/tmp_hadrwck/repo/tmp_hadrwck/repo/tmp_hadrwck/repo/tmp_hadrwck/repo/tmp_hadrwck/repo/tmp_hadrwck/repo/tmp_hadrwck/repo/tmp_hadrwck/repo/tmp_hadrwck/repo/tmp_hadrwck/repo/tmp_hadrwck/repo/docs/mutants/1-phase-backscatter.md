Not caught before this row: 12; killed by this row: 6; listed as equivalent: 6.

| Location | Mutation | Reason |
|---|---|---|
| src/amplitude.rs:126 `back_amplitude` col 59 | `* sign` to `/ sign` | `sign` is exactly `1` or `-1`, and division by `±1` gives the same float bits as multiplication. |
| src/backscatter.rs:87 `q_back` col 29 | `n % 2 == 0` to `!=` | It flips the sign of every term, so the sum is negated exactly and only `norm_sqr` of it is used. |
| src/backscatter.rs:88 `q_back` col 21 | `back + term` to `back - term` | The sum starts at zero, so it becomes the exact negation of the real sum, and only `norm_sqr` of it is used. |
| src/backscatter.rs:88 `q_back` col 67 | `c * sign` to `c / sign` | `sign` is exactly `1` or `-1`, so division and multiplication give the same bits. |
| src/coefficients.rs:271 `fill` col 13 | `n_up < n_max` to `<=` | `n_max = floor(x + 8 cbrt(x) + 3)` is always at least `floor(x) + 3`, so `n_up == n_max` never happens. |
| src/phase.rs:337 `rayleigh_phase_sample` col 16 | `q < 0` to `q <= 0` | The case `q == 0` returns earlier, so the two tests differ for no reachable `q`. |
