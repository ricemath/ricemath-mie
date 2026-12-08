# ricemath-mie

Compute Mie scattering by a homogeneous sphere in Rust: dimensionless efficiencies, scattering amplitudes, and Rayleigh limits for engineers and scientists.

## What you can compute

- [Compute extinction, scattering, absorption, and backscattering efficiencies](docs/guide/mie-scattering-efficiencies.md).
- [Compute asymmetry and radiation pressure efficiency](docs/guide/asymmetry-and-radiation-pressure.md).
- [Compute Mie coefficients and size work slices](docs/guide/mie-coefficients-and-work-slices.md).
- [Compute amplitude functions S1 and S2 at a scattering angle](docs/guide/scattering-amplitudes.md).
- [Compute Mueller matrix elements](docs/guide/mueller-matrix-elements.md).
- [Compute the phase function and linear polarization](docs/guide/phase-function-and-polarization.md).
- [Compute small-sphere efficiencies in the Rayleigh dipole limit](docs/guide/rayleigh-small-sphere-efficiencies.md).
- [Convert radius, wavelength, and refractive index to Mie inputs and cross sections](docs/guide/size-parameter-relative-index-and-cross-section.md).

Use the [guide index and “Which function do I need?” map](docs/guide/index.md) to choose a function.

## Install and compute extinction

The package name is `ricemath-mie`; the Rust crate name is `ricemath_mie`.
Release 0.1.0 is not published on crates.io yet. For a local checkout, add this dependency
and replace the path with the checkout location:

```toml
[dependencies]
ricemath-mie = { path = "../ricemath-mie" }
```

Compute extinction efficiency and convert it to a cross section. Both lengths use metres,
so the cross section is in square metres. The application supplies the work buffer.

```rust
use ricemath_mie::{Complex, cross_section, q_ext, size_parameter, work_len};
let radius = 100e-9_f64; // metres
let wavelength = 550e-9; // vacuum wavelength, metres
let x = size_parameter(radius, wavelength, 1.0).unwrap();
let m = Complex::new(1.5, 0.0); // sphere index relative to the medium
let mut work = vec![Complex::default(); work_len(x).unwrap()];
let extinction = q_ext(x, m, &mut work).unwrap();
let area = cross_section(extinction, radius).unwrap();
assert!(extinction.is_finite() && area > 0.0);
println!("Q_ext = {extinction}, extinction cross section = {area} m^2");
```

## Function index

Every free function re-exported by [the crate root](src/lib.rs) is listed below.
All functions return `Result<_, Error>`. Except for counts and the stated physical units,
inputs and outputs are dimensionless. `x` is the size parameter, `m` is the complex relative
refractive index, and `mu = cos(theta)` is the scattering-angle cosine.
`work` is a mutable slice of at least `work_len(x)` complex elements.
The supporting root types are `Complex<T>`, `Float`, and `Error`.

