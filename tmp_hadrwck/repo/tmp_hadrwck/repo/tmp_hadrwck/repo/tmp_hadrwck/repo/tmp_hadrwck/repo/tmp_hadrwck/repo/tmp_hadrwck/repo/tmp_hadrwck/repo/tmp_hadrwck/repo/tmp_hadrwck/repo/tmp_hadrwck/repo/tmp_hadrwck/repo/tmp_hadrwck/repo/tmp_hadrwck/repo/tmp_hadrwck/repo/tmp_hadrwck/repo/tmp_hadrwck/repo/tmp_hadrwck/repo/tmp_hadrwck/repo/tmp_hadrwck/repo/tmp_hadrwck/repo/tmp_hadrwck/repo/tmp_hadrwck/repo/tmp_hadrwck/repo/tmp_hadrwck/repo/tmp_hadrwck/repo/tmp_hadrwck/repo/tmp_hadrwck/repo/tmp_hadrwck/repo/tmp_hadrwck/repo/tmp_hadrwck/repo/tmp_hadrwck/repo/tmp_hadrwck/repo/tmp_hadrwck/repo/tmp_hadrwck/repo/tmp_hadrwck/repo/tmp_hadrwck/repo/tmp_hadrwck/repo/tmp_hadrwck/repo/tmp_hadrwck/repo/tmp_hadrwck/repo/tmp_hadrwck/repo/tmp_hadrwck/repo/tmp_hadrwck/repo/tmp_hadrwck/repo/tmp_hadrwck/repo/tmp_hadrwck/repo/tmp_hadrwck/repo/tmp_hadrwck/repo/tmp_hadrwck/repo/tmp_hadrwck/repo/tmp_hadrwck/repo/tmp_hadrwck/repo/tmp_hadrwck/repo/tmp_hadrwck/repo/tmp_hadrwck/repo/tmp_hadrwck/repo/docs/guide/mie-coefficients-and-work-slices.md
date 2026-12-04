# Compute Mie coefficients and size work slices

Compute dimensionless Mie coefficients `a_n`, `b_n` with Riccati–Bessel recurrences,
and size caller-owned output and work slices using `terms` and `work_len`.
The term count uses the modified Wiscombe-form rule `floor(x + 8 x^(1/3) + 3)`.

## Compute coefficients and allocate a reusable buffer

```rust
use ricemath_mie::{Complex, coefficients, q_sca, terms, work_len};
let x = 1.0_f64; // dimensionless size parameter
let m = Complex::new(1.5, 0.0); // dimensionless relative refractive index
let n = terms(x).unwrap();
let mut a = vec![Complex::default(); n];
let mut b = vec![Complex::default(); n];
let count = coefficients(x, m, &mut a, &mut b).unwrap();
let mut work = vec![Complex::default(); work_len(x).unwrap()];
let scattering = q_sca(x, m, &mut work).unwrap();
assert_eq!(count, n);
assert!(a[0].is_finite() && b[0].is_finite() && scattering.is_finite());
println!(
    "terms={count}, a_1={:?}, b_1={:?}, Q_sca={scattering}",
    a[0], b[0]
);
```

## Inputs

| Name | Unit | Valid range | Outside range |
|---|---|---|---|
| `x` | dimensionless | finite, `[2^-20, 1e4]` | `InvalidInput`, name `x` |
| `m` | dimensionless | finite parts >= 0; `0 < abs(m) <= 1000` | `InvalidInput`, name `m` |
| `a`, `b` | complex elements | each length >= `terms(x)` | `InvalidInput`, name `a` or `b` |
| `work` (series calls) | complex elements | length >= `work_len(x)` | `InvalidInput`, name `work` |

`x = 2 pi r n_medium / wavelength`; radius and vacuum wavelength must share a length unit.
`m` is relative to the real medium index. `work_len(x) = 2 * terms(x)`.

## Handle errors

`terms` and `work_len` check only `x`. `coefficients` checks `x`, `m`, `a`, then `b`.
Handle `Error::InvalidInput { name, reason }` by correcting inputs or resizing slices.
Replace `unwrap()` with `?` in application code. Series result functions can also return
`Error::NoValue { reason }` for a nonfinite result; preserve a fallback arm for the non-exhaustive enum.

## Accuracy

The [validation report](../validation-report.json) records worst errors in `eps * scale`:

| Function | f64 | f32 |
|---|---|---|
| `coefficients` | 2.590 | 1.967 |
| `terms`, `work_len` | 0 | 0 |

`eps` is machine epsilon; `scale` includes sensitivity and intermediate sizes
([PLAN C10](../../PLAN.md)). Zero measured count error does not bound coefficient error.
These are fixture measurements, not universal relative-error guarantees.

## Pitfalls

Order `n` is stored at index `n - 1`; only the first returned count of elements is written.
The crate allocates nothing. The example allocates in the caller; fixed arrays also work in `no_std`.
Series functions overwrite their work buffer and recompute coefficients on each call.
Use positive `m.im` for absorption. `f32` can underflow high-order coefficients; it has fewer replay rows.
The rule has larger constants than Wiscombe's original rule; do not substitute its term count.

## Related

[Efficiencies](mie-scattering-efficiencies.md), [asymmetry](asymmetry-and-radiation-pressure.md),
[amplitudes](scattering-amplitudes.md), [coefficient spec](../../spec/coefficients.yaml), and [term rule](../../spec/terms.yaml).
