# Compute scattering amplitudes S1 and S2

Compute dimensionless complex Mie amplitude functions `S1` (perpendicular) and `S2`
(parallel) at a scattering angle for a homogeneous sphere.
Pass the angle cosine `mu = cos(theta)` to `amplitude_s1` and `amplitude_s2`.

## Compute both amplitudes at a right angle

```rust
use ricemath_mie::{Complex, amplitude_s1, amplitude_s2, work_len};
let x = 1.0_f64; // dimensionless size parameter
let m = Complex::new(1.5, 0.01); // dimensionless relative refractive index
let mu = 0.0; // cos(theta), dimensionless; theta = pi/2 radians
let mut work = vec![Complex::default(); work_len(x).unwrap()];
let s1 = amplitude_s1(x, m, mu, &mut work).unwrap();
let s2 = amplitude_s2(x, m, mu, &mut work).unwrap();
assert!(s1.is_finite() && s2.is_finite());
println!("S1={s1:?}, S2={s2:?} (dimensionless complex amplitudes)");
```

## Inputs

| Name | Unit | Valid range | Outside range |
|---|---|---|---|
| `x` | dimensionless | finite, `[2^-20, 1e4]` | `InvalidInput`, name `x` |
| `m` | dimensionless | finite parts >= 0; `0 < abs(m) <= 1000` | `InvalidInput`, name `m` |
| `mu` | dimensionless | finite, `[-1, 1]` | `InvalidInput`, name `mu` |
| `work` | complex elements | length >= `work_len(x)` | `InvalidInput`, name `work` |

`x = 2 pi r n_medium / wavelength`; radius and vacuum wavelength use the same length unit.
`m` is the particle index divided by the real medium index.

## Handle errors

Checks run in table order. Use `?` instead of `unwrap()` in application code.
`Error::InvalidInput { name, reason }` identifies an input to correct or a buffer to resize.
`Error::NoValue { reason }` means a computed amplitude is nonfinite; report the failure.
Include a fallback arm when matching the non-exhaustive `Error` enum.

## Accuracy

The [validation report](../validation-report.json) records worst errors in `eps * scale`:

| Function | f64 | f32 |
|---|---|---|
| `amplitude_s1` | 1.100 | 1.334 |
| `amplitude_s2` | 1.574 | 1.655 |

These are measured complex-error moduli, not universal relative-error bounds.
`eps` is machine epsilon; `scale` includes sensitivity and intermediate sizes
([PLAN C10](../../PLAN.md)). The [amplitude spec](../../spec/amplitude.yaml) names the recurrences and validation routes.

## Pitfalls

Pass a cosine, not radians or degrees: `mu = 1` is forward, `mu = -1` is backward.
Complex amplitudes are not intensities; use Mueller elements for intensity combinations.
The phase convention is `exp(-i omega t)` and positive `m.im` means absorption.
`f32` has fewer amplitude replay rows; small results need care with underflow and cancellation.
The endpoint directions are valid inputs. Each call overwrites and reuses the work slice.

## Related

[Efficiencies and backscatter](mie-scattering-efficiencies.md), [buffer sizing](mie-coefficients-and-work-slices.md),
[asymmetry](asymmetry-and-radiation-pressure.md), and [Mueller elements, phase, polarization](../../README.md#function-index).
