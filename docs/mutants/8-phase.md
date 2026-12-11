Not caught before this row: 1; killed by this row: 0; listed as equivalent: 1.

| Location | Mutation | Reason |
|---|---|---|
| src/phase.rs:378 `rayleigh_phase_sample` col 16 | `<` to `<=` | The case `q == 0` returns `Ok(0)` at the earlier `if q == T::ZERO` test, so the sign test never sees `q == 0` and both operators choose the same branch for every other `q`. |