| Function | Returns (units) | Main inputs (units) | Note |
|---|---|---|---|
| `terms` | Series term count (`usize`) | `x` (dimensionless) | `floor(x + 8 x^(1/3) + 3)`; modified Wiscombe-form rule. |
| `work_len` | Work element count (`usize`) | `x` (dimensionless) | Twice `terms(x)`. |
| `coefficients` | Term count; writes complex `a_n`, `b_n` (dimensionless) | `x`, `m` (dimensionless); output slices `a`, `b` | Each output slice needs `terms(x)` elements; Riccati–Bessel recurrences. |
| `q_ext` | Extinction efficiency (dimensionless) | `x`, `m` (dimensionless), `work` | Extinction cross section divided by `pi r^2`. |
| `q_sca` | Scattering efficiency (dimensionless) | `x`, `m` (dimensionless), `work` | Scattering cross section divided by `pi r^2`. |
| `q_abs` | Absorption efficiency (dimensionless) | `x`, `m` (dimensionless), `work` | Difference of extinction and scattering sums. |
| `asymmetry` | `g = <cos(theta)>` (dimensionless) | `x`, `m` (dimensionless), `work` | Mean cosine of the scattering angle. |
| `q_pr` | Radiation pressure efficiency (dimensionless) | `x`, `m` (dimensionless), `work` | `Q_ext - g Q_sca`. |
| `q_back` | Backscattering efficiency (dimensionless) | `x`, `m` (dimensionless), `work` | `4 pi` times the backward differential cross section, divided by `pi r^2`. |
| `amplitude_s1` | Complex `S1` (dimensionless) | `x`, `m`, `mu` (dimensionless), `work` | Perpendicular scattering amplitude. |
| `amplitude_s2` | Complex `S2` (dimensionless) | `x`, `m`, `mu` (dimensionless), `work` | Parallel scattering amplitude. |
| `mueller_s11` | Mueller element `S11` (dimensionless) | `x`, `m`, `mu` (dimensionless), `work` | Half the sum of squared amplitude moduli. |
| `mueller_s12` | Mueller element `S12` (dimensionless) | `x`, `m`, `mu` (dimensionless), `work` | Half the difference of squared amplitude moduli, S2 minus S1. |
| `mueller_s33` | Mueller element `S33` (dimensionless) | `x`, `m`, `mu` (dimensionless), `work` | `Re(S2 conj(S1))`. |
| `mueller_s34` | Mueller element `S34` (dimensionless) | `x`, `m`, `mu` (dimensionless), `work` | `Im(S2 conj(S1))`; sign follows the time convention below. |
| `phase_function` | Normalized phase function (`sr^-1`) | `x`, `m`, `mu` (dimensionless), `work` | Integral over the sphere is 1 for unpolarized incident light. |
| `linear_polarization` | Degree of linear polarization (dimensionless) | `x`, `m`, `mu` (dimensionless), `work` | `-S12/S11`; positive means perpendicular polarization. |
| `rayleigh_q_sca` | Rayleigh scattering efficiency (dimensionless) | `x`, `m` (dimensionless) | Small-sphere dipole approximation; no work slice. |
| `rayleigh_q_abs` | Rayleigh absorption efficiency (dimensionless) | `x`, `m` (dimensionless) | Small-sphere dipole approximation; no work slice. |
| `rayleigh_q_ext` | Rayleigh extinction efficiency (dimensionless) | `x`, `m` (dimensionless) | Sum of Rayleigh scattering and absorption. |
| `size_parameter` | `x = 2 pi r n_medium / wavelength` (dimensionless) | `radius`, vacuum `wavelength` (same length unit); `n_medium` (dimensionless) | Does not enforce the Mie range on its result. |
| `relative_index` | Complex relative refractive index (dimensionless) | `m_particle`, `n_medium` (dimensionless) | Divides the particle index by the real medium index. |
| `cross_section` | Cross section (input length unit squared) | `q` (dimensionless), `radius` (length) | `q pi radius^2`; radius in metres gives square metres. |

## Errors and input rules

`Error` is a non-exhaustive enum implementing `Display` and `core::error::Error`.
`Error::InvalidInput { name, reason }` names the first invalid argument.
`Error::NoValue { reason }` means valid inputs produced a nonfinite intermediate or result.

- Mie series functions, `terms`, and `work_len` require finite `x` in `[2^-20, 1e4]`.
  Rayleigh functions instead require finite `x > 0`; use them only where the dipole approximation applies.
- Refractive indices have finite, nonnegative real and imaginary parts and `0 < |m| <= 1000`.
  The time convention is `exp(-i omega t)`; absorption has a positive imaginary index.
  `relative_index` checks this rule on `m_particle`; its output must still satisfy the rule
  when passed to a Mie function.
- Angular functions require finite `mu` in `[-1, 1]`. Slice errors name `work`, `a`, or `b`.
  Checks run in argument order: `x`, `m`, `mu` when present, then slices.
- `size_parameter` requires finite, positive `radius`, `wavelength`, and `n_medium`.
  `relative_index` checks the particle index (`name: "m"`), then finite, positive `n_medium`.
  `cross_section` checks finite `q >= 0`, then finite, positive `radius`.
- Overflow can return `NoValue`. Undefined phase or polarization at zero scattering or intensity
  also returns `NoValue`; a Rayleigh pole can do the same.

