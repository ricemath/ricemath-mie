Previously uncaught: 1; killed by this row: 0; equivalent: 1.

| Location | Mutation | Equivalence reason |
| --- | --- | --- |
| `src/phase.rs:378`, `rayleigh_phase_sample` | `q < T::ZERO` to `q <= T::ZERO` | The earlier `if q == T::ZERO { return Ok(T::ZERO); }` returns for either signed zero, so equality cannot reach the final comparison and both operators select the same result for every remaining `q`. |

The sealed `Float` trait admits only `f32` and `f64`; input validation restricts
`u` to finite values in `[0, 1]`, and `q = 4 * (2 * u - 1)` stays finite.
Thus the comparison operates on an ordinary nonzero finite value whenever it
is reached, and neither the result bits nor the error can differ.

`tests/mutants_10_phase.rs::rayleigh_median_returns_positive_zero_bits` checks
the exact median's positive-zero result in both types.
`tests/mutants_10_phase.rs::rayleigh_neighbors_straddle_the_median` checks the
signs at the immediately adjacent representable inputs in both types.
These tests support the boundary argument; they do not kill the equivalent mutant.

Validation: the two new tests and the existing phase sampling and float/backscatter
regressions passed (11 tests total); formatting checks and the workspace test
run also passed. The full 165-candidate mutation sweep and the gate did not
finish within the session budget. Initial attempts exhausted temporary storage;
retries used `TMPDIR` under `target/`. No complete mutation result or
`GATE GREEN` result is claimed.
