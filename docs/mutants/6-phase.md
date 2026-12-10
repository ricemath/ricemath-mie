Not caught before this row: 1. Killed by this row: 0. Listed as equivalent: 1.

# Mutants 6: phase

Source of the list: cargo-mutants 27.1.0 at commit ee748ccded, file `src/phase.rs`. This row did not run
cargo-mutants again. The mutation below was made by hand, `cargo test --offline` passed with it, and the
mutation was then undone. This row adds no test, because no input can tell the mutant from the real code.

## Equivalent

| Location | Mutation | Reason |
| --- | --- | --- |
| src/phase.rs:378 (`rayleigh_phase_sample`) | `<` to `<=` in `q < T::ZERO` | The two operators differ only at `q == 0`, and the earlier `if q == T::ZERO` returns for that value (of either sign) before this line is reached. |
