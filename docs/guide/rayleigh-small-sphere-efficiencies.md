# Compute small-sphere efficiencies in the Rayleigh dipole limit

Compute dimensionless scattering, absorption, and extinction efficiencies for a small sphere
with the Rayleigh dipole approximation, without a work buffer.

## Compute the three Rayleigh efficiencies

```rust
use ricemath_mie::{Complex, rayleigh_q_abs, rayleigh_q_ext, rayleigh_q_sca};
let x = 0.01_f64; // dimensionless size parameter
let m = Complex::new(1.5, 0.01); // dimensionless relative refractive index
let scattering = rayleigh_q_sca(x, m).unwrap();
let absorption = rayleigh_q_abs(x, m).unwrap();
let extinction = rayleigh_q_ext(x, m).unwrap();
assert!(scattering > 0.0 && absorption > 0.0);
assert_eq!(extinction, scattering + absorption);
println!("Rayleigh Q_sca={scattering}, Q_abs={absorption}, Q_ext={extinction}");
```

## Inputs

| Name | Unit | Valid range | Outside range |
|---|---|---|---|
| `x` | dimensionless | finite, `> 0` | `InvalidInput`, name `x` |
| `m` | dimensionless | finite parts >= 0; `0 < abs(m) <= 1000` | `InvalidInput`, name `m` |

`x = 2 pi r n_medium / wavelength` uses vacuum wavelength; `m` is relative to the real medium index.
The approximation requires both `x` and `abs(m) * x` much smaller than 1.

## Handle errors

Checks run in table order. Use `?` instead of `unwrap()` in application code.
`Error::InvalidInput { name, reason }` identifies an argument to correct.
`Error::NoValue { reason }` reports overflow or a nonfinite result near the pole `m^2 + 2 = 0`.
Keep a fallback arm for the non-exhaustive enum. Accepted inputs do not prove the approximation applies.

## Accuracy

The [validation report](../validation-report.json) records worst errors in `eps * scale`:

| Function | f64 | f32 |
|---|---|---|
| `rayleigh_q_sca` | 0.2283 | 0.2058 |
| `rayleigh_q_abs` | 0.2380 | 0.1362 |
| `rayleigh_q_ext` | 0.2806 | 0.1773 |

`eps` is machine epsilon; `scale` includes sensitivity and intermediate sizes ([PLAN C10](../../PLAN.md)).
These measure evaluation of the dipole formulas, not their difference from the full Mie solution.
They give no universal relative-error guarantee or cutoff for the approximation.

## Pitfalls

With `K = (m^2 - 1)/(m^2 + 2)`, scattering is `(8/3) x^4 |K|^2` and absorption is `4 x Im(K)`.
Extinction is their sum. Positive `m.im` means absorption with time factor `exp(-i omega t)`.
Large positive `x` is accepted but can invalidate the dipole approximation.
Below the Mie series lower limit `2^-20`, these functions still accept positive finite `x`.
Use the full Mie series when the dipole assumptions fail and the series input range permits it.

## Related

[Full Mie efficiencies](mie-scattering-efficiencies.md), [physical inputs and cross sections](size-parameter-relative-index-and-cross-section.md),
[guide index](index.md), and [Rayleigh spec](../../spec/rayleigh.yaml).
