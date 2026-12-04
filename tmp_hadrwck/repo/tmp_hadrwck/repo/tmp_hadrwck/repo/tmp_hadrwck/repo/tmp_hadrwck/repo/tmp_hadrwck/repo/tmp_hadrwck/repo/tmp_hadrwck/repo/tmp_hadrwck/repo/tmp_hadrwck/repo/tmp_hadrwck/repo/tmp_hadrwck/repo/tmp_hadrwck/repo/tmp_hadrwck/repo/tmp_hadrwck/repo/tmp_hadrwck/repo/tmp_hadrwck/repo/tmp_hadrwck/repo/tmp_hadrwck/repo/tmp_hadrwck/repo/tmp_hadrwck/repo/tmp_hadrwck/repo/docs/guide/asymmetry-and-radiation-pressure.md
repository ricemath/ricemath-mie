# Compute asymmetry and radiation pressure efficiency

Compute the dimensionless Mie asymmetry parameter `g = <cos(theta)>` and radiation
pressure efficiency `Q_pr = Q_ext - g Q_sca` for a homogeneous sphere.
Use `asymmetry` for the mean scattering-angle cosine and `q_pr` for radiation pressure efficiency.

## Compute g and Q_pr

```rust
use ricemath_mie::{Complex, asymmetry, q_pr, work_len};
let x = 1.0_f64; // dimensionless size parameter
let m = Complex::new(1.5, 0.01); // dimensionless relative refractive index
let mut work = vec![Complex::default(); work_len(x).unwrap()];
let g = asymmetry(x, m, &mut work).unwrap();
let pressure = q_pr(x, m, &mut work).unwrap();
assert!((-1.0..=1.0).contains(&g) && pressure.is_finite());
println!("g={g}, Q_pr={pressure} (both dimensionless)");
```

## Inputs

| Name | Unit | Valid range | Outside range |
|---|---|---|---|
| `x` | dimensionless | finite, `[2^-20, 1e4]` | `InvalidInput`, name `x` |
| `m` | dimensionless | finite parts >= 0; `0 < abs(m) <= 1000` | `InvalidInput`, name `m` |
| `work` | complex elements | length >= `work_len(x)` | `InvalidInput`, name `work` |

`x = 2 pi r n_medium / wavelength`; use the same length unit for radius and vacuum wavelength.
Divide the particle index by the real medium index to obtain `m`.

## Handle errors

Checks run in table order. Use `?` instead of `unwrap()` in fallible application code.
`Error::InvalidInput { name, reason }` identifies the argument to correct.
`Error::NoValue { reason }` reports a nonfinite result, including undefined `g` at zero scattering.
Do not replace undefined `g` with a measured value. `q_pr` computes its own sums without dividing by scattering.
Include a fallback arm when matching the non-exhaustive `Error` enum.

## Accuracy

The [validation report](../validation-report.json) records worst errors in `eps * scale`:

| Function | f64 | f32 |
|---|---|---|
| `asymmetry` | 1.574 | 1.166 |
| `q_pr` | 1.208 | 1.368 |

These are fixture measurements, not universal relative-error bounds.
`eps` is machine epsilon; `scale` includes sensitivity and intermediate sizes
([PLAN C10](../../PLAN.md)). Both types have 126 replay rows per function, including 12 error rows.

## Pitfalls

`g` is a mean cosine, not an angle in radians or degrees; its physical range is `[-1, 1]`.
Positive `m.im` means absorption with time factor `exp(-i omega t)`.
The zero-scattering case makes `g` undefined. Small spheres tend toward `g = 0`.
`f32` has its own fixture results; do not assume `f64` precision after changing the input suffix.
Below `2^-20`, the series functions reject `x` even if a dipole approximation would be useful.

## Related

[Efficiencies](mie-scattering-efficiencies.md), [buffer sizing](mie-coefficients-and-work-slices.md),
[amplitudes](scattering-amplitudes.md), and [`phase_function`](../../README.md#function-index).
See the [asymmetry spec](../../spec/asymmetry.yaml) for the coefficient sums and validation routes.
