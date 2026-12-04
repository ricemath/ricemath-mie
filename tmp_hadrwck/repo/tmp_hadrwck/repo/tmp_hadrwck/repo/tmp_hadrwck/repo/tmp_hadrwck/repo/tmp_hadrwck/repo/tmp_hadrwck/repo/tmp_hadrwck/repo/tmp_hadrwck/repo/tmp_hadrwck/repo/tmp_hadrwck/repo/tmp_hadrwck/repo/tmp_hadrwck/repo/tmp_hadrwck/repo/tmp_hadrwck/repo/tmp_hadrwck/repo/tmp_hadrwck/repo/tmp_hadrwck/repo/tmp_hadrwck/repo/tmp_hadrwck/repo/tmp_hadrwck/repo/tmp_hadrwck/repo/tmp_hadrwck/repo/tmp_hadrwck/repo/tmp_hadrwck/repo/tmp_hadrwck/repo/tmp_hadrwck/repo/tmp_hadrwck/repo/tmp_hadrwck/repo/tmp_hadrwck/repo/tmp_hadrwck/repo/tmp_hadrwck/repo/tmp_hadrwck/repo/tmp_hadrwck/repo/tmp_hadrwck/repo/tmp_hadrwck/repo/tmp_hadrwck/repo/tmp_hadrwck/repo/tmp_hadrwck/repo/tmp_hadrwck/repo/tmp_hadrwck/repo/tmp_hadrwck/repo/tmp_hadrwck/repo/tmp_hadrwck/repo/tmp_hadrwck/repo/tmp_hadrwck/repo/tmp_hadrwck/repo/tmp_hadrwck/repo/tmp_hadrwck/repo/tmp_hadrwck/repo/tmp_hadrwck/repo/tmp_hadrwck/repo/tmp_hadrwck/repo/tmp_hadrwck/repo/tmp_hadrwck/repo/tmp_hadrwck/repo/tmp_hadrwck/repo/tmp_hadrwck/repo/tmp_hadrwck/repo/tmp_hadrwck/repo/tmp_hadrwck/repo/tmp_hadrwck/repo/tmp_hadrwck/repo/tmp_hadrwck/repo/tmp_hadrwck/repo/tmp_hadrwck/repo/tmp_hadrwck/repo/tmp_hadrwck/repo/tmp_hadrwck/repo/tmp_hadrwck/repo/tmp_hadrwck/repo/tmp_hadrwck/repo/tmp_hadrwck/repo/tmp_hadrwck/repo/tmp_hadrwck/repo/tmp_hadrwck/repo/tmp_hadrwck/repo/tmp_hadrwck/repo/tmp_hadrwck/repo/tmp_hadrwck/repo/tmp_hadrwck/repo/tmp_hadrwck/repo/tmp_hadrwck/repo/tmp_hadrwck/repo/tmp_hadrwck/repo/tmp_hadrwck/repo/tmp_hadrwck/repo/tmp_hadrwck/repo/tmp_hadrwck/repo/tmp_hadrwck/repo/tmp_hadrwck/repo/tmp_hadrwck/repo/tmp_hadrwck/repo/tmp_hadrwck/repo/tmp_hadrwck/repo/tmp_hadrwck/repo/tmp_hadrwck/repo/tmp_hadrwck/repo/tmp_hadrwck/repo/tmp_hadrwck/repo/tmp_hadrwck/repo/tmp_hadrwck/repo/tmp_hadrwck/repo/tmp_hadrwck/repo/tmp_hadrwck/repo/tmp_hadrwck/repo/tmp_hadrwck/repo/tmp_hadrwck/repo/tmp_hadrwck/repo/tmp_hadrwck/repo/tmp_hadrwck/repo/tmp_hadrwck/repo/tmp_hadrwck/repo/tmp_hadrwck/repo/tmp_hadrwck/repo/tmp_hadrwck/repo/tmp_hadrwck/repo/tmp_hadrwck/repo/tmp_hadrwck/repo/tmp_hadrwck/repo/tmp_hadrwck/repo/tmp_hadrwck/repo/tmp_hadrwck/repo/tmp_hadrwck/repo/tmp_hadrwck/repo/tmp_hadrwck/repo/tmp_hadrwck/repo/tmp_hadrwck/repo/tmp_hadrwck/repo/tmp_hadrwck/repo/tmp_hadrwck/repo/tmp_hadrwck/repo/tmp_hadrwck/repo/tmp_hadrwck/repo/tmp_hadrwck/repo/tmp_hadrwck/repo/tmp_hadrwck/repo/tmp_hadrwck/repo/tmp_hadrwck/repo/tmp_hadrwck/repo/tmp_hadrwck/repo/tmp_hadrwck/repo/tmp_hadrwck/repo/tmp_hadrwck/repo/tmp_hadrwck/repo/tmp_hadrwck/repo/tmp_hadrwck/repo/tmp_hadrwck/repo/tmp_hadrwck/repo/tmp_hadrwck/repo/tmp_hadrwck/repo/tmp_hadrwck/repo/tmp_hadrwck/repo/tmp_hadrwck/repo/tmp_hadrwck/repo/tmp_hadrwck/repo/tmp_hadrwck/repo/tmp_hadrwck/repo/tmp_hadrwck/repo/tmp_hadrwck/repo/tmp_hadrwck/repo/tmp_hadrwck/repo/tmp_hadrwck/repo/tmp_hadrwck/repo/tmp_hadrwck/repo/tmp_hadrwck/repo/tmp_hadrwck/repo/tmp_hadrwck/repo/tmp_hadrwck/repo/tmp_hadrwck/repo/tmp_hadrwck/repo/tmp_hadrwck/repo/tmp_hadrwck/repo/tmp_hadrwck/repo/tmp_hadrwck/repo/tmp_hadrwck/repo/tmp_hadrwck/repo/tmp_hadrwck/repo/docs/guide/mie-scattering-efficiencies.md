# Compute Mie scattering efficiencies