All numerical functions support `f32` and `f64` through the sealed `Float` trait.
Use an input suffix such as `1.0_f32` to select single precision.
For `no_std`, add `default-features = false` to the dependency entry.
The crate allocates nothing; callers can supply fixed arrays instead of the example buffer.
Transcendental operations use `libm` in both modes.
Precision rule: for `f32` every operation runs in `f32` (constants rounded once, ascending sums, `f32` `libm` calls); only the term count `terms(x)` is computed in `f64`. Each function states this in its `# Precision` rustdoc section and has a runnable example.
Implemented extensions and their limits: `internal_coefficients` gives `c_n`, `d_n` for the same range as `coefficients`; `henyey_greenstein_sample` and `rayleigh_phase_sample` are closed-form inverse CDFs (none exists for the Mie phase function); `mean_q_ext`, `mean_q_sca` and `mean_q_abs` sum over nodes and weights that the caller gives (no node generation, no error estimate for the quadrature).

## Accuracy and validation

[The validation report](docs/validation-report.json) covers 23 functions in `f64` and `f32`: 46 entries.
It records 16,075 replay rows, including 522 input-error rows, and 15,121 route X comparisons across both types.
Route O uses mpmath at 50 digits, cross-checked by route S using another algorithm; route X uses scipy and numpy in float64.
Route P tests identities and limits, including the optical theorem and phase normalization; its counts are not in the report.
Worst error is measured in `eps * scale` (machine epsilon times the fixture scale), not relative error; per-row bounds give no universal accuracy guarantee.
There is no comparison with another Mie package; see [the plan](PLAN.md) for validation limits and [the specs](spec/) for formulas.

## Citations

The [specifications](spec/), [provenance](PROVENANCE.md), and [NOTICE](NOTICE) record the sources and their use.
The mathematical citations below have `read: none` and `locator: missing`; no source text or upstream Mie code was read or copied:

- Bohren, C. F. and Huffman, D. R. (1983), *Absorption and Scattering of Light by Small Particles*: textbook form of the Mie series.
- Wiscombe, W. J. (1980), *Improved Mie scattering algorithms*: named by the plan; the implemented term rule uses larger constants.
- miepython (MIT): named by the plan, not installed or used for validation.
- The Rayleigh dipole limit: no source text read; no locator recorded.

Reference-value sources are mpmath 1.3.0 (routes O and S), numpy 2.3.5, and scipy 1.16.3 (route X), all BSD-3-Clause.
Specs mark these value-source citations `read: none`; source code was not read. `libm` is the only library dependency (MIT OR Apache-2.0).

## C library

The C library `capi/` gives every function to C in f64 and f32 with the bits of the Rust result, caller work buffers and no allocation.
It uses `unsafe` only at the C boundary; the Rust crate has no unsafe code.
It also builds without `std` and is not published; see [docs/c-api.md](docs/c-api.md).

A pure Go port of every function is in `go/` (package `mie`, standard library only, `float32` and `float64`); see [docs/go.md](docs/go.md).

## JavaScript and WebAssembly

The WebAssembly module `wasm/` provides f64 and f32 functions through the JavaScript wrapper `wasm/js/`.
The wrapper is private and not published; see [docs/wasm.md](docs/wasm.md) for builds and a Node example.

## Python

The PyPI package is `pyrmmie` (`pip install pyrmmie`, `import pyrmmie`): platform wheels with the C library inside.
The package `pyrmmie` in `python/` binds the C library with ctypes (standard library only).
Every C numerical function has f64 and f32 bindings, replayed bit for bit against the fixtures.
The package is not published; see [docs/python.md](docs/python.md).
The Perl distribution `Math::RiceMath::Mie` in `perl/` binds the C library with FFI::Platypus; it is not on CPAN, see [docs/perl.md](docs/perl.md).

- MATLAB/Octave functions in `matlab/` bind the C library; see [docs/matlab.md](docs/matlab.md).
- [Excel add-in](docs/excel.md)
- [Excel XLL](docs/excel-xll.md)
## Licence

Licence: **MIT OR Apache-2.0**, as declared in [Cargo.toml](Cargo.toml).
