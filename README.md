# ricemath-mie

`ricemath-mie` calculates Mie scattering by a homogeneous sphere.
It gives dimensionless efficiencies, scattering amplitudes, Mueller matrix elements and Rayleigh limits.
It is for engineers and scientists who use Rust.
The method is the Mie series with Riccati–Bessel recurrences and a modified Wiscombe-form term rule.

- `no_std`: the crate works without the default feature `std`.
- No allocation: the caller supplies the work buffer.
- No unsafe code: the crate uses `#![forbid(unsafe_code)]`.
- `f32` and `f64`: all numerical functions accept the two types.
- Same bits on every platform: all transcendental operations use `libm`.

## Install

```sh
cargo add ricemath-mie
```

Or add this line to the `[dependencies]` section of Cargo.toml:

```toml
ricemath-mie = "0.1"
```

The package name is `ricemath-mie`. The Rust crate name is `ricemath_mie`.
For `no_std`, add `default-features = false` to the dependency entry.

## Example

This example calculates the extinction efficiency and converts it to a cross section.
Both lengths are in metres, so the cross section is in square metres.
The application supplies the work buffer.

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

## What you can calculate

- [Extinction, scattering, absorption and backscattering efficiencies](docs/guide/mie-scattering-efficiencies.md).
- [Asymmetry and radiation pressure efficiency](docs/guide/asymmetry-and-radiation-pressure.md).
- [Mie coefficients and the size of work slices](docs/guide/mie-coefficients-and-work-slices.md).
- [Amplitude functions S1 and S2 at a scattering angle](docs/guide/scattering-amplitudes.md).
- [Mueller matrix elements](docs/guide/mueller-matrix-elements.md).
- [Phase function and linear polarization](docs/guide/phase-function-and-polarization.md).
- [Small-sphere efficiencies in the Rayleigh dipole limit](docs/guide/rayleigh-small-sphere-efficiencies.md).
- [Mie inputs and cross sections from radius, wavelength and refractive index](docs/guide/size-parameter-relative-index-and-cross-section.md).

To choose a function, use the [guide index and the “Which function do I need?” map](docs/guide/index.md).

## Function index

This table lists every free function that [the crate root](src/lib.rs) re-exports.
All functions return `Result<_, Error>`.
Inputs and outputs are dimensionless, except counts and the stated physical units.
`x` is the size parameter. `m` is the complex relative refractive index.
`mu = cos(theta)` is the cosine of the scattering angle.
`work` is a mutable slice of at least `work_len(x)` complex elements.
The supporting root types are `Complex<T>`, `Float` and `Error`.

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

`Error` is a non-exhaustive enum. It implements `Display` and `core::error::Error`.
`Error::InvalidInput { name, reason }` names the first invalid argument.
`Error::NoValue { reason }` means that valid inputs gave a nonfinite intermediate or result.

- Mie series functions, `terms` and `work_len` require finite `x` in `[2^-20, 1e4]`.
- Rayleigh functions require finite `x > 0`. Use them only where the dipole approximation applies.
- Refractive indices have finite, nonnegative real and imaginary parts and `0 < |m| <= 1000`.
- The time convention is `exp(-i omega t)`. Absorption has a positive imaginary index.
- `relative_index` checks this rule on `m_particle`. Its output must also obey the rule when you give it to a Mie function.
- Angular functions require finite `mu` in `[-1, 1]`.
- Slice errors name `work`, `a` or `b`.
- The checks run in argument order: `x`, `m`, `mu` when present, then slices.
- `size_parameter` requires finite, positive `radius`, `wavelength` and `n_medium`.
- `relative_index` checks the particle index (`name: "m"`), then finite, positive `n_medium`.
- `cross_section` checks finite `q >= 0`, then finite, positive `radius`.
- Overflow can return `NoValue`.
- Undefined phase or polarization at zero scattering or zero intensity also returns `NoValue`. A Rayleigh pole can do the same.

## Number types

All numerical functions support `f32` and `f64` through the sealed `Float` trait.
To select single precision, use an input suffix such as `1.0_f32`.
The crate allocates nothing. Callers can supply fixed arrays instead of the buffer in the example.
Transcendental operations use `libm` with and without `std`.

