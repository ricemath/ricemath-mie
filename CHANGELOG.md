# Changelog

## Unreleased

- Repository seeded from the ricemath-cosmo and ricemath-fluid-compressible seeds (gate, rules, licences).
- Shared API: the sealed `Float` trait (f32, f64, libm), the `Complex` type (Smith's division), `Error`
  with the input checks and the limits `MIN_SIZE_PARAMETER`, `MAX_SIZE_PARAMETER`, `MAX_INDEX_MODULUS`,
  and the crate-internal downward recurrence of the logarithmic derivative (no allocation).
- `terms`, `work_len` and `coefficients` (the Mie coefficients `a_n`, `b_n` with stable recurrences),
  with unit tests and the replay of every fixture row (f64 and f32).
- Stub modules and specs for the other 20 functions; fixtures for all of them with an mpmath oracle, an
  independent mpmath route and scipy or numpy values; fixture and spec checks in the gate.
