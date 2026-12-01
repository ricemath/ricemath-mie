# Compute Mueller matrix elements

Compute dimensionless Mueller scattering matrix elements `S11`, `S12`, `S33`, and `S34`
from the Mie amplitudes of a homogeneous sphere at `mu = cos(theta)`.

## Compute intensity and polarization matrix elements

```rust
use ricemath_mie::{Complex, mueller_s11, mueller_s12, mueller_s33, mueller_s34, work_len};
let x = 1.0_f64; // dimensionless size parameter
let m = Complex::new(1.5, 0.01); // dimensionless relative refractive index
let mu = 0.0; // right-angle scattering
let mut work = vec![Complex::default(); work_len(x).unwrap()];
let s11 = mueller_s11(x, m, mu, &mut work).unwrap();
let s12 = mueller_s12(x, m, mu, &mut work).unwrap();
let s33 = mueller_s33(x, m, mu, &mut work).unwrap();
let s34 = mueller_s34(x, m, mu, &mut work).unwrap();
assert!(s11 > 0.0 && s12.is_finite() && s33.is_finite() && s34.is_finite());
println!("S11={s11}, S12={s12}, S33={s33}, S34={s34}");
```

## Inputs

| Name | Unit | Valid range | Outside range |
|---|---|---|---|
| `x` | dimensionless | finite, `[2^-20, 1e4]` | `InvalidInput`, name `x` |
| `m` | dimensionless | finite parts >= 0; `0 < abs(m) <= 1000` | `InvalidInput`, name `m` |
| `mu` | dimensionless | finite, `[-1, 1]` | `InvalidInput`, name `mu` |
| `work` | complex elements | length >= `work_len(x)` | `InvalidInput`, name `work` |

`m` is relative to the real medium index; `x = 2 pi r n_medium / wavelength` uses vacuum wavelength.

## Handle errors

Checks run in table order. Replace `unwrap()` with `?` in application code.
`Error::InvalidInput { name, reason }` identifies an input to correct or a buffer to resize.
`Error::NoValue { reason }` reports a nonfinite computed value.
Keep a fallback arm when matching the non-exhaustive enum.

## Accuracy

The [validation report](../validation-report.json) records worst errors in `eps * scale`:

| Function | f64 | f32 |
|---|---|---|
| `mueller_s11` | 1.101 | 1.331 |
| `mueller_s12` | 1.043 | 1.019 |
| `mueller_s33` | 1.574 | 1.331 |
| `mueller_s34` | 0.4557 | 0.9358 |

`eps` is machine epsilon; `scale` includes sensitivity and intermediate sizes ([PLAN C10](../../PLAN.md)).
These fixture measurements give no universal relative-error guarantee; `f32` has fewer replay rows.

## Pitfalls

`S11 = (|S2|^2 + |S1|^2)/2` is unnormalized intensity; `S12` uses S2 minus S1.
`S33 = Re(S2 conj(S1))` and `S34 = Im(S2 conj(S1))` follow time factor `exp(-i omega t)`.
Positive `m.im` means absorption. Pass an angle cosine, not degrees or radians.
Each call overwrites the work slice. These elements are not cross sections or a normalized phase function.

## Related

[Amplitudes](scattering-amplitudes.md), [phase and polarization](phase-function-and-polarization.md),
[buffer sizing](mie-coefficients-and-work-slices.md), [guide index](index.md), and [Mueller spec](../../spec/mueller.yaml).