Precision rule for `f32`: every operation runs in `f32`.
Constants are rounded once, sums are ascending and `libm` calls are `f32` calls.
Only the term count `terms(x)` is calculated in `f64`.
Each function states this in its `# Precision` rustdoc section and has a runnable example.

Extensions and their limits:

- `internal_coefficients` gives `c_n` and `d_n` for the same range as `coefficients`.
- `henyey_greenstein_sample` and `rayleigh_phase_sample` are closed-form inverse CDFs. No closed form exists for the Mie phase function.
- `mean_q_ext`, `mean_q_sca` and `mean_q_abs` sum over nodes and weights that the caller gives. They do not make nodes and do not estimate the quadrature error.

## Accuracy and validation

[The validation report](docs/validation-report.json) covers 23 functions in `f64` and `f32`: 46 entries.
It records 16,075 replay rows, including 522 input-error rows.
It records 15,121 route X comparisons across the two types.
Route O uses mpmath at 50 digits. Route S cross-checks route O with another algorithm.
Route X uses scipy and numpy in float64.
Route P tests identities and limits, including the optical theorem and phase normalization. The report does not have its counts.
The worst error is in `eps * scale` (machine epsilon times the fixture scale), not relative error.
The bounds for each row give no universal accuracy guarantee.
There is no comparison with another Mie package.
For the validation limits, see [the plan](PLAN.md). For the formulas, see [the specs](spec/).

## Other languages

### Python

The repository of this crate also contains a binding over the C library for Python (package `pyrmathmie`).
Status: partial. See [docs/python.md](docs/python.md).

### C

The repository of this crate also contains a C library (`capi/`) over the crate, with f64 and f32 functions and the same result bits.
Status: complete, not yet published. See [docs/c-api.md](docs/c-api.md).

### WebAssembly and JavaScript

The repository of this crate also contains a WebAssembly module (`wasm/`) with a JavaScript wrapper (`wasm/js/`).
Status: partial. See [docs/wasm.md](docs/wasm.md).
To use it from JavaScript, install the package from npm:

```sh
npm install @ricemath/mie
```

### Go

The repository of this crate also contains a complete port for Go (`go/`, package `mie`).
Status: complete, not yet published. See [docs/go.md](docs/go.md).
Install: `go get ricemath.com/mie@latest`. Package page: https://pkg.go.dev/ricemath.com/mie.

### Perl

The repository of this crate also contains a binding over the C library for Perl (`Math::RiceMath::Mie`).
Status: complete, not yet published. See [docs/perl.md](docs/perl.md).

### Excel (Office add-in)

The repository of this crate also contains an Office add-in for Excel (`excel/`) over the WebAssembly module.
Status: complete, not yet published. See [docs/excel.md](docs/excel.md).

### Excel (XLL add-in)

The repository of this crate also contains a binding over the C library for Excel as a native XLL add-in.
Status: complete, not yet published. See [docs/excel-xll.md](docs/excel-xll.md).

### MATLAB and Octave

The repository of this crate also contains a binding over the C library for MATLAB and Octave (`matlab/`).
Status: complete, not yet published. See [docs/matlab.md](docs/matlab.md).

## Citations and licence

The [specifications](spec/), [provenance](PROVENANCE.md) and [NOTICE](NOTICE) record the sources and their use.
The mathematical citations below have `read: none` and `locator: missing`.
No source text or upstream Mie code was read or copied.

- Bohren, C. F. and Huffman, D. R. (1983), *Absorption and Scattering of Light by Small Particles*: textbook form of the Mie series.
- Wiscombe, W. J. (1980), *Improved Mie scattering algorithms*: named by the plan. The implemented term rule uses larger constants.
- miepython (MIT): named by the plan. It was not installed or used for validation.
- The Rayleigh dipole limit: no source text was read. No locator is recorded.

The reference values come from mpmath 1.3.0 (routes O and S), numpy 2.3.5 and scipy 1.16.3 (route X). All three are BSD-3-Clause.
The specs mark these value-source citations `read: none`. Their source code was not read.
`libm` is the only library dependency (MIT OR Apache-2.0).

Licence: **MIT OR Apache-2.0**, as declared in [Cargo.toml](Cargo.toml).
