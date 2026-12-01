# Compute the phase function and linear polarization

Compute the Mie scattering phase function in `sr^-1` and dimensionless degree of linear
polarization for unpolarized incident light on a homogeneous sphere.

## Compute angular intensity and degree of linear polarization

```rust
use ricemath_mie::{Complex, linear_polarization, phase_function, work_len};
let x = 1.0_f64; // dimensionless size parameter
let m = Complex::new(1.5, 0.01); // dimensionless relative refractive index
let mu = 0.0; // right-angle scattering
let mut work = vec![Complex::default(); work_len(x).unwrap()];
let phase = phase_function(x, m, mu, &mut work).unwrap();
let polarization = linear_polarization(x, m, mu, &mut work).unwrap();
assert!(phase > 0.0 && (-1.0..=1.0).contains(&polarization));
println!("phase={phase} sr^-1, linear polarization={polarization}");
```

## Inputs

| Name | Unit | Valid range | Outside range |
|---|---|---|---|
| `x` | dimensionless | finite, `[2^-20, 1e4]` | `InvalidInput`, name `x` |
| `m` | dimensionless | finite parts >= 0; `0 < abs(m) <= 1000` | `InvalidInput`, name `m` |
| `mu` | dimensionless | finite, `[-1, 1]` | `InvalidInput`, name `mu` |
| `work` | complex elements | length >= `work_len(x)` | `InvalidInput`, name `work` |

`x = 2 pi r n_medium / wavelength` uses vacuum wavelength; `m` is relative to the real medium index.

## Handle errors

Checks run in table order. Use `?` instead of `unwrap()` in application code.
`Error::InvalidInput { name, reason }` identifies an input to correct or a slice to resize.
`Error::NoValue { reason }` reports a nonfinite result, including undefined phase at zero scattering
or undefined polarization at zero intensity. Preserve a fallback arm for the non-exhaustive enum.

## Accuracy

The [validation report](../validation-report.json) records worst errors in `eps * scale`:

| Function | f64 | f32 |
|---|---|---|
| `phase_function` | 0.6506 | 1.330 |
| `linear_polarization` | 1.046 | 1.018 |

`eps` is machine epsilon; `scale` includes sensitivity and intermediate sizes ([PLAN C10](../../PLAN.md)).
These fixture measurements give no universal relative-error guarantee.

## Pitfalls

The phase function integrates to 1 over the sphere (4 pi steradians), not over `mu` alone.
For azimuthal symmetry, the solid-angle integral is `2 pi` times the integral over `mu`.
Linear polarization is `-S12/S11`; positive values mean perpendicular to the scattering plane.
Pass `mu = cos(theta)`, not degrees or radians; forward and backward are `1` and `-1`.
Positive `m.im` means absorption with `exp(-i omega t)`. Each call overwrites its work buffer.

## Related

[Mueller elements](mueller-matrix-elements.md), [asymmetry](asymmetry-and-radiation-pressure.md),
[buffer sizing](mie-coefficients-and-work-slices.md), [guide index](index.md), and [phase spec](../../spec/phase.yaml).