Compute dimensionless extinction, scattering, absorption, and backscattering efficiencies
for a homogeneous sphere with `q_ext`, `q_sca`, `q_abs`, and `q_back`.
The Mie series gives cross sections divided by the geometric area `pi r^2`.

## Compute the four efficiencies

```rust
use ricemath_mie::{Complex, q_abs, q_back, q_ext, q_sca, work_len};
let x = 1.0_f64; // dimensionless size parameter
let m = Complex::new(1.5, 0.01); // dimensionless relative refractive index
let mut work = vec![Complex::default(); work_len(x).unwrap()];
let extinction = q_ext(x, m, &mut work).unwrap();
let scattering = q_sca(x, m, &mut work).unwrap();
let absorption = q_abs(x, m, &mut work).unwrap();
let backscatter = q_back(x, m, &mut work).unwrap();
assert!(extinction.is_finite() && scattering.is_finite());
assert!(absorption.is_finite() && backscatter.is_finite());
println!("Q_ext={extinction}, Q_sca={scattering}, Q_abs={absorption}, Q_back={backscatter}");
```

## Inputs

| Name | Unit | Valid range | Outside range |
|---|---|---|---|
| `x` | dimensionless | finite, `[2^-20, 1e4]` | `InvalidInput`, name `x` |
| `m` | dimensionless | finite parts >= 0; `0 < abs(m) <= 1000` | `InvalidInput`, name `m` |
| `work` | complex elements | length >= `work_len(x)` | `InvalidInput`, name `work` |

`x = 2 pi r n_medium / wavelength`, with radius and vacuum wavelength in the same unit.
`m` is the particle refractive index divided by the real medium index.

## Handle errors

Checks run in table order. Replace example `unwrap()` calls with `?` to propagate errors.
Match `Error::InvalidInput { name, reason }` to correct an argument or resize the buffer.
`Error::NoValue { reason }` means a nonfinite intermediate or result; report it to the caller.
Include a fallback arm when matching the non-exhaustive `Error` enum.

## Accuracy

The [validation report](../validation-report.json) gives these worst errors in `eps * scale`:

| Function | f64 | f32 |
|---|---|---|
| `q_ext` | 2.549 | 3.597 |
| `q_sca` | 1.831 | 1.431 |
| `q_abs` | 1.464 | 1.144 |
| `q_back` | 0.7057 | 0.7653 |

These are measured fixture results, not universal relative-error bounds.
`eps` is machine epsilon; `scale` includes sensitivity and intermediate sizes
([PLAN C10](../../PLAN.md)). At `x = 1e4`, efficiency fixtures cover only `m = 1.33`.

## Pitfalls

Absorption uses positive `m.im` with time factor `exp(-i omega t)`.
Cancellation can make `q_abs` slightly negative for a real index; it is not clamped.
Use `f64` when small absorption matters; the report has fewer `q_abs` rows for `f32`.
`q_back` uses `4 pi` times the backward differential cross section, not a hemisphere integral.
Below `2^-20`, consider the Rayleigh functions only where the dipole approximation applies.

## Related

[Buffer sizing](mie-coefficients-and-work-slices.md), [radiation pressure](asymmetry-and-radiation-pressure.md),
[amplitudes](scattering-amplitudes.md), and [`cross_section`, Rayleigh functions](../../README.md#function-index).
Formulas and validation routes: [efficiencies](../../spec/efficiency.yaml), [backscatter](../../spec/backscatter.yaml).
