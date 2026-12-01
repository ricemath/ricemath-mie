# ricemath-mie

Mie scattering of light by a homogeneous sphere in Rust for `f32` and `f64`: the Mie coefficients `a_n` and
`b_n`, the extinction, scattering, absorption and backscattering efficiencies, the asymmetry parameter and
the radiation pressure efficiency, the amplitude functions `S1` and `S2`, the elements of the Mueller
matrix, the phase function and the degree of linear polarization, the small-sphere (Rayleigh) limit, and
helpers from physical units. `no_std`, no allocation (the caller gives a work slice), no unsafe code,
results bit-identical on every platform (all transcendental math through `libm`).

## Status: release 0.1 ready for the owner

Release 0.1 is ready for the owner. Nothing is on crates.io yet. The crate keeps `publish = false`; the
owner does the first publish (`docs/release-checklist-0.1.md`).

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

One row for each public function. "What it gives" is taken from the spec field `summary`. "Stated range"
is the short form of the spec field `range_note`. The last two columns are the largest route O error of
`f64` and `f32` (`worst` in `docs/validation-report.json`), in units of `eps * scale`.

| Function | What it gives | Stated range | Route O f64 | Route O f32 |
|---|---|---|---|---|
| `terms` | the number of terms `n_max` of the Mie series | `x` finite in `[2^-20, 1e4]` | `0.000e0` | `0.000e0` |
| `work_len` | the length `2 n_max` of the work slice | `x` finite in `[2^-20, 1e4]` | `0.000e0` | `0.000e0` |
| `coefficients` | the Mie coefficients `a_n` and `b_n` of a homogeneous sphere, `n = 1..n_max`, written to the caller's slices | `x` finite in `[2^-20, 1e4]`; `m` both parts finite and at least 0, modulus in `(0, 1000]`; `a` and `b` at least `terms(x)` | `2.590e0` | `1.967e0` |
| `q_ext` | the extinction efficiency `Q_ext` (cross section over `pi r^2`) | `x` finite in `[2^-20, 1e4]`; `m` both parts finite and at least 0, modulus in `(0, 1000]`; `work` at least `work_len(x)` | `2.549e0` | `3.597e0` |
| `q_sca` | the scattering efficiency `Q_sca` (cross section over `pi r^2`) | `x` finite in `[2^-20, 1e4]`; `m` both parts finite and at least 0, modulus in `(0, 1000]`; `work` at least `work_len(x)` | `1.831e0` | `1.431e0` |
| `q_abs` | the absorption efficiency `Q_abs` (cross section over `pi r^2`) | `x` finite in `[2^-20, 1e4]`; `m` both parts finite and at least 0, modulus in `(0, 1000]`; `work` at least `work_len(x)` | `1.464e0` | `1.144e0` |
| `asymmetry` | the asymmetry parameter g = &lt;cos theta&gt; | `x` finite in `[2^-20, 1e4]`; `m` both parts finite and at least 0, modulus in `(0, 1000]`; `work` at least `work_len(x)` | `1.574e0` | `1.166e0` |
| `q_pr` | the radiation pressure efficiency `Q_pr = Q_ext - g Q_sca` | `x` finite in `[2^-20, 1e4]`; `m` both parts finite and at least 0, modulus in `(0, 1000]`; `work` at least `work_len(x)` | `1.208e0` | `1.368e0` |
| `q_back` | the backscattering efficiency `Q_back` (`4 pi` times the differential cross section at 180 degrees, over `pi r^2`) | `x` finite in `[2^-20, 1e4]`; `m` both parts finite and at least 0, modulus in `(0, 1000]`; `work` at least `work_len(x)` | `7.057e-1` | `7.653e-1` |
| `amplitude_s1` | the complex amplitude function `S1` (perpendicular) at `mu = cos(theta)` | `x` finite in `[2^-20, 1e4]`; `m` both parts finite and at least 0, modulus in `(0, 1000]`; `mu` finite in `[-1, 1]`; `work` at least `work_len(x)` | `1.100e0` | `1.334e0` |
| `amplitude_s2` | the complex amplitude function `S2` (parallel) at `mu = cos(theta)` | `x` finite in `[2^-20, 1e4]`; `m` both parts finite and at least 0, modulus in `(0, 1000]`; `mu` finite in `[-1, 1]`; `work` at least `work_len(x)` | `1.574e0` | `1.655e0` |
| `mueller_s11` | the element `S11` of the Mueller matrix of a sphere at `mu = cos(theta)` | `x` finite in `[2^-20, 1e4]`; `m` both parts finite and at least 0, modulus in `(0, 1000]`; `mu` finite in `[-1, 1]`; `work` at least `work_len(x)` | `1.101e0` | `1.331e0` |
| `mueller_s12` | the element `S12` of the Mueller matrix of a sphere at `mu = cos(theta)` | `x` finite in `[2^-20, 1e4]`; `m` both parts finite and at least 0, modulus in `(0, 1000]`; `mu` finite in `[-1, 1]`; `work` at least `work_len(x)` | `1.043e0` | `1.019e0` |
| `mueller_s33` | the element `S33` of the Mueller matrix of a sphere at `mu = cos(theta)` | `x` finite in `[2^-20, 1e4]`; `m` both parts finite and at least 0, modulus in `(0, 1000]`; `mu` finite in `[-1, 1]`; `work` at least `work_len(x)` | `1.574e0` | `1.331e0` |
| `mueller_s34` | the element `S34` of the Mueller matrix of a sphere at `mu = cos(theta)` | `x` finite in `[2^-20, 1e4]`; `m` both parts finite and at least 0, modulus in `(0, 1000]`; `mu` finite in `[-1, 1]`; `work` at least `work_len(x)` | `4.557e-1` | `9.358e-1` |
| `phase_function` | the phase function (its integral over `4 pi` steradians is 1) | `x` finite in `[2^-20, 1e4]`; `m` both parts finite and at least 0, modulus in `(0, 1000]`; `mu` finite in `[-1, 1]`; `work` at least `work_len(x)` | `6.506e-1` | `1.330e0` |
| `linear_polarization` | the degree of linear polarization `-S12/S11` at `mu = cos(theta)` | `x` finite in `[2^-20, 1e4]`; `m` both parts finite and at least 0, modulus in `(0, 1000]`; `mu` finite in `[-1, 1]`; `work` at least `work_len(x)` | `1.046e0` | `1.018e0` |
| `rayleigh_q_sca` | the scattering efficiency of a small sphere in the Rayleigh (dipole) limit | `x` finite and `> 0`; `m` as for the Mie functions | `2.283e-1` | `2.058e-1` |
| `rayleigh_q_abs` | the absorption efficiency of a small sphere in the Rayleigh (dipole) limit | `x` finite and `> 0`; `m` as for the Mie functions | `2.380e-1` | `1.362e-1` |
| `rayleigh_q_ext` | the extinction efficiency of a small sphere in the Rayleigh (dipole) limit | `x` finite and `> 0`; `m` as for the Mie functions | `2.806e-1` | `1.773e-1` |
| `size_parameter` | the size parameter `2 pi r n_medium / wavelength` | `radius`, `wavelength` and `n_medium` finite and `> 0` | `2.208e-1` | `2.419e-1` |
| `relative_index` | the relative index `m / n_medium` | `m` as for the Mie functions; `n_medium` finite and `> 0` | `0.000e0` | `6.356e-2` |
| `cross_section` | a cross section `Q pi r^2` | `q` finite and `>= 0`; `radius` finite and `> 0` | `2.089e-1` | `1.542e-1` |

```rust
use ricemath_mie::{Complex, q_ext, work_len};

let (x, m) = (1.0_f64, Complex::new(1.5, 0.0));
let mut work = vec![Complex::default(); work_len(x).unwrap()];
let extinction = q_ext(x, m, &mut work).unwrap();
assert!(extinction.is_finite());
```

## Licence

MIT OR Apache-2.0. See `NOTICE` for the third-party material used to design and check it.
