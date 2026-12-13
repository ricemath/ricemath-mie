# ricemath-mie

**Languages:** [Rust](https://github.com/ricemath/ricemath-mie/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-mie/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-mie/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-mie/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-mie/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-mie/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-mie/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-mie/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-mie/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-mie/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-mie/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-mie/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-mie/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-mie/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-mie/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-mie/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-mie/blob/main/docs/pages/under-construction.md#vb)

This library calculates what happens when light meets a round particle.
It tells you how much light changes direction and how much the particle takes in.
It also tells you which directions the light travels after it meets the particle.
Scientists and engineers use these results to study drops, dust, and small beads.
For example, you can estimate how a glass bead changes the light in a sensor.
The model treats each particle as a sphere made of one material.
The light arrives as a flat wave in a surrounding material that does not take in light.

`ricemath-mie` is a Rust crate. It gives dimensionless efficiencies, scattering amplitudes, Mueller matrix elements and Rayleigh limits.
It is for engineers and scientists who use Rust.

- `no_std`: the crate works without the default feature `std`.
- No allocation: the caller supplies the work buffer.
- No unsafe code: the crate uses `#![forbid(unsafe_code)]`.
- `f32` and `f64`: all numerical functions accept the two types.
- Same bits on every platform: all transcendental operations use `libm`.

## Install

Run this command in your project:

```sh
cargo add ricemath-mie
```

Or add this line to the `[dependencies]` section of Cargo.toml:

```toml
ricemath-mie = "0.1"
```

- The package name is `ricemath-mie`. The Rust crate name is `ricemath_mie`.
- The crate needs Rust 1.85 or newer (edition 2024).
- The crate runs on any platform that Rust supports. It has no other dependency than `libm`, so results have the same bits on every platform.
- The release workflow of the repository tests Linux (x86_64 and aarch64), macOS (Apple arm64), Windows (x86_64), s390x (big-endian) and riscv64.
- For `no_std`, add `default-features = false` to the dependency entry.

Import the functions that you need:

```rust
use ricemath_mie::{Complex, q_ext, work_len};
```

## Quick start

This program calculates the extinction efficiency and converts it to a cross section.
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

Printed result:

```text
Q_ext = 0.3381182292121619, extinction cross section = 0.000000000000010622297449377175 m^2
```

This program shows an error.
Every function checks its inputs and returns `Err` when an input breaks a limit.

```rust
use ricemath_mie::{Complex, q_ext};
let m = Complex::new(1.5, 0.0);
let mut work = [Complex::default(); 4];
// A size parameter of 0.0 is below the lower limit.
let result = q_ext(0.0_f64, m, &mut work);
println!("{}", result.unwrap_err());
```

Printed result:

```text
invalid input x: must be finite and between 2^-20 and 1e4
```

## Functions

Each function has its own section below.
All numerical functions return `Result<_, Error>`.
Inputs and outputs are dimensionless, except counts and the stated physical units.
`x` is the size parameter. `m` is the complex relative refractive index.
`mu = cos(theta)` is the cosine of the scattering angle.
`work` is a mutable slice of at least `work_len(x)` complex elements.
The supporting root types are `Complex<T>`, `Float` and `Error`.

To choose a function, use these guides:

- [Extinction, scattering, absorption and backscattering efficiencies](https://github.com/ricemath/ricemath-mie/blob/main/docs/guide/mie-scattering-efficiencies.md).
- [Asymmetry and radiation pressure efficiency](https://github.com/ricemath/ricemath-mie/blob/main/docs/guide/asymmetry-and-radiation-pressure.md).
- [Mie coefficients and the size of work slices](https://github.com/ricemath/ricemath-mie/blob/main/docs/guide/mie-coefficients-and-work-slices.md).
- [Amplitude functions S1 and S2 at a scattering angle](https://github.com/ricemath/ricemath-mie/blob/main/docs/guide/scattering-amplitudes.md).
- [Mueller matrix elements](https://github.com/ricemath/ricemath-mie/blob/main/docs/guide/mueller-matrix-elements.md).
- [Phase function and linear polarization](https://github.com/ricemath/ricemath-mie/blob/main/docs/guide/phase-function-and-polarization.md).
- [Small-sphere efficiencies in the Rayleigh dipole limit](https://github.com/ricemath/ricemath-mie/blob/main/docs/guide/rayleigh-small-sphere-efficiencies.md).
- [Mie inputs and cross sections from radius, wavelength and refractive index](https://github.com/ricemath/ricemath-mie/blob/main/docs/guide/size-parameter-relative-index-and-cross-section.md).
- [The guide index and the "Which function do I need?" map](https://github.com/ricemath/ricemath-mie/blob/main/docs/guide/index.md).

| Function | Returns (units) | Main inputs (units) | Note |
|---|---|---|---|
| [`terms`](#terms) | Series term count (`usize`) | `x` (dimensionless) | `floor(x + 8 x^(1/3) + 3)`; modified Wiscombe-form rule. |
| [`work_len`](#work_len) | Work element count (`usize`) | `x` (dimensionless) | Twice `terms(x)`. |
| [`coefficients`](#coefficients) | Term count; writes complex `a_n`, `b_n` (dimensionless) | `x`, `m` (dimensionless); output slices `a`, `b` | Each output slice needs `terms(x)` elements; Riccati–Bessel recurrences. |
| [`internal_coefficients`](#internal_coefficients) | The number of values written to each slice, starting with order 1 at index 0. Extra elements stay unchanged. Used elements can hold partial results on failure. | `x`, `m`, `c`, `d` | Uses logarithmic-derivative recurrences and internal-field ratios. |
| [`q_ext`](#q_ext) | Extinction efficiency (dimensionless) | `x`, `m` (dimensionless), `work` | Extinction cross section divided by `pi r^2`. |
| [`q_sca`](#q_sca) | Scattering efficiency (dimensionless) | `x`, `m` (dimensionless), `work` | Scattering cross section divided by `pi r^2`. |
| [`q_abs`](#q_abs) | Absorption efficiency (dimensionless) | `x`, `m` (dimensionless), `work` | Difference of extinction and scattering sums. |
| [`q_back`](#q_back) | Backscattering efficiency (dimensionless) | `x`, `m` (dimensionless), `work` | `4 pi` times the backward differential cross section, divided by `pi r^2`. |
| [`q_pr`](#q_pr) | Radiation pressure efficiency (dimensionless) | `x`, `m` (dimensionless), `work` | `Q_ext - g Q_sca`. |
| [`asymmetry`](#asymmetry) | `g = <cos(theta)>` (dimensionless) | `x`, `m` (dimensionless), `work` | Mean cosine of the scattering angle. |
| [`lidar_ratio`](#lidar_ratio) | Extinction cross section divided by the backward cross section per steradian, in sr. | `x`, `m`, `work` | Divides extinction by backscattering and multiplies by four pi. |
| [`single_scattering_albedo`](#single_scattering_albedo) | Dimensionless scattering-to-extinction ratio, limited to [0, 1] after rounding. | `x`, `m`, `work` | Divides the scattering sum by the extinction sum. |
| [`mean_q_ext`](#mean_q_ext) | Dimensionless efficiency weighted by both the supplied weights and particle outline areas. | `xs`, `weights`, `m`, `work` | Sums efficiencies at the supplied quadrature points with area weights. |
| [`mean_q_sca`](#mean_q_sca) | Dimensionless efficiency weighted by both the supplied weights and particle outline areas. | `xs`, `weights`, `m`, `work` | Sums efficiencies at the supplied quadrature points with area weights. |
| [`mean_q_abs`](#mean_q_abs) | Dimensionless efficiency weighted by both the supplied weights and particle outline areas. | `xs`, `weights`, `m`, `work` | Sums efficiencies at the supplied quadrature points with area weights. |
| [`amplitude_s1`](#amplitude_s1) | Complex `S1` (dimensionless) | `x`, `m`, `mu` (dimensionless), `work` | Perpendicular scattering amplitude. |
| [`amplitude_s2`](#amplitude_s2) | Complex `S2` (dimensionless) | `x`, `m`, `mu` (dimensionless), `work` | Parallel scattering amplitude. |
| [`forward_amplitude`](#forward_amplitude) | Dimensionless complex amplitude, equal to both S1 and S2 in the forward direction. | `x`, `m`, `work` | Sums coefficient pairs from highest order to lowest order. |
| [`back_amplitude`](#back_amplitude) | Dimensionless complex S1 amplitude; backward S2 has the opposite sign. | `x`, `m`, `work` | Sums alternating coefficient differences from highest order to lowest order. |
| [`q_ext_optical_theorem`](#q_ext_optical_theorem) | Dimensionless extinction efficiency. | `x`, `m`, `work` | Uses the real forward amplitude through the optical theorem, the relation between forward amplitude and extinction. |
| [`mueller_s11`](#mueller_s11) | Mueller element `S11` (dimensionless) | `x`, `m`, `mu` (dimensionless), `work` | Half the sum of squared amplitude moduli. |
| [`mueller_s12`](#mueller_s12) | Mueller element `S12` (dimensionless) | `x`, `m`, `mu` (dimensionless), `work` | Half the difference of squared amplitude moduli, S2 minus S1. |
| [`mueller_s33`](#mueller_s33) | Mueller element `S33` (dimensionless) | `x`, `m`, `mu` (dimensionless), `work` | `Re(S2 conj(S1))`. |
| [`mueller_s34`](#mueller_s34) | Mueller element `S34` (dimensionless) | `x`, `m`, `mu` (dimensionless), `work` | `Im(S2 conj(S1))`; sign follows the time convention below. |
| [`phase_function`](#phase_function) | Normalized phase function (`sr^-1`) | `x`, `m`, `mu` (dimensionless), `work` | Integral over the sphere is 1 for unpolarized incident light. |
| [`linear_polarization`](#linear_polarization) | Degree of linear polarization (dimensionless) | `x`, `m`, `mu` (dimensionless), `work` | `-S12/S11`; positive means perpendicular polarization. |
| [`henyey_greenstein_phase`](#henyey_greenstein_phase) | Phase function in sr^-1, with integral 1 over all directions. | `g`, `mu` | Evaluates the Henyey-Greenstein expression. |
| [`henyey_greenstein_sample`](#henyey_greenstein_sample) | Dimensionless scattering-angle cosine; sample a separate uniform azimuth to obtain a full direction. | `g`, `u` | Inverts the cumulative Henyey-Greenstein distribution with a small-bias expansion when the bias modulus is below 0.001. |
| [`rayleigh_phase`](#rayleigh_phase) | Phase function in sr^-1, with integral 1 over all directions. | `mu` | Evaluates the Rayleigh angular expression. |
| [`rayleigh_phase_sample`](#rayleigh_phase_sample) | Dimensionless scattering-angle cosine; sample a separate uniform azimuth to obtain a full direction. | `u` | Solves the cubic inverse of the cumulative Rayleigh distribution. |
| [`rayleigh_q_sca`](#rayleigh_q_sca) | Rayleigh scattering efficiency (dimensionless) | `x`, `m` (dimensionless) | Small-sphere dipole approximation; no work slice. |
| [`rayleigh_q_abs`](#rayleigh_q_abs) | Rayleigh absorption efficiency (dimensionless) | `x`, `m` (dimensionless) | Small-sphere dipole approximation; no work slice. |
| [`rayleigh_q_ext`](#rayleigh_q_ext) | Rayleigh extinction efficiency (dimensionless) | `x`, `m` (dimensionless) | Sum of Rayleigh scattering and absorption. |
| [`rayleigh_q_back`](#rayleigh_q_back) | Dimensionless backscattering efficiency with the same convention as q_back. Small-size validity is not checked. No work slice is needed. | `x`, `m` | Uses the backward Rayleigh dipole expression. |
| [`rayleigh_q_ext_second_order`](#rayleigh_q_ext_second_order) | Dimensionless corrected extinction efficiency. Small-size validity is not checked. No work slice is needed. | `x`, `m` | Applies the second-order Rayleigh extinction expression. |
| [`anomalous_diffraction_q_ext`](#anomalous_diffraction_q_ext) | Dimensionless efficiency. The approximation needs x much greater than 1 and an index close to 1; these conditions are not checked. | `x`, `m` | Evaluates the anomalous diffraction expression with a series near zero. |
| [`anomalous_diffraction_q_abs`](#anomalous_diffraction_q_abs) | Dimensionless efficiency. The approximation needs x much greater than 1 and an index close to 1; these conditions are not checked. | `x`, `m` | Evaluates the anomalous diffraction expression with a series near zero. |
| [`size_parameter`](#size_parameter) | `x = 2 pi r n_medium / wavelength` (dimensionless) | `radius`, vacuum `wavelength` (same length unit); `n_medium` (dimensionless) | Does not enforce the Mie range on its result. |
| [`relative_index`](#relative_index) | Complex relative refractive index (dimensionless) | `m_particle`, `n_medium` (dimensionless) | Divides the particle index by the real medium index. |
| [`cross_section`](#cross_section) | Cross section (input length unit squared) | `q` (dimensionless), `radius` (length) | `q pi radius^2`; radius in metres gives square metres. |
| [`radius_from_size_parameter`](#radius_from_size_parameter) | Radius in the wavelength length unit; no Mie size-range check is applied. | `x`, `wavelength`, `n_medium` | Inverts the size-parameter definition for radius. |
| [`wavelength_from_size_parameter`](#wavelength_from_size_parameter) | Vacuum wavelength in the radius length unit; no Mie size-range check is applied. | `x`, `radius`, `n_medium` | Inverts the size-parameter definition for wavelength. |
| [`efficiency_from_cross_section`](#efficiency_from_cross_section) | Dimensionless efficiency. | `c`, `radius` | Divides cross section by the circular outline area. |
| [`mass_extinction_coefficient`](#mass_extinction_coefficient) | Area per mass; metres and kg/m^3 give m^2/kg. | `q_ext`, `radius`, `density` | Divides three times extinction efficiency by four times density and radius. |
| [`Complex::new`](#complexnew) | A complex number with the supplied parts. | `re`, `im` | Stores the two parts unchanged. |
| [`Complex::real`](#complexreal) | A complex number with imaginary part zero. | `re` | Stores the real part and zero. |
| [`Complex::conj`](#complexconj) | Complex conjugate in the input unit. | none | Negates the imaginary part. |
| [`Complex::norm_sqr`](#complexnorm_sqr) | Squared modulus in the input unit squared; large parts can overflow. | none | Adds the squares of the two parts. |
| [`Complex::abs`](#complexabs) | Nonnegative modulus in the input unit. | none | Uses hypot to avoid overflow from squaring each part. |
| [`Complex::scale`](#complexscale) | The scaled complex number. | `s` | Multiplies each part by the real factor. |
| [`Complex::is_finite`](#complexis_finite) | A Boolean: true only when both parts are finite. | none | Tests both components for finiteness. |
| [`Float::from_f64`](#floatfrom_f64) | Value in the target type and input unit; conversion to f32 can round or overflow. | `v` | Rounds to nearest with ties to even for f32 and preserves f64. |
| [`Float::to_f64`](#floatto_f64) | Exact f64 representation in the input unit for finite f32 and f64 values. | none | Widens f32 or preserves f64. |
| [`Float::abs`](#floatabs) | Nonnegative magnitude in the input unit. | none | Clears the sign bit. |
| [`Float::min`](#floatmin) | The smaller value; returns other when self is NaN, and returns NaN when other is NaN. | `other` | Compares self with other. |
| [`Float::max`](#floatmax) | The larger value; returns other when self is NaN, and returns NaN when other is NaN. | `other` | Compares self with other. |
| [`Float::sqrt`](#floatsqrt) | Square root with square-root units; negative inputs give NaN. | none | Calls the libm square root. |
| [`Float::cbrt`](#floatcbrt) | Cube root with cube-root units, including for negative inputs. | none | Calls the libm cube root. |
| [`Float::sin`](#floatsin) | Dimensionless sine. | none | Calls the libm sine. |
| [`Float::cos`](#floatcos) | Dimensionless cosine. | none | Calls the libm cosine. |
| [`Float::hypot`](#floathypot) | Nonnegative distance in the input unit. | `other` | Calls the libm hypot function. |
| [`Float::is_nan`](#floatis_nan) | A Boolean: true for NaN. | none | Tests the floating point representation. |
| [`Float::is_finite`](#floatis_finite) | A Boolean: false for infinity and NaN. | none | Tests the floating point representation.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-mie/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-mie/blob/main/LICENSE-APACHE), at your option.

<!-- user-page --> |

### `terms`

- **In plain words:** Tells you how many wave contributions the calculation needs. Use it to size the two output slices for coefficients.

- **Call:**

  ```rust
  pub fn terms<T: Float>(x: T) -> Result<usize, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `T` | dimensionless | size parameter | finite, from `2^-20` to `1e4`, inclusive |

- **Result:** `Result<usize, Error>`. On success: a `usize` element count.

- **Types used:** `T` is `f32` or `f64`. The sealed trait `Float` is implemented for these two types.
  `Error` is a non-exhaustive enum. It has these variants:

  | Variant | Field | Type | Meaning |
  |---|---|---|---|
  | `InvalidInput` | `name` | `&'static str` | The name of the first invalid argument, for example `"x"`, `"m"`, `"mu"`, `"a"`, `"b"`, `"work"`, `"radius"`, `"wavelength"`, `"n_medium"` or `"q"`. |
  | `InvalidInput` | `reason` | `&'static str` | What is wrong with that argument. |
  | `NoValue` | `reason` | `&'static str` | Why valid inputs gave no finite result. |

  The public constants `MIN_SIZE_PARAMETER` (2^-20), `MAX_SIZE_PARAMETER` (1e4) and `MAX_INDEX_MODULUS` (1000) are the limits of the Mie functions, as `f64` values.

- **Errors:**

  - `Error::InvalidInput { name, reason }`: an input is outside its limit. The size parameter breaks its limit above. Correct the input that `name` shows. Use the limits in the Inputs table.
  - `Error::NoValue { reason }`: the inputs are valid, but an intermediate value or the result is not finite. Use a smaller size parameter, a smaller index, or less extreme values.

- **Example:**

  ```rust
  use ricemath_mie::{terms};
  let x = 10.0_f64; // size parameter
  println!("terms = {}", terms(x).unwrap());
  ```

  Printed result:

  ```text
  terms = 30
  ```

- **Method:** Rounds down `x + 8 cbrt(x) + 3`, calculated in `f64`.

### `work_len`

- **In plain words:** Tells you how much temporary memory a full scattering calculation needs. Use it before you create a work slice.

- **Call:**

  ```rust
  pub fn work_len<T: Float>(x: T) -> Result<usize, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `T` | dimensionless | size parameter | finite, from `2^-20` to `1e4`, inclusive |

- **Result:** `Result<usize, Error>`. On success: a `usize` count of complex elements, twice `terms(x)`.

- **Errors:**

  - `Error::InvalidInput { name, reason }`: an input is outside its limit. The size parameter breaks its limit above. Correct the input that `name` shows. Use the limits in the Inputs table.
  - `Error::NoValue { reason }`: the inputs are valid, but an intermediate value or the result is not finite. Use a smaller size parameter, a smaller index, or less extreme values.

- **Example:**

  ```rust
  use ricemath_mie::{work_len};
  let x = 10.0_f64; // size parameter
  println!("work_len = {}", work_len(x).unwrap());
  ```

  Printed result:

  ```text
  work_len = 60
  ```

- **Method:** Doubles the term count.

### `coefficients`

- **In plain words:** Gives the separate wave contributions outside the particle. Use them when you need to build your own scattering calculation.

- **Call:**

  ```rust
  pub fn coefficients<T: Float>(
      x: T,
      m: Complex<T>,
      a: &mut [Complex<T>],
      b: &mut [Complex<T>],
  ) -> Result<usize, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `T` | dimensionless | size parameter | finite, from `2^-20` to `1e4`, inclusive |
  | `m` | `Complex<T>` | dimensionless | relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000 |
  | `a` | `&mut [Complex<T>]` | dimensionless | writable slices of dimensionless complex output values | each needs at least `terms(x)` elements |
  | `b` | `&mut [Complex<T>]` | dimensionless | writable slices of dimensionless complex output values | each needs at least `terms(x)` elements |

- **Result:** `Result<usize, Error>`. On success: the number of values written to each slice; order 1 starts at index 0. Extra elements stay unchanged. On failure, the used elements can hold partial results. The slices `a` and `b` (or `c` and `d`) hold the values.

- **Types used:** `Complex<T>` is a complex number with two public fields: `re` (`T`, the real part) and `im` (`T`, the imaginary part).
  It has a C-compatible layout with the real part first.

- **Errors:**

  - `Error::InvalidInput { name, reason }`: an input is outside its limit. An input breaks a limit above, or an intermediate value or result is not finite. Correct the input that `name` shows. Use the limits in the Inputs table.
  - `Error::NoValue { reason }`: the inputs are valid, but an intermediate value or the result is not finite. Use a smaller size parameter, a smaller index, or less extreme values.

- **Example:**

  ```rust
  use ricemath_mie::{Complex, coefficients, terms};
  let x = 1.0_f64; // size parameter
  let m = Complex::new(1.5, 0.0);
  let n = terms(x).unwrap();
  let mut a = vec![Complex::default(); n];
  let mut b = vec![Complex::default(); n];
  let written = coefficients(x, m, &mut a, &mut b).unwrap();
  println!("terms = {}, a_1 = {:?}", written, a[0]);
  ```

  Printed result:

  ```text
  terms = 12, a_1 = Complex { re: 0.0348726970780272, im: -0.1834573303973743 }
  ```

- **Method:** Uses downward and upward recurrences for the Mie coefficients.

### `internal_coefficients`

- **In plain words:** Gives the separate wave contributions inside the particle. Use them to study the light within the material.

- **Call:**

  ```rust
  // use ricemath_mie::coefficients::internal_coefficients;
  pub fn internal_coefficients<T: Float>(
      x: T,
      m: Complex<T>,
      c: &mut [Complex<T>],
      d: &mut [Complex<T>],
  ) -> Result<usize, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `T` | dimensionless | size parameter | finite, from `2^-20` to `1e4`, inclusive |
  | `m` | `Complex<T>` | dimensionless | relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000 |
  | `c` | `&mut [Complex<T>]` | dimensionless | writable slices of dimensionless complex output values | each needs at least `terms(x)` elements |
  | `d` | `&mut [Complex<T>]` | dimensionless | writable slices of dimensionless complex output values | each needs at least `terms(x)` elements |

- **Result:** `Result<usize, Error>`. On success: the number of values written to each slice, starting with order 1 at index 0. Extra elements stay unchanged. Used elements can hold partial results on failure. The slices `a` and `b` (or `c` and `d`) hold the values.

- **Errors:**

  - `Error::InvalidInput { name, reason }`: an input is outside its limit. An input breaks a limit above, or an intermediate value or result is not finite. A large imaginary part of the internal size can cause overflow. Correct the input that `name` shows. Use the limits in the Inputs table.
  - `Error::NoValue { reason }`: the inputs are valid, but an intermediate value or the result is not finite. Use a smaller size parameter, a smaller index, or less extreme values.

- **Example:**

  ```rust
  use ricemath_mie::{Complex, terms};
  use ricemath_mie::coefficients::internal_coefficients;
  let x = 1.0_f64; // size parameter
  let m = Complex::new(1.5, 0.0);
  let n = terms(x).unwrap();
  let mut c = vec![Complex::default(); n];
  let mut d = vec![Complex::default(); n];
  let written = internal_coefficients(x, m, &mut c, &mut d).unwrap();
  println!("terms = {}, c_1 = {:?}", written, c[0]);
  ```

  Printed result:

  ```text
  terms = 12, c_1 = Complex { re: 0.8582280229067211, im: 0.024291752203689825 }
  ```

- **Method:** Uses logarithmic-derivative recurrences and internal-field ratios.

### `q_ext`

- **In plain words:** Tells you how much light the particle removes from the original beam. Use it to estimate the loss of light through a cloud of particles.

- **Call:**

  ```rust
  pub fn q_ext<T: Float>(x: T, m: Complex<T>, work: &mut [Complex<T>]) -> Result<T, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `T` | dimensionless | size parameter | finite, from `2^-20` to `1e4`, inclusive |
  | `m` | `Complex<T>` | dimensionless | relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000 |
  | `work` | `&mut [Complex<T>]` | none (scratch space) | writable slice of complex temporary values | at least `work_len(x)` elements; initial values do not matter |

- **Result:** `Result<T, Error>`. On success: dimensionless extinction efficiency.

- **Errors:**

  - `Error::InvalidInput { name, reason }`: an input is outside its limit. An input breaks a limit above, or an intermediate value or result is not finite. Correct the input that `name` shows. Use the limits in the Inputs table.
  - `Error::NoValue { reason }`: the inputs are valid, but an intermediate value or the result is not finite. Use a smaller size parameter, a smaller index, or less extreme values.

- **Example:**

  ```rust
  use ricemath_mie::{Complex, q_ext, work_len};
  let x = 1.0_f64; // size parameter, dimensionless
  let m = Complex::new(1.5, 0.01); // relative refractive index
  let mut work = vec![Complex::default(); work_len(x).unwrap()];
  println!("q_ext = {}", q_ext(x, m, &mut work).unwrap());
  ```

  Printed result:

  ```text
  q_ext = 0.24247933549977196
  ```

- **Method:** Sums the real parts of the Mie coefficients.

### `q_sca`

- **In plain words:** Tells you how much light the particle sends into other directions. Use it to separate redirected light from light taken in by the particle.

- **Call:**

  ```rust
  pub fn q_sca<T: Float>(x: T, m: Complex<T>, work: &mut [Complex<T>]) -> Result<T, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `T` | dimensionless | size parameter | finite, from `2^-20` to `1e4`, inclusive |
  | `m` | `Complex<T>` | dimensionless | relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000 |
  | `work` | `&mut [Complex<T>]` | none (scratch space) | writable slice of complex temporary values | at least `work_len(x)` elements; initial values do not matter |

- **Result:** `Result<T, Error>`. On success: dimensionless scattering efficiency.

- **Errors:**

  - `Error::InvalidInput { name, reason }`: an input is outside its limit. An input breaks a limit above, or an intermediate value or result is not finite. Correct the input that `name` shows. Use the limits in the Inputs table.
  - `Error::NoValue { reason }`: the inputs are valid, but an intermediate value or the result is not finite. Use a smaller size parameter, a smaller index, or less extreme values.

- **Example:**

  ```rust
  use ricemath_mie::{Complex, q_sca, work_len};
  let x = 1.0_f64; // size parameter, dimensionless
  let m = Complex::new(1.5, 0.01); // relative refractive index
  let mut work = vec![Complex::default(); work_len(x).unwrap()];
  println!("q_sca = {}", q_sca(x, m, &mut work).unwrap());
  ```

  Printed result:

  ```text
  q_sca = 0.2136385715990878
  ```

- **Method:** Sums squared moduli of the Mie coefficients.

### `q_abs`

- **In plain words:** Tells you how much light energy the particle takes in. Use it to estimate heating by light.

- **Call:**

  ```rust
  pub fn q_abs<T: Float>(x: T, m: Complex<T>, work: &mut [Complex<T>]) -> Result<T, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `T` | dimensionless | size parameter | finite, from `2^-20` to `1e4`, inclusive |
  | `m` | `Complex<T>` | dimensionless | relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000 |
  | `work` | `&mut [Complex<T>]` | none (scratch space) | writable slice of complex temporary values | at least `work_len(x)` elements; initial values do not matter |

- **Result:** `Result<T, Error>`. On success: dimensionless absorption efficiency; rounding can give a small negative value for a nonabsorbing sphere.

- **Errors:**

  - `Error::InvalidInput { name, reason }`: an input is outside its limit. An input breaks a limit above, or an intermediate value or result is not finite. Correct the input that `name` shows. Use the limits in the Inputs table.
  - `Error::NoValue { reason }`: the inputs are valid, but an intermediate value or the result is not finite. Use a smaller size parameter, a smaller index, or less extreme values.

- **Example:**

  ```rust
  use ricemath_mie::{Complex, q_abs, work_len};
  let x = 1.0_f64; // size parameter, dimensionless
  let m = Complex::new(1.5, 0.01); // relative refractive index
  let mut work = vec![Complex::default(); work_len(x).unwrap()];
  println!("q_abs = {}", q_abs(x, m, &mut work).unwrap());
  ```

  Printed result:

  ```text
  q_abs = 0.028840763900684158
  ```

- **Method:** Subtracts the scattering sum from the extinction sum.

### `q_back`

- **In plain words:** Tells you how strongly the particle returns light toward its source. Use it for a sensor that receives light from the direction it sends it.

- **Call:**

  ```rust
  pub fn q_back<T: Float>(x: T, m: Complex<T>, work: &mut [Complex<T>]) -> Result<T, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `T` | dimensionless | size parameter | finite, from `2^-20` to `1e4`, inclusive |
  | `m` | `Complex<T>` | dimensionless | relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000 |
  | `work` | `&mut [Complex<T>]` | none (scratch space) | writable slice of complex temporary values | at least `work_len(x)` elements; initial values do not matter |

- **Result:** `Result<T, Error>`. On success: dimensionless backscattering efficiency: four pi times the backward cross section per steradian, divided by the circular outline area.

- **Errors:**

  - `Error::InvalidInput { name, reason }`: an input is outside its limit. An input breaks a limit above, or an intermediate value or result is not finite. Correct the input that `name` shows. Use the limits in the Inputs table.
  - `Error::NoValue { reason }`: the inputs are valid, but an intermediate value or the result is not finite. Use a smaller size parameter, a smaller index, or less extreme values.

- **Example:**

  ```rust
  use ricemath_mie::{Complex, q_back, work_len};
  let x = 1.0_f64; // size parameter, dimensionless
  let m = Complex::new(1.5, 0.01); // relative refractive index
  let mut work = vec![Complex::default(); work_len(x).unwrap()];
  println!("q_back = {}", q_back(x, m, &mut work).unwrap());
  ```

  Printed result:

  ```text
  q_back = 0.18484960086899432
  ```

- **Method:** Sums alternating Mie coefficient differences and takes the squared modulus.

### `q_pr`

- **In plain words:** Tells you how strongly light pushes the particle along the incoming beam. Use it to estimate force from light.

- **Call:**

  ```rust
  pub fn q_pr<T: Float>(x: T, m: Complex<T>, work: &mut [Complex<T>]) -> Result<T, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `T` | dimensionless | size parameter | finite, from `2^-20` to `1e4`, inclusive |
  | `m` | `Complex<T>` | dimensionless | relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000 |
  | `work` | `&mut [Complex<T>]` | none (scratch space) | writable slice of complex temporary values | at least `work_len(x)` elements; initial values do not matter |

- **Result:** `Result<T, Error>`. On success: dimensionless radiation pressure efficiency.

- **Errors:**

  - `Error::InvalidInput { name, reason }`: an input is outside its limit. An input breaks a limit above, or an intermediate value or result is not finite. Correct the input that `name` shows. Use the limits in the Inputs table.
  - `Error::NoValue { reason }`: the inputs are valid, but an intermediate value or the result is not finite. Use a smaller size parameter, a smaller index, or less extreme values.

- **Example:**

  ```rust
  use ricemath_mie::{Complex, q_pr, work_len};
  let x = 1.0_f64; // size parameter, dimensionless
  let m = Complex::new(1.5, 0.01); // relative refractive index
  let mut work = vec![Complex::default(); work_len(x).unwrap()];
  println!("q_pr = {}", q_pr(x, m, &mut work).unwrap());
  ```

  Printed result:

  ```text
  q_pr = 0.1998165795842322
  ```

- **Method:** Combines extinction with the direction-weighted scattering sum.

### `asymmetry`

- **In plain words:** Tells you whether scattered light mostly goes forward or backward. Use it when a model needs one number for the direction bias.

- **Call:**

  ```rust
  pub fn asymmetry<T: Float>(x: T, m: Complex<T>, work: &mut [Complex<T>]) -> Result<T, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `T` | dimensionless | size parameter | finite, from `2^-20` to `1e4`, inclusive |
  | `m` | `Complex<T>` | dimensionless | relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000 |
  | `work` | `&mut [Complex<T>]` | none (scratch space) | writable slice of complex temporary values | at least `work_len(x)` elements; initial values do not matter |

- **Result:** `Result<T, Error>`. On success: dimensionless mean cosine of the scattering angle.

- **Errors:**

  - `Error::InvalidInput { name, reason }`: an input is outside its limit. An input breaks a limit above, or an intermediate value or result is not finite. Zero scattering makes the mean undefined. Correct the input that `name` shows. Use the limits in the Inputs table.
  - `Error::NoValue { reason }`: the inputs are valid, but an intermediate value or the result is not finite. Use a smaller size parameter, a smaller index, or less extreme values.

- **Example:**

  ```rust
  use ricemath_mie::{Complex, asymmetry, work_len};
  let x = 1.0_f64; // size parameter, dimensionless
  let m = Complex::new(1.5, 0.01); // relative refractive index
  let mut work = vec![Complex::default(); work_len(x).unwrap()];
  println!("asymmetry = {}", asymmetry(x, m, &mut work).unwrap());
  ```

  Printed result:

  ```text
  asymmetry = 0.1996959425267095
  ```

- **Method:** Divides the direction-weighted scattering sum by the scattering sum.

### `lidar_ratio`

- **In plain words:** Tells you how beam loss compares with the light returned to its source. Use it to interpret a laser return from particles.

- **Call:**

  ```rust
  // use ricemath_mie::backscatter::lidar_ratio;
  pub fn lidar_ratio<T: Float>(x: T, m: Complex<T>, work: &mut [Complex<T>]) -> Result<T, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `T` | dimensionless | size parameter | finite, from `2^-20` to `1e4`, inclusive |
  | `m` | `Complex<T>` | dimensionless | relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000 |
  | `work` | `&mut [Complex<T>]` | none (scratch space) | writable slice of complex temporary values | at least `work_len(x)` elements; initial values do not matter |

- **Result:** `Result<T, Error>`. On success: extinction cross section divided by the backward cross section per steradian, in sr.

- **Errors:**

  - `Error::InvalidInput { name, reason }`: an input is outside its limit. An input breaks a limit above, or an intermediate value or result is not finite. Zero backward return makes the ratio undefined. Correct the input that `name` shows. Use the limits in the Inputs table.
  - `Error::NoValue { reason }`: the inputs are valid, but an intermediate value or the result is not finite. Use a smaller size parameter, a smaller index, or less extreme values.

- **Example:**

  ```rust
  use ricemath_mie::{Complex, work_len};
  use ricemath_mie::backscatter::lidar_ratio;
  let x = 1.0_f64; // size parameter, dimensionless
  let m = Complex::new(1.5, 0.01); // relative refractive index
  let mut work = vec![Complex::default(); work_len(x).unwrap()];
  println!("lidar_ratio = {}", lidar_ratio(x, m, &mut work).unwrap());
  ```

  Printed result:

  ```text
  lidar_ratio = 16.48413186660429
  ```

- **Method:** Divides extinction by backscattering and multiplies by four pi.

### `single_scattering_albedo`

- **In plain words:** Tells you what share of the removed light is redirected rather than taken in. Use it to distinguish reflective particles from absorbing particles.

- **Call:**

  ```rust
  // use ricemath_mie::efficiency::single_scattering_albedo;
  pub fn single_scattering_albedo<T: Float>(
      x: T,
      m: Complex<T>,
      work: &mut [Complex<T>],
  ) -> Result<T, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `T` | dimensionless | size parameter | finite, from `2^-20` to `1e4`, inclusive |
  | `m` | `Complex<T>` | dimensionless | relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000 |
  | `work` | `&mut [Complex<T>]` | none (scratch space) | writable slice of complex temporary values | at least `work_len(x)` elements; initial values do not matter |

- **Result:** `Result<T, Error>`. On success: dimensionless scattering-to-extinction ratio, limited to [0, 1] after rounding.

- **Errors:**

  - `Error::InvalidInput { name, reason }`: an input is outside its limit. An input breaks a limit above, or an intermediate value or result is not finite. Zero extinction or an index equal to the medium makes the ratio undefined. Correct the input that `name` shows. Use the limits in the Inputs table.
  - `Error::NoValue { reason }`: the inputs are valid, but an intermediate value or the result is not finite. Use a smaller size parameter, a smaller index, or less extreme values.

- **Example:**

  ```rust
  use ricemath_mie::{Complex, work_len};
  use ricemath_mie::efficiency::single_scattering_albedo;
  let x = 1.0_f64; // size parameter, dimensionless
  let m = Complex::new(1.5, 0.01); // relative refractive index
  let mut work = vec![Complex::default(); work_len(x).unwrap()];
  println!("single_scattering_albedo = {}", single_scattering_albedo(x, m, &mut work).unwrap());
  ```

  Printed result:

  ```text
  single_scattering_albedo = 0.8810588793422717
  ```

- **Method:** Divides the scattering sum by the extinction sum.

### `mean_q_ext`

- **In plain words:** Tells you the mean efficiency for light removed from the beam by particles of different sizes. Use it when you have chosen sizes and their weights.

- **Call:**

  ```rust
  // use ricemath_mie::efficiency::mean_q_ext;
  pub fn mean_q_ext<T: Float>(
      xs: &[T],
      weights: &[T],
      m: Complex<T>,
      work: &mut [Complex<T>],
  ) -> Result<T, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `xs` | `&[T]` | dimensionless | nonempty slice of dimensionless size parameters | each must be finite and meet the `x` limit of [2^-20, 1e4] |
  | `weights` | `&[T]` | the unit of your quantity | slice with the same length as `xs` | finite nonnegative weights in any one common unit |
  | `m` | `Complex<T>` | dimensionless | relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000 |
  | `work` | `&mut [Complex<T>]` | none (scratch space) | writable complex temporary values | at least `work_len(max(xs))` elements |

- **Result:** `Result<T, Error>`. On success: dimensionless efficiency weighted by both the supplied weights and particle outline areas.

- **Errors:**

  - `Error::InvalidInput { name, reason }`: an input is outside its limit. An input breaks a limit above, or an intermediate value or result is not finite. All weights are zero. The function does not choose points or estimate integration error. Correct the input that `name` shows. Use the limits in the Inputs table.
  - `Error::NoValue { reason }`: the inputs are valid, but an intermediate value or the result is not finite. Use a smaller size parameter, a smaller index, or less extreme values.

- **Example:**

  ```rust
  use ricemath_mie::{Complex, work_len};
  use ricemath_mie::efficiency::mean_q_ext;
  let xs = [0.5_f64, 1.0, 1.5]; // size parameters
  let weights = [1.0, 2.0, 1.0]; // relative weights
  let m = Complex::new(1.5, 0.01);
  let mut work = vec![Complex::default(); work_len(1.5_f64).unwrap()];
  println!("mean_q_ext = {}", mean_q_ext(&xs, &weights, m, &mut work).unwrap());
  ```

  Printed result:

  ```text
  mean_q_ext = 0.5066952948571177
  ```

- **Method:** Sums efficiencies at the supplied quadrature points with area weights.

### `mean_q_sca`

- **In plain words:** Tells you the mean efficiency for light redirected by particles of different sizes. Use it when you have chosen sizes and their weights.

- **Call:**

  ```rust
  // use ricemath_mie::efficiency::mean_q_sca;
  pub fn mean_q_sca<T: Float>(
      xs: &[T],
      weights: &[T],
      m: Complex<T>,
      work: &mut [Complex<T>],
  ) -> Result<T, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `xs` | `&[T]` | dimensionless | nonempty slice of dimensionless size parameters | each must be finite and meet the `x` limit of [2^-20, 1e4] |
  | `weights` | `&[T]` | the unit of your quantity | slice with the same length as `xs` | finite nonnegative weights in any one common unit |
  | `m` | `Complex<T>` | dimensionless | relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000 |
  | `work` | `&mut [Complex<T>]` | none (scratch space) | writable complex temporary values | at least `work_len(max(xs))` elements |

- **Result:** `Result<T, Error>`. On success: dimensionless efficiency weighted by both the supplied weights and particle outline areas.

- **Errors:**

  - `Error::InvalidInput { name, reason }`: an input is outside its limit. An input breaks a limit above, or an intermediate value or result is not finite. All weights are zero. The function does not choose points or estimate integration error. Correct the input that `name` shows. Use the limits in the Inputs table.
  - `Error::NoValue { reason }`: the inputs are valid, but an intermediate value or the result is not finite. Use a smaller size parameter, a smaller index, or less extreme values.

- **Example:**

  ```rust
  use ricemath_mie::{Complex, work_len};
  use ricemath_mie::efficiency::mean_q_sca;
  let xs = [0.5_f64, 1.0, 1.5]; // size parameters
  let weights = [1.0, 2.0, 1.0]; // relative weights
  let m = Complex::new(1.5, 0.01);
  let mut work = vec![Complex::default(); work_len(1.5_f64).unwrap()];
  println!("mean_q_sca = {}", mean_q_sca(&xs, &weights, m, &mut work).unwrap());
  ```

  Printed result:

  ```text
  mean_q_sca = 0.46575944843284733
  ```

- **Method:** Sums efficiencies at the supplied quadrature points with area weights.

### `mean_q_abs`

- **In plain words:** Tells you the mean efficiency for light taken in by particles of different sizes. Use it when you have chosen sizes and their weights.

- **Call:**

  ```rust
  // use ricemath_mie::efficiency::mean_q_abs;
  pub fn mean_q_abs<T: Float>(
      xs: &[T],
      weights: &[T],
      m: Complex<T>,
      work: &mut [Complex<T>],
  ) -> Result<T, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `xs` | `&[T]` | dimensionless | nonempty slice of dimensionless size parameters | each must be finite and meet the `x` limit of [2^-20, 1e4] |
  | `weights` | `&[T]` | the unit of your quantity | slice with the same length as `xs` | finite nonnegative weights in any one common unit |
  | `m` | `Complex<T>` | dimensionless | relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000 |
  | `work` | `&mut [Complex<T>]` | none (scratch space) | writable complex temporary values | at least `work_len(max(xs))` elements |

- **Result:** `Result<T, Error>`. On success: dimensionless efficiency weighted by both the supplied weights and particle outline areas.

- **Errors:**

  - `Error::InvalidInput { name, reason }`: an input is outside its limit. An input breaks a limit above, or an intermediate value or result is not finite. All weights are zero. The function does not choose points or estimate integration error. Correct the input that `name` shows. Use the limits in the Inputs table.
  - `Error::NoValue { reason }`: the inputs are valid, but an intermediate value or the result is not finite. Use a smaller size parameter, a smaller index, or less extreme values.

- **Example:**

  ```rust
  use ricemath_mie::{Complex, work_len};
  use ricemath_mie::efficiency::mean_q_abs;
  let xs = [0.5_f64, 1.0, 1.5]; // size parameters
  let weights = [1.0, 2.0, 1.0]; // relative weights
  let m = Complex::new(1.5, 0.01);
  let mut work = vec![Complex::default(); work_len(1.5_f64).unwrap()];
  println!("mean_q_abs = {}", mean_q_abs(&xs, &weights, m, &mut work).unwrap());
  ```

  Printed result:

  ```text
  mean_q_abs = 0.04093584642427037
  ```

- **Method:** Sums efficiencies at the supplied quadrature points with area weights.

### `amplitude_s1`

- **In plain words:** Tells you the scattered wave strength and timing for light polarized perpendicular to the scattering plane. Use it at the direction you want to observe.

- **Call:**

  ```rust
  pub fn amplitude_s1<T: Float>(
      x: T,
      m: Complex<T>,
      mu: T,
      work: &mut [Complex<T>],
  ) -> Result<Complex<T>, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `T` | dimensionless | size parameter | finite, from `2^-20` to `1e4`, inclusive |
  | `m` | `Complex<T>` | dimensionless | relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000 |
  | `mu` | `T` | dimensionless | cosine of the scattering angle | finite, from -1 to 1, inclusive |
  | `work` | `&mut [Complex<T>]` | none (scratch space) | writable slice of complex temporary values | at least `work_len(x)` elements; initial values do not matter |

- **Result:** `Result<Complex<T>, Error>`. On success: a dimensionless complex amplitude.

- **Errors:**

  - `Error::InvalidInput { name, reason }`: an input is outside its limit. An input breaks a limit above, or an intermediate value or result is not finite. Correct the input that `name` shows. Use the limits in the Inputs table.
  - `Error::NoValue { reason }`: the inputs are valid, but an intermediate value or the result is not finite. Use a smaller size parameter, a smaller index, or less extreme values.

- **Example:**

  ```rust
  use ricemath_mie::{Complex, amplitude_s1, work_len};
  let x = 1.0_f64; // size parameter, dimensionless
  let m = Complex::new(1.5, 0.01); // relative refractive index
  let mut work = vec![Complex::default(); work_len(x).unwrap()];
  let mu = 0.0; // cosine of the scattering angle: 90 degrees
  println!("amplitude_s1 = {:?}", amplitude_s1(x, m, mu, &mut work).unwrap());
  ```

  Printed result:

  ```text
  amplitude_s1 = Complex { re: 0.05740328231728606, im: -0.2710329539845003 }
  ```

- **Method:** Sums the angular Mie series with angular recurrences.

### `amplitude_s2`

- **In plain words:** Tells you the scattered wave strength and timing for light polarized parallel to the scattering plane. Use it at the direction you want to observe.

- **Call:**

  ```rust
  pub fn amplitude_s2<T: Float>(
      x: T,
      m: Complex<T>,
      mu: T,
      work: &mut [Complex<T>],
  ) -> Result<Complex<T>, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `T` | dimensionless | size parameter | finite, from `2^-20` to `1e4`, inclusive |
  | `m` | `Complex<T>` | dimensionless | relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000 |
  | `mu` | `T` | dimensionless | cosine of the scattering angle | finite, from -1 to 1, inclusive |
  | `work` | `&mut [Complex<T>]` | none (scratch space) | writable slice of complex temporary values | at least `work_len(x)` elements; initial values do not matter |

- **Result:** `Result<Complex<T>, Error>`. On success: a dimensionless complex amplitude.

- **Errors:**

  - `Error::InvalidInput { name, reason }`: an input is outside its limit. An input breaks a limit above, or an intermediate value or result is not finite. Correct the input that `name` shows. Use the limits in the Inputs table.
  - `Error::NoValue { reason }`: the inputs are valid, but an intermediate value or the result is not finite. Use a smaller size parameter, a smaller index, or less extreme values.

- **Example:**

  ```rust
  use ricemath_mie::{Complex, amplitude_s2, work_len};
  let x = 1.0_f64; // size parameter, dimensionless
  let m = Complex::new(1.5, 0.01); // relative refractive index
  let mut work = vec![Complex::default(); work_len(x).unwrap()];
  let mu = 0.0; // cosine of the scattering angle: 90 degrees
  println!("amplitude_s2 = {:?}", amplitude_s2(x, m, mu, &mut work).unwrap());
  ```

  Printed result:

  ```text
  amplitude_s2 = Complex { re: 0.001695609691743747, im: -0.01672127915874972 }
  ```

- **Method:** Sums the angular Mie series with angular recurrences.

### `forward_amplitude`

- **In plain words:** Tells you the wave strength and timing straight ahead. Use it when you only need the forward direction.

- **Call:**

  ```rust
  // use ricemath_mie::amplitude::forward_amplitude;
  pub fn forward_amplitude<T: Float>(
      x: T,
      m: Complex<T>,
      work: &mut [Complex<T>],
  ) -> Result<Complex<T>, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `T` | dimensionless | size parameter | finite, from `2^-20` to `1e4`, inclusive |
  | `m` | `Complex<T>` | dimensionless | relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000 |
  | `work` | `&mut [Complex<T>]` | none (scratch space) | writable slice of complex temporary values | at least `work_len(x)` elements; initial values do not matter |

- **Result:** `Result<Complex<T>, Error>`. On success: dimensionless complex amplitude, equal to both S1 and S2 in the forward direction.

- **Errors:**

  - `Error::InvalidInput { name, reason }`: an input is outside its limit. An input breaks a limit above, or an intermediate value or result is not finite. Correct the input that `name` shows. Use the limits in the Inputs table.
  - `Error::NoValue { reason }`: the inputs are valid, but an intermediate value or the result is not finite. Use a smaller size parameter, a smaller index, or less extreme values.

- **Example:**

  ```rust
  use ricemath_mie::{Complex, work_len};
  use ricemath_mie::amplitude::forward_amplitude;
  let x = 1.0_f64; // size parameter, dimensionless
  let m = Complex::new(1.5, 0.01); // relative refractive index
  let mut work = vec![Complex::default(); work_len(x).unwrap()];
  println!("forward_amplitude = {:?}", forward_amplitude(x, m, &mut work).unwrap());
  ```

  Printed result:

  ```text
  forward_amplitude = Complex { re: 0.06061983387494299, im: -0.34403674364691084 }
  ```

- **Method:** Sums coefficient pairs from highest order to lowest order.

### `back_amplitude`

- **In plain words:** Tells you the wave strength and timing straight back toward the source. Use it when you only need the return direction.

- **Call:**

  ```rust
  // use ricemath_mie::amplitude::back_amplitude;
  pub fn back_amplitude<T: Float>(
      x: T,
      m: Complex<T>,
      work: &mut [Complex<T>],
  ) -> Result<Complex<T>, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `T` | dimensionless | size parameter | finite, from `2^-20` to `1e4`, inclusive |
  | `m` | `Complex<T>` | dimensionless | relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000 |
  | `work` | `&mut [Complex<T>]` | none (scratch space) | writable slice of complex temporary values | at least `work_len(x)` elements; initial values do not matter |

- **Result:** `Result<Complex<T>, Error>`. On success: dimensionless complex S1 amplitude; backward S2 has the opposite sign.

- **Errors:**

  - `Error::InvalidInput { name, reason }`: an input is outside its limit. An input breaks a limit above, or an intermediate value or result is not finite. Correct the input that `name` shows. Use the limits in the Inputs table.
  - `Error::NoValue { reason }`: the inputs are valid, but an intermediate value or the result is not finite. Use a smaller size parameter, a smaller index, or less extreme values.

- **Example:**

  ```rust
  use ricemath_mie::{Complex, work_len};
  use ricemath_mie::amplitude::back_amplitude;
  let x = 1.0_f64; // size parameter, dimensionless
  let m = Complex::new(1.5, 0.01); // relative refractive index
  let mut work = vec![Complex::default(); work_len(x).unwrap()];
  println!("back_amplitude = {:?}", back_amplitude(x, m, &mut work).unwrap());
  ```

  Printed result:

  ```text
  back_amplitude = Complex { re: 0.05442485303523353, im: -0.20796715026499213 }
  ```

- **Method:** Sums alternating coefficient differences from highest order to lowest order.

### `q_ext_optical_theorem`

- **In plain words:** Tells you the beam loss from the wave that travels straight ahead. Use it to connect forward wave strength with total light removal.

- **Call:**

  ```rust
  // use ricemath_mie::amplitude::q_ext_optical_theorem;
  pub fn q_ext_optical_theorem<T: Float>(
      x: T,
      m: Complex<T>,
      work: &mut [Complex<T>],
  ) -> Result<T, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `T` | dimensionless | size parameter | finite, from `2^-20` to `1e4`, inclusive |
  | `m` | `Complex<T>` | dimensionless | relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000 |
  | `work` | `&mut [Complex<T>]` | none (scratch space) | writable slice of complex temporary values | at least `work_len(x)` elements; initial values do not matter |

- **Result:** `Result<T, Error>`. On success: dimensionless extinction efficiency.

- **Errors:**

  - `Error::InvalidInput { name, reason }`: an input is outside its limit. An input breaks a limit above, or an intermediate value or result is not finite. Correct the input that `name` shows. Use the limits in the Inputs table.
  - `Error::NoValue { reason }`: the inputs are valid, but an intermediate value or the result is not finite. Use a smaller size parameter, a smaller index, or less extreme values.

- **Example:**

  ```rust
  use ricemath_mie::{Complex, work_len};
  use ricemath_mie::amplitude::q_ext_optical_theorem;
  let x = 1.0_f64; // size parameter, dimensionless
  let m = Complex::new(1.5, 0.01); // relative refractive index
  let mut work = vec![Complex::default(); work_len(x).unwrap()];
  println!("q_ext_optical_theorem = {}", q_ext_optical_theorem(x, m, &mut work).unwrap());
  ```

  Printed result:

  ```text
  q_ext_optical_theorem = 0.24247933549977196
  ```

- **Method:** Uses the real forward amplitude through the optical theorem, the relation between forward amplitude and extinction.

### `mueller_s11`

- **In plain words:** Tells you the scattered intensity factor for light with no preferred polarization. Use it to compare brightness at different angles.

- **Call:**

  ```rust
  pub fn mueller_s11<T: Float>(
      x: T,
      m: Complex<T>,
      mu: T,
      work: &mut [Complex<T>],
  ) -> Result<T, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `T` | dimensionless | size parameter | finite, from `2^-20` to `1e4`, inclusive |
  | `m` | `Complex<T>` | dimensionless | relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000 |
  | `mu` | `T` | dimensionless | cosine of the scattering angle | finite, from -1 to 1, inclusive |
  | `work` | `&mut [Complex<T>]` | none (scratch space) | writable slice of complex temporary values | at least `work_len(x)` elements; initial values do not matter |

- **Result:** `Result<T, Error>`. On success: dimensionless S11 intensity element.

- **Errors:**

  - `Error::InvalidInput { name, reason }`: an input is outside its limit. An input breaks a limit above, or an intermediate value or result is not finite. Correct the input that `name` shows. Use the limits in the Inputs table.
  - `Error::NoValue { reason }`: the inputs are valid, but an intermediate value or the result is not finite. Use a smaller size parameter, a smaller index, or less extreme values.

- **Example:**

  ```rust
  use ricemath_mie::{Complex, mueller_s11, work_len};
  let x = 1.0_f64; // size parameter, dimensionless
  let m = Complex::new(1.5, 0.01); // relative refractive index
  let mut work = vec![Complex::default(); work_len(x).unwrap()];
  let mu = 0.0; // cosine of the scattering angle: 90 degrees
  println!("mueller_s11 = {}", mueller_s11(x, m, mu, &mut work).unwrap());
  ```

  Printed result:

  ```text
  mueller_s11 = 0.03851823761764693
  ```

- **Method:** Averages the two squared amplitude moduli.

### `mueller_s12`

- **In plain words:** Tells you how two perpendicular linear polarizations differ in intensity. Use it as the S12 part of a polarization calculation.

- **Call:**

  ```rust
  pub fn mueller_s12<T: Float>(
      x: T,
      m: Complex<T>,
      mu: T,
      work: &mut [Complex<T>],
  ) -> Result<T, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `T` | dimensionless | size parameter | finite, from `2^-20` to `1e4`, inclusive |
  | `m` | `Complex<T>` | dimensionless | relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000 |
  | `mu` | `T` | dimensionless | cosine of the scattering angle | finite, from -1 to 1, inclusive |
  | `work` | `&mut [Complex<T>]` | none (scratch space) | writable slice of complex temporary values | at least `work_len(x)` elements; initial values do not matter |

- **Result:** `Result<T, Error>`. On success: dimensionless S12 element, with the S2 intensity minus the S1 intensity convention.

- **Errors:**

  - `Error::InvalidInput { name, reason }`: an input is outside its limit. An input breaks a limit above, or an intermediate value or result is not finite. Correct the input that `name` shows. Use the limits in the Inputs table.
  - `Error::NoValue { reason }`: the inputs are valid, but an intermediate value or the result is not finite. Use a smaller size parameter, a smaller index, or less extreme values.

- **Example:**

  ```rust
  use ricemath_mie::{Complex, mueller_s12, work_len};
  let x = 1.0_f64; // size parameter, dimensionless
  let m = Complex::new(1.5, 0.01); // relative refractive index
  let mut work = vec![Complex::default(); work_len(x).unwrap()];
  let mu = 0.0; // cosine of the scattering angle: 90 degrees
  println!("mueller_s12 = {}", mueller_s12(x, m, mu, &mut work).unwrap());
  ```

  Printed result:

  ```text
  mueller_s12 = -0.038235761348715355
  ```

- **Method:** Takes half the difference of the squared amplitude moduli.

### `mueller_s33`

- **In plain words:** Tells you how scattering keeps part of the relation between two polarization directions. Use it as the S33 part of a Mueller matrix.

- **Call:**

  ```rust
  pub fn mueller_s33<T: Float>(
      x: T,
      m: Complex<T>,
      mu: T,
      work: &mut [Complex<T>],
  ) -> Result<T, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `T` | dimensionless | size parameter | finite, from `2^-20` to `1e4`, inclusive |
  | `m` | `Complex<T>` | dimensionless | relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000 |
  | `mu` | `T` | dimensionless | cosine of the scattering angle | finite, from -1 to 1, inclusive |
  | `work` | `&mut [Complex<T>]` | none (scratch space) | writable slice of complex temporary values | at least `work_len(x)` elements; initial values do not matter |

- **Result:** `Result<T, Error>`. On success: dimensionless S33 element.

- **Errors:**

  - `Error::InvalidInput { name, reason }`: an input is outside its limit. An input breaks a limit above, or an intermediate value or result is not finite. Correct the input that `name` shows. Use the limits in the Inputs table.
  - `Error::NoValue { reason }`: the inputs are valid, but an intermediate value or the result is not finite. Use a smaller size parameter, a smaller index, or less extreme values.

- **Example:**

  ```rust
  use ricemath_mie::{Complex, mueller_s33, work_len};
  let x = 1.0_f64; // size parameter, dimensionless
  let m = Complex::new(1.5, 0.01); // relative refractive index
  let mut work = vec![Complex::default(); work_len(x).unwrap()];
  let mu = 0.0; // cosine of the scattering angle: 90 degrees
  println!("mueller_s33 = {}", mueller_s33(x, m, mu, &mut work).unwrap());
  ```

  Printed result:

  ```text
  mueller_s33 = 0.00462935124663049
  ```

- **Method:** Takes the real part of S2 times the conjugate of S1.

### `mueller_s34`

- **In plain words:** Tells you how scattering transfers between tilted linear and circular polarization. Use it as the S34 part of a Mueller matrix.

- **Call:**

  ```rust
  pub fn mueller_s34<T: Float>(
      x: T,
      m: Complex<T>,
      mu: T,
      work: &mut [Complex<T>],
  ) -> Result<T, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `T` | dimensionless | size parameter | finite, from `2^-20` to `1e4`, inclusive |
  | `m` | `Complex<T>` | dimensionless | relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000 |
  | `mu` | `T` | dimensionless | cosine of the scattering angle | finite, from -1 to 1, inclusive |
  | `work` | `&mut [Complex<T>]` | none (scratch space) | writable slice of complex temporary values | at least `work_len(x)` elements; initial values do not matter |

- **Result:** `Result<T, Error>`. On success: dimensionless S34 element, for time factor `exp(-i omega t)` and positive imaginary index for absorption.

- **Errors:**

  - `Error::InvalidInput { name, reason }`: an input is outside its limit. An input breaks a limit above, or an intermediate value or result is not finite. Correct the input that `name` shows. Use the limits in the Inputs table.
  - `Error::NoValue { reason }`: the inputs are valid, but an intermediate value or the result is not finite. Use a smaller size parameter, a smaller index, or less extreme values.

- **Example:**

  ```rust
  use ricemath_mie::{Complex, mueller_s34, work_len};
  let x = 1.0_f64; // size parameter, dimensionless
  let m = Complex::new(1.5, 0.01); // relative refractive index
  let mut work = vec![Complex::default(); work_len(x).unwrap()];
  let mu = 0.0; // cosine of the scattering angle: 90 degrees
  println!("mueller_s34 = {}", mueller_s34(x, m, mu, &mut work).unwrap());
  ```

  Printed result:

  ```text
  mueller_s34 = -0.000500290204697806
  ```

- **Method:** Takes the imaginary part of S2 times the conjugate of S1.

### `phase_function`

- **In plain words:** Tells you which directions scattered light is likely to take. Use it to compare directions without changing the total scattered power.

- **Call:**

  ```rust
  pub fn phase_function<T: Float>(
      x: T,
      m: Complex<T>,
      mu: T,
      work: &mut [Complex<T>],
  ) -> Result<T, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `T` | dimensionless | size parameter | finite, from `2^-20` to `1e4`, inclusive |
  | `m` | `Complex<T>` | dimensionless | relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000 |
  | `mu` | `T` | dimensionless | cosine of the scattering angle | finite, from -1 to 1, inclusive |
  | `work` | `&mut [Complex<T>]` | none (scratch space) | writable slice of complex temporary values | at least `work_len(x)` elements; initial values do not matter |

- **Result:** `Result<T, Error>`. On success: phase function in sr^-1, with integral 1 over all directions for unpolarized incident light.

- **Errors:**

  - `Error::InvalidInput { name, reason }`: an input is outside its limit. An input breaks a limit above, or an intermediate value or result is not finite. Zero scattering makes the function undefined. Correct the input that `name` shows. Use the limits in the Inputs table.
  - `Error::NoValue { reason }`: the inputs are valid, but an intermediate value or the result is not finite. Use a smaller size parameter, a smaller index, or less extreme values.

- **Example:**

  ```rust
  use ricemath_mie::{Complex, phase_function, work_len};
  let x = 1.0_f64; // size parameter, dimensionless
  let m = Complex::new(1.5, 0.01); // relative refractive index
  let mut work = vec![Complex::default(); work_len(x).unwrap()];
  let mu = 0.0; // cosine of the scattering angle: 90 degrees
  println!("phase_function = {}", phase_function(x, m, mu, &mut work).unwrap());
  ```

  Printed result:

  ```text
  phase_function = 0.05739008522806352
  ```

- **Method:** Divides angular intensity by the total scattering normalization.

### `linear_polarization`

- **In plain words:** Tells you how strongly scattered light prefers one linear polarization direction. Use it for light that starts with no preferred polarization.

- **Call:**

  ```rust
  pub fn linear_polarization<T: Float>(
      x: T,
      m: Complex<T>,
      mu: T,
      work: &mut [Complex<T>],
  ) -> Result<T, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `T` | dimensionless | size parameter | finite, from `2^-20` to `1e4`, inclusive |
  | `m` | `Complex<T>` | dimensionless | relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000 |
  | `mu` | `T` | dimensionless | cosine of the scattering angle | finite, from -1 to 1, inclusive |
  | `work` | `&mut [Complex<T>]` | none (scratch space) | writable slice of complex temporary values | at least `work_len(x)` elements; initial values do not matter |

- **Result:** `Result<T, Error>`. On success: dimensionless degree of linear polarization; positive values prefer the direction perpendicular to the scattering plane.

- **Errors:**

  - `Error::InvalidInput { name, reason }`: an input is outside its limit. An input breaks a limit above, or an intermediate value or result is not finite. Zero intensity makes polarization undefined. Correct the input that `name` shows. Use the limits in the Inputs table.
  - `Error::NoValue { reason }`: the inputs are valid, but an intermediate value or the result is not finite. Use a smaller size parameter, a smaller index, or less extreme values.

- **Example:**

  ```rust
  use ricemath_mie::{Complex, linear_polarization, work_len};
  let x = 1.0_f64; // size parameter, dimensionless
  let m = Complex::new(1.5, 0.01); // relative refractive index
  let mut work = vec![Complex::default(); work_len(x).unwrap()];
  let mu = 0.0; // cosine of the scattering angle: 90 degrees
  println!("linear_polarization = {}", linear_polarization(x, m, mu, &mut work).unwrap());
  ```

  Printed result:

  ```text
  linear_polarization = 0.9926664279987161
  ```

- **Method:** Divides the difference of the S1 and S2 intensities by their sum.

### `henyey_greenstein_phase`

- **In plain words:** Gives a simple estimate of the chance of scattering in a direction. Use it when you know the forward bias but do not need the full sphere calculation.

- **Call:**

  ```rust
  // use ricemath_mie::phase::henyey_greenstein_phase;
  pub fn henyey_greenstein_phase<T: Float>(g: T, mu: T) -> Result<T, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `g` | `T` | dimensionless | forward bias | finite and strictly between -1 and 1 |
  | `mu` | `T` | dimensionless | cosine of the scattering angle | finite, from -1 to 1, inclusive |

- **Result:** `Result<T, Error>`. On success: phase function in sr^-1, with integral 1 over all directions.

- **Errors:**

  - `Error::InvalidInput { name, reason }`: an input is outside its limit. An input breaks a limit above, or an intermediate value or result is not finite. Correct the input that `name` shows. Use the limits in the Inputs table.
  - `Error::NoValue { reason }`: the inputs are valid, but an intermediate value or the result is not finite. Use a smaller size parameter, a smaller index, or less extreme values.

- **Example:**

  ```rust
  use ricemath_mie::phase::henyey_greenstein_phase;
  let g = 0.5_f64; // mean cosine of the scattering angle
  let mu = 1.0; // forward direction
  println!("phase = {}", henyey_greenstein_phase(g, mu).unwrap());
  ```

  Printed result:

  ```text
  phase = 0.477464829275686
  ```

- **Method:** Evaluates the Henyey-Greenstein expression.

### `henyey_greenstein_sample`

- **In plain words:** Chooses a scattering direction from a random number and a forward bias. Use it to follow light through many scattering events.

- **Call:**

  ```rust
  // use ricemath_mie::phase::henyey_greenstein_sample;
  pub fn henyey_greenstein_sample<T: Float>(g: T, u: T) -> Result<T, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `g` | `T` | dimensionless | forward bias | finite and strictly between -1 and 1 |
  | `u` | `T` | dimensionless | uniform sample | finite, from 0 to 1, inclusive |

- **Result:** `Result<T, Error>`. On success: dimensionless scattering-angle cosine; sample a separate uniform azimuth to obtain a full direction.

- **Errors:**

  - `Error::InvalidInput { name, reason }`: an input is outside its limit. An input breaks a limit above, or an intermediate value or result is not finite. Correct the input that `name` shows. Use the limits in the Inputs table.
  - `Error::NoValue { reason }`: the inputs are valid, but an intermediate value or the result is not finite. Use a smaller size parameter, a smaller index, or less extreme values.

- **Example:**

  ```rust
  use ricemath_mie::phase::henyey_greenstein_sample;
  let g = 0.5_f64;
  let u = 0.25; // uniform number in [0, 1]
  println!("mu = {}", henyey_greenstein_sample(g, u).unwrap());
  ```

  Printed result:

  ```text
  mu = 0.25
  ```

- **Method:** Inverts the cumulative Henyey-Greenstein distribution with a small-bias expansion when the bias modulus is below 0.001.

### `rayleigh_phase`

- **In plain words:** Gives the relative chance of each direction for scattering by a very small sphere. Use it for light that starts with no preferred polarization.

- **Call:**

  ```rust
  // use ricemath_mie::phase::rayleigh_phase;
  pub fn rayleigh_phase<T: Float>(mu: T) -> Result<T, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `mu` | `T` | dimensionless | cosine of the scattering angle | finite, from -1 to 1, inclusive |

- **Result:** `Result<T, Error>`. On success: phase function in sr^-1, with integral 1 over all directions.

- **Errors:**

  - `Error::InvalidInput { name, reason }`: an input is outside its limit. An input breaks a limit above, or an intermediate value or result is not finite. Correct the input that `name` shows. Use the limits in the Inputs table.
  - `Error::NoValue { reason }`: the inputs are valid, but an intermediate value or the result is not finite. Use a smaller size parameter, a smaller index, or less extreme values.

- **Example:**

  ```rust
  use ricemath_mie::phase::rayleigh_phase;
  let mu = 0.0_f64; // cosine of the scattering angle
  println!("phase = {}", rayleigh_phase(mu).unwrap());
  ```

  Printed result:

  ```text
  phase = 0.05968310365946075
  ```

- **Method:** Evaluates the Rayleigh angular expression.

### `rayleigh_phase_sample`

- **In plain words:** Chooses a scattering direction for a very small sphere from a random number. Use it to follow light through many small-particle scattering events.

- **Call:**

  ```rust
  // use ricemath_mie::phase::rayleigh_phase_sample;
  pub fn rayleigh_phase_sample<T: Float>(u: T) -> Result<T, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `u` | `T` | dimensionless | uniform sample | finite, from 0 to 1, inclusive |

- **Result:** `Result<T, Error>`. On success: dimensionless scattering-angle cosine; sample a separate uniform azimuth to obtain a full direction.

- **Errors:**

  - `Error::InvalidInput { name, reason }`: an input is outside its limit. An input breaks a limit above, or an intermediate value or result is not finite. Correct the input that `name` shows. Use the limits in the Inputs table.
  - `Error::NoValue { reason }`: the inputs are valid, but an intermediate value or the result is not finite. Use a smaller size parameter, a smaller index, or less extreme values.

- **Example:**

  ```rust
  use ricemath_mie::phase::rayleigh_phase_sample;
  let u = 0.25_f64; // uniform number in [0, 1]
  println!("mu = {}", rayleigh_phase_sample(u).unwrap());
  ```

  Printed result:

  ```text
  mu = -0.5960716379833215
  ```

- **Method:** Solves the cubic inverse of the cumulative Rayleigh distribution.

### `rayleigh_q_sca`

- **In plain words:** Estimates how much light a very small sphere redirects. Use it when the sphere is much smaller than the wavelength.

- **Call:**

  ```rust
  pub fn rayleigh_q_sca<T: Float>(x: T, m: Complex<T>) -> Result<T, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `T` | dimensionless | size parameter | finite and greater than 0; no upper input limit |
  | `m` | `Complex<T>` | dimensionless | relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000 |

- **Result:** `Result<T, Error>`. On success: dimensionless scattering efficiency. Small-size validity is not checked. No work slice is needed.

- **Errors:**

  - `Error::InvalidInput { name, reason }`: an input is outside its limit. An input breaks a limit above, or an intermediate value or result is not finite. A zero denominator in the small-sphere response also gives no value. Correct the input that `name` shows. Use the limits in the Inputs table.
  - `Error::NoValue { reason }`: the inputs are valid, but an intermediate value or the result is not finite. Use a smaller size parameter, a smaller index, or less extreme values.

- **Example:**

  ```rust
  use ricemath_mie::{Complex, rayleigh_q_sca};
  let x = 0.01_f64; // size parameter
  let m = Complex::new(1.5, 0.01); // relative refractive index
  println!("rayleigh_q_sca = {}", rayleigh_q_sca(x, m).unwrap());
  ```

  Printed result:

  ```text
  rayleigh_q_sca = 0.0000000023077583311098966
  ```

- **Method:** Uses the Rayleigh dipole expression.

### `rayleigh_q_abs`

- **In plain words:** Estimates how much light energy a very small sphere takes in. Use it to estimate heating in the small-sphere limit.

- **Call:**

  ```rust
  pub fn rayleigh_q_abs<T: Float>(x: T, m: Complex<T>) -> Result<T, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `T` | dimensionless | size parameter | finite and greater than 0; no upper input limit |
  | `m` | `Complex<T>` | dimensionless | relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000 |

- **Result:** `Result<T, Error>`. On success: dimensionless absorption efficiency. Small-size validity is not checked. No work slice is needed.

- **Errors:**

  - `Error::InvalidInput { name, reason }`: an input is outside its limit. An input breaks a limit above, or an intermediate value or result is not finite. A zero denominator in the small-sphere response also gives no value. Correct the input that `name` shows. Use the limits in the Inputs table.
  - `Error::NoValue { reason }`: the inputs are valid, but an intermediate value or the result is not finite. Use a smaller size parameter, a smaller index, or less extreme values.

- **Example:**

  ```rust
  use ricemath_mie::{Complex, rayleigh_q_abs};
  let x = 0.01_f64; // size parameter
  let m = Complex::new(1.5, 0.01); // relative refractive index
  println!("rayleigh_q_abs = {}", rayleigh_q_abs(x, m).unwrap());
  ```

  Printed result:

  ```text
  rayleigh_q_abs = 0.00019930740665116087
  ```

- **Method:** Uses the imaginary part of the Rayleigh dipole response.

### `rayleigh_q_ext`

- **In plain words:** Estimates how much light a very small sphere removes from a beam. Use it when a small-sphere estimate is sufficient.

- **Call:**

  ```rust
  pub fn rayleigh_q_ext<T: Float>(x: T, m: Complex<T>) -> Result<T, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `T` | dimensionless | size parameter | finite and greater than 0; no upper input limit |
  | `m` | `Complex<T>` | dimensionless | relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000 |

- **Result:** `Result<T, Error>`. On success: dimensionless extinction efficiency. Small-size validity is not checked. No work slice is needed.

- **Errors:**

  - `Error::InvalidInput { name, reason }`: an input is outside its limit. An input breaks a limit above, or an intermediate value or result is not finite. A zero denominator in the small-sphere response also gives no value. Correct the input that `name` shows. Use the limits in the Inputs table.
  - `Error::NoValue { reason }`: the inputs are valid, but an intermediate value or the result is not finite. Use a smaller size parameter, a smaller index, or less extreme values.

- **Example:**

  ```rust
  use ricemath_mie::{Complex, rayleigh_q_ext};
  let x = 0.01_f64; // size parameter
  let m = Complex::new(1.5, 0.01); // relative refractive index
  println!("rayleigh_q_ext = {}", rayleigh_q_ext(x, m).unwrap());
  ```

  Printed result:

  ```text
  rayleigh_q_ext = 0.00019930971440949199
  ```

- **Method:** Adds the Rayleigh scattering and absorption expressions.

### `rayleigh_q_back`

- **In plain words:** Estimates how much light a very small sphere returns toward its source. Use it for a simple return-signal calculation.

- **Call:**

  ```rust
  // use ricemath_mie::rayleigh::rayleigh_q_back;
  pub fn rayleigh_q_back<T: Float>(x: T, m: Complex<T>) -> Result<T, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `T` | dimensionless | size parameter | finite and greater than 0; no upper input limit |
  | `m` | `Complex<T>` | dimensionless | relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000 |

- **Result:** `Result<T, Error>`. On success: dimensionless backscattering efficiency with the same convention as q_back. Small-size validity is not checked. No work slice is needed.

- **Errors:**

  - `Error::InvalidInput { name, reason }`: an input is outside its limit. An input breaks a limit above, or an intermediate value or result is not finite. A zero denominator in the small-sphere response also gives no value. Correct the input that `name` shows. Use the limits in the Inputs table.
  - `Error::NoValue { reason }`: the inputs are valid, but an intermediate value or the result is not finite. Use a smaller size parameter, a smaller index, or less extreme values.

- **Example:**

  ```rust
  use ricemath_mie::{Complex};
  use ricemath_mie::rayleigh::rayleigh_q_back;
  let x = 0.01_f64; // size parameter
  let m = Complex::new(1.5, 0.01); // relative refractive index
  println!("rayleigh_q_back = {}", rayleigh_q_back(x, m).unwrap());
  ```

  Printed result:

  ```text
  rayleigh_q_back = 0.0000000034616374966648447
  ```

- **Method:** Uses the backward Rayleigh dipole expression.

### `rayleigh_q_ext_second_order`

- **In plain words:** Estimates beam loss with a correction to the simplest small-sphere model. Use it when you need that extra small-size correction.

- **Call:**

  ```rust
  // use ricemath_mie::rayleigh::rayleigh_q_ext_second_order;
  pub fn rayleigh_q_ext_second_order<T: Float>(x: T, m: Complex<T>) -> Result<T, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `T` | dimensionless | size parameter | finite and greater than 0; no upper input limit |
  | `m` | `Complex<T>` | dimensionless | relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000 |

- **Result:** `Result<T, Error>`. On success: dimensionless corrected extinction efficiency. Small-size validity is not checked. No work slice is needed.

- **Errors:**

  - `Error::InvalidInput { name, reason }`: an input is outside its limit. An input breaks a limit above, or an intermediate value or result is not finite. A zero denominator in the small-sphere response also gives no value. Correct the input that `name` shows. Use the limits in the Inputs table.
  - `Error::NoValue { reason }`: the inputs are valid, but an intermediate value or the result is not finite. Use a smaller size parameter, a smaller index, or less extreme values.

- **Example:**

  ```rust
  use ricemath_mie::{Complex};
  use ricemath_mie::rayleigh::rayleigh_q_ext_second_order;
  let x = 0.01_f64; // size parameter
  let m = Complex::new(1.5, 0.01); // relative refractive index
  println!("rayleigh_q_ext_second_order = {}", rayleigh_q_ext_second_order(x, m).unwrap());
  ```

  Printed result:

  ```text
  rayleigh_q_ext_second_order = 0.0001993208844601053
  ```

- **Method:** Applies the second-order Rayleigh extinction expression.

### `anomalous_diffraction_q_ext`

- **In plain words:** Estimates how much light a large sphere removes from the beam. Use it when the particle index is close to the medium index.

- **Call:**

  ```rust
  // use ricemath_mie::efficiency::anomalous_diffraction_q_ext;
  pub fn anomalous_diffraction_q_ext<T: Float>(x: T, m: Complex<T>) -> Result<T, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `T` | dimensionless | size parameter | finite and greater than 0; no upper input limit |
  | `m` | `Complex<T>` | dimensionless | relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000 |

- **Result:** `Result<T, Error>`. On success: dimensionless efficiency. The approximation needs x much greater than 1 and an index close to 1; these conditions are not checked.

- **Errors:**

  - `Error::InvalidInput { name, reason }`: an input is outside its limit. An input breaks a limit above, or an intermediate value or result is not finite. Correct the input that `name` shows. Use the limits in the Inputs table.
  - `Error::NoValue { reason }`: the inputs are valid, but an intermediate value or the result is not finite. Use a smaller size parameter, a smaller index, or less extreme values.

- **Example:**

  ```rust
  use ricemath_mie::{Complex};
  use ricemath_mie::efficiency::anomalous_diffraction_q_ext;
  let x = 20.0_f64; // size parameter
  let m = Complex::new(1.05, 0.01); // relative refractive index
  println!("anomalous_diffraction_q_ext = {}", anomalous_diffraction_q_ext(x, m).unwrap());
  ```

  Printed result:

  ```text
  anomalous_diffraction_q_ext = 1.6303063291265127
  ```

- **Method:** Evaluates the anomalous diffraction expression with a series near zero.

### `anomalous_diffraction_q_abs`

- **In plain words:** Estimates how much light a large sphere takes in. Use it when the particle index is close to the medium index.

- **Call:**

  ```rust
  // use ricemath_mie::efficiency::anomalous_diffraction_q_abs;
  pub fn anomalous_diffraction_q_abs<T: Float>(x: T, m: Complex<T>) -> Result<T, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `T` | dimensionless | size parameter | finite and greater than 0; no upper input limit |
  | `m` | `Complex<T>` | dimensionless | relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000 |

- **Result:** `Result<T, Error>`. On success: dimensionless efficiency. The approximation needs x much greater than 1 and an index close to 1; these conditions are not checked.

- **Errors:**

  - `Error::InvalidInput { name, reason }`: an input is outside its limit. An input breaks a limit above, or an intermediate value or result is not finite. Correct the input that `name` shows. Use the limits in the Inputs table.
  - `Error::NoValue { reason }`: the inputs are valid, but an intermediate value or the result is not finite. Use a smaller size parameter, a smaller index, or less extreme values.

- **Example:**

  ```rust
  use ricemath_mie::{Complex};
  use ricemath_mie::efficiency::anomalous_diffraction_q_abs;
  let x = 20.0_f64; // size parameter
  let m = Complex::new(1.05, 0.01); // relative refractive index
  println!("anomalous_diffraction_q_abs = {}", anomalous_diffraction_q_abs(x, m).unwrap());
  ```

  Printed result:

  ```text
  anomalous_diffraction_q_abs = 0.40247542315937146
  ```

- **Method:** Evaluates the anomalous diffraction expression with a series near zero.

### `size_parameter`

- **In plain words:** Compares the particle size with the light wavelength in its surroundings. Use it to turn measured lengths into the input for scattering functions.

- **Call:**

  ```rust
  pub fn size_parameter<T: Float>(radius: T, wavelength: T, n_medium: T) -> Result<T, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `radius` | `T` | your length unit | particle radius in your chosen length unit | finite and greater than 0 |
  | `wavelength` | `T` | your length unit | vacuum wavelength in the same length unit as radius | finite and greater than 0 |
  | `n_medium` | `T` | dimensionless | real index of the surrounding medium | finite and greater than 0 |

- **Result:** `Result<T, Error>`. On success: dimensionless size parameter; the result is not restricted to the Mie input range.

- **Errors:**

  - `Error::InvalidInput { name, reason }`: an input is outside its limit. An input breaks a limit above, or an intermediate value or result is not finite. Correct the input that `name` shows. Use the limits in the Inputs table.
  - `Error::NoValue { reason }`: the inputs are valid, but an intermediate value or the result is not finite. Use a smaller size parameter, a smaller index, or less extreme values.

- **Example:**

  ```rust
  use ricemath_mie::{size_parameter};
  let radius = 100e-9_f64; // metres
  let wavelength = 550e-9; // vacuum wavelength, metres
  println!("x = {}", size_parameter(radius, wavelength, 1.0).unwrap());
  ```

  Printed result:

  ```text
  x = 1.1423973285781066
  ```

- **Method:** Multiplies radius by two pi and medium index, then divides by vacuum wavelength.

### `relative_index`

- **In plain words:** Compares the optical material of the particle with its surroundings. Use it before a scattering call when you have the particle and medium indices.

- **Call:**

  ```rust
  pub fn relative_index<T: Float>(m_particle: Complex<T>, n_medium: T) -> Result<Complex<T>, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `m_particle` | `Complex<T>` | dimensionless | particle complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000 |
  | `n_medium` | `T` | dimensionless | real index of the surrounding medium | finite and greater than 0 |

- **Result:** `Result<Complex<T>, Error>`. On success: dimensionless complex relative index; its modulus is not capped, so check its range before a Mie call.

- **Errors:**

  - `Error::InvalidInput { name, reason }`: an input is outside its limit. An input breaks a limit above, or an intermediate value or result is not finite. Correct the input that `name` shows. Use the limits in the Inputs table.
  - `Error::NoValue { reason }`: the inputs are valid, but an intermediate value or the result is not finite. Use a smaller size parameter, a smaller index, or less extreme values.

- **Example:**

  ```rust
  use ricemath_mie::{Complex, relative_index};
  let particle = Complex::new(1.5, 0.01);
  let n_medium = 1.33_f64;
  println!("m = {:?}", relative_index(particle, n_medium).unwrap());
  ```

  Printed result:

  ```text
  m = Complex { re: 1.1278195488721805, im: 0.007518796992481203 }
  ```

- **Method:** Divides each particle-index part by the real medium index.

### `cross_section`

- **In plain words:** Turns an efficiency into an effective area. Use it to calculate how strongly one particle affects the light beam.

- **Call:**

  ```rust
  pub fn cross_section<T: Float>(q: T, radius: T) -> Result<T, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `q` | `T` | dimensionless | efficiency | finite and at least 0 |
  | `radius` | `T` | your length unit | particle radius in your chosen length unit | finite and greater than 0 |

- **Result:** `Result<T, Error>`. On success: effective area in your length unit squared.

- **Errors:**

  - `Error::InvalidInput { name, reason }`: an input is outside its limit. An input breaks a limit above, or an intermediate value or result is not finite. Correct the input that `name` shows. Use the limits in the Inputs table.
  - `Error::NoValue { reason }`: the inputs are valid, but an intermediate value or the result is not finite. Use a smaller size parameter, a smaller index, or less extreme values.

- **Example:**

  ```rust
  use ricemath_mie::{cross_section};
  let q = 2.0_f64; // efficiency
  let radius = 100e-9; // metres
  println!("area = {} m^2", cross_section(q, radius).unwrap());
  ```

  Printed result:

  ```text
  area = 0.00000000000006283185307179586 m^2
  ```

- **Method:** Multiplies efficiency by the circular outline area.

### `radius_from_size_parameter`

- **In plain words:** Tells you the particle radius for a chosen optical size. Use it when you know the wavelength and surrounding material.

- **Call:**

  ```rust
  // use ricemath_mie::physical::radius_from_size_parameter;
  pub fn radius_from_size_parameter<T: Float>(x: T, wavelength: T, n_medium: T) -> Result<T, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `T` | dimensionless | size parameter | finite and greater than 0; no upper input limit |
  | `wavelength` | `T` | your length unit | vacuum wavelength in the same length unit as radius | finite and greater than 0 |
  | `n_medium` | `T` | dimensionless | real index of the surrounding medium | finite and greater than 0 |

- **Result:** `Result<T, Error>`. On success: radius in the wavelength length unit; no Mie size-range check is applied.

- **Errors:**

  - `Error::InvalidInput { name, reason }`: an input is outside its limit. An input breaks a limit above, or an intermediate value or result is not finite. Correct the input that `name` shows. Use the limits in the Inputs table.
  - `Error::NoValue { reason }`: the inputs are valid, but an intermediate value or the result is not finite. Use a smaller size parameter, a smaller index, or less extreme values.

- **Example:**

  ```rust
  use ricemath_mie::physical::radius_from_size_parameter;
  let x = 1.14_f64;
  let wavelength = 550e-9; // metres
  println!("radius = {} m", radius_from_size_parameter(x, wavelength, 1.0).unwrap());
  ```

  Printed result:

  ```text
  radius = 0.00000009979014931861837 m
  ```

- **Method:** Inverts the size-parameter definition for radius.

### `wavelength_from_size_parameter`

- **In plain words:** Tells you which vacuum wavelength gives a chosen optical size. Use it to choose light for a particle of known radius.

- **Call:**

  ```rust
  // use ricemath_mie::physical::wavelength_from_size_parameter;
  pub fn wavelength_from_size_parameter<T: Float>(x: T, radius: T, n_medium: T) -> Result<T, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `T` | dimensionless | size parameter | finite and greater than 0; no upper input limit |
  | `radius` | `T` | your length unit | particle radius in your chosen length unit | finite and greater than 0 |
  | `n_medium` | `T` | dimensionless | real index of the surrounding medium | finite and greater than 0 |

- **Result:** `Result<T, Error>`. On success: vacuum wavelength in the radius length unit; no Mie size-range check is applied.

- **Errors:**

  - `Error::InvalidInput { name, reason }`: an input is outside its limit. An input breaks a limit above, or an intermediate value or result is not finite. Correct the input that `name` shows. Use the limits in the Inputs table.
  - `Error::NoValue { reason }`: the inputs are valid, but an intermediate value or the result is not finite. Use a smaller size parameter, a smaller index, or less extreme values.

- **Example:**

  ```rust
  use ricemath_mie::physical::wavelength_from_size_parameter;
  let x = 1.14_f64;
  let radius = 100e-9; // metres
  println!("wavelength = {} m", wavelength_from_size_parameter(x, radius, 1.0).unwrap());
  ```

  Printed result:

  ```text
  wavelength = 0.0000005511566058929462 m
  ```

- **Method:** Inverts the size-parameter definition for wavelength.

### `efficiency_from_cross_section`

- **In plain words:** Turns an effective area into an efficiency. Use it to compare results for particles with different radii.

- **Call:**

  ```rust
  // use ricemath_mie::physical::efficiency_from_cross_section;
  pub fn efficiency_from_cross_section<T: Float>(c: T, radius: T) -> Result<T, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `c` | `T` | your length unit | cross section in the radius length unit squared | finite and at least 0 |
  | `radius` | `T` | your length unit | particle radius in your chosen length unit | finite and greater than 0 |

- **Result:** `Result<T, Error>`. On success: dimensionless efficiency.

- **Errors:**

  - `Error::InvalidInput { name, reason }`: an input is outside its limit. An input breaks a limit above, or an intermediate value or result is not finite. Correct the input that `name` shows. Use the limits in the Inputs table.
  - `Error::NoValue { reason }`: the inputs are valid, but an intermediate value or the result is not finite. Use a smaller size parameter, a smaller index, or less extreme values.

- **Example:**

  ```rust
  use ricemath_mie::physical::efficiency_from_cross_section;
  let area = 6.28e-14_f64; // square metres
  let radius = 100e-9; // metres
  println!("q = {}", efficiency_from_cross_section(area, radius).unwrap());
  ```

  Printed result:

  ```text
  q = 1.9989860852342056
  ```

- **Method:** Divides cross section by the circular outline area.

### `mass_extinction_coefficient`

- **In plain words:** Tells you the beam loss per unit mass of particles. Use it when your particle amount is given as a mass.

- **Call:**

  ```rust
  // use ricemath_mie::physical::mass_extinction_coefficient;
  pub fn mass_extinction_coefficient<T: Float>(q_ext: T, radius: T, density: T) -> Result<T, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `q_ext` | `T` | dimensionless | extinction efficiency | finite and at least 0 |
  | `radius` | `T` | your length unit | particle radius in your chosen length unit | finite and greater than 0 |
  | `density` | `T` | the unit of your quantity | particle material mass per volume in units consistent with radius | finite and greater than 0 |

- **Result:** `Result<T, Error>`. On success: area per mass; metres and kg/m^3 give m^2/kg.

- **Errors:**

  - `Error::InvalidInput { name, reason }`: an input is outside its limit. An input breaks a limit above, or an intermediate value or result is not finite. Correct the input that `name` shows. Use the limits in the Inputs table.
  - `Error::NoValue { reason }`: the inputs are valid, but an intermediate value or the result is not finite. Use a smaller size parameter, a smaller index, or less extreme values.

- **Example:**

  ```rust
  use ricemath_mie::physical::mass_extinction_coefficient;
  let q = 2.0_f64;
  let radius = 100e-9; // metres
  let density = 2000.0; // kg per cubic metre
  println!("coefficient = {} m^2/kg", mass_extinction_coefficient(q, radius, density).unwrap());
  ```

  Printed result:

  ```text
  coefficient = 7500.000000000001 m^2/kg
  ```

- **Method:** Divides three times extinction efficiency by four times density and radius.

### `Complex::new`

- **In plain words:** Builds a complex number from its two parts. Use it for a material that can absorb light.

- **Call:**

  ```rust
  impl<T: Float> Complex<T> {
      pub const fn new(re: T, im: T) -> Self { /* ... */ }
  }
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | `T` | the unit of your quantity | real and imaginary parts in the same unit | any values are accepted |
  | `im` | `T` | the unit of your quantity | real and imaginary parts in the same unit | any values are accepted |

- **Result:** `Self`. A complex number with the supplied parts.

- **Errors:**

  - None. This function returns no `Error`. No input validation or Error return; nonfinite inputs or overflow can give nonfinite values.

- **Example:**

  ```rust
  use ricemath_mie::{Complex};
  let z = Complex::new(1.5_f64, 0.01);
  println!("{z:?}");
  ```

  Printed result:

  ```text
  Complex { re: 1.5, im: 0.01 }
  ```

- **Method:** Stores the two parts unchanged.

### `Complex::real`

- **In plain words:** Builds a complex number with no imaginary part. Use it for a material that does not absorb light.

- **Call:**

  ```rust
  impl<T: Float> Complex<T> {
      pub fn real(re: T) -> Self { /* ... */ }
  }
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | `T` | see meaning | real part in your chosen unit | any value is accepted |

- **Result:** `Self`. A complex number with imaginary part zero.

- **Errors:**

  - None. This function returns no `Error`. No input validation or Error return; nonfinite inputs or overflow can give nonfinite values.

- **Example:**

  ```rust
  use ricemath_mie::{Complex};
  let z = Complex::real(2.5_f64);
  println!("{z:?}");
  ```

  Printed result:

  ```text
  Complex { re: 2.5, im: 0.0 }
  ```

- **Method:** Stores the real part and zero.

### `Complex::conj`

- **In plain words:** Reverses the sign of the imaginary part. Use it to combine wave amplitudes in intensity calculations.

- **Call:**

  ```rust
  impl<T: Float> Complex<T> {
      pub fn conj(self) -> Self { /* ... */ }
  }
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `self` | `Complex<T>` | the unit of your quantity | a complex number | any component values are accepted; units depend on the value you represent |

- **Result:** `Self`. Complex conjugate in the input unit.

- **Errors:**

  - None. This function returns no `Error`. No input validation or Error return; nonfinite inputs or overflow can give nonfinite values.

- **Example:**

  ```rust
  use ricemath_mie::{Complex};
  let z = Complex::new(3.0_f64, 4.0);
  println!("{:?}", z.conj());
  ```

  Printed result:

  ```text
  Complex { re: 3.0, im: -4.0 }
  ```

- **Method:** Negates the imaginary part.

### `Complex::norm_sqr`

- **In plain words:** Tells you the squared size of a complex number. Use it to get intensity from a wave amplitude.

- **Call:**

  ```rust
  impl<T: Float> Complex<T> {
      pub fn norm_sqr(self) -> T { /* ... */ }
  }
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `self` | `Complex<T>` | the unit of your quantity | a complex number | any component values are accepted; units depend on the value you represent |

- **Result:** `T`. Squared modulus in the input unit squared; large parts can overflow.

- **Errors:**

  - None. This function returns no `Error`. No input validation or Error return; nonfinite inputs or overflow can give nonfinite values.

- **Example:**

  ```rust
  use ricemath_mie::{Complex};
  let z = Complex::new(3.0_f64, 4.0);
  println!("{}", z.norm_sqr());
  ```

  Printed result:

  ```text
  25
  ```

- **Method:** Adds the squares of the two parts.

### `Complex::abs`

- **In plain words:** Tells you the size of a complex number. Use it to check how large an index or amplitude is.

- **Call:**

  ```rust
  impl<T: Float> Complex<T> {
      pub fn abs(self) -> T { /* ... */ }
  }
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `self` | `Complex<T>` | the unit of your quantity | a complex number | any component values are accepted; units depend on the value you represent |

- **Result:** `T`. Nonnegative modulus in the input unit.

- **Errors:**

  - None. This function returns no `Error`. No input validation or Error return; nonfinite inputs or overflow can give nonfinite values.

- **Example:**

  ```rust
  use ricemath_mie::{Complex};
  let z = Complex::new(3.0_f64, 4.0);
  println!("{}", z.abs());
  ```

  Printed result:

  ```text
  5
  ```

- **Method:** Uses hypot to avoid overflow from squaring each part.

### `Complex::scale`

- **In plain words:** Changes the size of a complex number by a real factor. Use it to adjust both parts by the same amount.

- **Call:**

  ```rust
  impl<T: Float> Complex<T> {
      pub fn scale(self, s: T) -> Self { /* ... */ }
  }
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `self` | `Complex<T>` | the unit of your quantity | a complex number | any component values are accepted; units depend on the value you represent |
  | `s` | `T` | the unit of your quantity | real multiplier | any value is accepted; units multiply with the input units |

- **Result:** `Self`. The scaled complex number.

- **Errors:**

  - None. This function returns no `Error`. No input validation or Error return; nonfinite inputs or overflow can give nonfinite values.

- **Example:**

  ```rust
  use ricemath_mie::{Complex};
  let z = Complex::new(3.0_f64, 4.0);
  println!("{:?}", z.scale(2.0));
  ```

  Printed result:

  ```text
  Complex { re: 6.0, im: 8.0 }
  ```

- **Method:** Multiplies each part by the real factor.

### `Complex::is_finite`

- **In plain words:** Checks whether both parts are ordinary finite numbers. Use it before you accept a complex result.

- **Call:**

  ```rust
  impl<T: Float> Complex<T> {
      pub fn is_finite(self) -> bool { /* ... */ }
  }
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `self` | `Complex<T>` | the unit of your quantity | a complex number | any component values are accepted; units depend on the value you represent |

- **Result:** `bool`. A Boolean: true only when both parts are finite.

- **Errors:**

  - None. This function returns no `Error`. Never returns an error; reports false for a nonfinite part.

- **Example:**

  ```rust
  use ricemath_mie::{Complex};
  let z = Complex::new(3.0_f64, 4.0);
  println!("{}", z.is_finite());
  ```

  Printed result:

  ```text
  true
  ```

- **Method:** Tests both components for finiteness.

### `Float::from_f64`

- **In plain words:** Converts a double-precision value to the number type in use. Use it to make a constant for either precision.

- **Call:**

  ```rust
  trait Float {
      fn from_f64(v: f64) -> Self;
  }
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `v` | `f64` | the unit of your quantity | f64 value in any unit | any value is accepted |

- **Result:** `Self`. Value in the target type and input unit; conversion to f32 can round or overflow.

- **Errors:**

  - None. This function returns no `Error`. No input validation or Error return; nonfinite inputs or overflow can give nonfinite values.

- **Example:**

  ```rust
  use ricemath_mie::{Float};
  let v = <f32 as Float>::from_f64(0.1);
  println!("{v:?}");
  ```

  Printed result:

  ```text
  0.1
  ```

- **Method:** Rounds to nearest with ties to even for f32 and preserves f64.

### `Float::to_f64`

- **In plain words:** Converts a value to double precision. Use it when an interface needs f64.

- **Call:**

  ```rust
  trait Float {
      fn to_f64(self) -> f64;
  }
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `self` | `T` | the unit of your quantity | a floating point value | any value is accepted; units follow your quantity |

- **Result:** `f64`. Exact f64 representation in the input unit for finite f32 and f64 values.

- **Errors:**

  - None. This function returns no `Error`. No input validation or Error return; nonfinite inputs or overflow can give nonfinite values.

- **Example:**

  ```rust
  use ricemath_mie::{Float};
  let v = Float::to_f64(0.1_f32);
  println!("{v:?}");
  ```

  Printed result:

  ```text
  0.10000000149011612
  ```

- **Method:** Widens f32 or preserves f64.

### `Float::abs`

- **In plain words:** Removes the sign from a real number. Use it to compare a size with a limit.

- **Call:**

  ```rust
  trait Float {
      fn abs(self) -> Self;
  }
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `self` | `T` | the unit of your quantity | a floating point value | any value is accepted; units follow your quantity |

- **Result:** `Self`. Nonnegative magnitude in the input unit.

- **Errors:**

  - None. This function returns no `Error`. No input validation or Error return; nonfinite inputs or overflow can give nonfinite values.

- **Example:**

  ```rust
  use ricemath_mie::{Float};
  let v = Float::abs(-2.5_f64);
  println!("{v:?}");
  ```

  Printed result:

  ```text
  2.5
  ```

- **Method:** Clears the sign bit.

### `Float::min`

- **In plain words:** Chooses the smaller of two numbers. Use it to set an upper bound on a value.

- **Call:**

  ```rust
  trait Float {
      fn min(self, other: Self) -> Self;
  }
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `self` | `T` | the unit of your quantity | a floating point value | any value is accepted; units follow your quantity |
  | `other` | `T` | the unit of your quantity | any floating point value in the same unit | none |

- **Result:** `Self`. The smaller value; returns other when self is NaN, and returns NaN when other is NaN.

- **Errors:**

  - None. This function returns no `Error`. No input validation or Error return; nonfinite inputs or overflow can give nonfinite values.

- **Example:**

  ```rust
  use ricemath_mie::{Float};
  let v = Float::min(3.0_f64, 4.0);
  println!("{v:?}");
  ```

  Printed result:

  ```text
  3.0
  ```

- **Method:** Compares self with other.

### `Float::max`

- **In plain words:** Chooses the larger of two numbers. Use it to set a lower bound on a value.

- **Call:**

  ```rust
  trait Float {
      fn max(self, other: Self) -> Self;
  }
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `self` | `T` | the unit of your quantity | a floating point value | any value is accepted; units follow your quantity |
  | `other` | `T` | the unit of your quantity | any floating point value in the same unit | none |

- **Result:** `Self`. The larger value; returns other when self is NaN, and returns NaN when other is NaN.

- **Errors:**

  - None. This function returns no `Error`. No input validation or Error return; nonfinite inputs or overflow can give nonfinite values.

- **Example:**

  ```rust
  use ricemath_mie::{Float};
  let v = Float::max(3.0_f64, 4.0);
  println!("{v:?}");
  ```

  Printed result:

  ```text
  4.0
  ```

- **Method:** Compares self with other.

### `Float::sqrt`

- **In plain words:** Finds the nonnegative number whose square is the input. Use it to turn a squared size back into a size.

- **Call:**

  ```rust
  trait Float {
      fn sqrt(self) -> Self;
  }
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `self` | `T` | the unit of your quantity | a floating point value | any value is accepted; units follow your quantity |

- **Result:** `Self`. Square root with square-root units; negative inputs give NaN.

- **Errors:**

  - None. This function returns no `Error`. No input validation or Error return; nonfinite inputs or overflow can give nonfinite values.

- **Example:**

  ```rust
  use ricemath_mie::{Float};
  let v = Float::sqrt(2.0_f64);
  println!("{v:?}");
  ```

  Printed result:

  ```text
  1.4142135623730951
  ```

- **Method:** Calls the libm square root.

### `Float::cbrt`

- **In plain words:** Finds the real number whose cube is the input. Use it when a size rule needs a cube root.

- **Call:**

  ```rust
  trait Float {
      fn cbrt(self) -> Self;
  }
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `self` | `T` | the unit of your quantity | a floating point value | any value is accepted; units follow your quantity |

- **Result:** `Self`. Cube root with cube-root units, including for negative inputs.

- **Errors:**

  - None. This function returns no `Error`. No input validation or Error return; nonfinite inputs or overflow can give nonfinite values.

- **Example:**

  ```rust
  use ricemath_mie::{Float};
  let v = Float::cbrt(-8.0_f64);
  println!("{v:?}");
  ```

  Printed result:

  ```text
  -2.0
  ```

- **Method:** Calls the libm cube root.

### `Float::sin`

- **In plain words:** Finds the sine of an angle. Use it in a wave or direction calculation.

- **Call:**

  ```rust
  trait Float {
      fn sin(self) -> Self;
  }
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `self` | `T` | radians | angle in radians | any value is accepted; infinite angles give NaN |

- **Result:** `Self`. Dimensionless sine.

- **Errors:**

  - None. This function returns no `Error`. No input validation or Error return; nonfinite inputs or overflow can give nonfinite values.

- **Example:**

  ```rust
  use ricemath_mie::{Float};
  let v = Float::sin(1.0_f64);
  println!("{v:?}");
  ```

  Printed result:

  ```text
  0.8414709848078965
  ```

- **Method:** Calls the libm sine.

### `Float::cos`

- **In plain words:** Finds the cosine of an angle. Use it to turn an angle into the direction input for scattering.

- **Call:**

  ```rust
  trait Float {
      fn cos(self) -> Self;
  }
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `self` | `T` | radians | angle in radians | any value is accepted; infinite angles give NaN |

- **Result:** `Self`. Dimensionless cosine.

- **Errors:**

  - None. This function returns no `Error`. No input validation or Error return; nonfinite inputs or overflow can give nonfinite values.

- **Example:**

  ```rust
  use ricemath_mie::{Float};
  let v = Float::cos(1.0_f64);
  println!("{v:?}");
  ```

  Printed result:

  ```text
  0.5403023058681398
  ```

- **Method:** Calls the libm cosine.

### `Float::hypot`

- **In plain words:** Finds a distance from two perpendicular components. Use it to find the size of a complex number without squaring large parts directly.

- **Call:**

  ```rust
  trait Float {
      fn hypot(self, other: Self) -> Self;
  }
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `self` | `T` | the unit of your quantity | a floating point value | any value is accepted; units follow your quantity |
  | `other` | `T` | the unit of your quantity | second component in the same unit | any value is accepted |

- **Result:** `Self`. Nonnegative distance in the input unit.

- **Errors:**

  - None. This function returns no `Error`. No input validation or Error return; nonfinite inputs or overflow can give nonfinite values.

- **Example:**

  ```rust
  use ricemath_mie::{Float};
  let v = Float::hypot(3.0_f64, 4.0);
  println!("{v:?}");
  ```

  Printed result:

  ```text
  5.0
  ```

- **Method:** Calls the libm hypot function.

### `Float::is_nan`

- **In plain words:** Checks whether a number represents an undefined value. Use it when you need to identify NaN.

- **Call:**

  ```rust
  trait Float {
      fn is_nan(self) -> bool;
  }
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `self` | `T` | the unit of your quantity | a floating point value | any value is accepted; units follow your quantity |

- **Result:** `bool`. A Boolean: true for NaN.

- **Errors:**

  - None. This function returns no `Error`. Never returns an error; returns a Boolean.

- **Example:**

  ```rust
  use ricemath_mie::{Float};
  let v = Float::is_nan(f64::NAN);
  println!("{v:?}");
  ```

  Printed result:

  ```text
  true
  ```

- **Method:** Tests the floating point representation.

### `Float::is_finite`

- **In plain words:** Checks whether a number is finite. Use it to reject infinite or undefined results.

- **Call:**

  ```rust
  trait Float {
      fn is_finite(self) -> bool;
  }
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `self` | `T` | the unit of your quantity | a floating point value | any value is accepted; units follow your quantity |

- **Result:** `bool`. A Boolean: false for infinity and NaN.

- **Errors:**

  - None. This function returns no `Error`. Never returns an error; returns a Boolean.

- **Example:**

  ```rust
  use ricemath_mie::{Float};
  let v = Float::is_finite(f64::INFINITY);
  println!("{v:?}");
  ```

  Printed result:

  ```text
  false
  ```

- **Method:** Tests the floating point representation.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-mie/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-mie/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

## Errors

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
The crate allocates nothing. Callers can supply fixed arrays instead of the buffer in the examples.
Transcendental operations use `libm` with and without `std`.

Precision rule for `f32`: every operation runs in `f32`.
Constants are rounded once, sums are ascending and `libm` calls are `f32` calls.
Only the term count `terms(x)` is calculated in `f64`.
Each function states this in its `# Precision` rustdoc section and has a runnable example.

Extensions and their limits:

- `internal_coefficients` gives `c_n` and `d_n` for the same range as `coefficients`.
- `henyey_greenstein_sample` and `rayleigh_phase_sample` are closed-form inverse CDFs. No closed form exists for the Mie phase function.
- `mean_q_ext`, `mean_q_sca` and `mean_q_abs` sum over nodes and weights that the caller gives. They do not make nodes and do not estimate the quadrature error.

## Accuracy

The [validation report](https://github.com/ricemath/ricemath-mie/blob/main/docs/validation-report.json) covers 23 functions in `f64` and `f32`: 46 entries.
It records 16,075 test rows, including 522 input-error rows.
It records 15,121 comparisons with reference values across the two types.

What was compared:

- Reference values from mpmath at 50 digits. A second algorithm cross-checks these values.
- Reference values from scipy and numpy in double precision.
- Identities and limits, for example the optical theorem and the normalization of the phase function. The report does not count these checks.
- No other Mie package. There is no comparison with another Mie package.

The largest error:

- The report states each error in `eps * scale`: machine epsilon times the scale of the reference value. It is not a relative error.
- The largest error is 2.59 for `f64` (`coefficients`) and 3.597 for `f32` (`q_ext`).
- The bounds for each row give no universal accuracy guarantee.

For the formulas, see [the specs](https://github.com/ricemath/ricemath-mie/blob/main/spec/).

## Sources

The method is the Mie series with Riccati–Bessel recurrences and a modified Wiscombe-form term rule.
The code was written new from the mathematics of the series. No source text or upstream Mie code was read or copied.
The reference values come from mpmath 1.3.0, numpy 2.3.5 and scipy 1.16.3. All three are BSD-3-Clause. Their source code was not read.
`libm` is the only library dependency (MIT OR Apache-2.0).
The crate is licensed MIT OR Apache-2.0, as declared in [Cargo.toml](https://github.com/ricemath/ricemath-mie/blob/main/Cargo.toml).

[PROVENANCE.md](https://github.com/ricemath/ricemath-mie/blob/main/PROVENANCE.md) lists each source, its licence and whether it was read. The [NOTICE](https://github.com/ricemath/ricemath-mie/blob/main/NOTICE) file records the use of the sources.

## Release notes

Newest first. [The full CHANGELOG.md](https://github.com/ricemath/ricemath-mie/blob/main/CHANGELOG.md) has the notes for all languages.

### Rust 0.1.1 (2026-12-08)

The `ricemath-mie` package is available from crates.io at version 0.1.1.
It provides the sphere-scattering functions described below for `f32` and `f64`.

### Rust 0.1.0 (2026-12-08)

The first Rust release calculates how a sphere redirects and absorbs light.

- Find beam loss, scattering, absorption, and backward return with `q_ext`, `q_sca`, `q_abs`, and `q_back`.
- Find the mean direction of scattered light with `asymmetry`.
- Estimate the push from light with `q_pr`.
- Find wave strength and timing at a chosen direction with `amplitude_s1` and `amplitude_s2`.
- Calculate intensity and polarization with `mueller_s11`, `mueller_s12`, `mueller_s33`, `mueller_s34`, `phase_function`, and `linear_polarization`.
- Use `rayleigh_q_sca`, `rayleigh_q_abs`, and `rayleigh_q_ext` for small-sphere estimates.
- Convert measured quantities with `size_parameter`, `relative_index`, and `cross_section`.
- Get the separate wave contributions with `coefficients`. Size output and temporary memory with `terms` and `work_len`.

The library supports single and double precision through `Float`.
`Complex` holds the real and imaginary parts of an index or amplitude.
Functions report invalid inputs through `Error`.
Callers supply memory for temporary values, so the library needs no memory allocation.
Build without the default `std` feature to use the library in a `no_std` program.

## Help

If you find an error or need help, open an issue on [the issues page](https://github.com/ricemath/ricemath-mie/issues).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-mie/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-mie/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
