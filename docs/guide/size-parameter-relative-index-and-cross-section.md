# Convert physical quantities to Mie inputs and cross sections

Convert sphere radius, vacuum wavelength, and refractive index to dimensionless Mie size parameter and relative index, and convert an efficiency to a cross section in length units squared.

## Compute extinction cross section from radius and wavelength

```rust
use ricemath_mie::{Complex, cross_section, q_ext, relative_index, size_parameter, work_len};
let radius = 100e-9_f64; // metres
let wavelength = 550e-9; // vacuum wavelength, metres
let n_medium = 1.33; // dimensionless real medium index
let x = size_parameter(radius, wavelength, n_medium).unwrap();
let m = relative_index(Complex::new(1.5, 0.01), n_medium).unwrap();
let mut work = vec![Complex::default(); work_len(x).unwrap()];
let efficiency = q_ext(x, m, &mut work).unwrap();
let area = cross_section(efficiency, radius).unwrap();
assert!(area > 0.0 && area.is_finite());
println!("x={x}, m={m:?}, extinction cross section={area} m^2");
```

## Inputs

| Name | Unit | Valid range | Outside range |
|---|---|---|---|
| `radius`, `wavelength` | same length unit | finite, `> 0` | `InvalidInput`, argument name |
| `n_medium` | dimensionless | finite, `> 0` | `InvalidInput`, name `n_medium` |
| `m_particle` | dimensionless | finite parts >= 0; `0 < abs(m_particle) <= 1000` | `InvalidInput`, name `m` |
| `q` | dimensionless | finite, `>= 0` | `InvalidInput`, name `q` |

`size_parameter` takes radius, wavelength, and medium index; `relative_index` takes particle and medium indices.
`cross_section` takes efficiency and radius. All support `f32` and `f64`.

## Handle errors

`size_parameter` checks radius, wavelength, then medium index; `relative_index` checks particle then medium index.
`cross_section` checks efficiency then radius. `Error::InvalidInput { name, reason }` names the first failure.
`Error::NoValue { reason }` reports a nonfinite result. Use `?` instead of `unwrap()` in application code
and preserve a fallback arm for the non-exhaustive enum.

## Accuracy

The [validation report](../validation-report.json) records worst errors in `eps * scale`:

| Function | f64 | f32 |
|---|---|---|
| `size_parameter` | 0.2208 | 0.2419 |
| `relative_index` | 0 | 0.06356 |
| `cross_section` | 0.2089 | 0.1542 |

`eps` is machine epsilon; `scale` includes sensitivity and intermediate sizes ([PLAN C10](../../PLAN.md)).
These fixture measurements give no universal relative-error guarantee; zero measured error is not exactness for all inputs.

## Pitfalls

Use radius, not diameter, and vacuum wavelength, not wavelength in the medium.
`x = 2 pi r n_medium / wavelength`; `m = m_particle / n_medium`. Do not divide the index twice.
These helpers do not enforce the Mie range on their outputs: series calls require `x` in `[2^-20, 1e4]`
and `0 < abs(m) <= 1000`. Positive imaginary index means absorption with `exp(-i omega t)`.
`cross_section = q pi r^2`: metres give square metres; nanometres give square nanometres.
A slightly negative computed absorption efficiency is rejected by `cross_section`.

## Related

[Mie efficiencies](mie-scattering-efficiencies.md), [Rayleigh efficiencies](rayleigh-small-sphere-efficiencies.md), [buffer sizing](mie-coefficients-and-work-slices.md), [guide index](index.md), and [physical spec](../../spec/physical.yaml).
