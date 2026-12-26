# mie, for R

**Languages:** [Rust](https://github.com/ricemath/ricemath-mie/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-mie/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-mie/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-mie/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-mie/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-mie/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-mie/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-mie/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-mie/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-mie/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-mie/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-mie/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-mie/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-mie/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-mie/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-mie/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-mie/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-mie/blob/main/cobol/README.md)

This library calculates what happens when light meets a round particle.
It tells you how much light changes direction and how much the particle takes in.
It also tells you which directions the light travels after it meets the particle.
Scientists and engineers use these results to study drops, dust, and small beads.
For example, you can estimate how a glass bead changes the light in a sensor.
The model treats each particle as a sphere made of one material.
The light arrives as a flat wave in a surrounding material that does not take in light.

The R package is `ricemath`. It calls the RiceMath C library.

## Install

The package is not on CRAN. Build it from a checkout. You need R, a C compiler and the Rust toolchain.

```sh
git clone https://github.com/ricemath/ricemath-mie
cd ricemath-mie
cargo build --release -p ricemath-mie-capi
RICEMATH_MIE_LIBDIR=$PWD/target/release RICEMATH_MIE_INCLUDE=$PWD/capi/include \
  R CMD INSTALL r
```

- Set `LD_LIBRARY_PATH` to the folder `target/release` before you start R (on macOS, `DYLD_LIBRARY_PATH`).
- Load the package with `library(ricemath)`.

## Quick start

This program calculates the extinction efficiency of a water droplet.
The radius is 0.5 and the vacuum wavelength is 0.55 (both in micrometres).
The medium index is 1 and the particle index is 1.33.

```r
library(ricemath)
x <- size_parameter(0.5, 0.55, 1.0)
m <- complex(real = 1.33, imaginary = 0)
print(x)
print(q_ext(x, m))
print(terms(x))
```

```text
[1] 5.711987
[1] 3.926392
[1] 23
```

## Errors

A bad input stops the call with an R error. The session goes on, and you can catch the error with `tryCatch`.
The error has the class `ricemath_mie_error`. It holds `kind`, `field` and `reason`.
Read `field` to see which argument is wrong, and `reason` to see its limit.

```r
e <- tryCatch(terms(0), error = function(e) e)
print(class(e))
print(e$kind)
print(e$field)
print(e$reason)
```

```text
[1] "ricemath_mie_error" "error"              "condition"
[1] "invalid_input"
[1] "x"
[1] "must be finite and between 2^-20 and 1e4"
```

The kind `invalid_input` means that an argument is outside its limit.
The kind `no_value` means that the inputs are valid but the result is not finite.
Use less extreme values.

## Functions

Each function takes plain numbers. A complex refractive index is an R complex number, for example `complex(real = 1.33, imaginary = 0.01)`.
Each function returns its result, or stops with an error as the Errors section shows.
`version()` returns the version of the C library as a character string.


### `terms`

**In plain words:** Tells you how many wave contributions the calculation needs. Use it to size the two output slices for coefficients.

**Call:** `terms(x)`

**Inputs:**

- `x`: dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.

**Result:** A whole number.

**It fails when:** The size parameter breaks its limit above.

### `work_len`

**In plain words:** Tells you how much temporary memory a full scattering calculation needs. Use it before you create a work slice.

**Call:** `work_len(x)`

**Inputs:**

- `x`: dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.

**Result:** A whole number, twice `terms(x)`.

**It fails when:** The size parameter breaks its limit above.

### `coefficients`

**In plain words:** Gives the separate wave contributions outside the particle. Use them when you need to build your own scattering calculation.

**Call:** `coefficients(x, m)`

**Inputs:**

- `x`: dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: dimensionless relative complex index (an R complex number); finite nonnegative parts, with modulus greater than 0 and at most 1000.

**Result:** A list of two complex vectors, each of length `terms(x)`; order 1 is the first element.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

### `internal_coefficients`

**In plain words:** Gives the separate wave contributions inside the particle. Use them to study the light within the material.

**Call:** `internal_coefficients(x, m)`

**Inputs:**

- `x`: dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: dimensionless relative complex index (an R complex number); finite nonnegative parts, with modulus greater than 0 and at most 1000.

**Result:** A list of two complex vectors, each of length `terms(x)`; order 1 is the first element.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite. A large imaginary part of the internal size can cause overflow.

### `q_ext`

**In plain words:** Tells you how much light the particle removes from the original beam. Use it to estimate the loss of light through a cloud of particles.

**Call:** `q_ext(x, m)`

**Inputs:**

- `x`: dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: dimensionless relative complex index (an R complex number); finite nonnegative parts, with modulus greater than 0 and at most 1000.

**Result:** Dimensionless extinction efficiency.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

### `q_sca`

**In plain words:** Tells you how much light the particle sends into other directions. Use it to separate redirected light from light taken in by the particle.

**Call:** `q_sca(x, m)`

**Inputs:**

- `x`: dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: dimensionless relative complex index (an R complex number); finite nonnegative parts, with modulus greater than 0 and at most 1000.

**Result:** Dimensionless scattering efficiency.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

### `q_abs`

**In plain words:** Tells you how much light energy the particle takes in. Use it to estimate heating by light.

**Call:** `q_abs(x, m)`

**Inputs:**

- `x`: dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: dimensionless relative complex index (an R complex number); finite nonnegative parts, with modulus greater than 0 and at most 1000.

**Result:** Dimensionless absorption efficiency; rounding can give a small negative value for a nonabsorbing sphere.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

### `q_back`

**In plain words:** Tells you how strongly the particle returns light toward its source. Use it for a sensor that receives light from the direction it sends it.

**Call:** `q_back(x, m)`

**Inputs:**

- `x`: dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: dimensionless relative complex index (an R complex number); finite nonnegative parts, with modulus greater than 0 and at most 1000.

**Result:** Dimensionless backscattering efficiency: four pi times the backward cross section per steradian, divided by the circular outline area.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

### `q_pr`

**In plain words:** Tells you how strongly light pushes the particle along the incoming beam. Use it to estimate force from light.

**Call:** `q_pr(x, m)`

**Inputs:**

- `x`: dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: dimensionless relative complex index (an R complex number); finite nonnegative parts, with modulus greater than 0 and at most 1000.

**Result:** Dimensionless radiation pressure efficiency.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

### `asymmetry`

**In plain words:** Tells you whether scattered light mostly goes forward or backward. Use it when a model needs one number for the direction bias.

**Call:** `asymmetry(x, m)`

**Inputs:**

- `x`: dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: dimensionless relative complex index (an R complex number); finite nonnegative parts, with modulus greater than 0 and at most 1000.

**Result:** Dimensionless mean cosine of the scattering angle.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite. Zero scattering makes the mean undefined.

### `lidar_ratio`

**In plain words:** Tells you how beam loss compares with the light returned to its source. Use it to interpret a laser return from particles.

**Call:** `lidar_ratio(x, m)`

**Inputs:**

- `x`: dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: dimensionless relative complex index (an R complex number); finite nonnegative parts, with modulus greater than 0 and at most 1000.

**Result:** Extinction cross section divided by the backward cross section per steradian, in sr.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite. Zero backward return makes the ratio undefined.

### `single_scattering_albedo`

**In plain words:** Tells you what share of the removed light is redirected rather than taken in. Use it to distinguish reflective particles from absorbing particles.

**Call:** `single_scattering_albedo(x, m)`

**Inputs:**

- `x`: dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: dimensionless relative complex index (an R complex number); finite nonnegative parts, with modulus greater than 0 and at most 1000.

**Result:** Dimensionless scattering-to-extinction ratio, limited to [0, 1] after rounding.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite. Zero extinction or an index equal to the medium makes the ratio undefined.

### `mean_q_ext`

**In plain words:** Tells you the mean efficiency for light removed from the beam by particles of different sizes. Use it when you have chosen sizes and their weights.

**Call:** `mean_q_ext(xs, weights, m)`

**Inputs:**

- `xs`: nonempty numeric vector of dimensionless size parameters; each must be finite and meet the `x` limit of [2^-20, 1e4].
- `weights`: numeric vector with the same length as `xs`; finite nonnegative weights in any one common unit.
- `m`: dimensionless relative complex index (an R complex number); finite nonnegative parts, with modulus greater than 0 and at most 1000.

**Result:** Dimensionless efficiency weighted by both the supplied weights and particle outline areas.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite. All weights are zero. The function does not choose points or estimate integration error.

### `mean_q_sca`

**In plain words:** Tells you the mean efficiency for light redirected by particles of different sizes. Use it when you have chosen sizes and their weights.

**Call:** `mean_q_sca(xs, weights, m)`

**Inputs:**

- `xs`: nonempty numeric vector of dimensionless size parameters; each must be finite and meet the `x` limit of [2^-20, 1e4].
- `weights`: numeric vector with the same length as `xs`; finite nonnegative weights in any one common unit.
- `m`: dimensionless relative complex index (an R complex number); finite nonnegative parts, with modulus greater than 0 and at most 1000.

**Result:** Dimensionless efficiency weighted by both the supplied weights and particle outline areas.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite. All weights are zero. The function does not choose points or estimate integration error.

### `mean_q_abs`

**In plain words:** Tells you the mean efficiency for light taken in by particles of different sizes. Use it when you have chosen sizes and their weights.

**Call:** `mean_q_abs(xs, weights, m)`

**Inputs:**

- `xs`: nonempty numeric vector of dimensionless size parameters; each must be finite and meet the `x` limit of [2^-20, 1e4].
- `weights`: numeric vector with the same length as `xs`; finite nonnegative weights in any one common unit.
- `m`: dimensionless relative complex index (an R complex number); finite nonnegative parts, with modulus greater than 0 and at most 1000.

**Result:** Dimensionless efficiency weighted by both the supplied weights and particle outline areas.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite. All weights are zero. The function does not choose points or estimate integration error.

### `amplitude_s1`

**In plain words:** Tells you the scattered wave strength and timing for light polarized perpendicular to the scattering plane. Use it at the direction you want to observe.

**Call:** `amplitude_s1(x, m, mu)`

**Inputs:**

- `x`: dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: dimensionless relative complex index (an R complex number); finite nonnegative parts, with modulus greater than 0 and at most 1000.
- `mu`: dimensionless cosine of the scattering angle; finite, from -1 to 1, inclusive.

**Result:** A dimensionless complex amplitude.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

### `amplitude_s2`

**In plain words:** Tells you the scattered wave strength and timing for light polarized parallel to the scattering plane. Use it at the direction you want to observe.

**Call:** `amplitude_s2(x, m, mu)`

**Inputs:**

- `x`: dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: dimensionless relative complex index (an R complex number); finite nonnegative parts, with modulus greater than 0 and at most 1000.
- `mu`: dimensionless cosine of the scattering angle; finite, from -1 to 1, inclusive.

**Result:** A dimensionless complex amplitude.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

### `forward_amplitude`

**In plain words:** Tells you the wave strength and timing straight ahead. Use it when you only need the forward direction.

**Call:** `forward_amplitude(x, m)`

**Inputs:**

- `x`: dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: dimensionless relative complex index (an R complex number); finite nonnegative parts, with modulus greater than 0 and at most 1000.

**Result:** Dimensionless complex amplitude, equal to both S1 and S2 in the forward direction.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

### `back_amplitude`

**In plain words:** Tells you the wave strength and timing straight back toward the source. Use it when you only need the return direction.

**Call:** `back_amplitude(x, m)`

**Inputs:**

- `x`: dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: dimensionless relative complex index (an R complex number); finite nonnegative parts, with modulus greater than 0 and at most 1000.

**Result:** Dimensionless complex S1 amplitude; backward S2 has the opposite sign.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

### `q_ext_optical_theorem`

**In plain words:** Tells you the beam loss from the wave that travels straight ahead. Use it to connect forward wave strength with total light removal.

**Call:** `q_ext_optical_theorem(x, m)`

**Inputs:**

- `x`: dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: dimensionless relative complex index (an R complex number); finite nonnegative parts, with modulus greater than 0 and at most 1000.

**Result:** Dimensionless extinction efficiency.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

### `mueller_s11`

**In plain words:** Tells you the scattered intensity factor for light with no preferred polarization. Use it to compare brightness at different angles.

**Call:** `mueller_s11(x, m, mu)`

**Inputs:**

- `x`: dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: dimensionless relative complex index (an R complex number); finite nonnegative parts, with modulus greater than 0 and at most 1000.
- `mu`: dimensionless cosine of the scattering angle; finite, from -1 to 1, inclusive.

**Result:** Dimensionless S11 intensity element.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

### `mueller_s12`

**In plain words:** Tells you how two perpendicular linear polarizations differ in intensity. Use it as the S12 part of a polarization calculation.

**Call:** `mueller_s12(x, m, mu)`

**Inputs:**

- `x`: dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: dimensionless relative complex index (an R complex number); finite nonnegative parts, with modulus greater than 0 and at most 1000.
- `mu`: dimensionless cosine of the scattering angle; finite, from -1 to 1, inclusive.

**Result:** Dimensionless S12 element, with the S2 intensity minus the S1 intensity convention.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

### `mueller_s33`

**In plain words:** Tells you how scattering keeps part of the relation between two polarization directions. Use it as the S33 part of a Mueller matrix.

**Call:** `mueller_s33(x, m, mu)`

**Inputs:**

- `x`: dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: dimensionless relative complex index (an R complex number); finite nonnegative parts, with modulus greater than 0 and at most 1000.
- `mu`: dimensionless cosine of the scattering angle; finite, from -1 to 1, inclusive.

**Result:** Dimensionless S33 element.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

### `mueller_s34`

**In plain words:** Tells you how scattering transfers between tilted linear and circular polarization. Use it as the S34 part of a Mueller matrix.

**Call:** `mueller_s34(x, m, mu)`

**Inputs:**

- `x`: dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: dimensionless relative complex index (an R complex number); finite nonnegative parts, with modulus greater than 0 and at most 1000.
- `mu`: dimensionless cosine of the scattering angle; finite, from -1 to 1, inclusive.

**Result:** Dimensionless S34 element, for time factor `exp(-i omega t)` and positive imaginary index for absorption.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

### `phase_function`

**In plain words:** Tells you which directions scattered light is likely to take. Use it to compare directions without changing the total scattered power.

**Call:** `phase_function(x, m, mu)`

**Inputs:**

- `x`: dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: dimensionless relative complex index (an R complex number); finite nonnegative parts, with modulus greater than 0 and at most 1000.
- `mu`: dimensionless cosine of the scattering angle; finite, from -1 to 1, inclusive.

**Result:** Phase function in sr^-1, with integral 1 over all directions for unpolarized incident light.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite. Zero scattering makes the function undefined.

### `linear_polarization`

**In plain words:** Tells you how strongly scattered light prefers one linear polarization direction. Use it for light that starts with no preferred polarization.

**Call:** `linear_polarization(x, m, mu)`

**Inputs:**

- `x`: dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: dimensionless relative complex index (an R complex number); finite nonnegative parts, with modulus greater than 0 and at most 1000.
- `mu`: dimensionless cosine of the scattering angle; finite, from -1 to 1, inclusive.

**Result:** Dimensionless degree of linear polarization; positive values prefer the direction perpendicular to the scattering plane.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite. Zero intensity makes polarization undefined.

### `henyey_greenstein_phase`

**In plain words:** Gives a simple estimate of the chance of scattering in a direction. Use it when you know the forward bias but do not need the full sphere calculation.

**Call:** `henyey_greenstein_phase(g, mu)`

**Inputs:**

- `g`: dimensionless forward bias; finite and strictly between -1 and 1.
- `mu`: dimensionless cosine of the scattering angle; finite, from -1 to 1, inclusive.

**Result:** Phase function in sr^-1, with integral 1 over all directions.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

### `henyey_greenstein_sample`

**In plain words:** Chooses a scattering direction from a random number and a forward bias. Use it to follow light through many scattering events.

**Call:** `henyey_greenstein_sample(g, u)`

**Inputs:**

- `g`: dimensionless forward bias; finite and strictly between -1 and 1.
- `u`: dimensionless uniform sample; finite, from 0 to 1, inclusive.

**Result:** Dimensionless scattering-angle cosine; sample a separate uniform azimuth to obtain a full direction.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

### `rayleigh_phase`

**In plain words:** Gives the relative chance of each direction for scattering by a very small sphere. Use it for light that starts with no preferred polarization.

**Call:** `rayleigh_phase(mu)`

**Inputs:**

- `mu`: dimensionless cosine of the scattering angle; finite, from -1 to 1, inclusive.

**Result:** Phase function in sr^-1, with integral 1 over all directions.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

### `rayleigh_phase_sample`

**In plain words:** Chooses a scattering direction for a very small sphere from a random number. Use it to follow light through many small-particle scattering events.

**Call:** `rayleigh_phase_sample(u)`

**Inputs:**

- `u`: dimensionless uniform sample; finite, from 0 to 1, inclusive.

**Result:** Dimensionless scattering-angle cosine; sample a separate uniform azimuth to obtain a full direction.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

### `rayleigh_q_sca`

**In plain words:** Estimates how much light a very small sphere redirects. Use it when the sphere is much smaller than the wavelength.

**Call:** `rayleigh_q_sca(x, m)`

**Inputs:**

- `x`: dimensionless size parameter; finite and greater than 0; no upper input limit.
- `m`: dimensionless relative complex index (an R complex number); finite nonnegative parts, with modulus greater than 0 and at most 1000.

**Result:** Dimensionless scattering efficiency. Small-size validity is not checked.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite. A zero denominator in the small-sphere response also gives no value.

### `rayleigh_q_abs`

**In plain words:** Estimates how much light energy a very small sphere takes in. Use it to estimate heating in the small-sphere limit.

**Call:** `rayleigh_q_abs(x, m)`

**Inputs:**

- `x`: dimensionless size parameter; finite and greater than 0; no upper input limit.
- `m`: dimensionless relative complex index (an R complex number); finite nonnegative parts, with modulus greater than 0 and at most 1000.

**Result:** Dimensionless absorption efficiency. Small-size validity is not checked.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite. A zero denominator in the small-sphere response also gives no value.

### `rayleigh_q_ext`

**In plain words:** Estimates how much light a very small sphere removes from a beam. Use it when a small-sphere estimate is sufficient.

**Call:** `rayleigh_q_ext(x, m)`

**Inputs:**

- `x`: dimensionless size parameter; finite and greater than 0; no upper input limit.
- `m`: dimensionless relative complex index (an R complex number); finite nonnegative parts, with modulus greater than 0 and at most 1000.

**Result:** Dimensionless extinction efficiency. Small-size validity is not checked.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite. A zero denominator in the small-sphere response also gives no value.

### `rayleigh_q_back`

**In plain words:** Estimates how much light a very small sphere returns toward its source. Use it for a simple return-signal calculation.

**Call:** `rayleigh_q_back(x, m)`

**Inputs:**

- `x`: dimensionless size parameter; finite and greater than 0; no upper input limit.
- `m`: dimensionless relative complex index (an R complex number); finite nonnegative parts, with modulus greater than 0 and at most 1000.

**Result:** Dimensionless backscattering efficiency with the same convention as q_back. Small-size validity is not checked.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite. A zero denominator in the small-sphere response also gives no value.

### `rayleigh_q_ext_second_order`

**In plain words:** Estimates beam loss with a correction to the simplest small-sphere model. Use it when you need that extra small-size correction.

**Call:** `rayleigh_q_ext_second_order(x, m)`

**Inputs:**

- `x`: dimensionless size parameter; finite and greater than 0; no upper input limit.
- `m`: dimensionless relative complex index (an R complex number); finite nonnegative parts, with modulus greater than 0 and at most 1000.

**Result:** Dimensionless corrected extinction efficiency. Small-size validity is not checked.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite. A zero denominator in the small-sphere response also gives no value.

### `anomalous_diffraction_q_ext`

**In plain words:** Estimates how much light a large sphere removes from the beam. Use it when the particle index is close to the medium index.

**Call:** `anomalous_diffraction_q_ext(x, m)`

**Inputs:**

- `x`: dimensionless size parameter; finite and greater than 0; no upper input limit.
- `m`: dimensionless relative complex index (an R complex number); finite nonnegative parts, with modulus greater than 0 and at most 1000.

**Result:** Dimensionless efficiency. The approximation needs x much greater than 1 and an index close to 1; these conditions are not checked.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

### `anomalous_diffraction_q_abs`

**In plain words:** Estimates how much light a large sphere takes in. Use it when the particle index is close to the medium index.

**Call:** `anomalous_diffraction_q_abs(x, m)`

**Inputs:**

- `x`: dimensionless size parameter; finite and greater than 0; no upper input limit.
- `m`: dimensionless relative complex index (an R complex number); finite nonnegative parts, with modulus greater than 0 and at most 1000.

**Result:** Dimensionless efficiency. The approximation needs x much greater than 1 and an index close to 1; these conditions are not checked.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

### `size_parameter`

**In plain words:** Compares the particle size with the light wavelength in its surroundings. Use it to turn measured lengths into the input for scattering functions.

**Call:** `size_parameter(radius, wavelength, n_medium)`

**Inputs:**

- `radius`: particle radius in your chosen length unit; finite and greater than 0.
- `wavelength`: vacuum wavelength in the same length unit as radius; finite and greater than 0.
- `n_medium`: dimensionless real index of the surrounding medium; finite and greater than 0.

**Result:** Dimensionless size parameter; the result is not restricted to the Mie input range.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

### `relative_index`

**In plain words:** Compares the optical material of the particle with its surroundings. Use it before a scattering call when you have the particle and medium indices.

**Call:** `relative_index(m, n_medium)`

**Inputs:**

- `m_particle`: dimensionless particle complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.
- `n_medium`: dimensionless real index of the surrounding medium; finite and greater than 0.

**Result:** Dimensionless complex relative index; its modulus is not capped, so check its range before a Mie call.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

### `cross_section`

**In plain words:** Turns an efficiency into an effective area. Use it to calculate how strongly one particle affects the light beam.

**Call:** `cross_section(q, radius)`

**Inputs:**

- `q`: dimensionless efficiency; finite and at least 0.
- `radius`: particle radius in your chosen length unit; finite and greater than 0.

**Result:** Effective area in your length unit squared.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

### `radius_from_size_parameter`

**In plain words:** Tells you the particle radius for a chosen optical size. Use it when you know the wavelength and surrounding material.

**Call:** `radius_from_size_parameter(x, wavelength, n_medium)`

**Inputs:**

- `x`: dimensionless size parameter; finite and greater than 0; no upper input limit.
- `wavelength`: vacuum wavelength in the same length unit as radius; finite and greater than 0.
- `n_medium`: dimensionless real index of the surrounding medium; finite and greater than 0.

**Result:** Radius in the wavelength length unit; no Mie size-range check is applied.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

### `wavelength_from_size_parameter`

**In plain words:** Tells you which vacuum wavelength gives a chosen optical size. Use it to choose light for a particle of known radius.

**Call:** `wavelength_from_size_parameter(x, radius, n_medium)`

**Inputs:**

- `x`: dimensionless size parameter; finite and greater than 0; no upper input limit.
- `radius`: particle radius in your chosen length unit; finite and greater than 0.
- `n_medium`: dimensionless real index of the surrounding medium; finite and greater than 0.

**Result:** Vacuum wavelength in the radius length unit; no Mie size-range check is applied.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

### `efficiency_from_cross_section`

**In plain words:** Turns an effective area into an efficiency. Use it to compare results for particles with different radii.

**Call:** `efficiency_from_cross_section(c, radius)`

**Inputs:**

- `c`: cross section in the radius length unit squared; finite and at least 0.
- `radius`: particle radius in your chosen length unit; finite and greater than 0.

**Result:** Dimensionless efficiency.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

### `mass_extinction_coefficient`

**In plain words:** Tells you the beam loss per unit mass of particles. Use it when your particle amount is given as a mass.

**Call:** `mass_extinction_coefficient(q_ext, radius, density)`

**Inputs:**

- `q_ext`: dimensionless extinction efficiency; finite and at least 0.
- `radius`: particle radius in your chosen length unit; finite and greater than 0.
- `density`: particle material mass per volume in units consistent with radius; finite and greater than 0.

**Result:** Area per mass; metres and kg/m^3 give m^2/kg.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

Not in this language: Complex::new, Complex::real, Complex::conj, Complex::norm_sqr, Complex::abs, Complex::scale, Complex::is_finite, Float::from_f64, Float::to_f64, Float::abs, Float::min, Float::max, Float::sqrt, Float::cbrt, Float::sin, Float::cos, Float::hypot, Float::is_nan, Float::is_finite, rayleigh_q_sca_batch, rayleigh_q_abs_batch, rayleigh_q_ext_batch, batch_kernel, size_parameter_u, size_parameter_propagate, relative_index_u, relative_index_propagate, rayleigh_phase_u, rayleigh_phase_propagate, henyey_greenstein_phase_u, henyey_greenstein_phase_propagate, henyey_greenstein_sample_u, henyey_greenstein_sample_propagate, rayleigh_phase_sample_u, rayleigh_phase_sample_propagate, anomalous_diffraction_q_ext_u, anomalous_diffraction_q_ext_propagate, anomalous_diffraction_q_abs_u, anomalous_diffraction_q_abs_propagate, cross_section_u, cross_section_propagate, radius_from_size_parameter_u, radius_from_size_parameter_propagate, wavelength_from_size_parameter_u, wavelength_from_size_parameter_propagate, efficiency_from_cross_section_u, efficiency_from_cross_section_propagate, mass_extinction_coefficient_u, mass_extinction_coefficient_propagate, rayleigh_q_sca_u, rayleigh_q_sca_propagate, rayleigh_q_abs_u, rayleigh_q_abs_propagate, rayleigh_q_ext_u, rayleigh_q_ext_propagate, rayleigh_q_back_u, rayleigh_q_back_propagate, rayleigh_q_ext_second_order_u, rayleigh_q_ext_second_order_propagate

## Uncertainty

Read more in [Numbers with an uncertainty](https://github.com/ricemath/ricemath-mie/blob/main/docs/guide/numbers-with-an-uncertainty.md).

Eighteen functions also accept uncertain numbers: `size_parameter`, `relative_index`, `cross_section`,
`radius_from_size_parameter`, `wavelength_from_size_parameter`, `efficiency_from_cross_section`,
`mass_extinction_coefficient`, `rayleigh_phase`, `rayleigh_phase_sample`, `henyey_greenstein_phase`,
`henyey_greenstein_sample`, `rayleigh_q_sca`, `rayleigh_q_abs`, `rayleigh_q_ext`, `rayleigh_q_back`,
`rayleigh_q_ext_second_order`, `anomalous_diffraction_q_ext` and `anomalous_diffraction_q_abs`.
An uncertain number is an S3 object of class `uncertain`. Your class gives the methods `nominal(x)` and
`std_dev(x)`, and optionally `covariance(a, b)`. It can stand at any scalar position and can be mixed with plain
numbers. For `m`, the `std_dev` belongs to the real part and the imaginary part is exact.

**The plain calls do not change.** A call with plain numbers has the same signature, the same errors, the same
result bits and the same speed as before. The uncertain path starts only when an argument has a class.

Side by side, with an uncertain radius `radius` (an object of class `uncertain`):

| Call | Result |
|---|---|
| `size_parameter(0.5, 0.55, 1.0)` | a plain number |
| `size_parameter(radius, 0.55, 1.0)` | your class: `nominal()` equals the plain result |

- Each result is `value + sum(g[i] * (x[i] - nominal(x[i])))`, built with your operators `+`, `-` and `*`.
- If `covariance(a, b)` returns a number, the C call receives the correlations.
- `relative_index` returns a list of class `ricemath_uncertain_complex` with `real`, `imag` and `unavailable`.
- An input near a limit gives a warning of class `ricemath_near_limit`; the result keeps its value.
- A field without a valid uncertainty is `NULL`, with its reason in `unavailable`. If no field is left, the call stops with an error.
- A bad `std_dev` stops with a `ricemath_mie_error` of kind `bad_std_dev` that names `std_dev`.
- An uncertain element in `mean_q_ext`, `mean_q_sca` or `mean_q_abs` stops with a `ricemath_type_error`.

## Release notes

- **Unreleased:** the R package has the numerical functions of the C library. It is not on CRAN: build it from a checkout, as the Install section shows.
- Version 0 makes no promise that the interface stays the same.
- For the Rust, Python and JavaScript releases, see the full [CHANGELOG.md](https://github.com/ricemath/ricemath-mie/blob/main/CHANGELOG.md).

## Help

Report a fault or ask a question on the [issues page](https://github.com/ricemath/ricemath-mie/issues).
The source folder is https://github.com/ricemath/ricemath-mie/tree/main/r .

## Technical notes

- The package source is in the `r/` folder. Its tests run with `testthat`.
- Licence files: [LICENSE-MIT](https://github.com/ricemath/ricemath-mie/blob/main/LICENSE-MIT) and [LICENSE-APACHE](https://github.com/ricemath/ricemath-mie/blob/main/LICENSE-APACHE).


---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-mie/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-mie/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
