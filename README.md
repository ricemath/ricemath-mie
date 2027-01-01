# ricemath-mie

**Languages:** [Rust](https://github.com/ricemath/ricemath-mie/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-mie/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-mie/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-mie/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-mie/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-mie/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-mie/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-mie/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-mie/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-mie/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-mie/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-mie/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-mie/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-mie/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-mie/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-mie/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-mie/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-mie/blob/main/cobol/README.md)

Perl: install with `cpanm Math::RiceMath::Mie`. See the [Perl install guide](https://github.com/ricemath/ricemath-mie/blob/main/docs/perl.md).

Ada: the package is not on the Alire index yet. The [Ada user page](https://github.com/ricemath/ricemath-mie/blob/main/docs/ada.md) gives the steps from the source.

This library calculates what happens when light meets a round particle.
It tells you how much light changes direction and how much the particle takes in.
It also tells you which directions the light travels after it meets the particle.
Scientists and engineers use these results to study drops, dust, and small beads.
For example, you can estimate how a glass bead changes the light in a sensor.
The model treats each particle as a sphere made of one material.
The light arrives as a flat wave in a surrounding material that does not take in light.

`ricemath-mie` calculates Mie scattering by a homogeneous sphere.
It gives dimensionless efficiencies, scattering amplitudes, Mueller matrix elements and Rayleigh limits.
It is for engineers and scientists who use Rust.

- `no_std`: the crate works without the default feature `std`.
- No allocation: the caller supplies the work buffer.
- No unsafe code with default features: the crate uses `#![forbid(unsafe_code)]`.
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
- Supported Rust versions: 1.85 and newer (edition 2024).
- Supported platforms: every platform that the Rust standard toolchain supports. The crate gives the same bits on each platform.
- For `no_std`, add `default-features = false` to the dependency entry.
- Import what you need at the top of your file:

See [worked examples](https://github.com/ricemath/ricemath-mie/blob/main/docs/pages/examples.md) for complete Rust and Python calculations.

```rust,ignore
use ricemath_mie::{
    Complex, cross_section, q_ext, size_parameter, work_len,
};
```

The Languages line at the top of this page links to the pages for the other languages.

## SIMD batches

The optional `simd` feature is off by default. To turn it on, use:

```toml
ricemath-mie = { version = "0.1", features = ["simd"] }
```

It provides SIMD kernels for `rayleigh_q_sca_batch`, `rayleigh_q_abs_batch`, and `rayleigh_q_ext_batch`.
These functions accept slices of `f32` or `f64` inputs and caller-owned output slices.
Results have the same bits as the scalar functions, including each lane's errors.
The kernels keep the scalar operation order and do not fuse multiply and add.

With `std`, x86-64 processors use AVX2 when available.
ARM64 processors use NEON, including with `no_std`.
Other targets use the scalar kernel. Without `std`, x86-64 also uses the scalar kernel.
The feature permits unsafe intrinsics only in the internal SIMD module.
See [batch measurements and the repeat command](https://github.com/ricemath/ricemath-mie/blob/main/docs/benchmarks.md) for measured speed.

## Quick start

This program calculates the extinction efficiency and converts it to a cross section.
Both lengths are in metres, so the cross section is in square metres.
The program supplies the work buffer.

```rust
use ricemath_mie::{
    Complex, cross_section, q_ext, size_parameter, work_len,
};

fn main() {
    let radius = 100e-9_f64; // metres
    let wavelength = 550e-9; // vacuum wavelength, metres
    let x = size_parameter(radius, wavelength, 1.0).unwrap();
    // sphere index relative to the medium
    let m = Complex::new(1.5, 0.0);
    let mut work = vec![Complex::default(); work_len(x).unwrap()];
    let extinction = q_ext(x, m, &mut work).unwrap();
    let area = cross_section(extinction, radius).unwrap();
    println!(
        "Q_ext = {extinction}, extinction cross section = {area} m^2"
    );
}
```

```text
Q_ext = 0.3381182292121619, extinction cross section = 0.000000000000010622297449377175 m^2
```

This program shows an error.
A function gives `Err` when an input breaks a rule.
The error names the input to correct.

```rust
use ricemath_mie::{Error, size_parameter};

fn main() {
    // A negative radius is not valid input.
    match size_parameter(-100e-9_f64, 550e-9, 1.0) {
        Ok(x) => println!("x = {x}"),
        Err(Error::InvalidInput { name, reason }) => {
            println!("correct {name}: {reason}")
        }
        Err(error) => println!("no value: {error}"),
    }
}
```

```text
correct radius: must be finite and greater than 0
```

## Functions

Every function returns `Result<_, Error>`, except the `Complex` and `Float` methods.
`T` stands for `f32` or `f64`.
`x` is the size parameter. `m` is the complex relative refractive index.
`mu = cos(theta)` is the cosine of the scattering angle.
`work` is a mutable slice of at least `work_len(x)` complex elements.
Inputs and outputs are dimensionless, except counts and the stated physical units.
The root of the crate re-exports every free function. The supporting root types are `Complex<T>`, `Float` and `Error`.

These guides explain how to choose a function:

- [Extinction, scattering, absorption and backscattering efficiencies](https://github.com/ricemath/ricemath-mie/blob/main/docs/guide/mie-scattering-efficiencies.md)
- [Asymmetry and radiation pressure efficiency](https://github.com/ricemath/ricemath-mie/blob/main/docs/guide/asymmetry-and-radiation-pressure.md)
- [Mie coefficients and the size of work slices](https://github.com/ricemath/ricemath-mie/blob/main/docs/guide/mie-coefficients-and-work-slices.md)
- [Amplitude functions S1 and S2 at a scattering angle](https://github.com/ricemath/ricemath-mie/blob/main/docs/guide/scattering-amplitudes.md)
- [Mueller matrix elements](https://github.com/ricemath/ricemath-mie/blob/main/docs/guide/mueller-matrix-elements.md)
- [Phase function and linear polarization](https://github.com/ricemath/ricemath-mie/blob/main/docs/guide/phase-function-and-polarization.md)
- [Small-sphere efficiencies in the Rayleigh dipole limit](https://github.com/ricemath/ricemath-mie/blob/main/docs/guide/rayleigh-small-sphere-efficiencies.md)
- [Mie inputs and cross sections from radius, wavelength and refractive index](https://github.com/ricemath/ricemath-mie/blob/main/docs/guide/size-parameter-relative-index-and-cross-section.md)
- [Guide index and the "Which function do I need?" map](https://github.com/ricemath/ricemath-mie/blob/main/docs/guide/index.md)

| Function | What it does |
|---|---|
| [`terms`](#terms) | Tells you how many wave contributions the calculation needs. |
| [`work_len`](#work_len) | Tells you how much temporary memory a full scattering calculation needs. |
| [`coefficients`](#coefficients) | Gives the separate wave contributions outside the particle. |
| [`internal_coefficients`](#internal_coefficients) | Gives the separate wave contributions inside the particle. |
| [`q_ext`](#q_ext) | Tells you how much light the particle removes from the original beam. |
| [`q_sca`](#q_sca) | Tells you how much light the particle sends into other directions. |
| [`q_abs`](#q_abs) | Tells you how much light energy the particle takes in. |
| [`q_back`](#q_back) | Tells you how strongly the particle returns light toward its source. |
| [`q_pr`](#q_pr) | Tells you how strongly light pushes the particle along the incoming beam. |
| [`asymmetry`](#asymmetry) | Tells you whether scattered light mostly goes forward or backward. |
| [`lidar_ratio`](#lidar_ratio) | Tells you how beam loss compares with the light returned to its source. |
| [`single_scattering_albedo`](#single_scattering_albedo) | Tells you what share of the removed light is redirected rather than taken in. |
| [`mean_q_ext`](#mean_q_ext) | Tells you the mean efficiency for light removed from the beam by particles of different sizes. |
| [`mean_q_sca`](#mean_q_sca) | Tells you the mean efficiency for light redirected by particles of different sizes. |
| [`mean_q_abs`](#mean_q_abs) | Tells you the mean efficiency for light taken in by particles of different sizes. |
| [`amplitude_s1`](#amplitude_s1) | Tells you the scattered wave strength and timing for light polarized perpendicular to the scattering plane. |
| [`amplitude_s2`](#amplitude_s2) | Tells you the scattered wave strength and timing for light polarized parallel to the scattering plane. |
| [`forward_amplitude`](#forward_amplitude) | Tells you the wave strength and timing straight ahead. |
| [`back_amplitude`](#back_amplitude) | Tells you the wave strength and timing straight back toward the source. |
| [`q_ext_optical_theorem`](#q_ext_optical_theorem) | Tells you the beam loss from the wave that travels straight ahead. |
| [`mueller_s11`](#mueller_s11) | Tells you the scattered intensity factor for light with no preferred polarization. |
| [`mueller_s12`](#mueller_s12) | Tells you how two perpendicular linear polarizations differ in intensity. |
| [`mueller_s33`](#mueller_s33) | Tells you how scattering keeps part of the relation between two polarization directions. |
| [`mueller_s34`](#mueller_s34) | Tells you how scattering transfers between tilted linear and circular polarization. |
| [`phase_function`](#phase_function) | Tells you which directions scattered light is likely to take. |
| [`linear_polarization`](#linear_polarization) | Tells you how strongly scattered light prefers one linear polarization direction. |
| [`henyey_greenstein_phase`](#henyey_greenstein_phase) | Gives a simple estimate of the chance of scattering in a direction. |
| [`henyey_greenstein_sample`](#henyey_greenstein_sample) | Chooses a scattering direction from a random number and a forward bias. |
| [`rayleigh_phase`](#rayleigh_phase) | Gives the relative chance of each direction for scattering by a very small sphere. |
| [`rayleigh_phase_sample`](#rayleigh_phase_sample) | Chooses a scattering direction for a very small sphere from a random number. |
| [`rayleigh_q_sca`](#rayleigh_q_sca) | Estimates how much light a very small sphere redirects. |
| [`rayleigh_q_abs`](#rayleigh_q_abs) | Estimates how much light energy a very small sphere takes in. |
| [`rayleigh_q_ext`](#rayleigh_q_ext) | Estimates how much light a very small sphere removes from a beam. |
| [`rayleigh_q_back`](#rayleigh_q_back) | Estimates how much light a very small sphere returns toward its source. |
| [`rayleigh_q_ext_second_order`](#rayleigh_q_ext_second_order) | Estimates beam loss with a correction to the simplest small-sphere model. |
| [`anomalous_diffraction_q_ext`](#anomalous_diffraction_q_ext) | Estimates how much light a large sphere removes from the beam. |
| [`anomalous_diffraction_q_abs`](#anomalous_diffraction_q_abs) | Estimates how much light a large sphere takes in. |
| [`size_parameter`](#size_parameter) | Compares the particle size with the light wavelength in its surroundings. |
| [`relative_index`](#relative_index) | Compares the optical material of the particle with its surroundings. |
| [`cross_section`](#cross_section) | Turns an efficiency into an effective area. |
| [`radius_from_size_parameter`](#radius_from_size_parameter) | Tells you the particle radius for a chosen optical size. |
| [`wavelength_from_size_parameter`](#wavelength_from_size_parameter) | Tells you which vacuum wavelength gives a chosen optical size. |
| [`efficiency_from_cross_section`](#efficiency_from_cross_section) | Turns an effective area into an efficiency. |
| [`mass_extinction_coefficient`](#mass_extinction_coefficient) | Tells you the beam loss per unit mass of particles. |
| [`Complex::new`](#complexnew) | Builds a complex number from its two parts. |
| [`Complex::real`](#complexreal) | Builds a complex number with no imaginary part. |
| [`Complex::conj`](#complexconj) | Reverses the sign of the imaginary part. |
| [`Complex::norm_sqr`](#complexnorm_sqr) | Tells you the squared size of a complex number. |
| [`Complex::abs`](#complexabs) | Tells you the size of a complex number. |
| [`Complex::scale`](#complexscale) | Changes the size of a complex number by a real factor. |
| [`Complex::is_finite`](#complexis_finite) | Checks whether both parts are ordinary finite numbers. |
| [`Float::from_f64`](#floatfrom_f64) | Converts a double-precision value to the number type in use. |
| [`Float::to_f64`](#floatto_f64) | Converts a value to double precision. |
| [`Float::abs`](#floatabs) | Removes the sign from a real number. |
| [`Float::min`](#floatmin) | Chooses the smaller of two numbers. |
| [`Float::max`](#floatmax) | Chooses the larger of two numbers. |
| [`Float::sqrt`](#floatsqrt) | Finds the nonnegative number whose square is the input. |
| [`Float::cbrt`](#floatcbrt) | Finds the real number whose cube is the input. |
| [`Float::sin`](#floatsin) | Finds the sine of an angle. |
| [`Float::cos`](#floatcos) | Finds the cosine of an angle. |
| [`Float::hypot`](#floathypot) | Finds a distance from two perpendicular components. |
| [`Float::is_nan`](#floatis_nan) | Checks whether a number represents an undefined value. |
| [`Float::is_finite`](#floatis_finite) | Checks whether a number is finite. |

### `terms`

**In plain words:** Tells you how many wave contributions the calculation needs. Use it to size the two output slices for coefficients.

**Call:**

```rust,ignore
pub fn terms<T: Float>(x: T) -> Result<usize, Error>
```

**Inputs:**

- `x`: type `T`; unit dimensionless; dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.

**Types used:** `Error` is a non-exhaustive enum. `Error::InvalidInput { name: &'static str, reason: &'static str }` names the first bad argument and says what is wrong. `Error::NoValue { reason: &'static str }` says that the result is not a finite number. `Float` is the sealed trait for `f32` and `f64`; its methods have their own sections below.

**Result:** type `Result<usize, Error>` (`T` is `f32` or `f64`). A `usize` element count.

**Errors:** The size parameter breaks its limit above. The error is `Error::InvalidInput { name, reason }`: correct the argument in `name`. Or the error is `Error::NoValue { reason }`: the inputs pass the checks, but the result is not finite, so use less extreme values.

**Example:**

```rust
use ricemath_mie::{terms};
let n = terms(1.0_f64).unwrap();
println!("{n}");
```

```text
12
```

**Method:** Rounds down `x + 8 cbrt(x) + 3`, calculated in `f64`.
### `work_len`

**In plain words:** Tells you how much temporary memory a full scattering calculation needs. Use it before you create a work slice.

**Call:**

```rust,ignore
pub fn work_len<T: Float>(x: T) -> Result<usize, Error>
```

**Inputs:**

- `x`: type `T`; unit dimensionless; dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.

**Result:** type `Result<usize, Error>` (`T` is `f32` or `f64`). A `usize` count of complex elements, twice `terms(x)`.

**Errors:** The size parameter breaks its limit above. The error is `Error::InvalidInput { name, reason }`: correct the argument in `name`. Or the error is `Error::NoValue { reason }`: the inputs pass the checks, but the result is not finite, so use less extreme values.

**Example:**

```rust
use ricemath_mie::{work_len};
let n = work_len(1.0_f64).unwrap();
println!("{n}");
```

```text
24
```

**Method:** Doubles the term count.
### `coefficients`

**In plain words:** Gives the separate wave contributions outside the particle. Use them when you need to build your own scattering calculation.

**Call:**

```rust,ignore
pub fn coefficients<T: Float>(
    x: T,
    m: Complex<T>,
    a: &mut [Complex<T>],
    b: &mut [Complex<T>],
) -> Result<usize, Error>
```

**Inputs:**

- `x`: type `T`; unit dimensionless; dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: type `Complex<T>`; unit dimensionless; dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.
- `a`: type `&mut [Complex<T>]`; unit dimensionless; writable slices of dimensionless complex output values; each needs at least `terms(x)` elements.
- `b`: type `&mut [Complex<T>]`; unit dimensionless; writable slices of dimensionless complex output values; each needs at least `terms(x)` elements.

**Types used:** `Complex<T>` has two public fields, `re` (real part, type `T`) and `im` (imaginary part, type `T`). Its methods have their own sections below.

**Result:** type `Result<usize, Error>` (`T` is `f32` or `f64`). The number of values written to each slice; order 1 starts at index 0. Extra elements stay unchanged. On failure, the used elements can hold partial results.

**Errors:** An input breaks a limit above, or an intermediate value or result is not finite. The error is `Error::InvalidInput { name, reason }`: correct the argument in `name`. Or the error is `Error::NoValue { reason }`: the inputs pass the checks, but the result is not finite, so use less extreme values.

**Example:**

```rust
use ricemath_mie::{Complex, coefficients, terms};
let x = 1.0_f64; // size parameter
let m = Complex::new(1.5, 0.01); // relative index
let n = terms(x).unwrap();
let mut a = vec![Complex::default(); n];
let mut b = vec![Complex::default(); n];
let count = coefficients(x, m, &mut a, &mut b).unwrap();
println!("{count} {:?} {:?}", a[0], b[0]);
```

```text
12 Complex { re: 0.038304677498791836, im: -0.18210779668403912 } Complex { re: 0.0015972701639504379, im: -0.028230684361595253 }
```

**Method:** Uses downward and upward recurrences for the Mie coefficients.
### `internal_coefficients`

**In plain words:** Gives the separate wave contributions inside the particle. Use them to study the light within the material.

**Call:**

```rust,ignore
pub fn internal_coefficients<T: Float>(
    x: T,
    m: Complex<T>,
    c: &mut [Complex<T>],
    d: &mut [Complex<T>],
) -> Result<usize, Error>
```

**Inputs:**

- `x`: type `T`; unit dimensionless; dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: type `Complex<T>`; unit dimensionless; dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.
- `c`: type `&mut [Complex<T>]`; unit dimensionless; writable slices of dimensionless complex output values; each needs at least `terms(x)` elements.
- `d`: type `&mut [Complex<T>]`; unit dimensionless; writable slices of dimensionless complex output values; each needs at least `terms(x)` elements.

**Result:** type `Result<usize, Error>` (`T` is `f32` or `f64`). The number of values written to each slice, starting with order 1 at index 0. Extra elements stay unchanged. Used elements can hold partial results on failure.

**Errors:** An input breaks a limit above, or an intermediate value or result is not finite. A large imaginary part of the internal size can cause overflow. The error is `Error::InvalidInput { name, reason }`: correct the argument in `name`. Or the error is `Error::NoValue { reason }`: the inputs pass the checks, but the result is not finite, so use less extreme values.

**Example:**

```rust
use ricemath_mie::{Complex, terms};
use ricemath_mie::coefficients::internal_coefficients;
let x = 1.0_f64; // size parameter
let m = Complex::new(1.5, 0.01); // relative index
let n = terms(x).unwrap();
let mut c = vec![Complex::default(); n];
let mut d = vec![Complex::default(); n];
let count = internal_coefficients(x, m, &mut c, &mut d).unwrap();
println!("{count} {:?} {:?}", c[0], d[0]);
```

```text
12 Complex { re: 0.8575023462717556, im: 0.02407082445200202 } Complex { re: 0.9125579977926408, im: 0.17212254024766807 }
```

**Method:** Uses logarithmic-derivative recurrences and internal-field ratios.
### `q_ext`

**In plain words:** Tells you how much light the particle removes from the original beam. Use it to estimate the loss of light through a cloud of particles.

**Call:**

```rust,ignore
pub fn q_ext<T: Float>(
    x: T,
    m: Complex<T>,
    work: &mut [Complex<T>],
) -> Result<T, Error>
```

**Inputs:**

- `x`: type `T`; unit dimensionless; dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: type `Complex<T>`; unit dimensionless; dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.
- `work`: type `&mut [Complex<T>]`; unit dimensionless; writable slice of complex temporary values; at least `work_len(x)` elements; initial values do not matter.

**Result:** type `Result<T, Error>` (`T` is `f32` or `f64`). Dimensionless extinction efficiency.

**Errors:** An input breaks a limit above, or an intermediate value or result is not finite. The error is `Error::InvalidInput { name, reason }`: correct the argument in `name`. Or the error is `Error::NoValue { reason }`: the inputs pass the checks, but the result is not finite, so use less extreme values.

**Example:**

```rust
use ricemath_mie::{Complex, q_ext, work_len};
let x = 1.0_f64; // size parameter
let m = Complex::new(1.5, 0.01); // relative index
let mut work = vec![Complex::default(); work_len(x).unwrap()];
let value = q_ext(x, m, &mut work).unwrap();
println!("{value:?}");
```

```text
0.24247933549977196
```

**Method:** Sums the real parts of the Mie coefficients.
### `q_sca`

**In plain words:** Tells you how much light the particle sends into other directions. Use it to separate redirected light from light taken in by the particle.

**Call:**

```rust,ignore
pub fn q_sca<T: Float>(
    x: T,
    m: Complex<T>,
    work: &mut [Complex<T>],
) -> Result<T, Error>
```

**Inputs:**

- `x`: type `T`; unit dimensionless; dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: type `Complex<T>`; unit dimensionless; dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.
- `work`: type `&mut [Complex<T>]`; unit dimensionless; writable slice of complex temporary values; at least `work_len(x)` elements; initial values do not matter.

**Result:** type `Result<T, Error>` (`T` is `f32` or `f64`). Dimensionless scattering efficiency.

**Errors:** An input breaks a limit above, or an intermediate value or result is not finite. The error is `Error::InvalidInput { name, reason }`: correct the argument in `name`. Or the error is `Error::NoValue { reason }`: the inputs pass the checks, but the result is not finite, so use less extreme values.

**Example:**

```rust
use ricemath_mie::{Complex, q_sca, work_len};
let x = 1.0_f64; // size parameter
let m = Complex::new(1.5, 0.01); // relative index
let mut work = vec![Complex::default(); work_len(x).unwrap()];
let value = q_sca(x, m, &mut work).unwrap();
println!("{value:?}");
```

```text
0.2136385715990878
```

**Method:** Sums squared moduli of the Mie coefficients.
### `q_abs`

**In plain words:** Tells you how much light energy the particle takes in. Use it to estimate heating by light.

**Call:**

```rust,ignore
pub fn q_abs<T: Float>(
    x: T,
    m: Complex<T>,
    work: &mut [Complex<T>],
) -> Result<T, Error>
```

**Inputs:**

- `x`: type `T`; unit dimensionless; dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: type `Complex<T>`; unit dimensionless; dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.
- `work`: type `&mut [Complex<T>]`; unit dimensionless; writable slice of complex temporary values; at least `work_len(x)` elements; initial values do not matter.

**Result:** type `Result<T, Error>` (`T` is `f32` or `f64`). Dimensionless absorption efficiency; rounding can give a small negative value for a nonabsorbing sphere.

**Errors:** An input breaks a limit above, or an intermediate value or result is not finite. The error is `Error::InvalidInput { name, reason }`: correct the argument in `name`. Or the error is `Error::NoValue { reason }`: the inputs pass the checks, but the result is not finite, so use less extreme values.

**Example:**

```rust
use ricemath_mie::{Complex, q_abs, work_len};
let x = 1.0_f64; // size parameter
let m = Complex::new(1.5, 0.01); // relative index
let mut work = vec![Complex::default(); work_len(x).unwrap()];
let value = q_abs(x, m, &mut work).unwrap();
println!("{value:?}");
```

```text
0.028840763900684158
```

**Method:** Subtracts the scattering sum from the extinction sum.
### `q_back`

**In plain words:** Tells you how strongly the particle returns light toward its source. Use it for a sensor that receives light from the direction it sends it.

**Call:**

```rust,ignore
pub fn q_back<T: Float>(
    x: T,
    m: Complex<T>,
    work: &mut [Complex<T>],
) -> Result<T, Error>
```

**Inputs:**

- `x`: type `T`; unit dimensionless; dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: type `Complex<T>`; unit dimensionless; dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.
- `work`: type `&mut [Complex<T>]`; unit dimensionless; writable slice of complex temporary values; at least `work_len(x)` elements; initial values do not matter.

**Result:** type `Result<T, Error>` (`T` is `f32` or `f64`). Dimensionless backscattering efficiency: four pi times the backward cross section per steradian, divided by the circular outline area.

**Errors:** An input breaks a limit above, or an intermediate value or result is not finite. The error is `Error::InvalidInput { name, reason }`: correct the argument in `name`. Or the error is `Error::NoValue { reason }`: the inputs pass the checks, but the result is not finite, so use less extreme values.

**Example:**

```rust
use ricemath_mie::{Complex, q_back, work_len};
let x = 1.0_f64; // size parameter
let m = Complex::new(1.5, 0.01); // relative index
let mut work = vec![Complex::default(); work_len(x).unwrap()];
let value = q_back(x, m, &mut work).unwrap();
println!("{value:?}");
```

```text
0.18484960086899432
```

**Method:** Sums alternating Mie coefficient differences and takes the squared modulus.
### `q_pr`

**In plain words:** Tells you how strongly light pushes the particle along the incoming beam. Use it to estimate force from light.

**Call:**

```rust,ignore
pub fn q_pr<T: Float>(
    x: T,
    m: Complex<T>,
    work: &mut [Complex<T>],
) -> Result<T, Error>
```

**Inputs:**

- `x`: type `T`; unit dimensionless; dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: type `Complex<T>`; unit dimensionless; dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.
- `work`: type `&mut [Complex<T>]`; unit dimensionless; writable slice of complex temporary values; at least `work_len(x)` elements; initial values do not matter.

**Result:** type `Result<T, Error>` (`T` is `f32` or `f64`). Dimensionless radiation pressure efficiency.

**Errors:** An input breaks a limit above, or an intermediate value or result is not finite. The error is `Error::InvalidInput { name, reason }`: correct the argument in `name`. Or the error is `Error::NoValue { reason }`: the inputs pass the checks, but the result is not finite, so use less extreme values.

**Example:**

```rust
use ricemath_mie::{Complex, q_pr, work_len};
let x = 1.0_f64; // size parameter
let m = Complex::new(1.5, 0.01); // relative index
let mut work = vec![Complex::default(); work_len(x).unwrap()];
let value = q_pr(x, m, &mut work).unwrap();
println!("{value:?}");
```

```text
0.1998165795842322
```

**Method:** Combines extinction with the direction-weighted scattering sum.
### `asymmetry`

**In plain words:** Tells you whether scattered light mostly goes forward or backward. Use it when a model needs one number for the direction bias.

**Call:**

```rust,ignore
pub fn asymmetry<T: Float>(
    x: T,
    m: Complex<T>,
    work: &mut [Complex<T>],
) -> Result<T, Error>
```

**Inputs:**

- `x`: type `T`; unit dimensionless; dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: type `Complex<T>`; unit dimensionless; dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.
- `work`: type `&mut [Complex<T>]`; unit dimensionless; writable slice of complex temporary values; at least `work_len(x)` elements; initial values do not matter.

**Result:** type `Result<T, Error>` (`T` is `f32` or `f64`). Dimensionless mean cosine of the scattering angle.

**Errors:** An input breaks a limit above, or an intermediate value or result is not finite. Zero scattering makes the mean undefined. The error is `Error::InvalidInput { name, reason }`: correct the argument in `name`. Or the error is `Error::NoValue { reason }`: the inputs pass the checks, but the result is not finite, so use less extreme values.

**Example:**

```rust
use ricemath_mie::{Complex, asymmetry, work_len};
let x = 1.0_f64; // size parameter
let m = Complex::new(1.5, 0.01); // relative index
let mut work = vec![Complex::default(); work_len(x).unwrap()];
let value = asymmetry(x, m, &mut work).unwrap();
println!("{value:?}");
```

```text
0.1996959425267095
```

**Method:** Divides the direction-weighted scattering sum by the scattering sum.
### `lidar_ratio`

**In plain words:** Tells you how beam loss compares with the light returned to its source. Use it to interpret a laser return from particles.

**Call:**

```rust,ignore
pub fn lidar_ratio<T: Float>(
    x: T,
    m: Complex<T>,
    work: &mut [Complex<T>],
) -> Result<T, Error>
```

**Inputs:**

- `x`: type `T`; unit dimensionless; dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: type `Complex<T>`; unit dimensionless; dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.
- `work`: type `&mut [Complex<T>]`; unit dimensionless; writable slice of complex temporary values; at least `work_len(x)` elements; initial values do not matter.

**Result:** type `Result<T, Error>` (`T` is `f32` or `f64`). Extinction cross section divided by the backward cross section per steradian, in sr.

**Errors:** An input breaks a limit above, or an intermediate value or result is not finite. Zero backward return makes the ratio undefined. The error is `Error::InvalidInput { name, reason }`: correct the argument in `name`. Or the error is `Error::NoValue { reason }`: the inputs pass the checks, but the result is not finite, so use less extreme values.

**Example:**

```rust
use ricemath_mie::{Complex, work_len};
use ricemath_mie::backscatter::lidar_ratio;
let x = 1.0_f64; // size parameter
let m = Complex::new(1.5, 0.01); // relative index
let mut work = vec![Complex::default(); work_len(x).unwrap()];
let value = lidar_ratio(x, m, &mut work).unwrap();
println!("{value:?}");
```

```text
16.48413186660429
```

**Method:** Divides extinction by backscattering and multiplies by four pi.
### `single_scattering_albedo`

**In plain words:** Tells you what share of the removed light is redirected rather than taken in. Use it to distinguish reflective particles from absorbing particles.

**Call:**

```rust,ignore
pub fn single_scattering_albedo<T: Float>(
    x: T,
    m: Complex<T>,
    work: &mut [Complex<T>],
) -> Result<T, Error>
```

**Inputs:**

- `x`: type `T`; unit dimensionless; dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: type `Complex<T>`; unit dimensionless; dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.
- `work`: type `&mut [Complex<T>]`; unit dimensionless; writable slice of complex temporary values; at least `work_len(x)` elements; initial values do not matter.

**Result:** type `Result<T, Error>` (`T` is `f32` or `f64`). Dimensionless scattering-to-extinction ratio, limited to [0, 1] after rounding.

**Errors:** An input breaks a limit above, or an intermediate value or result is not finite. Zero extinction or an index equal to the medium makes the ratio undefined. The error is `Error::InvalidInput { name, reason }`: correct the argument in `name`. Or the error is `Error::NoValue { reason }`: the inputs pass the checks, but the result is not finite, so use less extreme values.

**Example:**

```rust
use ricemath_mie::{Complex, work_len};
use ricemath_mie::efficiency::single_scattering_albedo;
let x = 1.0_f64; // size parameter
let m = Complex::new(1.5, 0.01); // relative index
let mut work = vec![Complex::default(); work_len(x).unwrap()];
let value = single_scattering_albedo(x, m, &mut work).unwrap();
println!("{value:?}");
```

```text
0.8810588793422717
```

**Method:** Divides the scattering sum by the extinction sum.
### `mean_q_ext`

**In plain words:** Tells you the mean efficiency for light removed from the beam by particles of different sizes. Use it when you have chosen sizes and their weights.

**Call:**

```rust,ignore
pub fn mean_q_ext<T: Float>(
    xs: &[T],
    weights: &[T],
    m: Complex<T>,
    work: &mut [Complex<T>],
) -> Result<T, Error>
```

**Inputs:**

- `xs`: type `&[T]`; unit dimensionless; nonempty slice of dimensionless size parameters; each must be finite and meet the `x` limit of [2^-20, 1e4].
- `weights`: type `&[T]`; unit any one unit, the same for all; slice with the same length as `xs`; finite nonnegative weights in any one common unit.
- `m`: type `Complex<T>`; unit dimensionless; dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.
- `work`: type `&mut [Complex<T>]`; unit dimensionless; writable complex temporary values; at least `work_len(max(xs))` elements.

**Result:** type `Result<T, Error>` (`T` is `f32` or `f64`). Dimensionless efficiency weighted by both the supplied weights and particle outline areas.

**Errors:** An input breaks a limit above, or an intermediate value or result is not finite. All weights are zero. The function does not choose points or estimate integration error. The error is `Error::InvalidInput { name, reason }`: correct the argument in `name`. Or the error is `Error::NoValue { reason }`: the inputs pass the checks, but the result is not finite, so use less extreme values.

**Example:**

```rust
use ricemath_mie::{Complex, work_len};
use ricemath_mie::efficiency::mean_q_ext;
let xs = [0.8_f64, 1.0, 1.2]; // size parameters
let weights = [1.0, 2.0, 1.0];
let m = Complex::new(1.5, 0.01);
let mut work = vec![Complex::default(); work_len(1.2_f64).unwrap()];
let value = mean_q_ext(&xs, &weights, m, &mut work).unwrap();
println!("{value:?}");
```

```text
0.287956465067099
```

**Method:** Sums efficiencies at the supplied quadrature points with area weights.
### `mean_q_sca`

**In plain words:** Tells you the mean efficiency for light redirected by particles of different sizes. Use it when you have chosen sizes and their weights.

**Call:**

```rust,ignore
pub fn mean_q_sca<T: Float>(
    xs: &[T],
    weights: &[T],
    m: Complex<T>,
    work: &mut [Complex<T>],
) -> Result<T, Error>
```

**Inputs:**

- `xs`: type `&[T]`; unit dimensionless; nonempty slice of dimensionless size parameters; each must be finite and meet the `x` limit of [2^-20, 1e4].
- `weights`: type `&[T]`; unit any one unit, the same for all; slice with the same length as `xs`; finite nonnegative weights in any one common unit.
- `m`: type `Complex<T>`; unit dimensionless; dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.
- `work`: type `&mut [Complex<T>]`; unit dimensionless; writable complex temporary values; at least `work_len(max(xs))` elements.

**Result:** type `Result<T, Error>` (`T` is `f32` or `f64`). Dimensionless efficiency weighted by both the supplied weights and particle outline areas.

**Errors:** An input breaks a limit above, or an intermediate value or result is not finite. All weights are zero. The function does not choose points or estimate integration error. The error is `Error::InvalidInput { name, reason }`: correct the argument in `name`. Or the error is `Error::NoValue { reason }`: the inputs pass the checks, but the result is not finite, so use less extreme values.

**Example:**

```rust
use ricemath_mie::{Complex, work_len};
use ricemath_mie::efficiency::mean_q_sca;
let xs = [0.8_f64, 1.0, 1.2]; // size parameters
let weights = [1.0, 2.0, 1.0];
let m = Complex::new(1.5, 0.01);
let mut work = vec![Complex::default(); work_len(1.2_f64).unwrap()];
let value = mean_q_sca(&xs, &weights, m, &mut work).unwrap();
println!("{value:?}");
```

```text
0.25723770600418594
```

**Method:** Sums efficiencies at the supplied quadrature points with area weights.
### `mean_q_abs`

**In plain words:** Tells you the mean efficiency for light taken in by particles of different sizes. Use it when you have chosen sizes and their weights.

**Call:**

```rust,ignore
pub fn mean_q_abs<T: Float>(
    xs: &[T],
    weights: &[T],
    m: Complex<T>,
    work: &mut [Complex<T>],
) -> Result<T, Error>
```

**Inputs:**

- `xs`: type `&[T]`; unit dimensionless; nonempty slice of dimensionless size parameters; each must be finite and meet the `x` limit of [2^-20, 1e4].
- `weights`: type `&[T]`; unit any one unit, the same for all; slice with the same length as `xs`; finite nonnegative weights in any one common unit.
- `m`: type `Complex<T>`; unit dimensionless; dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.
- `work`: type `&mut [Complex<T>]`; unit dimensionless; writable complex temporary values; at least `work_len(max(xs))` elements.

**Result:** type `Result<T, Error>` (`T` is `f32` or `f64`). Dimensionless efficiency weighted by both the supplied weights and particle outline areas.

**Errors:** An input breaks a limit above, or an intermediate value or result is not finite. All weights are zero. The function does not choose points or estimate integration error. The error is `Error::InvalidInput { name, reason }`: correct the argument in `name`. Or the error is `Error::NoValue { reason }`: the inputs pass the checks, but the result is not finite, so use less extreme values.

**Example:**

```rust
use ricemath_mie::{Complex, work_len};
use ricemath_mie::efficiency::mean_q_abs;
let xs = [0.8_f64, 1.0, 1.2]; // size parameters
let weights = [1.0, 2.0, 1.0];
let m = Complex::new(1.5, 0.01);
let mut work = vec![Complex::default(); work_len(1.2_f64).unwrap()];
let value = mean_q_abs(&xs, &weights, m, &mut work).unwrap();
println!("{value:?}");
```

```text
0.03071875906291301
```

**Method:** Sums efficiencies at the supplied quadrature points with area weights.
### `amplitude_s1`

**In plain words:** Tells you the scattered wave strength and timing for light polarized perpendicular to the scattering plane. Use it at the direction you want to observe.

**Call:**

```rust,ignore
pub fn amplitude_s1<T: Float>(
    x: T,
    m: Complex<T>,
    mu: T,
    work: &mut [Complex<T>],
) -> Result<Complex<T>, Error>
```

**Inputs:**

- `x`: type `T`; unit dimensionless; dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: type `Complex<T>`; unit dimensionless; dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.
- `mu`: type `T`; unit dimensionless; dimensionless cosine of the scattering angle; finite, from -1 to 1, inclusive.
- `work`: type `&mut [Complex<T>]`; unit dimensionless; writable slice of complex temporary values; at least `work_len(x)` elements; initial values do not matter.

**Result:** type `Result<Complex<T>, Error>` (`T` is `f32` or `f64`). A dimensionless complex amplitude.

**Errors:** An input breaks a limit above, or an intermediate value or result is not finite. The error is `Error::InvalidInput { name, reason }`: correct the argument in `name`. Or the error is `Error::NoValue { reason }`: the inputs pass the checks, but the result is not finite, so use less extreme values.

**Example:**

```rust
use ricemath_mie::{Complex, amplitude_s1, work_len};
let x = 1.0_f64; // size parameter
let m = Complex::new(1.5, 0.01); // relative index
let mu = 0.0; // cos(theta): scattering at 90 degrees
let mut work = vec![Complex::default(); work_len(x).unwrap()];
let value = amplitude_s1(x, m, mu, &mut work).unwrap();
println!("{value:?}");
```

```text
Complex { re: 0.05740328231728606, im: -0.2710329539845003 }
```

**Method:** Sums the angular Mie series with angular recurrences.
### `amplitude_s2`

**In plain words:** Tells you the scattered wave strength and timing for light polarized parallel to the scattering plane. Use it at the direction you want to observe.

**Call:**

```rust,ignore
pub fn amplitude_s2<T: Float>(
    x: T,
    m: Complex<T>,
    mu: T,
    work: &mut [Complex<T>],
) -> Result<Complex<T>, Error>
```

**Inputs:**

- `x`: type `T`; unit dimensionless; dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: type `Complex<T>`; unit dimensionless; dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.
- `mu`: type `T`; unit dimensionless; dimensionless cosine of the scattering angle; finite, from -1 to 1, inclusive.
- `work`: type `&mut [Complex<T>]`; unit dimensionless; writable slice of complex temporary values; at least `work_len(x)` elements; initial values do not matter.

**Result:** type `Result<Complex<T>, Error>` (`T` is `f32` or `f64`). A dimensionless complex amplitude.

**Errors:** An input breaks a limit above, or an intermediate value or result is not finite. The error is `Error::InvalidInput { name, reason }`: correct the argument in `name`. Or the error is `Error::NoValue { reason }`: the inputs pass the checks, but the result is not finite, so use less extreme values.

**Example:**

```rust
use ricemath_mie::{Complex, amplitude_s2, work_len};
let x = 1.0_f64; // size parameter
let m = Complex::new(1.5, 0.01); // relative index
let mu = 0.0; // cos(theta): scattering at 90 degrees
let mut work = vec![Complex::default(); work_len(x).unwrap()];
let value = amplitude_s2(x, m, mu, &mut work).unwrap();
println!("{value:?}");
```

```text
Complex { re: 0.001695609691743747, im: -0.01672127915874972 }
```

**Method:** Sums the angular Mie series with angular recurrences.
### `forward_amplitude`

**In plain words:** Tells you the wave strength and timing straight ahead. Use it when you only need the forward direction.

**Call:**

```rust,ignore
pub fn forward_amplitude<T: Float>(
    x: T,
    m: Complex<T>,
    work: &mut [Complex<T>],
) -> Result<Complex<T>, Error>
```

**Inputs:**

- `x`: type `T`; unit dimensionless; dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: type `Complex<T>`; unit dimensionless; dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.
- `work`: type `&mut [Complex<T>]`; unit dimensionless; writable slice of complex temporary values; at least `work_len(x)` elements; initial values do not matter.

**Result:** type `Result<Complex<T>, Error>` (`T` is `f32` or `f64`). Dimensionless complex amplitude, equal to both S1 and S2 in the forward direction.

**Errors:** An input breaks a limit above, or an intermediate value or result is not finite. The error is `Error::InvalidInput { name, reason }`: correct the argument in `name`. Or the error is `Error::NoValue { reason }`: the inputs pass the checks, but the result is not finite, so use less extreme values.

**Example:**

```rust
use ricemath_mie::{Complex, work_len};
use ricemath_mie::amplitude::forward_amplitude;
let x = 1.0_f64; // size parameter
let m = Complex::new(1.5, 0.01); // relative index
let mut work = vec![Complex::default(); work_len(x).unwrap()];
let value = forward_amplitude(x, m, &mut work).unwrap();
println!("{value:?}");
```

```text
Complex { re: 0.06061983387494299, im: -0.34403674364691084 }
```

**Method:** Sums coefficient pairs from highest order to lowest order.
### `back_amplitude`

**In plain words:** Tells you the wave strength and timing straight back toward the source. Use it when you only need the return direction.

**Call:**

```rust,ignore
pub fn back_amplitude<T: Float>(
    x: T,
    m: Complex<T>,
    work: &mut [Complex<T>],
) -> Result<Complex<T>, Error>
```

**Inputs:**

- `x`: type `T`; unit dimensionless; dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: type `Complex<T>`; unit dimensionless; dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.
- `work`: type `&mut [Complex<T>]`; unit dimensionless; writable slice of complex temporary values; at least `work_len(x)` elements; initial values do not matter.

**Result:** type `Result<Complex<T>, Error>` (`T` is `f32` or `f64`). Dimensionless complex S1 amplitude; backward S2 has the opposite sign.

**Errors:** An input breaks a limit above, or an intermediate value or result is not finite. The error is `Error::InvalidInput { name, reason }`: correct the argument in `name`. Or the error is `Error::NoValue { reason }`: the inputs pass the checks, but the result is not finite, so use less extreme values.

**Example:**

```rust
use ricemath_mie::{Complex, work_len};
use ricemath_mie::amplitude::back_amplitude;
let x = 1.0_f64; // size parameter
let m = Complex::new(1.5, 0.01); // relative index
let mut work = vec![Complex::default(); work_len(x).unwrap()];
let value = back_amplitude(x, m, &mut work).unwrap();
println!("{value:?}");
```

```text
Complex { re: 0.05442485303523353, im: -0.20796715026499213 }
```

**Method:** Sums alternating coefficient differences from highest order to lowest order.
### `q_ext_optical_theorem`

**In plain words:** Tells you the beam loss from the wave that travels straight ahead. Use it to connect forward wave strength with total light removal.

**Call:**

```rust,ignore
pub fn q_ext_optical_theorem<T: Float>(
    x: T,
    m: Complex<T>,
    work: &mut [Complex<T>],
) -> Result<T, Error>
```

**Inputs:**

- `x`: type `T`; unit dimensionless; dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: type `Complex<T>`; unit dimensionless; dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.
- `work`: type `&mut [Complex<T>]`; unit dimensionless; writable slice of complex temporary values; at least `work_len(x)` elements; initial values do not matter.

**Result:** type `Result<T, Error>` (`T` is `f32` or `f64`). Dimensionless extinction efficiency.

**Errors:** An input breaks a limit above, or an intermediate value or result is not finite. The error is `Error::InvalidInput { name, reason }`: correct the argument in `name`. Or the error is `Error::NoValue { reason }`: the inputs pass the checks, but the result is not finite, so use less extreme values.

**Example:**

```rust
use ricemath_mie::{Complex, work_len};
use ricemath_mie::amplitude::q_ext_optical_theorem;
let x = 1.0_f64; // size parameter
let m = Complex::new(1.5, 0.01); // relative index
let mut work = vec![Complex::default(); work_len(x).unwrap()];
let value = q_ext_optical_theorem(x, m, &mut work).unwrap();
println!("{value:?}");
```

```text
0.24247933549977196
```

**Method:** Uses the real forward amplitude through the optical theorem, the relation between forward amplitude and extinction.
### `mueller_s11`

**In plain words:** Tells you the scattered intensity factor for light with no preferred polarization. Use it to compare brightness at different angles.

**Call:**

```rust,ignore
pub fn mueller_s11<T: Float>(
    x: T,
    m: Complex<T>,
    mu: T,
    work: &mut [Complex<T>],
) -> Result<T, Error>
```

**Inputs:**

- `x`: type `T`; unit dimensionless; dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: type `Complex<T>`; unit dimensionless; dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.
- `mu`: type `T`; unit dimensionless; dimensionless cosine of the scattering angle; finite, from -1 to 1, inclusive.
- `work`: type `&mut [Complex<T>]`; unit dimensionless; writable slice of complex temporary values; at least `work_len(x)` elements; initial values do not matter.

**Result:** type `Result<T, Error>` (`T` is `f32` or `f64`). Dimensionless S11 intensity element.

**Errors:** An input breaks a limit above, or an intermediate value or result is not finite. The error is `Error::InvalidInput { name, reason }`: correct the argument in `name`. Or the error is `Error::NoValue { reason }`: the inputs pass the checks, but the result is not finite, so use less extreme values.

**Example:**

```rust
use ricemath_mie::{Complex, mueller_s11, work_len};
let x = 1.0_f64; // size parameter
let m = Complex::new(1.5, 0.01); // relative index
let mu = 0.0; // cos(theta): scattering at 90 degrees
let mut work = vec![Complex::default(); work_len(x).unwrap()];
let value = mueller_s11(x, m, mu, &mut work).unwrap();
println!("{value:?}");
```

```text
0.03851823761764693
```

**Method:** Averages the two squared amplitude moduli.
### `mueller_s12`

**In plain words:** Tells you how two perpendicular linear polarizations differ in intensity. Use it as the S12 part of a polarization calculation.

**Call:**

```rust,ignore
pub fn mueller_s12<T: Float>(
    x: T,
    m: Complex<T>,
    mu: T,
    work: &mut [Complex<T>],
) -> Result<T, Error>
```

**Inputs:**

- `x`: type `T`; unit dimensionless; dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: type `Complex<T>`; unit dimensionless; dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.
- `mu`: type `T`; unit dimensionless; dimensionless cosine of the scattering angle; finite, from -1 to 1, inclusive.
- `work`: type `&mut [Complex<T>]`; unit dimensionless; writable slice of complex temporary values; at least `work_len(x)` elements; initial values do not matter.

**Result:** type `Result<T, Error>` (`T` is `f32` or `f64`). Dimensionless S12 element, with the S2 intensity minus the S1 intensity convention.

**Errors:** An input breaks a limit above, or an intermediate value or result is not finite. The error is `Error::InvalidInput { name, reason }`: correct the argument in `name`. Or the error is `Error::NoValue { reason }`: the inputs pass the checks, but the result is not finite, so use less extreme values.

**Example:**

```rust
use ricemath_mie::{Complex, mueller_s12, work_len};
let x = 1.0_f64; // size parameter
let m = Complex::new(1.5, 0.01); // relative index
let mu = 0.0; // cos(theta): scattering at 90 degrees
let mut work = vec![Complex::default(); work_len(x).unwrap()];
let value = mueller_s12(x, m, mu, &mut work).unwrap();
println!("{value:?}");
```

```text
-0.038235761348715355
```

**Method:** Takes half the difference of the squared amplitude moduli.
### `mueller_s33`

**In plain words:** Tells you how scattering keeps part of the relation between two polarization directions. Use it as the S33 part of a Mueller matrix.

**Call:**

```rust,ignore
pub fn mueller_s33<T: Float>(
    x: T,
    m: Complex<T>,
    mu: T,
    work: &mut [Complex<T>],
) -> Result<T, Error>
```

**Inputs:**

- `x`: type `T`; unit dimensionless; dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: type `Complex<T>`; unit dimensionless; dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.
- `mu`: type `T`; unit dimensionless; dimensionless cosine of the scattering angle; finite, from -1 to 1, inclusive.
- `work`: type `&mut [Complex<T>]`; unit dimensionless; writable slice of complex temporary values; at least `work_len(x)` elements; initial values do not matter.

**Result:** type `Result<T, Error>` (`T` is `f32` or `f64`). Dimensionless S33 element.

**Errors:** An input breaks a limit above, or an intermediate value or result is not finite. The error is `Error::InvalidInput { name, reason }`: correct the argument in `name`. Or the error is `Error::NoValue { reason }`: the inputs pass the checks, but the result is not finite, so use less extreme values.

**Example:**

```rust
use ricemath_mie::{Complex, mueller_s33, work_len};
let x = 1.0_f64; // size parameter
let m = Complex::new(1.5, 0.01); // relative index
let mu = 0.0; // cos(theta): scattering at 90 degrees
let mut work = vec![Complex::default(); work_len(x).unwrap()];
let value = mueller_s33(x, m, mu, &mut work).unwrap();
println!("{value:?}");
```

```text
0.00462935124663049
```

**Method:** Takes the real part of S2 times the conjugate of S1.
### `mueller_s34`

**In plain words:** Tells you how scattering transfers between tilted linear and circular polarization. Use it as the S34 part of a Mueller matrix.

**Call:**

```rust,ignore
pub fn mueller_s34<T: Float>(
    x: T,
    m: Complex<T>,
    mu: T,
    work: &mut [Complex<T>],
) -> Result<T, Error>
```

**Inputs:**

- `x`: type `T`; unit dimensionless; dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: type `Complex<T>`; unit dimensionless; dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.
- `mu`: type `T`; unit dimensionless; dimensionless cosine of the scattering angle; finite, from -1 to 1, inclusive.
- `work`: type `&mut [Complex<T>]`; unit dimensionless; writable slice of complex temporary values; at least `work_len(x)` elements; initial values do not matter.

**Result:** type `Result<T, Error>` (`T` is `f32` or `f64`). Dimensionless S34 element, for time factor `exp(-i omega t)` and positive imaginary index for absorption.

**Errors:** An input breaks a limit above, or an intermediate value or result is not finite. The error is `Error::InvalidInput { name, reason }`: correct the argument in `name`. Or the error is `Error::NoValue { reason }`: the inputs pass the checks, but the result is not finite, so use less extreme values.

**Example:**

```rust
use ricemath_mie::{Complex, mueller_s34, work_len};
let x = 1.0_f64; // size parameter
let m = Complex::new(1.5, 0.01); // relative index
let mu = 0.0; // cos(theta): scattering at 90 degrees
let mut work = vec![Complex::default(); work_len(x).unwrap()];
let value = mueller_s34(x, m, mu, &mut work).unwrap();
println!("{value:?}");
```

```text
-0.000500290204697806
```

**Method:** Takes the imaginary part of S2 times the conjugate of S1.
### `phase_function`

**In plain words:** Tells you which directions scattered light is likely to take. Use it to compare directions without changing the total scattered power.

**Call:**

```rust,ignore
pub fn phase_function<T: Float>(
    x: T,
    m: Complex<T>,
    mu: T,
    work: &mut [Complex<T>],
) -> Result<T, Error>
```

**Inputs:**

- `x`: type `T`; unit dimensionless; dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: type `Complex<T>`; unit dimensionless; dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.
- `mu`: type `T`; unit dimensionless; dimensionless cosine of the scattering angle; finite, from -1 to 1, inclusive.
- `work`: type `&mut [Complex<T>]`; unit dimensionless; writable slice of complex temporary values; at least `work_len(x)` elements; initial values do not matter.

**Result:** type `Result<T, Error>` (`T` is `f32` or `f64`). Phase function in sr^-1, with integral 1 over all directions for unpolarized incident light.

**Errors:** An input breaks a limit above, or an intermediate value or result is not finite. Zero scattering makes the function undefined. The error is `Error::InvalidInput { name, reason }`: correct the argument in `name`. Or the error is `Error::NoValue { reason }`: the inputs pass the checks, but the result is not finite, so use less extreme values.

**Example:**

```rust
use ricemath_mie::{Complex, phase_function, work_len};
let x = 1.0_f64; // size parameter
let m = Complex::new(1.5, 0.01); // relative index
let mu = 0.0; // cos(theta): scattering at 90 degrees
let mut work = vec![Complex::default(); work_len(x).unwrap()];
let value = phase_function(x, m, mu, &mut work).unwrap();
println!("{value:?}");
```

```text
0.05739008522806352
```

**Method:** Divides angular intensity by the total scattering normalization.
### `linear_polarization`

**In plain words:** Tells you how strongly scattered light prefers one linear polarization direction. Use it for light that starts with no preferred polarization.

**Call:**

```rust,ignore
pub fn linear_polarization<T: Float>(
    x: T,
    m: Complex<T>,
    mu: T,
    work: &mut [Complex<T>],
) -> Result<T, Error>
```

**Inputs:**

- `x`: type `T`; unit dimensionless; dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: type `Complex<T>`; unit dimensionless; dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.
- `mu`: type `T`; unit dimensionless; dimensionless cosine of the scattering angle; finite, from -1 to 1, inclusive.
- `work`: type `&mut [Complex<T>]`; unit dimensionless; writable slice of complex temporary values; at least `work_len(x)` elements; initial values do not matter.

**Result:** type `Result<T, Error>` (`T` is `f32` or `f64`). Dimensionless degree of linear polarization; positive values prefer the direction perpendicular to the scattering plane.

**Errors:** An input breaks a limit above, or an intermediate value or result is not finite. Zero intensity makes polarization undefined. The error is `Error::InvalidInput { name, reason }`: correct the argument in `name`. Or the error is `Error::NoValue { reason }`: the inputs pass the checks, but the result is not finite, so use less extreme values.

**Example:**

```rust
use ricemath_mie::{Complex, linear_polarization, work_len};
let x = 1.0_f64; // size parameter
let m = Complex::new(1.5, 0.01); // relative index
let mu = 0.0; // cos(theta): scattering at 90 degrees
let mut work = vec![Complex::default(); work_len(x).unwrap()];
let value = linear_polarization(x, m, mu, &mut work).unwrap();
println!("{value:?}");
```

```text
0.9926664279987161
```

**Method:** Divides the difference of the S1 and S2 intensities by their sum.
### `henyey_greenstein_phase`

**In plain words:** Gives a simple estimate of the chance of scattering in a direction. Use it when you know the forward bias but do not need the full sphere calculation.

**Call:**

```rust,ignore
pub fn henyey_greenstein_phase<T: Float>(
    g: T,
    mu: T,
) -> Result<T, Error>
```

**Inputs:**

- `g`: type `T`; unit dimensionless; dimensionless forward bias; finite and strictly between -1 and 1.
- `mu`: type `T`; unit dimensionless; dimensionless cosine of the scattering angle; finite, from -1 to 1, inclusive.

**Result:** type `Result<T, Error>` (`T` is `f32` or `f64`). Phase function in sr^-1, with integral 1 over all directions.

**Errors:** An input breaks a limit above, or an intermediate value or result is not finite. The error is `Error::InvalidInput { name, reason }`: correct the argument in `name`. Or the error is `Error::NoValue { reason }`: the inputs pass the checks, but the result is not finite, so use less extreme values.

**Example:**

```rust
use ricemath_mie::phase::henyey_greenstein_phase;
let value = henyey_greenstein_phase(0.5_f64, 0.0).unwrap();
println!("{value:?}");
```

```text
0.04270575260503062
```

**Method:** Evaluates the Henyey-Greenstein expression.
### `henyey_greenstein_sample`

**In plain words:** Chooses a scattering direction from a random number and a forward bias. Use it to follow light through many scattering events.

**Call:**

```rust,ignore
pub fn henyey_greenstein_sample<T: Float>(
    g: T,
    u: T,
) -> Result<T, Error>
```

**Inputs:**

- `g`: type `T`; unit dimensionless; dimensionless forward bias; finite and strictly between -1 and 1.
- `u`: type `T`; unit dimensionless; dimensionless uniform sample; finite, from 0 to 1, inclusive.

**Result:** type `Result<T, Error>` (`T` is `f32` or `f64`). Dimensionless scattering-angle cosine; sample a separate uniform azimuth to obtain a full direction.

**Errors:** An input breaks a limit above, or an intermediate value or result is not finite. The error is `Error::InvalidInput { name, reason }`: correct the argument in `name`. Or the error is `Error::NoValue { reason }`: the inputs pass the checks, but the result is not finite, so use less extreme values.

**Example:**

```rust
use ricemath_mie::phase::henyey_greenstein_sample;
let mu = henyey_greenstein_sample(0.5_f64, 0.5).unwrap();
println!("{mu:?}");
```

```text
0.6875
```

**Method:** Inverts the cumulative Henyey-Greenstein distribution with a small-bias expansion when the bias modulus is below 0.001.
### `rayleigh_phase`

**In plain words:** Gives the relative chance of each direction for scattering by a very small sphere. Use it for light that starts with no preferred polarization.

**Call:**

```rust,ignore
pub fn rayleigh_phase<T: Float>(mu: T) -> Result<T, Error>
```

**Inputs:**

- `mu`: type `T`; unit dimensionless; dimensionless cosine of the scattering angle; finite, from -1 to 1, inclusive.

**Result:** type `Result<T, Error>` (`T` is `f32` or `f64`). Phase function in sr^-1, with integral 1 over all directions.

**Errors:** An input breaks a limit above, or an intermediate value or result is not finite. The error is `Error::InvalidInput { name, reason }`: correct the argument in `name`. Or the error is `Error::NoValue { reason }`: the inputs pass the checks, but the result is not finite, so use less extreme values.

**Example:**

```rust
use ricemath_mie::phase::rayleigh_phase;
let value = rayleigh_phase(0.0_f64).unwrap();
println!("{value:?}");
```

```text
0.05968310365946075
```

**Method:** Evaluates the Rayleigh angular expression.
### `rayleigh_phase_sample`

**In plain words:** Chooses a scattering direction for a very small sphere from a random number. Use it to follow light through many small-particle scattering events.

**Call:**

```rust,ignore
pub fn rayleigh_phase_sample<T: Float>(u: T) -> Result<T, Error>
```

**Inputs:**

- `u`: type `T`; unit dimensionless; dimensionless uniform sample; finite, from 0 to 1, inclusive.

**Result:** type `Result<T, Error>` (`T` is `f32` or `f64`). Dimensionless scattering-angle cosine; sample a separate uniform azimuth to obtain a full direction.

**Errors:** An input breaks a limit above, or an intermediate value or result is not finite. The error is `Error::InvalidInput { name, reason }`: correct the argument in `name`. Or the error is `Error::NoValue { reason }`: the inputs pass the checks, but the result is not finite, so use less extreme values.

**Example:**

```rust
use ricemath_mie::phase::rayleigh_phase_sample;
let mu = rayleigh_phase_sample(0.5_f64).unwrap();
println!("{mu:?}");
```

```text
0.0
```

**Method:** Solves the cubic inverse of the cumulative Rayleigh distribution.
### `rayleigh_q_sca`

**In plain words:** Estimates how much light a very small sphere redirects. Use it when the sphere is much smaller than the wavelength.

**Call:**

```rust,ignore
pub fn rayleigh_q_sca<T: Float>(x: T, m: Complex<T>) -> Result<T, Error>
```

**Inputs:**

- `x`: type `T`; unit dimensionless; dimensionless size parameter; finite and greater than 0; no upper input limit.
- `m`: type `Complex<T>`; unit dimensionless; dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.

**Result:** type `Result<T, Error>` (`T` is `f32` or `f64`). Dimensionless scattering efficiency. Small-size validity is not checked. No work slice is needed.

**Errors:** An input breaks a limit above, or an intermediate value or result is not finite. A zero denominator in the small-sphere response also gives no value. The error is `Error::InvalidInput { name, reason }`: correct the argument in `name`. Or the error is `Error::NoValue { reason }`: the inputs pass the checks, but the result is not finite, so use less extreme values.

**Example:**

```rust
use ricemath_mie::{Complex, rayleigh_q_sca};
let x = 0.01_f64; // size parameter
let m = Complex::new(1.5, 0.01);
let value = rayleigh_q_sca(x, m).unwrap();
println!("{value:?}");
```

```text
2.3077583311098966e-9
```

**Method:** Uses the Rayleigh dipole expression.
### `rayleigh_q_abs`

**In plain words:** Estimates how much light energy a very small sphere takes in. Use it to estimate heating in the small-sphere limit.

**Call:**

```rust,ignore
pub fn rayleigh_q_abs<T: Float>(x: T, m: Complex<T>) -> Result<T, Error>
```

**Inputs:**

- `x`: type `T`; unit dimensionless; dimensionless size parameter; finite and greater than 0; no upper input limit.
- `m`: type `Complex<T>`; unit dimensionless; dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.

**Result:** type `Result<T, Error>` (`T` is `f32` or `f64`). Dimensionless absorption efficiency. Small-size validity is not checked. No work slice is needed.

**Errors:** An input breaks a limit above, or an intermediate value or result is not finite. A zero denominator in the small-sphere response also gives no value. The error is `Error::InvalidInput { name, reason }`: correct the argument in `name`. Or the error is `Error::NoValue { reason }`: the inputs pass the checks, but the result is not finite, so use less extreme values.

**Example:**

```rust
use ricemath_mie::{Complex, rayleigh_q_abs};
let x = 0.01_f64; // size parameter
let m = Complex::new(1.5, 0.01);
let value = rayleigh_q_abs(x, m).unwrap();
println!("{value:?}");
```

```text
0.00019930740665116087
```

**Method:** Uses the imaginary part of the Rayleigh dipole response.
### `rayleigh_q_ext`

**In plain words:** Estimates how much light a very small sphere removes from a beam. Use it when a small-sphere estimate is sufficient.

**Call:**

```rust,ignore
pub fn rayleigh_q_ext<T: Float>(x: T, m: Complex<T>) -> Result<T, Error>
```

**Inputs:**

- `x`: type `T`; unit dimensionless; dimensionless size parameter; finite and greater than 0; no upper input limit.
- `m`: type `Complex<T>`; unit dimensionless; dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.

**Result:** type `Result<T, Error>` (`T` is `f32` or `f64`). Dimensionless extinction efficiency. Small-size validity is not checked. No work slice is needed.

**Errors:** An input breaks a limit above, or an intermediate value or result is not finite. A zero denominator in the small-sphere response also gives no value. The error is `Error::InvalidInput { name, reason }`: correct the argument in `name`. Or the error is `Error::NoValue { reason }`: the inputs pass the checks, but the result is not finite, so use less extreme values.

**Example:**

```rust
use ricemath_mie::{Complex, rayleigh_q_ext};
let x = 0.01_f64; // size parameter
let m = Complex::new(1.5, 0.01);
let value = rayleigh_q_ext(x, m).unwrap();
println!("{value:?}");
```

```text
0.00019930971440949199
```

**Method:** Adds the Rayleigh scattering and absorption expressions.
### `rayleigh_q_back`

**In plain words:** Estimates how much light a very small sphere returns toward its source. Use it for a simple return-signal calculation.

**Call:**

```rust,ignore
pub fn rayleigh_q_back<T: Float>(
    x: T,
    m: Complex<T>,
) -> Result<T, Error>
```

**Inputs:**

- `x`: type `T`; unit dimensionless; dimensionless size parameter; finite and greater than 0; no upper input limit.
- `m`: type `Complex<T>`; unit dimensionless; dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.

**Result:** type `Result<T, Error>` (`T` is `f32` or `f64`). Dimensionless backscattering efficiency with the same convention as q_back. Small-size validity is not checked. No work slice is needed.

**Errors:** An input breaks a limit above, or an intermediate value or result is not finite. A zero denominator in the small-sphere response also gives no value. The error is `Error::InvalidInput { name, reason }`: correct the argument in `name`. Or the error is `Error::NoValue { reason }`: the inputs pass the checks, but the result is not finite, so use less extreme values.

**Example:**

```rust
use ricemath_mie::{Complex};
use ricemath_mie::rayleigh::rayleigh_q_back;
let x = 0.01_f64; // size parameter
let m = Complex::new(1.5, 0.01);
let value = rayleigh_q_back(x, m).unwrap();
println!("{value:?}");
```

```text
3.4616374966648447e-9
```

**Method:** Uses the backward Rayleigh dipole expression.
### `rayleigh_q_ext_second_order`

**In plain words:** Estimates beam loss with a correction to the simplest small-sphere model. Use it when you need that extra small-size correction.

**Call:**

```rust,ignore
pub fn rayleigh_q_ext_second_order<T: Float>(
    x: T,
    m: Complex<T>,
) -> Result<T, Error>
```

**Inputs:**

- `x`: type `T`; unit dimensionless; dimensionless size parameter; finite and greater than 0; no upper input limit.
- `m`: type `Complex<T>`; unit dimensionless; dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.

**Result:** type `Result<T, Error>` (`T` is `f32` or `f64`). Dimensionless corrected extinction efficiency. Small-size validity is not checked. No work slice is needed.

**Errors:** An input breaks a limit above, or an intermediate value or result is not finite. A zero denominator in the small-sphere response also gives no value. The error is `Error::InvalidInput { name, reason }`: correct the argument in `name`. Or the error is `Error::NoValue { reason }`: the inputs pass the checks, but the result is not finite, so use less extreme values.

**Example:**

```rust
use ricemath_mie::{Complex};
use ricemath_mie::rayleigh::rayleigh_q_ext_second_order;
let x = 0.01_f64; // size parameter
let m = Complex::new(1.5, 0.01);
let value = rayleigh_q_ext_second_order(x, m).unwrap();
println!("{value:?}");
```

```text
0.0001993208844601053
```

**Method:** Applies the second-order Rayleigh extinction expression.
### `anomalous_diffraction_q_ext`

**In plain words:** Estimates how much light a large sphere removes from the beam. Use it when the particle index is close to the medium index.

**Call:**

```rust,ignore
pub fn anomalous_diffraction_q_ext<T: Float>(
    x: T,
    m: Complex<T>,
) -> Result<T, Error>
```

**Inputs:**

- `x`: type `T`; unit dimensionless; dimensionless size parameter; finite and greater than 0; no upper input limit.
- `m`: type `Complex<T>`; unit dimensionless; dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.

**Result:** type `Result<T, Error>` (`T` is `f32` or `f64`). Dimensionless efficiency. The approximation needs x much greater than 1 and an index close to 1; these conditions are not checked.

**Errors:** An input breaks a limit above, or an intermediate value or result is not finite. The error is `Error::InvalidInput { name, reason }`: correct the argument in `name`. Or the error is `Error::NoValue { reason }`: the inputs pass the checks, but the result is not finite, so use less extreme values.

**Example:**

```rust
use ricemath_mie::{Complex};
use ricemath_mie::efficiency::anomalous_diffraction_q_ext;
let x = 5.0_f64; // size parameter
let m = Complex::new(1.05, 0.001);
let value = anomalous_diffraction_q_ext(x, m).unwrap();
println!("{value:?}");
```

```text
0.135577042470318
```

**Method:** Evaluates the anomalous diffraction expression with a series near zero.
### `anomalous_diffraction_q_abs`

**In plain words:** Estimates how much light a large sphere takes in. Use it when the particle index is close to the medium index.

**Call:**

```rust,ignore
pub fn anomalous_diffraction_q_abs<T: Float>(
    x: T,
    m: Complex<T>,
) -> Result<T, Error>
```

**Inputs:**

- `x`: type `T`; unit dimensionless; dimensionless size parameter; finite and greater than 0; no upper input limit.
- `m`: type `Complex<T>`; unit dimensionless; dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.

**Result:** type `Result<T, Error>` (`T` is `f32` or `f64`). Dimensionless efficiency. The approximation needs x much greater than 1 and an index close to 1; these conditions are not checked.

**Errors:** An input breaks a limit above, or an intermediate value or result is not finite. The error is `Error::InvalidInput { name, reason }`: correct the argument in `name`. Or the error is `Error::NoValue { reason }`: the inputs pass the checks, but the result is not finite, so use less extreme values.

**Example:**

```rust
use ricemath_mie::{Complex};
use ricemath_mie::efficiency::anomalous_diffraction_q_abs;
let x = 5.0_f64; // size parameter
let m = Complex::new(1.05, 0.001);
let value = anomalous_diffraction_q_abs(x, m).unwrap();
println!("{value:?}");
```

```text
0.01323386445204133
```

**Method:** Evaluates the anomalous diffraction expression with a series near zero.
### `size_parameter`

**In plain words:** Compares the particle size with the light wavelength in its surroundings. Use it to turn measured lengths into the input for scattering functions.

**Call:**

```rust,ignore
pub fn size_parameter<T: Float>(
    radius: T,
    wavelength: T,
    n_medium: T,
) -> Result<T, Error>
```

**Inputs:**

- `radius`: type `T`; unit length (one unit for all lengths); particle radius in your chosen length unit; finite and greater than 0.
- `wavelength`: type `T`; unit length (one unit for all lengths); vacuum wavelength in the same length unit as radius; finite and greater than 0.
- `n_medium`: type `T`; unit dimensionless; dimensionless real index of the surrounding medium; finite and greater than 0.

**Result:** type `Result<T, Error>` (`T` is `f32` or `f64`). Dimensionless size parameter; the result is not restricted to the Mie input range.

**Errors:** An input breaks a limit above, or an intermediate value or result is not finite. The error is `Error::InvalidInput { name, reason }`: correct the argument in `name`. Or the error is `Error::NoValue { reason }`: the inputs pass the checks, but the result is not finite, so use less extreme values.

**Example:**

```rust
use ricemath_mie::{size_parameter};
let radius = 100e-9_f64; // metres
let wavelength = 550e-9; // metres, in vacuum
let x = size_parameter(radius, wavelength, 1.0).unwrap();
println!("{x:?}");
```

```text
1.1423973285781066
```

**Method:** Multiplies radius by two pi and medium index, then divides by vacuum wavelength.
### `relative_index`

**In plain words:** Compares the optical material of the particle with its surroundings. Use it before a scattering call when you have the particle and medium indices.

**Call:**

```rust,ignore
pub fn relative_index<T: Float>(
    m_particle: Complex<T>,
    n_medium: T,
) -> Result<Complex<T>, Error>
```

**Inputs:**

- `m_particle`: type `Complex<T>`; unit dimensionless; dimensionless particle complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.
- `n_medium`: type `T`; unit dimensionless; dimensionless real index of the surrounding medium; finite and greater than 0.

**Result:** type `Result<Complex<T>, Error>` (`T` is `f32` or `f64`). Dimensionless complex relative index; its modulus is not capped, so check its range before a Mie call.

**Errors:** An input breaks a limit above, or an intermediate value or result is not finite. The error is `Error::InvalidInput { name, reason }`: correct the argument in `name`. Or the error is `Error::NoValue { reason }`: the inputs pass the checks, but the result is not finite, so use less extreme values.

**Example:**

```rust
use ricemath_mie::{Complex, relative_index};
let m = relative_index(Complex::new(1.5, 0.01), 1.33_f64).unwrap();
println!("{m:?}");
```

```text
Complex { re: 1.1278195488721805, im: 0.007518796992481203 }
```

**Method:** Divides each particle-index part by the real medium index.
### `cross_section`

**In plain words:** Turns an efficiency into an effective area. Use it to calculate how strongly one particle affects the light beam.

**Call:**

```rust,ignore
pub fn cross_section<T: Float>(q: T, radius: T) -> Result<T, Error>
```

**Inputs:**

- `q`: type `T`; unit dimensionless; dimensionless efficiency; finite and at least 0.
- `radius`: type `T`; unit length (one unit for all lengths); particle radius in your chosen length unit; finite and greater than 0.

**Result:** type `Result<T, Error>` (`T` is `f32` or `f64`). Effective area in your length unit squared.

**Errors:** An input breaks a limit above, or an intermediate value or result is not finite. The error is `Error::InvalidInput { name, reason }`: correct the argument in `name`. Or the error is `Error::NoValue { reason }`: the inputs pass the checks, but the result is not finite, so use less extreme values.

**Example:**

```rust
use ricemath_mie::{cross_section};
let area = cross_section(2.0_f64, 100e-9).unwrap(); // square metres
println!("{area:?}");
```

```text
6.283185307179586e-14
```

**Method:** Multiplies efficiency by the circular outline area.
### `radius_from_size_parameter`

**In plain words:** Tells you the particle radius for a chosen optical size. Use it when you know the wavelength and surrounding material.

**Call:**

```rust,ignore
pub fn radius_from_size_parameter<T: Float>(
    x: T,
    wavelength: T,
    n_medium: T,
) -> Result<T, Error>
```

**Inputs:**

- `x`: type `T`; unit dimensionless; dimensionless size parameter; finite and greater than 0; no upper input limit.
- `wavelength`: type `T`; unit length (one unit for all lengths); vacuum wavelength in the same length unit as radius; finite and greater than 0.
- `n_medium`: type `T`; unit dimensionless; dimensionless real index of the surrounding medium; finite and greater than 0.

**Result:** type `Result<T, Error>` (`T` is `f32` or `f64`). Radius in the wavelength length unit; no Mie size-range check is applied.

**Errors:** An input breaks a limit above, or an intermediate value or result is not finite. The error is `Error::InvalidInput { name, reason }`: correct the argument in `name`. Or the error is `Error::NoValue { reason }`: the inputs pass the checks, but the result is not finite, so use less extreme values.

**Example:**

```rust
use ricemath_mie::physical::radius_from_size_parameter;
let radius = radius_from_size_parameter(1.0_f64, 550e-9, 1.0).unwrap();
println!("{radius:?}"); // metres
```

```text
8.753521870054244e-8
```

**Method:** Inverts the size-parameter definition for radius.
### `wavelength_from_size_parameter`

**In plain words:** Tells you which vacuum wavelength gives a chosen optical size. Use it to choose light for a particle of known radius.

**Call:**

```rust,ignore
pub fn wavelength_from_size_parameter<T: Float>(
    x: T,
    radius: T,
    n_medium: T,
) -> Result<T, Error>
```

**Inputs:**

- `x`: type `T`; unit dimensionless; dimensionless size parameter; finite and greater than 0; no upper input limit.
- `radius`: type `T`; unit length (one unit for all lengths); particle radius in your chosen length unit; finite and greater than 0.
- `n_medium`: type `T`; unit dimensionless; dimensionless real index of the surrounding medium; finite and greater than 0.

**Result:** type `Result<T, Error>` (`T` is `f32` or `f64`). Vacuum wavelength in the radius length unit; no Mie size-range check is applied.

**Errors:** An input breaks a limit above, or an intermediate value or result is not finite. The error is `Error::InvalidInput { name, reason }`: correct the argument in `name`. Or the error is `Error::NoValue { reason }`: the inputs pass the checks, but the result is not finite, so use less extreme values.

**Example:**

```rust
use ricemath_mie::physical::wavelength_from_size_parameter;
let wavelength =
    wavelength_from_size_parameter(1.0_f64, 100e-9, 1.0).unwrap();
println!("{wavelength:?}"); // metres
```

```text
6.283185307179586e-7
```

**Method:** Inverts the size-parameter definition for wavelength.
### `efficiency_from_cross_section`

**In plain words:** Turns an effective area into an efficiency. Use it to compare results for particles with different radii.

**Call:**

```rust,ignore
pub fn efficiency_from_cross_section<T: Float>(
    c: T,
    radius: T,
) -> Result<T, Error>
```

**Inputs:**

- `c`: type `T`; unit length unit squared; cross section in the radius length unit squared; finite and at least 0.
- `radius`: type `T`; unit length (one unit for all lengths); particle radius in your chosen length unit; finite and greater than 0.

**Result:** type `Result<T, Error>` (`T` is `f32` or `f64`). Dimensionless efficiency.

**Errors:** An input breaks a limit above, or an intermediate value or result is not finite. The error is `Error::InvalidInput { name, reason }`: correct the argument in `name`. Or the error is `Error::NoValue { reason }`: the inputs pass the checks, but the result is not finite, so use less extreme values.

**Example:**

```rust
use ricemath_mie::physical::efficiency_from_cross_section;
let q = efficiency_from_cross_section(6.0e-14_f64, 100e-9).unwrap();
println!("{q:?}");
```

```text
1.9098593171027443
```

**Method:** Divides cross section by the circular outline area.
### `mass_extinction_coefficient`

**In plain words:** Tells you the beam loss per unit mass of particles. Use it when your particle amount is given as a mass.

**Call:**

```rust,ignore
pub fn mass_extinction_coefficient<T: Float>(
    q_ext: T,
    radius: T,
    density: T,
) -> Result<T, Error>
```

**Inputs:**

- `q_ext`: type `T`; unit dimensionless; dimensionless extinction efficiency; finite and at least 0.
- `radius`: type `T`; unit length (one unit for all lengths); particle radius in your chosen length unit; finite and greater than 0.
- `density`: type `T`; unit none; particle material mass per volume in units consistent with radius; finite and greater than 0.

**Result:** type `Result<T, Error>` (`T` is `f32` or `f64`). Area per mass; metres and kg/m^3 give m^2/kg.

**Errors:** An input breaks a limit above, or an intermediate value or result is not finite. The error is `Error::InvalidInput { name, reason }`: correct the argument in `name`. Or the error is `Error::NoValue { reason }`: the inputs pass the checks, but the result is not finite, so use less extreme values.

**Example:**

```rust
use ricemath_mie::physical::mass_extinction_coefficient;
let k = mass_extinction_coefficient(2.0_f64, 100e-9, 1000.0).unwrap();
println!("{k:?}");
```

```text
15000.000000000002
```

**Method:** Divides three times extinction efficiency by four times density and radius.
### `Complex::new`

**In plain words:** Builds a complex number from its two parts. Use it for a material that can absorb light.

**Call:**

```rust,ignore
pub const fn new(re: T, im: T) -> Self
```

**Inputs:**

- `re`: type `T`; unit any one unit, the same for both; real and imaginary parts in the same unit; any values are accepted.
- `im`: type `T`; unit any one unit, the same for both; real and imaginary parts in the same unit; any values are accepted.

**Result:** type `Self` (`T` is `f32` or `f64`). A complex number with the supplied parts.

**Errors:** No input validation or Error return; nonfinite inputs or overflow can give nonfinite values.

**Example:**

```rust
use ricemath_mie::{Complex};
let z = Complex::new(1.5_f64, 0.01);
println!("{z:?}");
```

```text
Complex { re: 1.5, im: 0.01 }
```

**Method:** Stores the two parts unchanged.
### `Complex::real`

**In plain words:** Builds a complex number with no imaginary part. Use it for a material that does not absorb light.

**Call:**

```rust,ignore
pub fn real(re: T) -> Self
```

**Inputs:**

- `re`: type `T`; unit none; real part in your chosen unit; any value is accepted.

**Result:** type `Self` (`T` is `f32` or `f64`). A complex number with imaginary part zero.

**Errors:** No input validation or Error return; nonfinite inputs or overflow can give nonfinite values.

**Example:**

```rust
use ricemath_mie::{Complex};
let z = Complex::real(1.5_f64);
println!("{z:?}");
```

```text
Complex { re: 1.5, im: 0.0 }
```

**Method:** Stores the real part and zero.
### `Complex::conj`

**In plain words:** Reverses the sign of the imaginary part. Use it to combine wave amplitudes in intensity calculations.

**Call:**

```rust,ignore
pub fn conj(self) -> Self
```

**Inputs:**

- `self`: unit dimensionless; a complex number; any component values are accepted; units depend on the value you represent.

**Result:** type `Self` (`T` is `f32` or `f64`). Complex conjugate in the input unit.

**Errors:** No input validation or Error return; nonfinite inputs or overflow can give nonfinite values.

**Example:**

```rust
use ricemath_mie::{Complex};
let z = Complex::new(1.5_f64, 0.01).conj();
println!("{z:?}");
```

```text
Complex { re: 1.5, im: -0.01 }
```

**Method:** Negates the imaginary part.
### `Complex::norm_sqr`

**In plain words:** Tells you the squared size of a complex number. Use it to get intensity from a wave amplitude.

**Call:**

```rust,ignore
pub fn norm_sqr(self) -> T
```

**Inputs:**

- `self`: unit dimensionless; a complex number; any component values are accepted; units depend on the value you represent.

**Result:** type `T` (`T` is `f32` or `f64`). Squared modulus in the input unit squared; large parts can overflow.

**Errors:** No input validation or Error return; nonfinite inputs or overflow can give nonfinite values.

**Example:**

```rust
use ricemath_mie::{Complex};
let n = Complex::new(3.0_f64, 4.0).norm_sqr();
println!("{n:?}");
```

```text
25.0
```

**Method:** Adds the squares of the two parts.
### `Complex::abs`

**In plain words:** Tells you the size of a complex number. Use it to check how large an index or amplitude is.

**Call:**

```rust,ignore
pub fn abs(self) -> T
```

**Inputs:**

- `self`: unit dimensionless; a complex number; any component values are accepted; units depend on the value you represent.

**Result:** type `T` (`T` is `f32` or `f64`). Nonnegative modulus in the input unit.

**Errors:** No input validation or Error return; nonfinite inputs or overflow can give nonfinite values.

**Example:**

```rust
use ricemath_mie::{Complex};
let n = Complex::new(3.0_f64, 4.0).abs();
println!("{n:?}");
```

```text
5.0
```

**Method:** Uses hypot to avoid overflow from squaring each part.
### `Complex::scale`

**In plain words:** Changes the size of a complex number by a real factor. Use it to adjust both parts by the same amount.

**Call:**

```rust,ignore
pub fn scale(self, s: T) -> Self
```

**Inputs:**

- `self`: unit dimensionless; a complex number; any component values are accepted; units depend on the value you represent.
- `s`: type `T`; unit none; real multiplier; any value is accepted; units multiply with the input units.

**Result:** type `Self` (`T` is `f32` or `f64`). The scaled complex number.

**Errors:** No input validation or Error return; nonfinite inputs or overflow can give nonfinite values.

**Example:**

```rust
use ricemath_mie::{Complex};
let z = Complex::new(3.0_f64, 4.0).scale(0.5);
println!("{z:?}");
```

```text
Complex { re: 1.5, im: 2.0 }
```

**Method:** Multiplies each part by the real factor.
### `Complex::is_finite`

**In plain words:** Checks whether both parts are ordinary finite numbers. Use it before you accept a complex result.

**Call:**

```rust,ignore
pub fn is_finite(self) -> bool
```

**Inputs:**

- `self`: unit dimensionless; a complex number; any component values are accepted; units depend on the value you represent.

**Result:** type `bool` (`T` is `f32` or `f64`). A Boolean: true only when both parts are finite.

**Errors:** Never returns an error; reports false for a nonfinite part.

**Example:**

```rust
use ricemath_mie::{Complex};
let ok = Complex::new(3.0_f64, 4.0).is_finite();
println!("{ok}");
```

```text
true
```

**Method:** Tests both components for finiteness.
### `Float::from_f64`

**In plain words:** Converts a double-precision value to the number type in use. Use it to make a constant for either precision.

**Call:**

```rust,ignore
fn from_f64(v: f64) -> Self
```

**Inputs:**

- `v`: type `f64`; unit any unit; f64 value in any unit; any value is accepted.

**Result:** type `Self` (`T` is `f32` or `f64`). Value in the target type and input unit; conversion to f32 can round or overflow.

**Errors:** No input validation or Error return; nonfinite inputs or overflow can give nonfinite values.

**Example:**

```rust
use ricemath_mie::{Float};
let v: f32 = Float::from_f64(0.1);
println!("{v:?}");
```

```text
0.1
```

**Method:** Rounds to nearest with ties to even for f32 and preserves f64.
### `Float::to_f64`

**In plain words:** Converts a value to double precision. Use it when an interface needs f64.

**Call:**

```rust,ignore
fn to_f64(self) -> f64
```

**Inputs:**

- `self`: unit none; a floating point value; any value is accepted; units follow your quantity.

**Result:** type `f64` (`T` is `f32` or `f64`). Exact f64 representation in the input unit for finite f32 and f64 values.

**Errors:** No input validation or Error return; nonfinite inputs or overflow can give nonfinite values.

**Example:**

```rust
use ricemath_mie::{Float};
let v = Float::to_f64(0.5_f32);
println!("{v:?}");
```

```text
0.5
```

**Method:** Widens f32 or preserves f64.
### `Float::abs`

**In plain words:** Removes the sign from a real number. Use it to compare a size with a limit.

**Call:**

```rust,ignore
fn abs(self) -> Self
```

**Inputs:**

- `self`: unit none; a floating point value; any value is accepted; units follow your quantity.

**Result:** type `Self` (`T` is `f32` or `f64`). Nonnegative magnitude in the input unit.

**Errors:** No input validation or Error return; nonfinite inputs or overflow can give nonfinite values.

**Example:**

```rust
use ricemath_mie::{Float};
let v = Float::abs(-2.5_f64);
println!("{v:?}");
```

```text
2.5
```

**Method:** Clears the sign bit.
### `Float::min`

**In plain words:** Chooses the smaller of two numbers. Use it to set an upper bound on a value.

**Call:**

```rust,ignore
fn min(self, other: Self) -> Self
```

**Inputs:**

- `self`: unit none; a floating point value; any value is accepted; units follow your quantity.
- `other`: type `Self`; unit any one unit, the same for both; any floating point value in the same unit.; none stated

**Result:** type `Self` (`T` is `f32` or `f64`). The smaller value; returns other when self is NaN, and returns NaN when other is NaN.

**Errors:** No input validation or Error return; nonfinite inputs or overflow can give nonfinite values.

**Example:**

```rust
use ricemath_mie::{Float};
let v = Float::min(1.0_f64, 2.0);
println!("{v:?}");
```

```text
1.0
```

**Method:** Compares self with other.
### `Float::max`

**In plain words:** Chooses the larger of two numbers. Use it to set a lower bound on a value.

**Call:**

```rust,ignore
fn max(self, other: Self) -> Self
```

**Inputs:**

- `self`: unit none; a floating point value; any value is accepted; units follow your quantity.
- `other`: type `Self`; unit any one unit, the same for both; any floating point value in the same unit.; none stated

**Result:** type `Self` (`T` is `f32` or `f64`). The larger value; returns other when self is NaN, and returns NaN when other is NaN.

**Errors:** No input validation or Error return; nonfinite inputs or overflow can give nonfinite values.

**Example:**

```rust
use ricemath_mie::{Float};
let v = Float::max(1.0_f64, 2.0);
println!("{v:?}");
```

```text
2.0
```

**Method:** Compares self with other.
### `Float::sqrt`

**In plain words:** Finds the nonnegative number whose square is the input. Use it to turn a squared size back into a size.

**Call:**

```rust,ignore
fn sqrt(self) -> Self
```

**Inputs:**

- `self`: unit none; a floating point value; any value is accepted; units follow your quantity.

**Result:** type `Self` (`T` is `f32` or `f64`). Square root with square-root units; negative inputs give NaN.

**Errors:** No input validation or Error return; nonfinite inputs or overflow can give nonfinite values.

**Example:**

```rust
use ricemath_mie::{Float};
let v = Float::sqrt(2.0_f64);
println!("{v:?}");
```

```text
1.4142135623730951
```

**Method:** Calls the libm square root.
### `Float::cbrt`

**In plain words:** Finds the real number whose cube is the input. Use it when a size rule needs a cube root.

**Call:**

```rust,ignore
fn cbrt(self) -> Self
```

**Inputs:**

- `self`: unit none; a floating point value; any value is accepted; units follow your quantity.

**Result:** type `Self` (`T` is `f32` or `f64`). Cube root with cube-root units, including for negative inputs.

**Errors:** No input validation or Error return; nonfinite inputs or overflow can give nonfinite values.

**Example:**

```rust
use ricemath_mie::{Float};
let v = Float::cbrt(27.0_f64);
println!("{v:?}");
```

```text
3.0
```

**Method:** Calls the libm cube root.
### `Float::sin`

**In plain words:** Finds the sine of an angle. Use it in a wave or direction calculation.

**Call:**

```rust,ignore
fn sin(self) -> Self
```

**Inputs:**

- `self`: unit none; angle in radians; any value is accepted; infinite angles give NaN.

**Result:** type `Self` (`T` is `f32` or `f64`). Dimensionless sine.

**Errors:** No input validation or Error return; nonfinite inputs or overflow can give nonfinite values.

**Example:**

```rust
use ricemath_mie::{Float};
let v = Float::sin(1.0_f64);
println!("{v:?}");
```

```text
0.8414709848078965
```

**Method:** Calls the libm sine.
### `Float::cos`

**In plain words:** Finds the cosine of an angle. Use it to turn an angle into the direction input for scattering.

**Call:**

```rust,ignore
fn cos(self) -> Self
```

**Inputs:**

- `self`: unit none; angle in radians; any value is accepted; infinite angles give NaN.

**Result:** type `Self` (`T` is `f32` or `f64`). Dimensionless cosine.

**Errors:** No input validation or Error return; nonfinite inputs or overflow can give nonfinite values.

**Example:**

```rust
use ricemath_mie::{Float};
let v = Float::cos(1.0_f64);
println!("{v:?}");
```

```text
0.5403023058681398
```

**Method:** Calls the libm cosine.
### `Float::hypot`

**In plain words:** Finds a distance from two perpendicular components. Use it to find the size of a complex number without squaring large parts directly.

**Call:**

```rust,ignore
fn hypot(self, other: Self) -> Self
```

**Inputs:**

- `self`: unit none; a floating point value; any value is accepted; units follow your quantity.
- `other`: type `Self`; unit any one unit, the same for both; second component in the same unit; any value is accepted.

**Result:** type `Self` (`T` is `f32` or `f64`). Nonnegative distance in the input unit.

**Errors:** No input validation or Error return; nonfinite inputs or overflow can give nonfinite values.

**Example:**

```rust
use ricemath_mie::{Float};
let v = Float::hypot(3.0_f64, 4.0);
println!("{v:?}");
```

```text
5.0
```

**Method:** Calls the libm hypot function.
### `Float::is_nan`

**In plain words:** Checks whether a number represents an undefined value. Use it when you need to identify NaN.

**Call:**

```rust,ignore
fn is_nan(self) -> bool
```

**Inputs:**

- `self`: unit none; a floating point value; any value is accepted; units follow your quantity.

**Result:** type `bool` (`T` is `f32` or `f64`). A Boolean: true for NaN.

**Errors:** Never returns an error; returns a Boolean.

**Example:**

```rust
use ricemath_mie::{Float};
let v = Float::is_nan(f64::NAN);
println!("{v}");
```

```text
true
```

**Method:** Tests the floating point representation.
### `Float::is_finite`

**In plain words:** Checks whether a number is finite. Use it to reject infinite or undefined results.

**Call:**

```rust,ignore
fn is_finite(self) -> bool
```

**Inputs:**

- `self`: unit none; a floating point value; any value is accepted; units follow your quantity.

**Result:** type `bool` (`T` is `f32` or `f64`). A Boolean: false for infinity and NaN.

**Errors:** Never returns an error; returns a Boolean.

**Example:**

```rust
use ricemath_mie::{Float};
let v = Float::is_finite(1.0_f64);
println!("{v}");
```

```text
true
```

**Method:** Tests the floating point representation. --- **[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library. Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-mie/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-mie/blob/main/LICENSE-APACHE), at your option. <!-- user-page -->

### size_parameter_u

**In plain words:** Gives the size parameter and its standard deviation from a measured radius, wavelength and medium index.

**More detail:** The value is the plain `size_parameter` result. The standard deviation comes from the exact partial derivatives of the formula.

**How it fits:** Use it in place of [`size_parameter`](#size_parameter) when the inputs are measured.

**Inputs:**

- `radius`: measured radius; finite and greater than 0.
- `wavelength`: measured vacuum wavelength in the same unit; finite and greater than 0.
- `n_medium`: measured dimensionless index; finite and greater than 0.

**Result:** The size parameter with its standard deviation and an optional `near_limit` warning.

**It fails when:** A standard deviation is negative, infinite or NaN, or the plain call fails.

**Method:** Adds the squares of each partial derivative times each standard deviation.

### size_parameter_propagate

**In plain words:** Gives the same result as `size_parameter_u` from arrays, with an optional correlation matrix, and also the gradient.

**More detail:** The gradient holds the partial derivative of every input, also of an exact input.

**How it fits:** Use it when inputs are linked; see [`size_parameter_u`](#size_parameter_u) for independent inputs.

**Inputs:**

- `values`: radius, wavelength and medium index, as in the plain call.
- `std_devs`: one standard deviation for each value; at least 0.
- `correlation`: none, or a symmetric matrix with a diagonal of 1 that is positive semidefinite.

**Result:** The output with its standard deviation and the gradient of three numbers.

**It fails when:** A standard deviation or the matrix is not valid, or the plain call fails.

**Method:** Uses the sum over i and j of the gradient, the standard deviations and the correlation.

### relative_index_u

**In plain words:** Gives the relative refractive index and its standard deviations from a measured particle index and medium index.

**More detail:** The inputs are the real part, the imaginary part and the medium index. The result has a real part and an imaginary part, each with a standard deviation.

**How it fits:** Use it in place of [`relative_index`](#relative_index) when the inputs are measured.

**Inputs:**

- `m_re`: measured real part of the particle index; at least 0.
- `m_im`: measured imaginary part; at least 0.
- `n_medium`: measured medium index; finite and greater than 0.

**Result:** A real part and an imaginary part, each with a standard deviation and an optional `near_limit` warning.

**It fails when:** A standard deviation is not valid, or the plain call fails.

**Method:** Divides each part by the medium index and uses the exact derivatives.

### relative_index_propagate

**In plain words:** Gives the same result as `relative_index_u` from arrays, with an optional correlation matrix, and also the gradients.

**More detail:** It returns the real part and the imaginary part, each with its gradient of three numbers.

**How it fits:** Use it when inputs are linked; see [`relative_index_u`](#relative_index_u).

**Inputs:**

- `values`: real part, imaginary part and medium index.
- `std_devs`: one standard deviation for each value; at least 0.
- `correlation`: none, or a symmetric matrix with a diagonal of 1 that is positive semidefinite.

**Result:** Two outputs with their gradients.

**It fails when:** A standard deviation or the matrix is not valid, or the plain call fails.

**Method:** Uses the sum over i and j of the gradient, the standard deviations and the correlation.

### rayleigh_phase_u

**In plain words:** Gives the Rayleigh phase density and its standard deviation from a measured scattering cosine.

**More detail:** The value is the plain result. The standard deviation uses the exact derivative `3 mu / (8 pi)`.

**How it fits:** Use it in place of [`rayleigh_phase`](#rayleigh_phase) when the cosine is measured.

**Inputs:**

- `mu`: measured scattering cosine; from -1 to 1.

**Result:** The density with its standard deviation. The warning `near_limit` names `mu` when it may leave the range.

**It fails when:** The standard deviation is not valid, or the plain call fails.

**Method:** Multiplies the exact derivative by the standard deviation.

### rayleigh_phase_propagate

**In plain words:** Gives the same result as `rayleigh_phase_u` from arrays, and also the gradient.

**More detail:** One input, so the correlation matrix has one entry, 1.

**How it fits:** See [`rayleigh_phase_u`](#rayleigh_phase_u).

**Inputs:**

- `values`: the cosine in an array of one.
- `std_devs`: its standard deviation in an array of one.
- `correlation`: none, or the matrix with one entry, 1.

**Result:** The output with its standard deviation and the gradient of one number.

**It fails when:** The standard deviation or the matrix is not valid, or the plain call fails.

**Method:** Multiplies the exact derivative by the standard deviation.

### henyey_greenstein_phase_u

**In plain words:** Gives the Henyey-Greenstein phase density and its standard deviation from a measured mean cosine and scattering cosine.

**More detail:** The value is the plain result. The standard deviation uses the exact derivatives with respect to `g` and `mu`.

**How it fits:** Use it in place of [`henyey_greenstein_phase`](#henyey_greenstein_phase) when the inputs are measured.

**Inputs:**

- `g`: measured mean cosine; greater than -1 and less than 1.
- `mu`: measured scattering cosine; from -1 to 1.

**Result:** The density with its standard deviation. The warning `near_limit` names the first input that may leave its range.

**It fails when:** A standard deviation is not valid, or the plain call fails.

**Method:** Adds the squares of each partial derivative times each standard deviation.

### henyey_greenstein_phase_propagate

**In plain words:** Gives the same result as `henyey_greenstein_phase_u` from arrays, with an optional correlation matrix, and also the gradient.

**More detail:** The gradient holds the derivative with respect to `g` and to `mu`, also when an input is exact.

**How it fits:** See [`henyey_greenstein_phase_u`](#henyey_greenstein_phase_u).

**Inputs:**

- `values`: `g` and `mu`.
- `std_devs`: one standard deviation for each value; at least 0.
- `correlation`: none, or a symmetric matrix with a diagonal of 1 that is positive semidefinite.

**Result:** The output with its standard deviation and the gradient of two numbers.

**It fails when:** A standard deviation or the matrix is not valid, or the plain call fails.

**Method:** Uses the sum over i and j of the gradient, the standard deviations and the correlation.

### henyey_greenstein_sample_u

**In plain words:** Gives a sampled scattering cosine and its standard deviation from a measured mean cosine and a measured uniform number.

**More detail:** The value is the plain result. The standard deviation uses the exact derivatives with respect to `g` and `u`.

**How it fits:** Use it in place of [`henyey_greenstein_sample`](#henyey_greenstein_sample) when the inputs are measured.

**Inputs:**

- `g`: measured mean cosine; greater than -1 and less than 1.
- `u`: measured uniform number; from 0 to 1.

**Result:** The cosine with its standard deviation. The warning `near_limit` names the first input that may leave its range.

**It fails when:** A standard deviation is not valid, or the plain call fails.

**Method:** Adds the squares of each partial derivative times each standard deviation.

### henyey_greenstein_sample_propagate

**In plain words:** Gives the same result as `henyey_greenstein_sample_u` from arrays, with an optional correlation matrix, and also the gradient.

**More detail:** The gradient holds the derivative with respect to `g` and to `u`, also when an input is exact.

**How it fits:** See [`henyey_greenstein_sample_u`](#henyey_greenstein_sample_u).

**Inputs:**

- `values`: `g` and `u`.
- `std_devs`: one standard deviation for each value; at least 0.
- `correlation`: none, or a symmetric matrix with a diagonal of 1 that is positive semidefinite.

**Result:** The output with its standard deviation and the gradient of two numbers.

**It fails when:** A standard deviation or the matrix is not valid, or the plain call fails.

**Method:** Uses the sum over i and j of the gradient, the standard deviations and the correlation.

### rayleigh_phase_sample_u

**In plain words:** Gives a sampled scattering cosine and its standard deviation from a measured uniform number.

**More detail:** The value is the plain result. The standard deviation uses the implicit derivative `8 / (3 (1 + mu^2))` of the equation that the sample solves.

**How it fits:** Use it in place of [`rayleigh_phase_sample`](#rayleigh_phase_sample) when the uniform number is measured.

**Inputs:**

- `u`: measured uniform number; from 0 to 1.

**Result:** The cosine with its standard deviation. The warning `near_limit` names `u` when it may leave the range.

**It fails when:** The standard deviation is not valid, or the plain call fails.

**Method:** Multiplies the implicit derivative by the standard deviation.

### rayleigh_phase_sample_propagate

**In plain words:** Gives the same result as `rayleigh_phase_sample_u` from arrays, and also the gradient.

**More detail:** One input, so the correlation matrix has one entry, 1.

**How it fits:** See [`rayleigh_phase_sample_u`](#rayleigh_phase_sample_u).

**Inputs:**

- `values`: the uniform number in an array of one.
- `std_devs`: its standard deviation in an array of one.
- `correlation`: none, or the matrix with one entry, 1.

**Result:** The output with its standard deviation and the gradient of one number.

**It fails when:** The standard deviation or the matrix is not valid, or the plain call fails.

**Method:** Multiplies the implicit derivative by the standard deviation.

### anomalous_diffraction_q_ext_u

**In plain words:** Gives the result of `anomalous_diffraction_q_ext` with its standard deviation from measured `x`, `m.re` and `m.im`.

**More detail:** The value is the plain result. The standard deviation comes from the exact partial derivatives of the closed form. The division seams of the closed form have a value step of 0, so no output is unavailable. A `near_limit` warning shows when an input is within 2 standard deviations of its range.
The method is the propagation of uncertainty.

**How it fits:** Use it in place of [`anomalous_diffraction_q_ext`](#anomalous_diffraction_q_ext) when the inputs are measured.

**Inputs:**

- `x`: measured size parameter; finite and greater than 0.
- `m_re`: measured real part of the relative index; at least 0.
- `m_im`: measured imaginary part of the relative index; at least 0.

**Result:** The efficiency with its standard deviation and an optional `near_limit` warning.

**It fails when:** A standard deviation is negative, infinite or NaN, or the plain call fails.

**Method:** Adds the squares of each partial derivative times each standard deviation.

### anomalous_diffraction_q_ext_propagate

**In plain words:** Gives the same result as `anomalous_diffraction_q_ext_u` from arrays, with an optional correlation matrix, and also the gradient.

**More detail:** The gradient holds the partial derivative of every input, also of an exact input.
The method is the propagation of uncertainty.

**How it fits:** Use it when inputs are linked; see [`anomalous_diffraction_q_ext_u`](#anomalous_diffraction_q_ext_u) for independent inputs.

**Inputs:**

- `values`: `x`, `m.re` and `m.im`, as in the plain call.
- `std_devs`: one standard deviation for each value; at least 0.
- `correlation`: none, or a symmetric matrix with a diagonal of 1 that is positive semidefinite.

**Result:** The output with its standard deviation and the gradient of three numbers.

**It fails when:** A standard deviation or the matrix is not valid, or the plain call fails.

**Method:** Uses the sum over i and j of the gradient, the standard deviations and the correlation.

### anomalous_diffraction_q_abs_u

**In plain words:** Gives the result of `anomalous_diffraction_q_abs` with its standard deviation from measured `x`, `m.re` and `m.im`.

**More detail:** The value is the plain result. The standard deviation comes from the exact partial derivatives of the closed form. The division seams of the closed form have a value step of 0, so no output is unavailable. A `near_limit` warning shows when an input is within 2 standard deviations of its range.
The method is the propagation of uncertainty.

**How it fits:** Use it in place of [`anomalous_diffraction_q_abs`](#anomalous_diffraction_q_abs) when the inputs are measured.

**Inputs:**

- `x`: measured size parameter; finite and greater than 0.
- `m_re`: measured real part of the relative index; at least 0.
- `m_im`: measured imaginary part of the relative index; at least 0.

**Result:** The efficiency with its standard deviation and an optional `near_limit` warning.

**It fails when:** A standard deviation is negative, infinite or NaN, or the plain call fails.

**Method:** Adds the squares of each partial derivative times each standard deviation.

### anomalous_diffraction_q_abs_propagate

**In plain words:** Gives the same result as `anomalous_diffraction_q_abs_u` from arrays, with an optional correlation matrix, and also the gradient.

**More detail:** The gradient holds the partial derivative of every input, also of an exact input.
The method is the propagation of uncertainty.

**How it fits:** Use it when inputs are linked; see [`anomalous_diffraction_q_abs_u`](#anomalous_diffraction_q_abs_u) for independent inputs.

**Inputs:**

- `values`: `x`, `m.re` and `m.im`, as in the plain call.
- `std_devs`: one standard deviation for each value; at least 0.
- `correlation`: none, or a symmetric matrix with a diagonal of 1 that is positive semidefinite.

**Result:** The output with its standard deviation and the gradient of three numbers.

**It fails when:** A standard deviation or the matrix is not valid, or the plain call fails.

**Method:** Uses the sum over i and j of the gradient, the standard deviations and the correlation.

### cross_section_u

**In plain words:** Gives a cross section and its standard deviation from measured inputs.

**More detail:** The value is the plain `cross_section` result. The standard deviation comes from the exact partial derivatives of the formula. A warning when q or radius is within 2 standard deviations of 0.
The method is the propagation of uncertainty.

**How it fits:** Use it in place of [`cross_section`](#cross_section) when the inputs are measured.

**Inputs:**

- `q`: measured; efficiency; finite and at least 0.
- `radius`: measured; measured radius; finite and greater than 0.

**Result:** The value with its standard deviation and an optional `near_limit` warning. No input has a jump where an output is unavailable.

**It fails when:** A standard deviation is negative, infinite or NaN, or the plain call fails.

**Method:** Adds the squares of each partial derivative times each standard deviation.

### cross_section_propagate

**In plain words:** Gives the same result as `cross_section_u` from arrays, with an optional correlation matrix, and also the gradient.

**More detail:** The gradient holds the partial derivative of every input, also of an exact input.
The method is the propagation of uncertainty.

**How it fits:** Use it when inputs are linked; see [`cross_section_u`](#cross_section_u) for independent inputs.

**Inputs:**

- `values`: the inputs, as in the plain call.
- `std_devs`: one standard deviation for each value; at least 0.
- `correlation`: none, or a symmetric matrix with a diagonal of 1 that is positive semidefinite.

**Result:** The output with its standard deviation and the gradient of 2 numbers.

**It fails when:** A standard deviation or the matrix is not valid, or the plain call fails.

**Method:** Uses the sum over i and j of the gradient, the standard deviations and the correlation.

### radius_from_size_parameter_u

**In plain words:** Gives a radius and its standard deviation from measured inputs.

**More detail:** The value is the plain `radius_from_size_parameter` result. The standard deviation comes from the exact partial derivatives of the formula. The warning `near_limit` names the input that is within 2 standard deviations of 0.
The method is the propagation of uncertainty.

**How it fits:** Use it in place of [`radius_from_size_parameter`](#radius_from_size_parameter) when the inputs are measured.

**Inputs:**

- `x`: measured; size parameter; finite and greater than 0.
- `wavelength`: measured; vacuum wavelength; finite and greater than 0.
- `n_medium`: measured; medium index; finite and greater than 0.

**Result:** The value with its standard deviation and an optional `near_limit` warning. No input has a jump where an output is unavailable.

**It fails when:** A standard deviation is negative, infinite or NaN, or the plain call fails.

**Method:** Adds the squares of each partial derivative times each standard deviation.

### radius_from_size_parameter_propagate

**In plain words:** Gives the same result as `radius_from_size_parameter_u` from arrays, with an optional correlation matrix, and also the gradient.

**More detail:** The gradient holds the partial derivative of every input, also of an exact input.
The method is the propagation of uncertainty.

**How it fits:** Use it when inputs are linked; see [`radius_from_size_parameter_u`](#radius_from_size_parameter_u) for independent inputs.

**Inputs:**

- `values`: the inputs, as in the plain call.
- `std_devs`: one standard deviation for each value; at least 0.
- `correlation`: none, or a symmetric matrix with a diagonal of 1 that is positive semidefinite.

**Result:** The output with its standard deviation and the gradient of 3 numbers.

**It fails when:** A standard deviation or the matrix is not valid, or the plain call fails.

**Method:** Uses the sum over i and j of the gradient, the standard deviations and the correlation.

### wavelength_from_size_parameter_u

**In plain words:** Gives a vacuum wavelength and its standard deviation from measured inputs.

**More detail:** The value is the plain `wavelength_from_size_parameter` result. The standard deviation comes from the exact partial derivatives of the formula. The warning `near_limit` names the input that is within 2 standard deviations of 0.
The method is the propagation of uncertainty.

**How it fits:** Use it in place of [`wavelength_from_size_parameter`](#wavelength_from_size_parameter) when the inputs are measured.

**Inputs:**

- `x`: measured; size parameter; finite and greater than 0.
- `radius`: measured; radius; finite and greater than 0.
- `n_medium`: measured; medium index; finite and greater than 0.

**Result:** The value with its standard deviation and an optional `near_limit` warning. No input has a jump where an output is unavailable.

**It fails when:** A standard deviation is negative, infinite or NaN, or the plain call fails.

**Method:** Adds the squares of each partial derivative times each standard deviation.

### wavelength_from_size_parameter_propagate

**In plain words:** Gives the same result as `wavelength_from_size_parameter_u` from arrays, with an optional correlation matrix, and also the gradient.

**More detail:** The gradient holds the partial derivative of every input, also of an exact input.
The method is the propagation of uncertainty.

**How it fits:** Use it when inputs are linked; see [`wavelength_from_size_parameter_u`](#wavelength_from_size_parameter_u) for independent inputs.

**Inputs:**

- `values`: the inputs, as in the plain call.
- `std_devs`: one standard deviation for each value; at least 0.
- `correlation`: none, or a symmetric matrix with a diagonal of 1 that is positive semidefinite.

**Result:** The output with its standard deviation and the gradient of 3 numbers.

**It fails when:** A standard deviation or the matrix is not valid, or the plain call fails.

**Method:** Uses the sum over i and j of the gradient, the standard deviations and the correlation.

### efficiency_from_cross_section_u

**In plain words:** Gives an efficiency and its standard deviation from measured inputs.

**More detail:** The value is the plain `efficiency_from_cross_section` result. The standard deviation comes from the exact partial derivatives of the formula. The warning `near_limit` names the input that is within 2 standard deviations of 0.
The method is the propagation of uncertainty.

**How it fits:** Use it in place of [`efficiency_from_cross_section`](#efficiency_from_cross_section) when the inputs are measured.

**Inputs:**

- `c`: measured; cross section; finite and at least 0.
- `radius`: measured; radius; finite and greater than 0.

**Result:** The value with its standard deviation and an optional `near_limit` warning. No input has a jump where an output is unavailable.

**It fails when:** A standard deviation is negative, infinite or NaN, or the plain call fails.

**Method:** Adds the squares of each partial derivative times each standard deviation.

### efficiency_from_cross_section_propagate

**In plain words:** Gives the same result as `efficiency_from_cross_section_u` from arrays, with an optional correlation matrix, and also the gradient.

**More detail:** The gradient holds the partial derivative of every input, also of an exact input.
The method is the propagation of uncertainty.

**How it fits:** Use it when inputs are linked; see [`efficiency_from_cross_section_u`](#efficiency_from_cross_section_u) for independent inputs.

**Inputs:**

- `values`: the inputs, as in the plain call.
- `std_devs`: one standard deviation for each value; at least 0.
- `correlation`: none, or a symmetric matrix with a diagonal of 1 that is positive semidefinite.

**Result:** The output with its standard deviation and the gradient of 2 numbers.

**It fails when:** A standard deviation or the matrix is not valid, or the plain call fails.

**Method:** Uses the sum over i and j of the gradient, the standard deviations and the correlation.

### mass_extinction_coefficient_u

**In plain words:** Gives a mass extinction coefficient and its standard deviation from measured inputs.

**More detail:** The value is the plain `mass_extinction_coefficient` result. The standard deviation comes from the exact partial derivatives of the formula. The warning `near_limit` names the input that is within 2 standard deviations of 0.
The method is the propagation of uncertainty.

**How it fits:** Use it in place of [`mass_extinction_coefficient`](#mass_extinction_coefficient) when the inputs are measured.

**Inputs:**

- `q_ext`: measured; extinction efficiency; finite and at least 0.
- `radius`: measured; radius; finite and greater than 0.
- `density`: measured; particle density; finite and greater than 0.

**Result:** The value with its standard deviation and an optional `near_limit` warning. No input has a jump where an output is unavailable.

**It fails when:** A standard deviation is negative, infinite or NaN, or the plain call fails.

**Method:** Adds the squares of each partial derivative times each standard deviation.

### mass_extinction_coefficient_propagate

**In plain words:** Gives the same result as `mass_extinction_coefficient_u` from arrays, with an optional correlation matrix, and also the gradient.

**More detail:** The gradient holds the partial derivative of every input, also of an exact input.
The method is the propagation of uncertainty.

**How it fits:** Use it when inputs are linked; see [`mass_extinction_coefficient_u`](#mass_extinction_coefficient_u) for independent inputs.

**Inputs:**

- `values`: the inputs, as in the plain call.
- `std_devs`: one standard deviation for each value; at least 0.
- `correlation`: none, or a symmetric matrix with a diagonal of 1 that is positive semidefinite.

**Result:** The output with its standard deviation and the gradient of 3 numbers.

**It fails when:** A standard deviation or the matrix is not valid, or the plain call fails.

**Method:** Uses the sum over i and j of the gradient, the standard deviations and the correlation.

### rayleigh_q_sca_u

**In plain words:** Gives the scattering efficiency and its standard deviation from measured inputs.

**More detail:** The value is the plain `rayleigh_q_sca` result. The standard deviation comes from the exact partial derivatives of the formula. The warning `near_limit` names the input that leaves its range, also the modulus of the index above 1000. The two corners where the complex division changes its form give the same value and slope on both sides, so no output is unavailable.
The method is the propagation of uncertainty.

**How it fits:** Use it in place of [`rayleigh_q_sca`](#rayleigh_q_sca) when the inputs are measured.

**Inputs:**

- `x`: measured; size parameter; finite and greater than 0.
- `m_re`: measured; real part of the index; finite and at least 0.
- `m_im`: measured; imaginary part of the index; finite and at least 0.

**Result:** The value with its standard deviation and an optional `near_limit` warning. No input has a jump where an output is unavailable.

**It fails when:** A standard deviation is negative, infinite or NaN, or the plain call fails.

**Method:** Adds the squares of each partial derivative times each standard deviation.

### rayleigh_q_sca_propagate

**In plain words:** Gives the same result as `rayleigh_q_sca_u` from arrays, with an optional correlation matrix, and also the gradient.

**More detail:** The gradient holds the partial derivative of every input, also of an exact input.
The method is the propagation of uncertainty.

**How it fits:** Use it when inputs are linked; see [`rayleigh_q_sca_u`](#rayleigh_q_sca_u) for independent inputs.

**Inputs:**

- `values`: the inputs, as in the plain call.
- `std_devs`: one standard deviation for each value; at least 0.
- `correlation`: none, or a symmetric matrix with a diagonal of 1 that is positive semidefinite.

**Result:** The output with its standard deviation and the gradient of 3 numbers.

**It fails when:** A standard deviation or the matrix is not valid, or the plain call fails.

**Method:** Uses the sum over i and j of the gradient, the standard deviations and the correlation.

### rayleigh_q_abs_u

**In plain words:** Gives the absorption efficiency and its standard deviation from measured inputs.

**More detail:** The value is the plain `rayleigh_q_abs` result. The standard deviation comes from the exact partial derivatives of the formula. The warning `near_limit` names the input that leaves its range, also the modulus of the index above 1000. The two corners where the complex division changes its form give the same value and slope on both sides, so no output is unavailable.
The method is the propagation of uncertainty.

**How it fits:** Use it in place of [`rayleigh_q_abs`](#rayleigh_q_abs) when the inputs are measured.

**Inputs:**

- `x`: measured; size parameter; finite and greater than 0.
- `m_re`: measured; real part of the index; finite and at least 0.
- `m_im`: measured; imaginary part of the index; finite and at least 0.

**Result:** The value with its standard deviation and an optional `near_limit` warning. No input has a jump where an output is unavailable.

**It fails when:** A standard deviation is negative, infinite or NaN, or the plain call fails.

**Method:** Adds the squares of each partial derivative times each standard deviation.

### rayleigh_q_abs_propagate

**In plain words:** Gives the same result as `rayleigh_q_abs_u` from arrays, with an optional correlation matrix, and also the gradient.

**More detail:** The gradient holds the partial derivative of every input, also of an exact input.
The method is the propagation of uncertainty.

**How it fits:** Use it when inputs are linked; see [`rayleigh_q_abs_u`](#rayleigh_q_abs_u) for independent inputs.

**Inputs:**

- `values`: the inputs, as in the plain call.
- `std_devs`: one standard deviation for each value; at least 0.
- `correlation`: none, or a symmetric matrix with a diagonal of 1 that is positive semidefinite.

**Result:** The output with its standard deviation and the gradient of 3 numbers.

**It fails when:** A standard deviation or the matrix is not valid, or the plain call fails.

**Method:** Uses the sum over i and j of the gradient, the standard deviations and the correlation.

### rayleigh_q_ext_u

**In plain words:** Gives the extinction efficiency and its standard deviation from measured inputs.

**More detail:** The value is the plain `rayleigh_q_ext` result. The standard deviation comes from the exact partial derivatives of the formula. The warning `near_limit` names the input that leaves its range, also the modulus of the index above 1000. The two corners where the complex division changes its form give the same value and slope on both sides, so no output is unavailable.
The method is the propagation of uncertainty.

**How it fits:** Use it in place of [`rayleigh_q_ext`](#rayleigh_q_ext) when the inputs are measured.

**Inputs:**

- `x`: measured; size parameter; finite and greater than 0.
- `m_re`: measured; real part of the index; finite and at least 0.
- `m_im`: measured; imaginary part of the index; finite and at least 0.

**Result:** The value with its standard deviation and an optional `near_limit` warning. No input has a jump where an output is unavailable.

**It fails when:** A standard deviation is negative, infinite or NaN, or the plain call fails.

**Method:** Adds the squares of each partial derivative times each standard deviation.

### rayleigh_q_ext_propagate

**In plain words:** Gives the same result as `rayleigh_q_ext_u` from arrays, with an optional correlation matrix, and also the gradient.

**More detail:** The gradient holds the partial derivative of every input, also of an exact input.
The method is the propagation of uncertainty.

**How it fits:** Use it when inputs are linked; see [`rayleigh_q_ext_u`](#rayleigh_q_ext_u) for independent inputs.

**Inputs:**

- `values`: the inputs, as in the plain call.
- `std_devs`: one standard deviation for each value; at least 0.
- `correlation`: none, or a symmetric matrix with a diagonal of 1 that is positive semidefinite.

**Result:** The output with its standard deviation and the gradient of 3 numbers.

**It fails when:** A standard deviation or the matrix is not valid, or the plain call fails.

**Method:** Uses the sum over i and j of the gradient, the standard deviations and the correlation.

### rayleigh_q_back_u

**In plain words:** Gives the backscattering efficiency and its standard deviation from measured inputs.

**More detail:** The value is the plain `rayleigh_q_back` result. The standard deviation comes from the exact partial derivatives of the formula. The warning `near_limit` names the input that leaves its range, also the modulus of the index above 1000. The two corners where the complex division changes its form give the same value and slope on both sides, so no output is unavailable.
The method is the propagation of uncertainty.

**How it fits:** Use it in place of [`rayleigh_q_back`](#rayleigh_q_back) when the inputs are measured.

**Inputs:**

- `x`: measured; size parameter; finite and greater than 0.
- `m_re`: measured; real part of the index; finite and at least 0.
- `m_im`: measured; imaginary part of the index; finite and at least 0.

**Result:** The value with its standard deviation and an optional `near_limit` warning. No input has a jump where an output is unavailable.

**It fails when:** A standard deviation is negative, infinite or NaN, or the plain call fails.

**Method:** Adds the squares of each partial derivative times each standard deviation.

### rayleigh_q_back_propagate

**In plain words:** Gives the same result as `rayleigh_q_back_u` from arrays, with an optional correlation matrix, and also the gradient.

**More detail:** The gradient holds the partial derivative of every input, also of an exact input.
The method is the propagation of uncertainty.

**How it fits:** Use it when inputs are linked; see [`rayleigh_q_back_u`](#rayleigh_q_back_u) for independent inputs.

**Inputs:**

- `values`: the inputs, as in the plain call.
- `std_devs`: one standard deviation for each value; at least 0.
- `correlation`: none, or a symmetric matrix with a diagonal of 1 that is positive semidefinite.

**Result:** The output with its standard deviation and the gradient of 3 numbers.

**It fails when:** A standard deviation or the matrix is not valid, or the plain call fails.

**Method:** Uses the sum over i and j of the gradient, the standard deviations and the correlation.

### rayleigh_q_ext_second_order_u

**In plain words:** Gives the extinction efficiency with the second-order term and its standard deviation from measured inputs.

**More detail:** The value is the plain `rayleigh_q_ext_second_order` result. The standard deviation comes from the exact partial derivatives of the formula. The warning `near_limit` names the input that leaves its range, also the modulus of the index above 1000. The two corners where the complex division changes its form give the same value and slope on both sides, so no output is unavailable.
The method is the propagation of uncertainty.

**How it fits:** Use it in place of [`rayleigh_q_ext_second_order`](#rayleigh_q_ext_second_order) when the inputs are measured.

**Inputs:**

- `x`: measured; size parameter; finite and greater than 0.
- `m_re`: measured; real part of the index; finite and at least 0.
- `m_im`: measured; imaginary part of the index; finite and at least 0.

**Result:** The value with its standard deviation and an optional `near_limit` warning. No input has a jump where an output is unavailable.

**It fails when:** A standard deviation is negative, infinite or NaN, or the plain call fails.

**Method:** Adds the squares of each partial derivative times each standard deviation.

### rayleigh_q_ext_second_order_propagate

**In plain words:** Gives the same result as `rayleigh_q_ext_second_order_u` from arrays, with an optional correlation matrix, and also the gradient.

**More detail:** The gradient holds the partial derivative of every input, also of an exact input.
The method is the propagation of uncertainty.

**How it fits:** Use it when inputs are linked; see [`rayleigh_q_ext_second_order_u`](#rayleigh_q_ext_second_order_u) for independent inputs.

**Inputs:**

- `values`: the inputs, as in the plain call.
- `std_devs`: one standard deviation for each value; at least 0.
- `correlation`: none, or a symmetric matrix with a diagonal of 1 that is positive semidefinite.

**Result:** The output with its standard deviation and the gradient of 3 numbers.

**It fails when:** A standard deviation or the matrix is not valid, or the plain call fails.

**Method:** Uses the sum over i and j of the gradient, the standard deviations and the correlation.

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

## Accuracy

[The validation report](https://github.com/ricemath/ricemath-mie/blob/main/docs/validation-report.json) covers 47 functions in `f64` and `f32`: 94 entries.
It records 16,075 test rows. 522 of them check that bad input gives an error.
It compares 15,121 results with scipy and numpy in float64, for both number types.
The main reference values come from mpmath at 50 digits. A second algorithm cross-checks them.
Other tests check identities and limits, for example the optical theorem and the normalization of the phase function.
The report does not count these tests.
The largest error is 3.597 times `eps * scale`.
`eps` is the machine epsilon of the number type. `scale` is the size of the test value.
This is not a relative error.
The bounds for each test row give no universal accuracy guarantee.
There is no comparison with another Mie package.
For the formulas, see [the specifications](https://github.com/ricemath/ricemath-mie/blob/main/spec/).

## Sources

The code is new. It follows the Mie series for a homogeneous sphere, the Riccati–Bessel recurrences and the Rayleigh dipole limit.
The term rule is a modified Wiscombe form with larger constants.
The text and code of these works were not read. No page or section locator is recorded for them:

- Bohren, C. F. and Huffman, D. R. (1983), *Absorption and Scattering of Light by Small Particles*: textbook form of the Mie series.
- Wiscombe, W. J. (1980), *Improved Mie scattering algorithms*: the source of the term rule form.
- miepython (MIT): not installed and not used for validation.
- The Rayleigh dipole limit: no source text was read.

The reference values come from mpmath 1.3.0, numpy 2.3.5 and scipy 1.16.3 (all BSD-3-Clause). Their source code was not read.
The crate has two dependencies: `libm`, for the elementary functions (MIT OR Apache-2.0), and `ricemath-core`, which supplies the shared `Measured`, `Uncertain`, `Warning` and `Fraction` types for the uncertainty functions (alias `num_core` in Cargo.toml).
For the details, see [PROVENANCE.md](https://github.com/ricemath/ricemath-mie/blob/main/PROVENANCE.d/_frame.md) and [NOTICE](https://github.com/ricemath/ricemath-mie/blob/main/NOTICE).

## Numbers with an uncertainty

| Measured form | Plain function | Units |
|---|---|---|
| [`forward_amplitude_u`](#forward_amplitude_u) | `forward_amplitude` | dimensionless |
| [`back_amplitude_u`](#back_amplitude_u) | `back_amplitude` | dimensionless |
| [`q_ext_optical_theorem_u`](#q_ext_optical_theorem_u) | `q_ext_optical_theorem` | dimensionless |
| [`amplitude_s1_u`](#amplitude_s1_u) | `amplitude_s1` | dimensionless |
| [`amplitude_s2_u`](#amplitude_s2_u) | `amplitude_s2` | dimensionless |
| [`asymmetry_u`](#asymmetry_u) | `asymmetry` | dimensionless |
| [`q_pr_u`](#q_pr_u) | `q_pr` | dimensionless |
| [`q_back_u`](#q_back_u) | `q_back` | dimensionless |
| [`lidar_ratio_u`](#lidar_ratio_u) | `lidar_ratio` | dimensionless |
| [`mean_q_ext_u`](#mean_q_ext_u) | `mean_q_ext` | dimensionless |
| [`mean_q_sca_u`](#mean_q_sca_u) | `mean_q_sca` | dimensionless |
| [`mean_q_abs_u`](#mean_q_abs_u) | `mean_q_abs` | dimensionless |
| [`q_ext_u`](#q_ext_u) | `q_ext` | dimensionless |
| [`q_sca_u`](#q_sca_u) | `q_sca` | dimensionless |
| [`q_abs_u`](#q_abs_u) | `q_abs` | dimensionless |
| [`single_scattering_albedo_u`](#single_scattering_albedo_u) | `single_scattering_albedo` | dimensionless |
| [`mueller_s11_u`](#mueller_s11_u) | `mueller_s11` | dimensionless |
| [`mueller_s12_u`](#mueller_s12_u) | `mueller_s12` | dimensionless |
| [`mueller_s33_u`](#mueller_s33_u) | `mueller_s33` | dimensionless |
| [`mueller_s34_u`](#mueller_s34_u) | `mueller_s34` | dimensionless |
| [`phase_function_u`](#phase_function_u) | `phase_function` | dimensionless |
| [`linear_polarization_u`](#linear_polarization_u) | `linear_polarization` | dimensionless |


The `Measured`, `Uncertain`, `Warning`, `WarningKind`, `Unavailable` and `Field` types are shared by the ricemath libraries: they are the types of the crate `ricemath-core` (alias `num_core`, module `measured`), and `ricemath_mie::uncertain` exports them again. A `Measured` value of another ricemath library goes into a `_u` function with no conversion. `Measured::from_fraction` is available through the exported `Fraction`.

If your inputs are measured, give each one as a value and a standard deviation, in the order of the plain function.
The result then has its own standard deviation. The value is the same as the plain result.

| Plain call | Uncertain call |
|---|---|
| `size_parameter(0.5, 0.55, 1.33)` | `size_parameter_u(Measured::new(0.5, 0.005)?, Measured::new(0.55, 0.001)?, Measured::exact(1.33))` |
| gives `7.596942` | gives `7.596942` with `std_dev` `0.077215` |

Read more in [Numbers with an uncertainty](https://github.com/ricemath/ricemath-mie/blob/main/docs/guide/numbers-with-an-uncertainty.md).

### forward_amplitude_u

**In plain words:** Gives `forward_amplitude` and its standard deviation from independent measured inputs.

**More detail:** The value keeps the bits of the plain result and the uncertainty uses checked numerical slopes.
See [propagation of uncertainty](https://github.com/ricemath/ricemath-mie/blob/main/docs/guide/numbers-with-an-uncertainty.md#what-std_dev-means).

**How it fits:** Use it in place of [`forward_amplitude`](#forward_amplitude) when the physical inputs are measured independently.

**Inputs:** Measured `x`, `m_re`, `m_im`; all dimensionless, in `f64`, plus a caller work slice sized for the perturbed size parameters.

**Result:** An array of the real and imaginary components with their standard deviations, in that order; their covariance is not returned. A near-limit warning identifies an input whose two-standard-deviation interval leaves the domain.

**It fails when:** The plain call fails or no consistent finite slope is found. Too little work space at a perturbed size can also make the slope unavailable.

**Method:** Combine independent slope contributions with the hypotenuse operation; exact inputs are not varied.

**Precision:** The value is bit-identical to the plain `f64` result; differences and uncertainty accumulation use `f64`.

**Languages:** Rust only.

### back_amplitude_u

**In plain words:** Gives `back_amplitude` and its standard deviation from independent measured inputs.

**More detail:** The value keeps the bits of the plain result and the uncertainty uses checked numerical slopes.
See [propagation of uncertainty](https://github.com/ricemath/ricemath-mie/blob/main/docs/guide/numbers-with-an-uncertainty.md#what-std_dev-means).

**How it fits:** Use it in place of [`back_amplitude`](#back_amplitude) when the physical inputs are measured independently.

**Inputs:** Measured `x`, `m_re`, `m_im`; all dimensionless, in `f64`, plus a caller work slice sized for the perturbed size parameters.

**Result:** An array of the real and imaginary components with their standard deviations, in that order; their covariance is not returned. A near-limit warning identifies an input whose two-standard-deviation interval leaves the domain.

**It fails when:** The plain call fails or no consistent finite slope is found. Too little work space at a perturbed size can also make the slope unavailable.

**Method:** Combine independent slope contributions with the hypotenuse operation; exact inputs are not varied.

**Precision:** The value is bit-identical to the plain `f64` result; differences and uncertainty accumulation use `f64`.

**Languages:** Rust only.

### q_ext_optical_theorem_u

**In plain words:** Gives `q_ext_optical_theorem` and its standard deviation from independent measured inputs.

**More detail:** The value keeps the bits of the plain result and the uncertainty uses checked numerical slopes.
See [propagation of uncertainty](https://github.com/ricemath/ricemath-mie/blob/main/docs/guide/numbers-with-an-uncertainty.md#what-std_dev-means).

**How it fits:** Use it in place of [`q_ext_optical_theorem`](#q_ext_optical_theorem) when the physical inputs are measured independently.

**Inputs:** Measured `x`, `m_re`, `m_im`; all dimensionless, in `f64`, plus a caller work slice sized for the perturbed size parameters.

**Result:** The plain dimensionless value with its standard deviation. A near-limit warning identifies an input whose two-standard-deviation interval leaves the domain.

**It fails when:** The plain call fails or no consistent finite slope is found. Too little work space at a perturbed size can also make the slope unavailable.

**Method:** Combine independent slope contributions with the hypotenuse operation; exact inputs are not varied.

**Precision:** The value is bit-identical to the plain `f64` result; differences and uncertainty accumulation use `f64`.

**Languages:** Rust only.

### amplitude_s1_u

**In plain words:** Gives `amplitude_s1` and its standard deviation from independent measured inputs.

**More detail:** The value keeps the bits of the plain result and the uncertainty uses checked numerical slopes.
See [propagation of uncertainty](https://github.com/ricemath/ricemath-mie/blob/main/docs/guide/numbers-with-an-uncertainty.md#what-std_dev-means).

**How it fits:** Use it in place of [`amplitude_s1`](#amplitude_s1) when the physical inputs are measured independently.

**Inputs:** Measured `x`, `m_re`, `m_im`, and `mu`; all dimensionless, in `f64`, plus a caller work slice sized for the perturbed size parameters.

**Result:** An array of the real and imaginary components with their standard deviations, in that order; their covariance is not returned. A near-limit warning identifies an input whose two-standard-deviation interval leaves the domain.

**It fails when:** The plain call fails or no consistent finite slope is found. Too little work space at a perturbed size can also make the slope unavailable.

**Method:** Combine independent slope contributions with the hypotenuse operation; exact inputs are not varied.

**Precision:** The value is bit-identical to the plain `f64` result; differences and uncertainty accumulation use `f64`.

**Languages:** Rust only.

### amplitude_s2_u

**In plain words:** Gives `amplitude_s2` and its standard deviation from independent measured inputs.

**More detail:** The value keeps the bits of the plain result and the uncertainty uses checked numerical slopes.
See [propagation of uncertainty](https://github.com/ricemath/ricemath-mie/blob/main/docs/guide/numbers-with-an-uncertainty.md#what-std_dev-means).

**How it fits:** Use it in place of [`amplitude_s2`](#amplitude_s2) when the physical inputs are measured independently.

**Inputs:** Measured `x`, `m_re`, `m_im`, and `mu`; all dimensionless, in `f64`, plus a caller work slice sized for the perturbed size parameters.

**Result:** An array of the real and imaginary components with their standard deviations, in that order; their covariance is not returned. A near-limit warning identifies an input whose two-standard-deviation interval leaves the domain.

**It fails when:** The plain call fails or no consistent finite slope is found. Too little work space at a perturbed size can also make the slope unavailable.

**Method:** Combine independent slope contributions with the hypotenuse operation; exact inputs are not varied.

**Precision:** The value is bit-identical to the plain `f64` result; differences and uncertainty accumulation use `f64`.

**Languages:** Rust only.

### asymmetry_u

**In plain words:** Gives `asymmetry` and its standard deviation from independent measured inputs.

**More detail:** The value keeps the bits of the plain result and the uncertainty uses checked numerical slopes.
See [propagation of uncertainty](https://github.com/ricemath/ricemath-mie/blob/main/docs/guide/numbers-with-an-uncertainty.md#what-std_dev-means).

**How it fits:** Use it in place of [`asymmetry`](#asymmetry) when the physical inputs are measured independently.

**Inputs:** Measured `x`, `m_re`, `m_im`; all dimensionless, in `f64`, plus a caller work slice sized for the perturbed size parameters.

**Result:** The plain dimensionless value with its standard deviation. A near-limit warning identifies an input whose two-standard-deviation interval leaves the domain.

**It fails when:** The plain call fails or no consistent finite slope is found. Too little work space at a perturbed size can also make the slope unavailable.

**Method:** Combine independent slope contributions with the hypotenuse operation; exact inputs are not varied.

**Precision:** The value is bit-identical to the plain `f64` result; differences and uncertainty accumulation use `f64`.

**Languages:** Rust only.

### q_pr_u

**In plain words:** Gives `q_pr` and its standard deviation from independent measured inputs.

**More detail:** The value keeps the bits of the plain result and the uncertainty uses checked numerical slopes.
See [propagation of uncertainty](https://github.com/ricemath/ricemath-mie/blob/main/docs/guide/numbers-with-an-uncertainty.md#what-std_dev-means).

**How it fits:** Use it in place of [`q_pr`](#q_pr) when the physical inputs are measured independently.

**Inputs:** Measured `x`, `m_re`, `m_im`; all dimensionless, in `f64`, plus a caller work slice sized for the perturbed size parameters.

**Result:** The plain dimensionless value with its standard deviation. A near-limit warning identifies an input whose two-standard-deviation interval leaves the domain.

**It fails when:** The plain call fails or no consistent finite slope is found. Too little work space at a perturbed size can also make the slope unavailable.

**Method:** Combine independent slope contributions with the hypotenuse operation; exact inputs are not varied.

**Precision:** The value is bit-identical to the plain `f64` result; differences and uncertainty accumulation use `f64`.

**Languages:** Rust only.

### q_back_u

**In plain words:** Gives `q_back` and its standard deviation from independent measured inputs.

**More detail:** The value keeps the bits of the plain result and the uncertainty uses checked numerical slopes.
See [propagation of uncertainty](https://github.com/ricemath/ricemath-mie/blob/main/docs/guide/numbers-with-an-uncertainty.md#what-std_dev-means).

**How it fits:** Use it in place of [`q_back`](#q_back) when the physical inputs are measured independently.

**Inputs:** Measured `x`, `m_re`, `m_im`; all dimensionless, in `f64`, plus a caller work slice sized for the perturbed size parameters.

**Result:** The plain dimensionless value with its standard deviation. A near-limit warning identifies an input whose two-standard-deviation interval leaves the domain.

**It fails when:** The plain call fails or no consistent finite slope is found. Too little work space at a perturbed size can also make the slope unavailable.

**Method:** Combine independent slope contributions with the hypotenuse operation; exact inputs are not varied.

**Precision:** The value is bit-identical to the plain `f64` result; differences and uncertainty accumulation use `f64`.

**Languages:** Rust only.

### lidar_ratio_u

**In plain words:** Gives `lidar_ratio` and its standard deviation from independent measured inputs.

**More detail:** The value keeps the bits of the plain result and the uncertainty uses checked numerical slopes.
See [propagation of uncertainty](https://github.com/ricemath/ricemath-mie/blob/main/docs/guide/numbers-with-an-uncertainty.md#what-std_dev-means).

**How it fits:** Use it in place of [`lidar_ratio`](#lidar_ratio) when the physical inputs are measured independently.

**Inputs:** Measured `x`, `m_re`, `m_im`; all dimensionless, in `f64`, plus a caller work slice sized for the perturbed size parameters.

**Result:** The plain dimensionless value with its standard deviation. A near-limit warning identifies an input whose two-standard-deviation interval leaves the domain.

**It fails when:** The plain call fails or no consistent finite slope is found. Too little work space at a perturbed size can also make the slope unavailable.

**Method:** Combine independent slope contributions with the hypotenuse operation; exact inputs are not varied.

**Precision:** The value is bit-identical to the plain `f64` result; differences and uncertainty accumulation use `f64`.

**Languages:** Rust only.

### mean_q_ext_u

**In plain words:** Gives `mean_q_ext` and its standard deviation from independent measured inputs.

**More detail:** The value keeps the bits of the plain result and the uncertainty uses checked numerical slopes.
See [propagation of uncertainty](https://github.com/ricemath/ricemath-mie/blob/main/docs/guide/numbers-with-an-uncertainty.md#what-std_dev-means).

**How it fits:** Use it in place of [`mean_q_ext`](#q_ext) when the physical inputs are measured independently.

**Inputs:** Equal nonempty slices of measured size nodes and number weights, measured `m_re` and `m_im`, real scratch with twice the node count, and complex workspace sized for perturbed nodes. All values and deviations are dimensionless `f64`. The index measurements are shared by all nodes.

**Result:** The plain dimensionless value with its standard deviation. A near-limit warning identifies an input whose two-standard-deviation interval leaves the domain.

**It fails when:** The plain call fails or no consistent finite slope is found. Too little work space at a perturbed size can also make the slope unavailable.

**Method:** Differentiate normalized area weights analytically in the weights and use checked slopes for nodes and the shared index. Combine independent contributions with the hypotenuse operation. Exact inputs are not varied; correlations and quadrature error are excluded.

**Precision:** The value is bit-identical to the plain `f64` result; differences and uncertainty accumulation use `f64`.

**Languages:** Rust only.

### mean_q_sca_u

**In plain words:** Gives `mean_q_sca` and its standard deviation from independent measured inputs.

**More detail:** The value keeps the bits of the plain result and the uncertainty uses checked numerical slopes.
See [propagation of uncertainty](https://github.com/ricemath/ricemath-mie/blob/main/docs/guide/numbers-with-an-uncertainty.md#what-std_dev-means).

**How it fits:** Use it in place of [`mean_q_sca`](#q_ext) when the physical inputs are measured independently.

**Inputs:** Equal nonempty slices of measured size nodes and number weights, measured `m_re` and `m_im`, real scratch with twice the node count, and complex workspace sized for perturbed nodes. All values and deviations are dimensionless `f64`. The index measurements are shared by all nodes.

**Result:** The plain dimensionless value with its standard deviation. A near-limit warning identifies an input whose two-standard-deviation interval leaves the domain.

**It fails when:** The plain call fails or no consistent finite slope is found. Too little work space at a perturbed size can also make the slope unavailable.

**Method:** Differentiate normalized area weights analytically in the weights and use checked slopes for nodes and the shared index. Combine independent contributions with the hypotenuse operation. Exact inputs are not varied; correlations and quadrature error are excluded.

**Precision:** The value is bit-identical to the plain `f64` result; differences and uncertainty accumulation use `f64`.

**Languages:** Rust only.

### mean_q_abs_u

**In plain words:** Gives `mean_q_abs` and its standard deviation from independent measured inputs.

**More detail:** The value keeps the bits of the plain result and the uncertainty uses checked numerical slopes.
See [propagation of uncertainty](https://github.com/ricemath/ricemath-mie/blob/main/docs/guide/numbers-with-an-uncertainty.md#what-std_dev-means).

**How it fits:** Use it in place of [`mean_q_abs`](#q_ext) when the physical inputs are measured independently.

**Inputs:** Equal nonempty slices of measured size nodes and number weights, measured `m_re` and `m_im`, real scratch with twice the node count, and complex workspace sized for perturbed nodes. All values and deviations are dimensionless `f64`. The index measurements are shared by all nodes.

**Result:** The plain dimensionless value with its standard deviation. A near-limit warning identifies an input whose two-standard-deviation interval leaves the domain.

**It fails when:** The plain call fails or no consistent finite slope is found. Too little work space at a perturbed size can also make the slope unavailable.

**Method:** Differentiate normalized area weights analytically in the weights and use checked slopes for nodes and the shared index. Combine independent contributions with the hypotenuse operation. Exact inputs are not varied; correlations and quadrature error are excluded.

**Precision:** The value is bit-identical to the plain `f64` result; differences and uncertainty accumulation use `f64`.

**Languages:** Rust only.

### q_ext_u

**In plain words:** Gives `q_ext` and its standard deviation from independent measured inputs.

**More detail:** The value keeps the bits of the plain result and the uncertainty uses checked numerical slopes.
See [propagation of uncertainty](https://github.com/ricemath/ricemath-mie/blob/main/docs/guide/numbers-with-an-uncertainty.md#what-std_dev-means).

**How it fits:** Use it in place of [`q_ext`](#q_ext) when the physical inputs are measured independently.

**Inputs:** Measured `x`, `m_re`, `m_im`; all dimensionless, in `f64`, plus a caller work slice sized for the perturbed size parameters.

**Result:** The plain dimensionless value with its standard deviation. A near-limit warning identifies an input whose two-standard-deviation interval leaves the domain.

**It fails when:** The plain call fails or no consistent finite slope is found. Too little work space at a perturbed size can also make the slope unavailable.

**Method:** Combine independent slope contributions with the hypotenuse operation; exact inputs are not varied.

**Precision:** The value is bit-identical to the plain `f64` result; differences and uncertainty accumulation use `f64`.

**Languages:** Rust only.

### q_sca_u

**In plain words:** Gives `q_sca` and its standard deviation from independent measured inputs.

**More detail:** The value keeps the bits of the plain result and the uncertainty uses checked numerical slopes.
See [propagation of uncertainty](https://github.com/ricemath/ricemath-mie/blob/main/docs/guide/numbers-with-an-uncertainty.md#what-std_dev-means).

**How it fits:** Use it in place of [`q_sca`](#q_sca) when the physical inputs are measured independently.

**Inputs:** Measured `x`, `m_re`, `m_im`; all dimensionless, in `f64`, plus a caller work slice sized for the perturbed size parameters.

**Result:** The plain dimensionless value with its standard deviation. A near-limit warning identifies an input whose two-standard-deviation interval leaves the domain.

**It fails when:** The plain call fails or no consistent finite slope is found. Too little work space at a perturbed size can also make the slope unavailable.

**Method:** Combine independent slope contributions with the hypotenuse operation; exact inputs are not varied.

**Precision:** The value is bit-identical to the plain `f64` result; differences and uncertainty accumulation use `f64`.

**Languages:** Rust only.

### q_abs_u

**In plain words:** Gives `q_abs` and its standard deviation from independent measured inputs.

**More detail:** The value keeps the bits of the plain result and the uncertainty uses checked numerical slopes.
See [propagation of uncertainty](https://github.com/ricemath/ricemath-mie/blob/main/docs/guide/numbers-with-an-uncertainty.md#what-std_dev-means).

**How it fits:** Use it in place of [`q_abs`](#q_abs) when the physical inputs are measured independently.

**Inputs:** Measured `x`, `m_re`, `m_im`; all dimensionless, in `f64`, plus a caller work slice sized for the perturbed size parameters.

**Result:** The plain dimensionless value with its standard deviation. A near-limit warning identifies an input whose two-standard-deviation interval leaves the domain.

**It fails when:** The plain call fails or no consistent finite slope is found. Too little work space at a perturbed size can also make the slope unavailable.

**Method:** Combine independent slope contributions with the hypotenuse operation; exact inputs are not varied.

**Precision:** The value is bit-identical to the plain `f64` result; differences and uncertainty accumulation use `f64`.

**Languages:** Rust only.

### single_scattering_albedo_u

**In plain words:** Gives `single_scattering_albedo` and its standard deviation from independent measured inputs.

**More detail:** The value keeps the bits of the plain result and the uncertainty uses checked numerical slopes.
See [propagation of uncertainty](https://github.com/ricemath/ricemath-mie/blob/main/docs/guide/numbers-with-an-uncertainty.md#what-std_dev-means).

**How it fits:** Use it in place of [`single_scattering_albedo`](#single_scattering_albedo) when the physical inputs are measured independently.

**Inputs:** Measured `x`, `m_re`, `m_im`; all dimensionless, in `f64`, plus a caller work slice sized for the perturbed size parameters.

**Result:** The plain dimensionless value with its standard deviation. A near-limit warning identifies an input whose two-standard-deviation interval leaves the domain.

**It fails when:** The plain call fails or no consistent finite slope is found. Too little work space at a perturbed size can also make the slope unavailable.

**Method:** Combine independent slope contributions with the hypotenuse operation; exact inputs are not varied.

**Precision:** The value is bit-identical to the plain `f64` result; differences and uncertainty accumulation use `f64`.

**Languages:** Rust only.

### mueller_s11_u

**In plain words:** Gives `mueller_s11` and its standard deviation from independent measured inputs.

**More detail:** The value keeps the bits of the plain result and the uncertainty uses checked numerical slopes.
See [propagation of uncertainty](https://github.com/ricemath/ricemath-mie/blob/main/docs/guide/numbers-with-an-uncertainty.md#what-std_dev-means).

**How it fits:** Use it in place of [`mueller_s11`](#mueller_s11) when the physical inputs are measured independently.

**Inputs:** Measured `x`, `m_re`, `m_im`, and `mu`; all dimensionless, in `f64`, plus a caller work slice sized for the perturbed size parameters.

**Result:** The plain dimensionless value with its standard deviation. A near-limit warning identifies an input whose two-standard-deviation interval leaves the domain.

**It fails when:** The plain call fails or no consistent finite slope is found. Too little work space at a perturbed size can also make the slope unavailable.

**Method:** Combine independent slope contributions with the hypotenuse operation; exact inputs are not varied.

**Precision:** The value is bit-identical to the plain `f64` result; differences and uncertainty accumulation use `f64`.

**Languages:** Rust only.

### mueller_s12_u

**In plain words:** Gives `mueller_s12` and its standard deviation from independent measured inputs.

**More detail:** The value keeps the bits of the plain result and the uncertainty uses checked numerical slopes.
See [propagation of uncertainty](https://github.com/ricemath/ricemath-mie/blob/main/docs/guide/numbers-with-an-uncertainty.md#what-std_dev-means).

**How it fits:** Use it in place of [`mueller_s12`](#mueller_s12) when the physical inputs are measured independently.

**Inputs:** Measured `x`, `m_re`, `m_im`, and `mu`; all dimensionless, in `f64`, plus a caller work slice sized for the perturbed size parameters.

**Result:** The plain dimensionless value with its standard deviation. A near-limit warning identifies an input whose two-standard-deviation interval leaves the domain.

**It fails when:** The plain call fails or no consistent finite slope is found. Too little work space at a perturbed size can also make the slope unavailable.

**Method:** Combine independent slope contributions with the hypotenuse operation; exact inputs are not varied.

**Precision:** The value is bit-identical to the plain `f64` result; differences and uncertainty accumulation use `f64`.

**Languages:** Rust only.

### mueller_s33_u

**In plain words:** Gives `mueller_s33` and its standard deviation from independent measured inputs.

**More detail:** The value keeps the bits of the plain result and the uncertainty uses checked numerical slopes.
See [propagation of uncertainty](https://github.com/ricemath/ricemath-mie/blob/main/docs/guide/numbers-with-an-uncertainty.md#what-std_dev-means).

**How it fits:** Use it in place of [`mueller_s33`](#mueller_s33) when the physical inputs are measured independently.

**Inputs:** Measured `x`, `m_re`, `m_im`, and `mu`; all dimensionless, in `f64`, plus a caller work slice sized for the perturbed size parameters.

**Result:** The plain dimensionless value with its standard deviation. A near-limit warning identifies an input whose two-standard-deviation interval leaves the domain.

**It fails when:** The plain call fails or no consistent finite slope is found. Too little work space at a perturbed size can also make the slope unavailable.

**Method:** Combine independent slope contributions with the hypotenuse operation; exact inputs are not varied.

**Precision:** The value is bit-identical to the plain `f64` result; differences and uncertainty accumulation use `f64`.

**Languages:** Rust only.

### mueller_s34_u

**In plain words:** Gives `mueller_s34` and its standard deviation from independent measured inputs.

**More detail:** The value keeps the bits of the plain result and the uncertainty uses checked numerical slopes.
See [propagation of uncertainty](https://github.com/ricemath/ricemath-mie/blob/main/docs/guide/numbers-with-an-uncertainty.md#what-std_dev-means).

**How it fits:** Use it in place of [`mueller_s34`](#mueller_s34) when the physical inputs are measured independently.

**Inputs:** Measured `x`, `m_re`, `m_im`, and `mu`; all dimensionless, in `f64`, plus a caller work slice sized for the perturbed size parameters.

**Result:** The plain dimensionless value with its standard deviation. A near-limit warning identifies an input whose two-standard-deviation interval leaves the domain.

**It fails when:** The plain call fails or no consistent finite slope is found. Too little work space at a perturbed size can also make the slope unavailable.

**Method:** Combine independent slope contributions with the hypotenuse operation; exact inputs are not varied.

**Precision:** The value is bit-identical to the plain `f64` result; differences and uncertainty accumulation use `f64`.

**Languages:** Rust only.

### phase_function_u

**In plain words:** Gives `phase_function` and its standard deviation from independent measured inputs.

**More detail:** The value keeps the bits of the plain result and the uncertainty uses checked numerical slopes.
See [propagation of uncertainty](https://github.com/ricemath/ricemath-mie/blob/main/docs/guide/numbers-with-an-uncertainty.md#what-std_dev-means).

**How it fits:** Use it in place of [`phase_function`](#phase_function) when the physical inputs are measured independently.

**Inputs:** Measured `x`, `m_re`, `m_im`, and `mu`; all dimensionless, in `f64`, plus a caller work slice sized for the perturbed size parameters.

**Result:** The plain dimensionless value with its standard deviation. A near-limit warning identifies an input whose two-standard-deviation interval leaves the domain.

**It fails when:** The plain call fails or no consistent finite slope is found. Too little work space at a perturbed size can also make the slope unavailable.

**Method:** Combine independent slope contributions with the hypotenuse operation; exact inputs are not varied.

**Precision:** The value is bit-identical to the plain `f64` result; differences and uncertainty accumulation use `f64`.

**Languages:** Rust only.

### linear_polarization_u

**In plain words:** Gives `linear_polarization` and its standard deviation from independent measured inputs.

**More detail:** The value keeps the bits of the plain result and the uncertainty uses checked numerical slopes.
See [propagation of uncertainty](https://github.com/ricemath/ricemath-mie/blob/main/docs/guide/numbers-with-an-uncertainty.md#what-std_dev-means).

**How it fits:** Use it in place of [`linear_polarization`](#linear_polarization) when the physical inputs are measured independently.

**Inputs:** Measured `x`, `m_re`, `m_im`, and `mu`; all dimensionless, in `f64`, plus a caller work slice sized for the perturbed size parameters.

**Result:** The plain dimensionless value with its standard deviation. A near-limit warning identifies an input whose two-standard-deviation interval leaves the domain.

**It fails when:** The plain call fails or no consistent finite slope is found. Too little work space at a perturbed size can also make the slope unavailable.

**Method:** Combine independent slope contributions with the hypotenuse operation; exact inputs are not varied.

**Precision:** The value is bit-identical to the plain `f64` result; differences and uncertainty accumulation use `f64`.

**Languages:** Rust only.

## Number types

`name` takes `f64`; `name_f32` takes `f32` and rounds once; `name_u` takes measured values; and `name_ratio` takes integers or exact ratios. When a function has an exact rational formula, its ratio form returns an exact `Fraction`; other ratio forms round each ratio once and return the plain `f64` result. A 64-bit integer that `f64` cannot represent exactly is an error. The full list is in `docs/number-forms.tsv`.

For example, `rayleigh_phase(0.0)` gives `0.75`, and `rayleigh_phase_f32(0.0_f32)` gives `0.75`. `rayleigh_phase_u(Measured::exact(0.0))` gives value `0.75` with standard deviation `0.0`. `mass_extinction_coefficient_ratio(2, 1, 3)` gives the exact ratio `1/2`.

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
- `henyey_greenstein_sample` and `rayleigh_phase_sample` are closed-form inverse CDFs (inverse cumulative distribution functions). No closed form exists for the Mie phase function.
- `mean_q_ext`, `mean_q_sca` and `mean_q_abs` sum over nodes and weights that the caller gives. They do not make nodes and do not estimate the quadrature error.

## Release notes

### Rust 0.1.2 (2026-12-14)

- New pages. Each function has a section in plain words with its inputs, its result, its errors and an example.
- New batch functions `rayleigh_q_sca_batch`, `rayleigh_q_abs_batch` and `rayleigh_q_ext_batch` for Rayleigh scattering, absorption and extinction. `batch_kernel` gives the name of the kernel. Each lane keeps the scalar result bits and errors. Wrong lengths give the error `BatchError` and leave all outputs unchanged.
- No change to the other functions or their results.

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

The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-mie/blob/main/CHANGELOG.d/_frame.md).

## Help

To ask a question or report a fault, open an issue on the [issues page](https://github.com/ricemath/ricemath-mie/issues).

### rayleigh_q_sca_batch

**In plain words:** Calculates small-sphere scattering for a list of particles.

### rayleigh_q_abs_batch

**In plain words:** Calculates small-sphere absorption for a list of particles.

### rayleigh_q_ext_batch

**In plain words:** Calculates small-sphere extinction for a list of particles.

### batch_kernel

**In plain words:** Tells you which batch calculation method is in use.

The [batch functions](https://github.com/ricemath/ricemath-mie/blob/main/docs/pages/functions.md#batch-functions) are in the Rust library only.

The [bibliography](https://github.com/ricemath/ricemath-mie/blob/main/docs/bibliography/README.md) names the source of each function.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-mie/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-mie/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
