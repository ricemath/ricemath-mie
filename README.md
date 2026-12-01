# ricemath-mie

Mie scattering of light by a homogeneous sphere in Rust for `f32` and `f64`: the Mie coefficients `a_n` and
`b_n`, the extinction, scattering, absorption and backscattering efficiencies, the asymmetry parameter and
the radiation pressure efficiency, the amplitude functions `S1` and `S2`, the elements of the Mueller
matrix, the phase function and the degree of linear polarization, the small-sphere (Rayleigh) limit, and
helpers from physical units. `no_std`, no allocation (the caller gives a work slice), no unsafe code,
results bit-identical on every platform (all transcendental math through `libm`).

## Status: started, nothing published

The repository is seeded: the shared API, the stable recurrences, the Mie coefficients, the oracle fixtures
of every planned function and the gate. The SkyBuild factory writes the other functions row by row
(`PLAN.md`). Nothing is on crates.io; the crate has `publish = false`.

Every function is checked against an mpmath oracle at 50 digits (two independent calculations that must
agree), against scipy and numpy in float64, and by properties (the energy identity of the coefficients for
a sphere that does not absorb, the small-sphere limit, the optical theorem). Each tolerance is measured for
the stated method and is tight enough that the textbook upward recurrence fails for a small sphere. There
is no comparison with another Mie package yet.

```rust
use ricemath_mie::{Complex, coefficients, terms};

let (x, m) = (1.0_f64, Complex::new(1.5, 0.0)); // size parameter, relative refractive index
let n = terms(x).unwrap(); // 12
let (mut a, mut b) = (vec![Complex::default(); n], vec![Complex::default(); n]);
coefficients(x, m, &mut a, &mut b).unwrap();
```

The size parameter is `x = 2 pi r n_medium / wavelength` in `[2^-20, 1e4]`; the index `m` of the sphere
relative to the medium has `m.im >= 0` for an absorbing sphere (time factor `exp(-i omega t)`) and a
modulus of at most 1000. Angles are given as `mu = cos(theta)`.

## Functions

The release row fills this table (function, what it gives, stated range, measured agreement).

## Licence

MIT OR Apache-2.0. See `NOTICE` for the third-party material used to design and check it.
