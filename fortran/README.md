# ricemath-mie for Fortran

**Languages:** [Rust](https://github.com/ricemath/ricemath-mie/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-mie/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-mie/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-mie/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-mie/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-mie/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-mie/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-mie/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-mie/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-mie/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-mie/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-mie/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-mie/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-mie/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-mie/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-mie/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-mie/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-mie/blob/main/cobol/README.md)

## What it does

This library calculates what happens when light meets a round particle.
It tells you how much light changes direction and how much the particle takes in.
It also tells you which directions the light travels afterwards.
The Fortran module `ricemath_mie` calls the C library of ricemath-mie.

The source folder is [fortran](https://github.com/ricemath/ricemath-mie/tree/main/fortran).

## Install

You need Rust (`cargo`), a Fortran compiler (`gfortran`) and the Fortran package manager (`fpm`).

1. Get the source and build the C library:

```sh
git clone https://github.com/ricemath/ricemath-mie
cd ricemath-mie
cargo build --release -p ricemath-mie-capi
```

2. In the `fpm.toml` of your program, name the folder:

```toml
[dependencies]
ricemath_mie = { path = "../ricemath-mie/fortran" }
```

3. Run your program. Tell fpm and the system where the C library is (Linux):

```sh
export LD_LIBRARY_PATH="$PWD/../ricemath-mie/target/release"
fpm run --link-flag "-L$PWD/../ricemath-mie/target/release"
```

To run the example below from the `ricemath-mie` folder:

```sh
export LD_LIBRARY_PATH="$PWD/target/release"
fpm run --example --directory fortran --link-flag "-L$PWD/target/release"
```

## Example

```fortran
program fog_droplet
  use, intrinsic :: iso_fortran_env, only: real64
  use ricemath_mie
  implicit none
  real(real64) :: x, q
  integer :: status
  type(rm_mie_error_detail) :: detail

  ! A water droplet of radius 5 micrometres in green light (0.55 micrometres) in air.
  call mie_size_parameter(5.0_real64, 0.55_real64, 1.0_real64, x, status)
  call mie_q_ext(x, (1.333_real64, 0.0_real64), q, status, detail)
  if (status /= mie_ok) then
    print '(2a)', 'error: ', mie_error_reason(detail)
  else
    print '(a, f8.4)', 'size parameter x = ', x
    print '(a, f8.4)', 'extinction efficiency = ', q
  end if

  ! A negative size is rejected; the program goes on.
  call mie_q_ext(-1.0_real64, (1.333_real64, 0.0_real64), q, status, detail)
  print '(4a)', 'rejected: ', mie_error_kind_name(status), ' in ', mie_error_field(detail)
end program fog_droplet
```

It prints:

```text
size parameter x =  57.1199
extinction efficiency =   2.1110
rejected: invalid_input in x
```

## How to read an error

Every calculation sets `status`. The program never stops because of a rejected input.
The value `mie_ok` (0) means success. After any other value, do not use the results.

- `mie_error_kind(status)` gives the kind: `mie_invalid_input`, `mie_no_value` (the inputs are
  valid, but there is no finite result), `mie_null_pointer`, `mie_panic` or `mie_unknown_error`.
- `mie_error_kind_name(status)` gives the name of the kind as text.
- Add a last argument of type `rm_mie_error_detail` to any calculation to learn more.
  `mie_error_field(detail)` names the rejected input and `mie_error_reason(detail)` gives the reason.

`mie_version()` gives the version of the C library.

## Numbers you give and get

- Each function takes `real(c_double)` or `real(c_float)` values (the same as `real64` and `real32`
  with gfortran). Use one precision for all inputs and results of a call.
- The index `m` is a Fortran `complex` number: real part, then imaginary part for absorption.
- `mu` is the cosine of the scattering angle.
- Counts such as the number of terms are default integers.
- The module makes the temporary memory for you.

## Functions

In Fortran each name starts with `mie_`. The end of each call line is `status`, an integer. A last argument `detail` is optional.

Not in this language: Complex::new, Complex::real, Complex::conj, Complex::norm_sqr, Complex::abs, Complex::scale, Complex::is_finite, Float::from_f64, Float::to_f64, Float::abs, Float::min, Float::max, Float::sqrt, Float::cbrt, Float::sin, Float::cos, Float::hypot, Float::is_nan, Float::is_finite, size_parameter_u, size_parameter_propagate, relative_index_u, relative_index_propagate, rayleigh_phase_u, rayleigh_phase_propagate, henyey_greenstein_phase_u, henyey_greenstein_phase_propagate, henyey_greenstein_sample_u, henyey_greenstein_sample_propagate, rayleigh_phase_sample_u, rayleigh_phase_sample_propagate, anomalous_diffraction_q_ext_u, anomalous_diffraction_q_ext_propagate, anomalous_diffraction_q_abs_u, anomalous_diffraction_q_abs_propagate, cross_section_u, cross_section_propagate, radius_from_size_parameter_u, radius_from_size_parameter_propagate, wavelength_from_size_parameter_u, wavelength_from_size_parameter_propagate, efficiency_from_cross_section_u, efficiency_from_cross_section_propagate, mass_extinction_coefficient_u, mass_extinction_coefficient_propagate, rayleigh_q_sca_u, rayleigh_q_sca_propagate, rayleigh_q_abs_u, rayleigh_q_abs_propagate, rayleigh_q_ext_u, rayleigh_q_ext_propagate, rayleigh_q_back_u, rayleigh_q_back_propagate, rayleigh_q_ext_second_order_u, rayleigh_q_ext_second_order_propagate

### terms

**In plain words:** Tells you how many wave contributions the calculation needs. Use it to size the two output slices for coefficients.

```fortran
call mie_terms(x, out, status)
```

**Inputs:**

- `x`: dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.

**Result:** A integer element count.

### work_len

**In plain words:** Tells you how much temporary memory a full scattering calculation needs. Use it before you create a work slice.

```fortran
call mie_work_len(x, out, status)
```

**Inputs:**

- `x`: dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.

**Result:** A integer count of complex elements, twice `terms(x)`.

### coefficients

**In plain words:** Gives the separate wave contributions outside the particle. Use them when you need to build your own scattering calculation.

```fortran
call mie_coefficients(x, m, a, b, out, status)
```

**Inputs:**

- `x`: dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.
- `a`, `b`: writable arrays of dimensionless complex output values; each needs at least `terms(x)` elements.

**Result:** The number of values written to each array; order 1 starts at index 0. Extra elements stay unchanged. On failure, the used elements can hold partial results.

### internal_coefficients

**In plain words:** Gives the separate wave contributions inside the particle. Use them to study the light within the material.

```fortran
call mie_internal_coefficients(x, m, a, b, out, status)
```

**Inputs:**

- `x`: dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.
- `c`, `d`: writable arrays of dimensionless complex output values; each needs at least `terms(x)` elements.

**Result:** The number of values written to each array, starting with order 1 at index 0. Extra elements stay unchanged. Used elements can hold partial results on failure.

### q_ext

**In plain words:** Tells you how much light the particle removes from the original beam. Use it to estimate the loss of light through a cloud of particles.

```fortran
call mie_q_ext(x, m, out, status)
```

**Inputs:**

- `x`: dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.

**Result:** Dimensionless extinction efficiency.

### q_sca

**In plain words:** Tells you how much light the particle sends into other directions. Use it to separate redirected light from light taken in by the particle.

```fortran
call mie_q_sca(x, m, out, status)
```

**Inputs:**

- `x`: dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.

**Result:** Dimensionless scattering efficiency.

### q_abs

**In plain words:** Tells you how much light energy the particle takes in. Use it to estimate heating by light.

```fortran
call mie_q_abs(x, m, out, status)
```

**Inputs:**

- `x`: dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.

**Result:** Dimensionless absorption efficiency; rounding can give a small negative value for a nonabsorbing sphere.

### q_back

**In plain words:** Tells you how strongly the particle returns light toward its source. Use it for a sensor that receives light from the direction it sends it.

```fortran
call mie_q_back(x, m, out, status)
```

**Inputs:**

- `x`: dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.

**Result:** Dimensionless backscattering efficiency: four pi times the backward cross section per steradian, divided by the circular outline area.

### q_pr

**In plain words:** Tells you how strongly light pushes the particle along the incoming beam. Use it to estimate force from light.

```fortran
call mie_q_pr(x, m, out, status)
```

**Inputs:**

- `x`: dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.

**Result:** Dimensionless radiation pressure efficiency.

### asymmetry

**In plain words:** Tells you whether scattered light mostly goes forward or backward. Use it when a model needs one number for the direction bias.

```fortran
call mie_asymmetry(x, m, out, status)
```

**Inputs:**

- `x`: dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.

**Result:** Dimensionless mean cosine of the scattering angle.

### lidar_ratio

**In plain words:** Tells you how beam loss compares with the light returned to its source. Use it to interpret a laser return from particles.

```fortran
call mie_lidar_ratio(x, m, out, status)
```

**Inputs:**

- `x`: dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.

**Result:** Extinction cross section divided by the backward cross section per steradian, in sr.

### single_scattering_albedo

**In plain words:** Tells you what share of the removed light is redirected rather than taken in. Use it to distinguish reflective particles from absorbing particles.

```fortran
call mie_single_scattering_albedo(x, m, out, status)
```

**Inputs:**

- `x`: dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.

**Result:** Dimensionless scattering-to-extinction ratio, limited to [0, 1] after rounding.

### mean_q_ext

**In plain words:** Tells you the mean efficiency for light removed from the beam by particles of different sizes. Use it when you have chosen sizes and their weights.

```fortran
call mie_mean_q_ext(xs, weights, m, out, status)
```

**Inputs:**

- `xs`: nonempty array of dimensionless size parameters; each must be finite and meet the `x` limit of [2^-20, 1e4].
- `weights`: array with the same length as `xs`; finite nonnegative weights in any one common unit.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.

**Result:** Dimensionless efficiency weighted by both the supplied weights and particle outline areas.

### mean_q_sca

**In plain words:** Tells you the mean efficiency for light redirected by particles of different sizes. Use it when you have chosen sizes and their weights.

```fortran
call mie_mean_q_sca(xs, weights, m, out, status)
```

**Inputs:**

- `xs`: nonempty array of dimensionless size parameters; each must be finite and meet the `x` limit of [2^-20, 1e4].
- `weights`: array with the same length as `xs`; finite nonnegative weights in any one common unit.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.

**Result:** Dimensionless efficiency weighted by both the supplied weights and particle outline areas.

### mean_q_abs

**In plain words:** Tells you the mean efficiency for light taken in by particles of different sizes. Use it when you have chosen sizes and their weights.

```fortran
call mie_mean_q_abs(xs, weights, m, out, status)
```

**Inputs:**

- `xs`: nonempty array of dimensionless size parameters; each must be finite and meet the `x` limit of [2^-20, 1e4].
- `weights`: array with the same length as `xs`; finite nonnegative weights in any one common unit.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.

**Result:** Dimensionless efficiency weighted by both the supplied weights and particle outline areas.

### amplitude_s1

**In plain words:** Tells you the scattered wave strength and timing for light polarized perpendicular to the scattering plane. Use it at the direction you want to observe.

```fortran
call mie_amplitude_s1(x, m, mu, out, status)
```

**Inputs:**

- `x`: dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.
- `mu`: dimensionless cosine of the scattering angle; finite, from -1 to 1, inclusive.

**Result:** A dimensionless complex amplitude.

### amplitude_s2

**In plain words:** Tells you the scattered wave strength and timing for light polarized parallel to the scattering plane. Use it at the direction you want to observe.

```fortran
call mie_amplitude_s2(x, m, mu, out, status)
```

**Inputs:**

- `x`: dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.
- `mu`: dimensionless cosine of the scattering angle; finite, from -1 to 1, inclusive.

**Result:** A dimensionless complex amplitude.

### forward_amplitude

**In plain words:** Tells you the wave strength and timing straight ahead. Use it when you only need the forward direction.

```fortran
call mie_forward_amplitude(x, m, out, status)
```

**Inputs:**

- `x`: dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.

**Result:** Dimensionless complex amplitude, equal to both S1 and S2 in the forward direction.

### back_amplitude

**In plain words:** Tells you the wave strength and timing straight back toward the source. Use it when you only need the return direction.

```fortran
call mie_back_amplitude(x, m, out, status)
```

**Inputs:**

- `x`: dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.

**Result:** Dimensionless complex S1 amplitude; backward S2 has the opposite sign.

### q_ext_optical_theorem

**In plain words:** Tells you the beam loss from the wave that travels straight ahead. Use it to connect forward wave strength with total light removal.

```fortran
call mie_q_ext_optical_theorem(x, m, out, status)
```

**Inputs:**

- `x`: dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.

**Result:** Dimensionless extinction efficiency.

### mueller_s11

**In plain words:** Tells you the scattered intensity factor for light with no preferred polarization. Use it to compare brightness at different angles.

```fortran
call mie_mueller_s11(x, m, mu, out, status)
```

**Inputs:**

- `x`: dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.
- `mu`: dimensionless cosine of the scattering angle; finite, from -1 to 1, inclusive.

**Result:** Dimensionless S11 intensity element.

### mueller_s12

**In plain words:** Tells you how two perpendicular linear polarizations differ in intensity. Use it as the S12 part of a polarization calculation.

```fortran
call mie_mueller_s12(x, m, mu, out, status)
```

**Inputs:**

- `x`: dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.
- `mu`: dimensionless cosine of the scattering angle; finite, from -1 to 1, inclusive.

**Result:** Dimensionless S12 element, with the S2 intensity minus the S1 intensity convention.

### mueller_s33

**In plain words:** Tells you how scattering keeps part of the relation between two polarization directions. Use it as the S33 part of a Mueller matrix.

```fortran
call mie_mueller_s33(x, m, mu, out, status)
```

**Inputs:**

- `x`: dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.
- `mu`: dimensionless cosine of the scattering angle; finite, from -1 to 1, inclusive.

**Result:** Dimensionless S33 element.

### mueller_s34

**In plain words:** Tells you how scattering transfers between tilted linear and circular polarization. Use it as the S34 part of a Mueller matrix.

```fortran
call mie_mueller_s34(x, m, mu, out, status)
```

**Inputs:**

- `x`: dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.
- `mu`: dimensionless cosine of the scattering angle; finite, from -1 to 1, inclusive.

**Result:** Dimensionless S34 element, for time factor `exp(-i omega t)` and positive imaginary index for absorption.

### phase_function

**In plain words:** Tells you which directions scattered light is likely to take. Use it to compare directions without changing the total scattered power.

```fortran
call mie_phase_function(x, m, mu, out, status)
```

**Inputs:**

- `x`: dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.
- `mu`: dimensionless cosine of the scattering angle; finite, from -1 to 1, inclusive.

**Result:** Phase function in sr^-1, with integral 1 over all directions for unpolarized incident light.

### linear_polarization

**In plain words:** Tells you how strongly scattered light prefers one linear polarization direction. Use it for light that starts with no preferred polarization.

```fortran
call mie_linear_polarization(x, m, mu, out, status)
```

**Inputs:**

- `x`: dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.
- `mu`: dimensionless cosine of the scattering angle; finite, from -1 to 1, inclusive.

**Result:** Dimensionless degree of linear polarization; positive values prefer the direction perpendicular to the scattering plane.

### henyey_greenstein_phase

**In plain words:** Gives a simple estimate of the chance of scattering in a direction. Use it when you know the forward bias but do not need the full sphere calculation.

```fortran
call mie_henyey_greenstein_phase(g, mu, out, status)
```

**Inputs:**

- `g`: dimensionless forward bias; finite and strictly between -1 and 1.
- `mu`: dimensionless cosine of the scattering angle; finite, from -1 to 1, inclusive.

**Result:** Phase function in sr^-1, with integral 1 over all directions.

### henyey_greenstein_sample

**In plain words:** Chooses a scattering direction from a random number and a forward bias. Use it to follow light through many scattering events.

```fortran
call mie_henyey_greenstein_sample(g, u, out, status)
```

**Inputs:**

- `g`: dimensionless forward bias; finite and strictly between -1 and 1.
- `u`: dimensionless uniform sample; finite, from 0 to 1, inclusive.

**Result:** Dimensionless scattering-angle cosine; sample a separate uniform azimuth to obtain a full direction.

### rayleigh_phase

**In plain words:** Gives the relative chance of each direction for scattering by a very small sphere. Use it for light that starts with no preferred polarization.

```fortran
call mie_rayleigh_phase(mu, out, status)
```

**Inputs:**

- `mu`: dimensionless cosine of the scattering angle; finite, from -1 to 1, inclusive.

**Result:** Phase function in sr^-1, with integral 1 over all directions.

### rayleigh_phase_sample

**In plain words:** Chooses a scattering direction for a very small sphere from a random number. Use it to follow light through many small-particle scattering events.

```fortran
call mie_rayleigh_phase_sample(u, out, status)
```

**Inputs:**

- `u`: dimensionless uniform sample; finite, from 0 to 1, inclusive.

**Result:** Dimensionless scattering-angle cosine; sample a separate uniform azimuth to obtain a full direction.

### rayleigh_q_sca

**In plain words:** Estimates how much light a very small sphere redirects. Use it when the sphere is much smaller than the wavelength.

```fortran
call mie_rayleigh_q_sca(x, m, out, status)
```

**Inputs:**

- `x`: dimensionless size parameter; finite and greater than 0; no upper input limit.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.

**Result:** Dimensionless scattering efficiency. Small-size validity is not checked. No work array is needed.

### rayleigh_q_abs

**In plain words:** Estimates how much light energy a very small sphere takes in. Use it to estimate heating in the small-sphere limit.

```fortran
call mie_rayleigh_q_abs(x, m, out, status)
```

**Inputs:**

- `x`: dimensionless size parameter; finite and greater than 0; no upper input limit.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.

**Result:** Dimensionless absorption efficiency. Small-size validity is not checked. No work array is needed.

### rayleigh_q_ext

**In plain words:** Estimates how much light a very small sphere removes from a beam. Use it when a small-sphere estimate is sufficient.

```fortran
call mie_rayleigh_q_ext(x, m, out, status)
```

**Inputs:**

- `x`: dimensionless size parameter; finite and greater than 0; no upper input limit.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.

**Result:** Dimensionless extinction efficiency. Small-size validity is not checked. No work array is needed.

### rayleigh_q_back

**In plain words:** Estimates how much light a very small sphere returns toward its source. Use it for a simple return-signal calculation.

```fortran
call mie_rayleigh_q_back(x, m, out, status)
```

**Inputs:**

- `x`: dimensionless size parameter; finite and greater than 0; no upper input limit.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.

**Result:** Dimensionless backscattering efficiency with the same convention as q_back. Small-size validity is not checked. No work array is needed.

### rayleigh_q_ext_second_order

**In plain words:** Estimates beam loss with a correction to the simplest small-sphere model. Use it when you need that extra small-size correction.

```fortran
call mie_rayleigh_q_ext_second_order(x, m, out, status)
```

**Inputs:**

- `x`: dimensionless size parameter; finite and greater than 0; no upper input limit.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.

**Result:** Dimensionless corrected extinction efficiency. Small-size validity is not checked. No work array is needed.

### anomalous_diffraction_q_ext

**In plain words:** Estimates how much light a large sphere removes from the beam. Use it when the particle index is close to the medium index.

```fortran
call mie_anomalous_diffraction_q_ext(x, m, out, status)
```

**Inputs:**

- `x`: dimensionless size parameter; finite and greater than 0; no upper input limit.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.

**Result:** Dimensionless efficiency. The approximation needs x much greater than 1 and an index close to 1; these conditions are not checked.

### anomalous_diffraction_q_abs

**In plain words:** Estimates how much light a large sphere takes in. Use it when the particle index is close to the medium index.

```fortran
call mie_anomalous_diffraction_q_abs(x, m, out, status)
```

**Inputs:**

- `x`: dimensionless size parameter; finite and greater than 0; no upper input limit.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.

**Result:** Dimensionless efficiency. The approximation needs x much greater than 1 and an index close to 1; these conditions are not checked.

### size_parameter

**In plain words:** Compares the particle size with the light wavelength in its surroundings. Use it to turn measured lengths into the input for scattering functions.

```fortran
call mie_size_parameter(radius, wavelength, n_medium, out, status)
```

**Inputs:**

- `radius`: particle radius in your chosen length unit; finite and greater than 0.
- `wavelength`: vacuum wavelength in the same length unit as radius; finite and greater than 0.
- `n_medium`: dimensionless real index of the surrounding medium; finite and greater than 0.

**Result:** Dimensionless size parameter; the result is not restricted to the Mie input range.

### relative_index

**In plain words:** Compares the optical material of the particle with its surroundings. Use it before a scattering call when you have the particle and medium indices.

```fortran
call mie_relative_index(m, n_medium, out, status)
```

**Inputs:**

- `m_particle`: dimensionless particle complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.
- `n_medium`: dimensionless real index of the surrounding medium; finite and greater than 0.

**Result:** Dimensionless complex relative index; its modulus is not capped, so check its range before a Mie call.

### cross_section

**In plain words:** Turns an efficiency into an effective area. Use it to calculate how strongly one particle affects the light beam.

```fortran
call mie_cross_section(q, radius, out, status)
```

**Inputs:**

- `q`: dimensionless efficiency; finite and at least 0.
- `radius`: particle radius in your chosen length unit; finite and greater than 0.

**Result:** Effective area in your length unit squared.

### radius_from_size_parameter

**In plain words:** Tells you the particle radius for a chosen optical size. Use it when you know the wavelength and surrounding material.

```fortran
call mie_radius_from_size_parameter(x, wavelength, n_medium, out, status)
```

**Inputs:**

- `x`: dimensionless size parameter; finite and greater than 0; no upper input limit.
- `wavelength`: vacuum wavelength in the same length unit as radius; finite and greater than 0.
- `n_medium`: dimensionless real index of the surrounding medium; finite and greater than 0.

**Result:** Radius in the wavelength length unit; no Mie size-range check is applied.

### wavelength_from_size_parameter

**In plain words:** Tells you which vacuum wavelength gives a chosen optical size. Use it to choose light for a particle of known radius.

```fortran
call mie_wavelength_from_size_parameter(x, radius, n_medium, out, status)
```

**Inputs:**

- `x`: dimensionless size parameter; finite and greater than 0; no upper input limit.
- `radius`: particle radius in your chosen length unit; finite and greater than 0.
- `n_medium`: dimensionless real index of the surrounding medium; finite and greater than 0.

**Result:** Vacuum wavelength in the radius length unit; no Mie size-range check is applied.

### efficiency_from_cross_section

**In plain words:** Turns an effective area into an efficiency. Use it to compare results for particles with different radii.

```fortran
call mie_efficiency_from_cross_section(c, radius, out, status)
```

**Inputs:**

- `c`: cross section in the radius length unit squared; finite and at least 0.
- `radius`: particle radius in your chosen length unit; finite and greater than 0.

**Result:** Dimensionless efficiency.

### mass_extinction_coefficient

**In plain words:** Tells you the beam loss per unit mass of particles. Use it when your particle amount is given as a mass.

```fortran
call mie_mass_extinction_coefficient(q_ext, radius, density, out, status)
```

**Inputs:**

- `q_ext`: dimensionless extinction efficiency; finite and at least 0.
- `radius`: particle radius in your chosen length unit; finite and greater than 0.
- `density`: particle material mass per volume in units consistent with radius; finite and greater than 0.

**Result:** Area per mass; metres and kg/m^3 give m^2/kg.

## Uncertainty

Read more in [Numbers with an uncertainty](https://github.com/ricemath/ricemath-mie/blob/main/docs/guide/numbers-with-an-uncertainty.md).

The module `ricemath_mie_uncertain` adds same-name generic interfaces for inputs with a standard deviation.
It covers the size parameter, the relative index, the cross-section conversions, the Rayleigh functions, the
anomalous diffraction functions and the phase and sampling functions. The plain calls do not change: their
signatures, results, errors and dependencies stay as they are. Both calls side by side:

```fortran
use ricemath_mie
use ricemath_mie_uncertain
! plain call
call mie_size_parameter(radius, wavelength, n_medium, out, status)
! call with uncertainty: each input is a mie_measured (value, std_dev)
call mie_size_parameter(mie_measured(radius, 0.01_c_double), mie_measured(wavelength, 0), &
    mie_measured(n_medium, 0), result, status)
print *, result%value, result%std_dev, result%grad
if (result%note /= 0) print *, mie_note_text(result%note)
```

The inputs are in the plain order. A complex input is a `mie_measured_complex`; a complex result is a
`mie_complex_result` with `re` and `im`. `result%value` has the bits of the plain call. `result%grad` is the
full gradient, also for exact inputs (`std_dev` 0). The standard deviation uses the full covariance sum; the
default is independent inputs, and `correlation=` takes a symmetric matrix with one row for each input.
A `std_dev` that is negative, infinite or NaN gives status kind 6 and the field `std_dev`; an invalid matrix
gives kind 7. Plain errors keep their kind and reason.

Look at `result%note` after status 0: a call can succeed and still carry a note. `mie_note_text(result%note)`
gives the text, for example `near_limit: x` when an input plus or minus 2 standard deviations leaves its
range or a seam is within reach. An output that jumps at a seam has `available` false and no value; a call
with no available output returns status kind 8. The plain calls do not change.

## Number types

The existing plain and single precision calls remain available. The new C forms
ending in `_f32`, `_ratio` or `_i64` have no additional binding here when the plain
function is already bound: the forms of this language come with its own task.
The integer and ratio forms require that language's own input and result types.


## Release notes

- 0.1.1: the first Fortran module, for the functions of the C library.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-mie/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-mie/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
