# ricemath-mie, for C

**Languages:** [Rust](https://github.com/ricemath/ricemath-mie/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-mie/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-mie/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-mie/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-mie/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-mie/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-mie/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-mie/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-mie/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-mie/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-mie/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-mie/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-mie/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-mie/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-mie/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-mie/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-mie/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-mie/blob/main/cobol/README.md)

This library calculates what happens when light meets a round particle.
It tells you how much light changes direction and how much the particle takes in.
It also tells you which directions the light travels after it meets the particle.
Scientists and engineers use these results to study drops, dust, and small beads.
For example, you can estimate how a glass bead changes the light in a sensor.
The model treats each particle as a sphere made of one material.
The light arrives as a flat wave in a surrounding material that does not take in light.


## Install

The C library is available from this checkout. It is not in a package registry.
Use Rust 1.85 or later to build it and a C99 compiler to use it.
The header also works in C++.
The commands below build and link on Linux. Other platforms need their target linker options.

Run from the repository root:

```sh
cargo build --release -p ricemath-mie-capi
```

This builds `target/release/libricemath_mie_capi.a` and, on Linux,
`target/release/libricemath_mie_capi.so`. Include `ricemath_mie.h` in your C program.
Link the static library on Linux:

```sh
cc -std=c99 -I capi/include prog.c target/release/libricemath_mie_capi.a -ldl -lpthread -lm -o prog
./prog
```

Or link and run with the shared library:

```sh
cc -std=c99 -I capi/include prog.c -L target/release -lricemath_mie_capi -lm -o prog
LD_LIBRARY_PATH=target/release ./prog
```

Use `#include "ricemath_mie.h"` to import the declarations.

## Prebuilt archives

Prebuilt archives are on the release page: `https://github.com/ricemath/ricemath-mie/releases`.
Each archive has the C99 header, the shared library, the static library, and the license files.
The shared library does not name a folder of the build machine: a program finds it through the folder it was linked from (an rpath) or through a standard library folder, so copy it next to your program or set the rpath when you link.
The archive name is `ricemath-mie-capi-<version>-<target>.tar.gz`.
On Windows, the archive name ends in `.zip`.

Each release has these archives. Use the normal archive (level baseline) unless you know your processor.

| Level | Targets | Archive name ends with | Use |
| --- | --- | --- | --- |
| baseline | `x86_64-unknown-linux-gnu`, `aarch64-unknown-linux-gnu`, `x86_64-apple-darwin`, `aarch64-apple-darwin`, `x86_64-pc-windows-msvc`, `aarch64-pc-windows-msvc` | `<target>` | Normal and recommended. Runs on every processor of its target. |
| x86-64-v3 | `x86_64-unknown-linux-gnu`, `x86_64-pc-windows-msvc` | `<target>-x86-64-v3` | Processors with AVX2 (about 2015 and later). |
| x86-64-v4 | `x86_64-unknown-linux-gnu`, `x86_64-pc-windows-msvc` | `<target>-x86-64-v4` | Processors with AVX-512. |

The level builds do not use fused multiply-add, so the results have the same bits as the baseline archive.
A release can say `<target> <level>: built and not run`. Then the build machine had no such processor, and the archive was not run there.

To see the level of a processor on Linux, run `/lib64/ld-linux-x86-64.so.2 --help`.
The list at the end shows the levels, for example `x86-64-v3 (supported, searched)`.
A program stops on a processor below the level of its archive.

Each release has a file named `SHA256SUMS.txt`.
Download the archive and `SHA256SUMS.txt` into one folder.
Then verify the archive:

```sh
sha256sum -c SHA256SUMS.txt
```

Do not use an archive if the check fails.

## Quick start

Save this complete program as `prog.c`. Build it with the static link command above.
It calculates beam loss for a sphere with size parameter 5 and index 1.33.

```c
#include "ricemath_mie.h"
#include <stdio.h>
int main(void) {
    size_t needed = 0;
    rm_mie_complex work[64];
    rm_mie_complex m = {1.33, 0};
    rm_mie_error_detail detail;
    double result = 0;
    int32_t code = rm_mie_work_len(5, &needed, &detail);
    if (code != 0 || needed > 64) return 1;
    code = rm_mie_q_ext(5, m, work, 64, &result, &detail);
    if (code != 0) {
        fprintf(stderr, "%s: %s\n", detail.field, detail.reason);
        return 1;
    }
    printf("%.6f\n", result);
    return 0;
}
```

```text
3.591033
```

This complete program shows how to read an input error.

```c
#include "ricemath_mie.h"
#include <stdio.h>
int main(void) {
    size_t result = 0;
    rm_mie_error_detail detail;
    int32_t code = rm_mie_terms(20000, &result, &detail);
    printf("%d %d %s %s\n", (int)code, (int)rm_mie_error_kind(code),
           rm_mie_error_kind_name(code), detail.field);
    return code == 0;
}
```

```text
257 1 invalid_input x
```

## Functions

Words used below:

- **Scattering:** light changes direction when it meets a particle.
- **Absorption:** a particle takes energy from light, for example as heat.
- **Extinction:** light leaves the original beam through scattering and absorption.
- **Sphere:** a round object with the same radius in every direction.
- **Radius:** the distance from the centre of a sphere to its surface.
- **Wavelength:** the distance between wave peaks, measured in vacuum unless stated otherwise.
- **Medium:** the material around the particle.
- **Refractive index:** a number that describes how a material changes the speed of light.
- **Relative index:** the particle index divided by the medium index.
- **Complex number:** a number with real and imaginary parts that can describe wave strength and timing.
- **Imaginary part:** the second part of a complex number, which describes absorption in a refractive index.
- **Conjugate:** a complex number with the same real part and the opposite imaginary part.
- **Modulus:** the nonnegative size of a real or complex number.
- **Size parameter:** a number that compares the particle radius with the wavelength in the medium.
- **Dimensionless:** a value with no physical unit.
- **Finite:** a value that is neither infinite nor NaN, the computer value for an undefined number.
- **Cross section:** an effective area that measures how strongly a particle affects light.
- **Efficiency:** a cross section divided by the area of the particle's circular outline.
- **Backscattering:** light returns toward its source.
- **Intensity:** the amount of light power per area.
- **Amplitude:** a complex number that describes the strength and timing of a wave.
- **Polarization:** the direction and pattern of the light wave's electric vibration.
- **Scattering plane:** the plane through the incoming and outgoing directions.
- **Mueller matrix:** a table that describes how scattering changes intensity and polarization.
- **Phase function:** a measure of how likely scattered light is to travel in each direction.
- **Steradian (sr):** a unit of solid angle, which measures how much of the view a direction covers.
- **Radian:** an angle unit, with two pi radians in a full turn.
- **Azimuth:** the angle around the incoming direction.
- **Cosine:** a number that describes an angle, with 1 forward, 0 sideways, and -1 backward here.
- **Asymmetry parameter:** the mean cosine of the scattering angle, which measures the forward bias.
- **Coefficient:** a number that gives the contribution of one part of a calculation.
- **Mie series:** a sum of wave contributions that solves scattering by a uniform sphere.
- **Recurrence:** a calculation that uses earlier values to obtain the next value.
- **Rayleigh approximation:** a simpler model for a sphere much smaller than the wavelength.
- **Dipole:** the simplest pattern of electric or magnetic wave response.
- **Anomalous diffraction approximation:** a simpler model for a large sphere with an index close to the medium index.
- **Henyey-Greenstein model:** a simple phase function set by one forward-bias value.
- **Uniform sample:** a random number drawn with equal likelihood over a stated interval.
- **Quadrature:** an estimate of an integral from values at chosen points and their weights.
- **Slice:** a view of a sequence of values in memory.
- **Work slice:** memory that the caller supplies for temporary values.
- **Floating point:** a computer number format with limited precision and range, here `f32` or `f64`.


The section names below omit `rm_mie_`. Use the full declaration in each section.
Each calculation has a `double` function and a `_f32` function that uses `float`.
All memory belongs to the caller. The library allocates nothing.
Only `detail` may be null. All other pointers are required, even when a length is zero.
Pointers must be aligned and valid for their full extent. Outputs and temporary arrays must not overlap.
Lengths count elements, not bytes. No byte extent may exceed `isize::MAX`.
Give each call in progress separate temporary memory and error detail.

| Function | Purpose |
|---|---|
| [rm_mie_terms](#terms) | Tells you how many wave contributions the calculation needs. |
| [rm_mie_work_len](#work_len) | Tells you how much temporary memory a full scattering calculation needs. |
| [rm_mie_coefficients](#coefficients) | Gives the separate wave contributions outside the particle. |
| [rm_mie_internal_coefficients](#internal_coefficients) | Gives the separate wave contributions inside the particle. |
| [rm_mie_q_ext](#q_ext) | Tells you how much light the particle removes from the original beam. |
| [rm_mie_q_sca](#q_sca) | Tells you how much light the particle sends into other directions. |
| [rm_mie_q_abs](#q_abs) | Tells you how much light energy the particle takes in. |
| [rm_mie_q_back](#q_back) | Tells you how strongly the particle returns light toward its source. |
| [rm_mie_q_pr](#q_pr) | Tells you how strongly light pushes the particle along the incoming beam. |
| [rm_mie_asymmetry](#asymmetry) | Tells you whether scattered light mostly goes forward or backward. |
| [rm_mie_lidar_ratio](#lidar_ratio) | Tells you how beam loss compares with the light returned to its source. |
| [rm_mie_single_scattering_albedo](#single_scattering_albedo) | Tells you what share of the removed light is redirected rather than taken in. |
| [rm_mie_mean_q_ext](#mean_q_ext) | Tells you the mean efficiency for light removed from the beam by particles of different sizes. |
| [rm_mie_mean_q_sca](#mean_q_sca) | Tells you the mean efficiency for light redirected by particles of different sizes. |
| [rm_mie_mean_q_abs](#mean_q_abs) | Tells you the mean efficiency for light taken in by particles of different sizes. |
| [rm_mie_amplitude_s1](#amplitude_s1) | Tells you the scattered wave strength and timing for light polarized perpendicular to the scattering plane. |
| [rm_mie_amplitude_s2](#amplitude_s2) | Tells you the scattered wave strength and timing for light polarized parallel to the scattering plane. |
| [rm_mie_forward_amplitude](#forward_amplitude) | Tells you the wave strength and timing straight ahead. |
| [rm_mie_back_amplitude](#back_amplitude) | Tells you the wave strength and timing straight back toward the source. |
| [rm_mie_q_ext_optical_theorem](#q_ext_optical_theorem) | Tells you the beam loss from the wave that travels straight ahead. |
| [rm_mie_mueller_s11](#mueller_s11) | Tells you the scattered intensity factor for light with no preferred polarization. |
| [rm_mie_mueller_s12](#mueller_s12) | Tells you how two perpendicular linear polarizations differ in intensity. |
| [rm_mie_mueller_s33](#mueller_s33) | Tells you how scattering keeps part of the relation between two polarization directions. |
| [rm_mie_mueller_s34](#mueller_s34) | Tells you how scattering transfers between tilted linear and circular polarization. |
| [rm_mie_phase_function](#phase_function) | Tells you which directions scattered light is likely to take. |
| [rm_mie_linear_polarization](#linear_polarization) | Tells you how strongly scattered light prefers one linear polarization direction. |
| [rm_mie_henyey_greenstein_phase](#henyey_greenstein_phase) | Gives a simple estimate of the chance of scattering in a direction. |
| [rm_mie_henyey_greenstein_sample](#henyey_greenstein_sample) | Chooses a scattering direction from a random number and a forward bias. |
| [rm_mie_rayleigh_phase](#rayleigh_phase) | Gives the relative chance of each direction for scattering by a very small sphere. |
| [rm_mie_rayleigh_phase_sample](#rayleigh_phase_sample) | Chooses a scattering direction for a very small sphere from a random number. |
| [rm_mie_rayleigh_q_sca](#rayleigh_q_sca) | Estimates how much light a very small sphere redirects. |
| [rm_mie_rayleigh_q_abs](#rayleigh_q_abs) | Estimates how much light energy a very small sphere takes in. |
| [rm_mie_rayleigh_q_ext](#rayleigh_q_ext) | Estimates how much light a very small sphere removes from a beam. |
| [rm_mie_rayleigh_q_back](#rayleigh_q_back) | Estimates how much light a very small sphere returns toward its source. |
| [rm_mie_rayleigh_q_ext_second_order](#rayleigh_q_ext_second_order) | Estimates beam loss with a correction to the simplest small-sphere model. |
| [rm_mie_anomalous_diffraction_q_ext](#anomalous_diffraction_q_ext) | Estimates how much light a large sphere removes from the beam. |
| [rm_mie_anomalous_diffraction_q_abs](#anomalous_diffraction_q_abs) | Estimates how much light a large sphere takes in. |
| [rm_mie_size_parameter](#size_parameter) | Compares the particle size with the light wavelength in its surroundings. |
| [rm_mie_relative_index](#relative_index) | Compares the optical material of the particle with its surroundings. |
| [rm_mie_cross_section](#cross_section) | Turns an efficiency into an effective area. |
| [rm_mie_radius_from_size_parameter](#radius_from_size_parameter) | Tells you the particle radius for a chosen optical size. |
| [rm_mie_wavelength_from_size_parameter](#wavelength_from_size_parameter) | Tells you which vacuum wavelength gives a chosen optical size. |
| [rm_mie_efficiency_from_cross_section](#efficiency_from_cross_section) | Turns an effective area into an efficiency. |
| [rm_mie_mass_extinction_coefficient](#mass_extinction_coefficient) | Tells you the beam loss per unit mass of particles. |
| [rm_mie_error_kind](#error_kind) | Read status or version text. |
| [rm_mie_error_kind_name](#error_kind_name) | Read status or version text. |
| [rm_mie_version](#version) | Read status or version text. |

Rust numeric helper methods are not C exports. Use C arithmetic and complex structs instead.

Not in this language: Complex::new, Complex::real, Complex::conj, Complex::norm_sqr, Complex::abs, Complex::scale, Complex::is_finite, Float::from_f64, Float::to_f64, Float::abs, Float::min, Float::max, Float::sqrt, Float::cbrt, Float::sin, Float::cos, Float::hypot, Float::is_nan, Float::is_finite, size_parameter_u, size_parameter_propagate, relative_index_u, relative_index_propagate, rayleigh_phase_u, rayleigh_phase_propagate, henyey_greenstein_phase_u, henyey_greenstein_phase_propagate, henyey_greenstein_sample_u, henyey_greenstein_sample_propagate, rayleigh_phase_sample_u, rayleigh_phase_sample_propagate, anomalous_diffraction_q_ext_u, anomalous_diffraction_q_ext_propagate, anomalous_diffraction_q_abs_u, anomalous_diffraction_q_abs_propagate, cross_section_u, cross_section_propagate, radius_from_size_parameter_u, radius_from_size_parameter_propagate, wavelength_from_size_parameter_u, wavelength_from_size_parameter_propagate, efficiency_from_cross_section_u, efficiency_from_cross_section_propagate, mass_extinction_coefficient_u, mass_extinction_coefficient_propagate, rayleigh_q_sca_u, rayleigh_q_sca_propagate, rayleigh_q_abs_u, rayleigh_q_abs_propagate, rayleigh_q_ext_u, rayleigh_q_ext_propagate, rayleigh_q_back_u, rayleigh_q_back_propagate, rayleigh_q_ext_second_order_u, rayleigh_q_ext_second_order_propagate

### terms

**In plain words:** Tells you how many wave contributions the calculation needs. Use it to size the two output slices for coefficients.

**Call:**

```c
int32_t rm_mie_terms(double x, size_t *out, rm_mie_error_detail *detail);
int32_t rm_mie_terms_f32(float x, size_t *out, rm_mie_error_detail *detail);
int32_t rm_mie_terms_ratio(rm_ratio x, size_t *out, rm_mie_error_detail *detail);
int32_t rm_mie_terms_i64(int64_t x, size_t *out, rm_mie_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` | 1 (no unit) | dimensionless size parameter | finite, from `2^-20` to `1e4`, inclusive. |
| `out` | `size_t *` | as result | Required pointer to the result described below. Read it only after code 0. | Non-null; valid for one writable result. |
| `detail` | `rm_mie_error_detail *` | none | Optional pointer to caller-owned error detail. Null requests no detail. Success clears all fields. | Null, or valid for one writable detail struct. |

**Result:** A `size_t` element count. The return type is `int32_t`: 0 means success. `*out` is a `size_t` count. The `_f32` version uses float values and `rm_mie_complex_f32`; counts remain `size_t`.

**Errors:** `RM_MIE_INVALID_INPUT`: correct each input that breaks the limits in the table. The size parameter breaks its limit above. `RM_MIE_NULL_POINTER`: supply every required pointer. `RM_MIE_PANIC` or `RM_MIE_UNKNOWN_ERROR`: report the failure with its detail. See [Errors](#errors).

**Example:**

```c
#include "ricemath_mie.h"
#include <stdio.h>
int main(void) {
    size_t result = 0;
    int32_t code = rm_mie_terms(5, &result, NULL);
    if (code != 0) return 1;
    printf("%zu\n", result);
    return 0;
}
```

```text
21
```

**Method:** Rounds down `x + 8 cbrt(x) + 3`, calculated in `f64`.

### work_len

**In plain words:** Tells you how much temporary memory a full scattering calculation needs. Use it before you create a work slice.

**Call:**

```c
int32_t rm_mie_work_len(double x, size_t *out, rm_mie_error_detail *detail);
int32_t rm_mie_work_len_f32(float x, size_t *out, rm_mie_error_detail *detail);
int32_t rm_mie_work_len_ratio(rm_ratio x, size_t *out, rm_mie_error_detail *detail);
int32_t rm_mie_work_len_i64(int64_t x, size_t *out, rm_mie_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` | 1 (no unit) | dimensionless size parameter | finite, from `2^-20` to `1e4`, inclusive. |
| `out` | `size_t *` | as result | Required pointer to the result described below. Read it only after code 0. | Non-null; valid for one writable result. |
| `detail` | `rm_mie_error_detail *` | none | Optional pointer to caller-owned error detail. Null requests no detail. Success clears all fields. | Null, or valid for one writable detail struct. |

**Result:** A `size_t` count of complex elements, twice `terms(x)`. The return type is `int32_t`: 0 means success. `*out` is a `size_t` count. The `_f32` version uses float values and `rm_mie_complex_f32`; counts remain `size_t`.

**Errors:** `RM_MIE_INVALID_INPUT`: correct each input that breaks the limits in the table. The size parameter breaks its limit above. `RM_MIE_NULL_POINTER`: supply every required pointer. `RM_MIE_PANIC` or `RM_MIE_UNKNOWN_ERROR`: report the failure with its detail. See [Errors](#errors).

**Example:**

```c
#include "ricemath_mie.h"
#include <stdio.h>
int main(void) {
    size_t result = 0;
    int32_t code = rm_mie_work_len(5, &result, NULL);
    if (code != 0) return 1;
    printf("%zu\n", result);
    return 0;
}
```

```text
42
```

**Method:** Doubles the term count.

### coefficients

**In plain words:** Gives the separate wave contributions outside the particle. Use them when you need to build your own scattering calculation.

**Call:**

```c
int32_t rm_mie_coefficients(double x, rm_mie_complex m, rm_mie_complex *a, size_t a_len, rm_mie_complex *b, size_t b_len, size_t *out, rm_mie_error_detail *detail);
int32_t rm_mie_coefficients_f32(float x, rm_mie_complex_f32 m, rm_mie_complex_f32 *a, size_t a_len, rm_mie_complex_f32 *b, size_t b_len, size_t *out, rm_mie_error_detail *detail);
int32_t rm_mie_coefficients_ratio(rm_ratio x, rm_mie_complex m, rm_mie_complex *a, size_t a_len, rm_mie_complex *b, size_t b_len, size_t *out, rm_mie_error_detail *detail);
int32_t rm_mie_coefficients_i64(int64_t x, rm_mie_complex m, rm_mie_complex *a, size_t a_len, rm_mie_complex *b, size_t b_len, size_t *out, rm_mie_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` | 1 (no unit) | dimensionless size parameter | finite, from `2^-20` to `1e4`, inclusive. |
| `m` | `rm_mie_complex` | 1 (no unit) | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000. |
| `a` | `rm_mie_complex *` | 1 (no unit) | writable arrays of dimensionless complex output values | each needs at least `rm_mie_terms(x)` elements. |
| `a_len` | `size_t` | elements | Number of elements available at `a`. | Must meet its array limit. |
| `b` | `rm_mie_complex *` | 1 (no unit) | writable arrays of dimensionless complex output values | each needs at least `rm_mie_terms(x)` elements. |
| `b_len` | `size_t` | elements | Number of elements available at `b`. | Must meet its array limit. |
| `out` | `size_t *` | as result | Required pointer to the result described below. Read it only after code 0. | Non-null; valid for one writable result. |
| `detail` | `rm_mie_error_detail *` | none | Optional pointer to caller-owned error detail. Null requests no detail. Success clears all fields. | Null, or valid for one writable detail struct. |

**Result:** The number of values written to each array; order 1 starts at index 0. Extra elements stay unchanged. On failure, the used elements can hold partial results. The return type is `int32_t`: 0 means success. `*out` is a `size_t` count. `out` receives the count. The `a` and `b` arrays receive a_n and b_n; each element has `re` and `im` fields. The `_f32` version uses float values and `rm_mie_complex_f32`; counts remain `size_t`.

**Errors:** `RM_MIE_INVALID_INPUT`: correct each input that breaks the limits in the table. `RM_MIE_NO_VALUE`: the calculation has no finite result; check the physical inputs and the model limits. `RM_MIE_NULL_POINTER`: supply every required pointer. `RM_MIE_PANIC` or `RM_MIE_UNKNOWN_ERROR`: report the failure with its detail. See [Errors](#errors).

**Example:**

```c
#include "ricemath_mie.h"
#include <stdio.h>
int main(void) {
    rm_mie_complex m = {1.33, 0.01 };
    rm_mie_complex a[64];
    rm_mie_complex b[64];
    size_t result = 0;
    int32_t code = rm_mie_coefficients(5, m, a, 64, b, 64, &result, NULL);
    if (code != 0) return 1;
    printf("%zu %.10g %.10g\n", result, a[0].re, a[0].im);
    return 0;
}
```

```text
21 0.9564732046 -0.074094791
```

**Method:** Uses downward and upward recurrences for the Mie coefficients.

### internal_coefficients

**In plain words:** Gives the separate wave contributions inside the particle. Use them to study the light within the material.

**Call:**

```c
int32_t rm_mie_internal_coefficients(double x, rm_mie_complex m, rm_mie_complex *a, size_t a_len, rm_mie_complex *b, size_t b_len, size_t *out, rm_mie_error_detail *detail);
int32_t rm_mie_internal_coefficients_f32(float x, rm_mie_complex_f32 m, rm_mie_complex_f32 *a, size_t a_len, rm_mie_complex_f32 *b, size_t b_len, size_t *out, rm_mie_error_detail *detail);
int32_t rm_mie_internal_coefficients_ratio(rm_ratio x, rm_mie_complex m, rm_mie_complex *a, size_t a_len, rm_mie_complex *b, size_t b_len, size_t *out, rm_mie_error_detail *detail);
int32_t rm_mie_internal_coefficients_i64(int64_t x, rm_mie_complex m, rm_mie_complex *a, size_t a_len, rm_mie_complex *b, size_t b_len, size_t *out, rm_mie_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` | 1 (no unit) | dimensionless size parameter | finite, from `2^-20` to `1e4`, inclusive. |
| `m` | `rm_mie_complex` | 1 (no unit) | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000. |
| `a` | `rm_mie_complex *` | 1 (no unit) | Required writable output array of at least `rm_mie_terms(x)` elements | receives c_n. |
| `a_len` | `size_t` | elements | Number of elements available at `a`. | Must meet its array limit. |
| `b` | `rm_mie_complex *` | 1 (no unit) | Required writable output array of at least `rm_mie_terms(x)` elements | receives d_n. |
| `b_len` | `size_t` | elements | Number of elements available at `b`. | Must meet its array limit. |
| `out` | `size_t *` | as result | Required pointer to the result described below. Read it only after code 0. | Non-null; valid for one writable result. |
| `detail` | `rm_mie_error_detail *` | none | Optional pointer to caller-owned error detail. Null requests no detail. Success clears all fields. | Null, or valid for one writable detail struct. |

**Result:** The number of values written to each array, starting with order 1 at index 0. Extra elements stay unchanged. Used elements can hold partial results on failure. The return type is `int32_t`: 0 means success. `*out` is a `size_t` count. `out` receives the count. The `a` and `b` arrays receive c_n and d_n; each element has `re` and `im` fields. The `_f32` version uses float values and `rm_mie_complex_f32`; counts remain `size_t`.

**Errors:** `RM_MIE_INVALID_INPUT`: correct each input that breaks the limits in the table. `RM_MIE_NO_VALUE`: the calculation has no finite result; check the physical inputs and the model limits. A large imaginary part of the internal size can cause overflow. `RM_MIE_NULL_POINTER`: supply every required pointer. `RM_MIE_PANIC` or `RM_MIE_UNKNOWN_ERROR`: report the failure with its detail. See [Errors](#errors).

**Example:**

```c
#include "ricemath_mie.h"
#include <stdio.h>
int main(void) {
    rm_mie_complex m = {1.33, 0.01 };
    rm_mie_complex a[64];
    rm_mie_complex b[64];
    size_t result = 0;
    int32_t code = rm_mie_internal_coefficients(5, m, a, 64, b, 64, &result, NULL);
    if (code != 0) return 1;
    printf("%zu %.10g %.10g\n", result, a[0].re, a[0].im);
    return 0;
}
```

```text
21 -0.1823788113 1.141493389
```

**Method:** Uses logarithmic-derivative recurrences and internal-field ratios.

### q_ext

**In plain words:** Tells you how much light the particle removes from the original beam. Use it to estimate the loss of light through a cloud of particles.

**Call:**

```c
int32_t rm_mie_q_ext(double x, rm_mie_complex m, rm_mie_complex *work, size_t work_len, double *out, rm_mie_error_detail *detail);
int32_t rm_mie_q_ext_f32(float x, rm_mie_complex_f32 m, rm_mie_complex_f32 *work, size_t work_len, float *out, rm_mie_error_detail *detail);
int32_t rm_mie_q_ext_ratio(rm_ratio x, rm_mie_complex m, rm_mie_complex *work, size_t work_len, double *out, rm_mie_error_detail *detail);
int32_t rm_mie_q_ext_i64(int64_t x, rm_mie_complex m, rm_mie_complex *work, size_t work_len, double *out, rm_mie_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` | 1 (no unit) | dimensionless size parameter | finite, from `2^-20` to `1e4`, inclusive. |
| `m` | `rm_mie_complex` | 1 (no unit) | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000. |
| `work` | `rm_mie_complex *` | 1 (no unit) | writable array of complex temporary values | at least `rm_mie_work_len(x)` elements; initial values do not matter. |
| `work_len` | `size_t` | elements | Number of elements available at `work`. | Must meet its array limit. |
| `out` | `double *` | as result | Required pointer to the result described below. Read it only after code 0. | Non-null; valid for one writable result. |
| `detail` | `rm_mie_error_detail *` | none | Optional pointer to caller-owned error detail. Null requests no detail. Success clears all fields. | Null, or valid for one writable detail struct. |

**Result:** Dimensionless extinction efficiency. The return type is `int32_t`: 0 means success. `*out` is a `double` value. The `_f32` version uses float values and `rm_mie_complex_f32`; counts remain `size_t`.

**Errors:** `RM_MIE_INVALID_INPUT`: correct each input that breaks the limits in the table. `RM_MIE_NO_VALUE`: the calculation has no finite result; check the physical inputs and the model limits. `RM_MIE_NULL_POINTER`: supply every required pointer. `RM_MIE_PANIC` or `RM_MIE_UNKNOWN_ERROR`: report the failure with its detail. See [Errors](#errors).

**Example:**

```c
#include "ricemath_mie.h"
#include <stdio.h>
int main(void) {
    rm_mie_complex m = {1.33, 0.01 };
    rm_mie_complex work[64];
    double result = 0;
    int32_t code = rm_mie_q_ext(5, m, work, 64, &result, NULL);
    if (code != 0) return 1;
    printf("%.10g\n", result);
    return 0;
}
```

```text
3.484147367
```

**Method:** Sums the real parts of the Mie coefficients.

### q_sca

**In plain words:** Tells you how much light the particle sends into other directions. Use it to separate redirected light from light taken in by the particle.

**Call:**

```c
int32_t rm_mie_q_sca(double x, rm_mie_complex m, rm_mie_complex *work, size_t work_len, double *out, rm_mie_error_detail *detail);
int32_t rm_mie_q_sca_f32(float x, rm_mie_complex_f32 m, rm_mie_complex_f32 *work, size_t work_len, float *out, rm_mie_error_detail *detail);
int32_t rm_mie_q_sca_ratio(rm_ratio x, rm_mie_complex m, rm_mie_complex *work, size_t work_len, double *out, rm_mie_error_detail *detail);
int32_t rm_mie_q_sca_i64(int64_t x, rm_mie_complex m, rm_mie_complex *work, size_t work_len, double *out, rm_mie_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` | 1 (no unit) | dimensionless size parameter | finite, from `2^-20` to `1e4`, inclusive. |
| `m` | `rm_mie_complex` | 1 (no unit) | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000. |
| `work` | `rm_mie_complex *` | 1 (no unit) | writable array of complex temporary values | at least `rm_mie_work_len(x)` elements; initial values do not matter. |
| `work_len` | `size_t` | elements | Number of elements available at `work`. | Must meet its array limit. |
| `out` | `double *` | as result | Required pointer to the result described below. Read it only after code 0. | Non-null; valid for one writable result. |
| `detail` | `rm_mie_error_detail *` | none | Optional pointer to caller-owned error detail. Null requests no detail. Success clears all fields. | Null, or valid for one writable detail struct. |

**Result:** Dimensionless scattering efficiency. The return type is `int32_t`: 0 means success. `*out` is a `double` value. The `_f32` version uses float values and `rm_mie_complex_f32`; counts remain `size_t`.

**Errors:** `RM_MIE_INVALID_INPUT`: correct each input that breaks the limits in the table. `RM_MIE_NO_VALUE`: the calculation has no finite result; check the physical inputs and the model limits. `RM_MIE_NULL_POINTER`: supply every required pointer. `RM_MIE_PANIC` or `RM_MIE_UNKNOWN_ERROR`: report the failure with its detail. See [Errors](#errors).

**Example:**

```c
#include "ricemath_mie.h"
#include <stdio.h>
int main(void) {
    rm_mie_complex m = {1.33, 0.01 };
    rm_mie_complex work[64];
    double result = 0;
    int32_t code = rm_mie_q_sca(5, m, work, 64, &result, NULL);
    if (code != 0) return 1;
    printf("%.10g\n", result);
    return 0;
}
```

```text
3.288906472
```

**Method:** Sums squared moduli of the Mie coefficients.

### q_abs

**In plain words:** Tells you how much light energy the particle takes in. Use it to estimate heating by light.

**Call:**

```c
int32_t rm_mie_q_abs(double x, rm_mie_complex m, rm_mie_complex *work, size_t work_len, double *out, rm_mie_error_detail *detail);
int32_t rm_mie_q_abs_f32(float x, rm_mie_complex_f32 m, rm_mie_complex_f32 *work, size_t work_len, float *out, rm_mie_error_detail *detail);
int32_t rm_mie_q_abs_ratio(rm_ratio x, rm_mie_complex m, rm_mie_complex *work, size_t work_len, double *out, rm_mie_error_detail *detail);
int32_t rm_mie_q_abs_i64(int64_t x, rm_mie_complex m, rm_mie_complex *work, size_t work_len, double *out, rm_mie_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` | 1 (no unit) | dimensionless size parameter | finite, from `2^-20` to `1e4`, inclusive. |
| `m` | `rm_mie_complex` | 1 (no unit) | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000. |
| `work` | `rm_mie_complex *` | 1 (no unit) | writable array of complex temporary values | at least `rm_mie_work_len(x)` elements; initial values do not matter. |
| `work_len` | `size_t` | elements | Number of elements available at `work`. | Must meet its array limit. |
| `out` | `double *` | as result | Required pointer to the result described below. Read it only after code 0. | Non-null; valid for one writable result. |
| `detail` | `rm_mie_error_detail *` | none | Optional pointer to caller-owned error detail. Null requests no detail. Success clears all fields. | Null, or valid for one writable detail struct. |

**Result:** Dimensionless absorption efficiency; rounding can give a small negative value for a nonabsorbing sphere. The return type is `int32_t`: 0 means success. `*out` is a `double` value. The `_f32` version uses float values and `rm_mie_complex_f32`; counts remain `size_t`.

**Errors:** `RM_MIE_INVALID_INPUT`: correct each input that breaks the limits in the table. `RM_MIE_NO_VALUE`: the calculation has no finite result; check the physical inputs and the model limits. `RM_MIE_NULL_POINTER`: supply every required pointer. `RM_MIE_PANIC` or `RM_MIE_UNKNOWN_ERROR`: report the failure with its detail. See [Errors](#errors).

**Example:**

```c
#include "ricemath_mie.h"
#include <stdio.h>
int main(void) {
    rm_mie_complex m = {1.33, 0.01 };
    rm_mie_complex work[64];
    double result = 0;
    int32_t code = rm_mie_q_abs(5, m, work, 64, &result, NULL);
    if (code != 0) return 1;
    printf("%.10g\n", result);
    return 0;
}
```

```text
0.1952408949
```

**Method:** Subtracts the scattering sum from the extinction sum.

### q_back

**In plain words:** Tells you how strongly the particle returns light toward its source. Use it for a sensor that receives light from the direction it sends it.

**Call:**

```c
int32_t rm_mie_q_back(double x, rm_mie_complex m, rm_mie_complex *work, size_t work_len, double *out, rm_mie_error_detail *detail);
int32_t rm_mie_q_back_f32(float x, rm_mie_complex_f32 m, rm_mie_complex_f32 *work, size_t work_len, float *out, rm_mie_error_detail *detail);
int32_t rm_mie_q_back_ratio(rm_ratio x, rm_mie_complex m, rm_mie_complex *work, size_t work_len, double *out, rm_mie_error_detail *detail);
int32_t rm_mie_q_back_i64(int64_t x, rm_mie_complex m, rm_mie_complex *work, size_t work_len, double *out, rm_mie_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` | 1 (no unit) | dimensionless size parameter | finite, from `2^-20` to `1e4`, inclusive. |
| `m` | `rm_mie_complex` | 1 (no unit) | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000. |
| `work` | `rm_mie_complex *` | 1 (no unit) | writable array of complex temporary values | at least `rm_mie_work_len(x)` elements; initial values do not matter. |
| `work_len` | `size_t` | elements | Number of elements available at `work`. | Must meet its array limit. |
| `out` | `double *` | as result | Required pointer to the result described below. Read it only after code 0. | Non-null; valid for one writable result. |
| `detail` | `rm_mie_error_detail *` | none | Optional pointer to caller-owned error detail. Null requests no detail. Success clears all fields. | Null, or valid for one writable detail struct. |

**Result:** Dimensionless backscattering efficiency: four pi times the backward cross section per steradian, divided by the circular outline area. The return type is `int32_t`: 0 means success. `*out` is a `double` value. The `_f32` version uses float values and `rm_mie_complex_f32`; counts remain `size_t`.

**Errors:** `RM_MIE_INVALID_INPUT`: correct each input that breaks the limits in the table. `RM_MIE_NO_VALUE`: the calculation has no finite result; check the physical inputs and the model limits. `RM_MIE_NULL_POINTER`: supply every required pointer. `RM_MIE_PANIC` or `RM_MIE_UNKNOWN_ERROR`: report the failure with its detail. See [Errors](#errors).

**Example:**

```c
#include "ricemath_mie.h"
#include <stdio.h>
int main(void) {
    rm_mie_complex m = {1.33, 0.01 };
    rm_mie_complex work[64];
    double result = 0;
    int32_t code = rm_mie_q_back(5, m, work, 64, &result, NULL);
    if (code != 0) return 1;
    printf("%.10g\n", result);
    return 0;
}
```

```text
0.2433626734
```

**Method:** Sums alternating Mie coefficient differences and takes the squared modulus.

### q_pr

**In plain words:** Tells you how strongly light pushes the particle along the incoming beam. Use it to estimate force from light.

**Call:**

```c
int32_t rm_mie_q_pr(double x, rm_mie_complex m, rm_mie_complex *work, size_t work_len, double *out, rm_mie_error_detail *detail);
int32_t rm_mie_q_pr_f32(float x, rm_mie_complex_f32 m, rm_mie_complex_f32 *work, size_t work_len, float *out, rm_mie_error_detail *detail);
int32_t rm_mie_q_pr_ratio(rm_ratio x, rm_mie_complex m, rm_mie_complex *work, size_t work_len, double *out, rm_mie_error_detail *detail);
int32_t rm_mie_q_pr_i64(int64_t x, rm_mie_complex m, rm_mie_complex *work, size_t work_len, double *out, rm_mie_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` | 1 (no unit) | dimensionless size parameter | finite, from `2^-20` to `1e4`, inclusive. |
| `m` | `rm_mie_complex` | 1 (no unit) | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000. |
| `work` | `rm_mie_complex *` | 1 (no unit) | writable array of complex temporary values | at least `rm_mie_work_len(x)` elements; initial values do not matter. |
| `work_len` | `size_t` | elements | Number of elements available at `work`. | Must meet its array limit. |
| `out` | `double *` | as result | Required pointer to the result described below. Read it only after code 0. | Non-null; valid for one writable result. |
| `detail` | `rm_mie_error_detail *` | none | Optional pointer to caller-owned error detail. Null requests no detail. Success clears all fields. | Null, or valid for one writable detail struct. |

**Result:** Dimensionless radiation pressure efficiency. The return type is `int32_t`: 0 means success. `*out` is a `double` value. The `_f32` version uses float values and `rm_mie_complex_f32`; counts remain `size_t`.

**Errors:** `RM_MIE_INVALID_INPUT`: correct each input that breaks the limits in the table. `RM_MIE_NO_VALUE`: the calculation has no finite result; check the physical inputs and the model limits. `RM_MIE_NULL_POINTER`: supply every required pointer. `RM_MIE_PANIC` or `RM_MIE_UNKNOWN_ERROR`: report the failure with its detail. See [Errors](#errors).

**Example:**

```c
#include "ricemath_mie.h"
#include <stdio.h>
int main(void) {
    rm_mie_complex m = {1.33, 0.01 };
    rm_mie_complex work[64];
    double result = 0;
    int32_t code = rm_mie_q_pr(5, m, work, 64, &result, NULL);
    if (code != 0) return 1;
    printf("%.10g\n", result);
    return 0;
}
```

```text
0.6789674093
```

**Method:** Combines extinction with the direction-weighted scattering sum.

### asymmetry

**In plain words:** Tells you whether scattered light mostly goes forward or backward. Use it when a model needs one number for the direction bias.

**Call:**

```c
int32_t rm_mie_asymmetry(double x, rm_mie_complex m, rm_mie_complex *work, size_t work_len, double *out, rm_mie_error_detail *detail);
int32_t rm_mie_asymmetry_f32(float x, rm_mie_complex_f32 m, rm_mie_complex_f32 *work, size_t work_len, float *out, rm_mie_error_detail *detail);
int32_t rm_mie_asymmetry_ratio(rm_ratio x, rm_mie_complex m, rm_mie_complex *work, size_t work_len, double *out, rm_mie_error_detail *detail);
int32_t rm_mie_asymmetry_i64(int64_t x, rm_mie_complex m, rm_mie_complex *work, size_t work_len, double *out, rm_mie_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` | 1 (no unit) | dimensionless size parameter | finite, from `2^-20` to `1e4`, inclusive. |
| `m` | `rm_mie_complex` | 1 (no unit) | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000. |
| `work` | `rm_mie_complex *` | 1 (no unit) | writable array of complex temporary values | at least `rm_mie_work_len(x)` elements; initial values do not matter. |
| `work_len` | `size_t` | elements | Number of elements available at `work`. | Must meet its array limit. |
| `out` | `double *` | as result | Required pointer to the result described below. Read it only after code 0. | Non-null; valid for one writable result. |
| `detail` | `rm_mie_error_detail *` | none | Optional pointer to caller-owned error detail. Null requests no detail. Success clears all fields. | Null, or valid for one writable detail struct. |

**Result:** Dimensionless mean cosine of the scattering angle. The return type is `int32_t`: 0 means success. `*out` is a `double` value. The `_f32` version uses float values and `rm_mie_complex_f32`; counts remain `size_t`.

**Errors:** `RM_MIE_INVALID_INPUT`: correct each input that breaks the limits in the table. `RM_MIE_NO_VALUE`: the calculation has no finite result; check the physical inputs and the model limits. Zero scattering makes the mean undefined. `RM_MIE_NULL_POINTER`: supply every required pointer. `RM_MIE_PANIC` or `RM_MIE_UNKNOWN_ERROR`: report the failure with its detail. See [Errors](#errors).

**Example:**

```c
#include "ricemath_mie.h"
#include <stdio.h>
int main(void) {
    rm_mie_complex m = {1.33, 0.01 };
    rm_mie_complex work[64];
    double result = 0;
    int32_t code = rm_mie_asymmetry(5, m, work, 64, &result, NULL);
    if (code != 0) return 1;
    printf("%.10g\n", result);
    return 0;
}
```

```text
0.8529217786
```

**Method:** Divides the direction-weighted scattering sum by the scattering sum.

### lidar_ratio

**In plain words:** Tells you how beam loss compares with the light returned to its source. Use it to interpret a laser return from particles.

**Call:**

```c
int32_t rm_mie_lidar_ratio(double x, rm_mie_complex m, rm_mie_complex *work, size_t work_len, double *out, rm_mie_error_detail *detail);
int32_t rm_mie_lidar_ratio_f32(float x, rm_mie_complex_f32 m, rm_mie_complex_f32 *work, size_t work_len, float *out, rm_mie_error_detail *detail);
int32_t rm_mie_lidar_ratio_ratio(rm_ratio x, rm_mie_complex m, rm_mie_complex *work, size_t work_len, double *out, rm_mie_error_detail *detail);
int32_t rm_mie_lidar_ratio_i64(int64_t x, rm_mie_complex m, rm_mie_complex *work, size_t work_len, double *out, rm_mie_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` | 1 (no unit) | dimensionless size parameter | finite, from `2^-20` to `1e4`, inclusive. |
| `m` | `rm_mie_complex` | 1 (no unit) | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000. |
| `work` | `rm_mie_complex *` | 1 (no unit) | writable array of complex temporary values | at least `rm_mie_work_len(x)` elements; initial values do not matter. |
| `work_len` | `size_t` | elements | Number of elements available at `work`. | Must meet its array limit. |
| `out` | `double *` | as result | Required pointer to the result described below. Read it only after code 0. | Non-null; valid for one writable result. |
| `detail` | `rm_mie_error_detail *` | none | Optional pointer to caller-owned error detail. Null requests no detail. Success clears all fields. | Null, or valid for one writable detail struct. |

**Result:** Extinction cross section divided by the backward cross section per steradian, in sr. The return type is `int32_t`: 0 means success. `*out` is a `double` value. The `_f32` version uses float values and `rm_mie_complex_f32`; counts remain `size_t`.

**Errors:** `RM_MIE_INVALID_INPUT`: correct each input that breaks the limits in the table. `RM_MIE_NO_VALUE`: the calculation has no finite result; check the physical inputs and the model limits. Zero backward return makes the ratio undefined. `RM_MIE_NULL_POINTER`: supply every required pointer. `RM_MIE_PANIC` or `RM_MIE_UNKNOWN_ERROR`: report the failure with its detail. See [Errors](#errors).

**Example:**

```c
#include "ricemath_mie.h"
#include <stdio.h>
int main(void) {
    rm_mie_complex m = {1.33, 0.01 };
    rm_mie_complex work[64];
    double result = 0;
    int32_t code = rm_mie_lidar_ratio(5, m, work, 64, &result, NULL);
    if (code != 0) return 1;
    printf("%.10g\n", result);
    return 0;
}
```

```text
179.9088023
```

**Method:** Divides extinction by backscattering and multiplies by four pi.

### single_scattering_albedo

**In plain words:** Tells you what share of the removed light is redirected rather than taken in. Use it to distinguish reflective particles from absorbing particles.

**Call:**

```c
int32_t rm_mie_single_scattering_albedo(double x, rm_mie_complex m, rm_mie_complex *work, size_t work_len, double *out, rm_mie_error_detail *detail);
int32_t rm_mie_single_scattering_albedo_f32(float x, rm_mie_complex_f32 m, rm_mie_complex_f32 *work, size_t work_len, float *out, rm_mie_error_detail *detail);
int32_t rm_mie_single_scattering_albedo_ratio(rm_ratio x, rm_mie_complex m, rm_mie_complex *work, size_t work_len, double *out, rm_mie_error_detail *detail);
int32_t rm_mie_single_scattering_albedo_i64(int64_t x, rm_mie_complex m, rm_mie_complex *work, size_t work_len, double *out, rm_mie_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` | 1 (no unit) | dimensionless size parameter | finite, from `2^-20` to `1e4`, inclusive. |
| `m` | `rm_mie_complex` | 1 (no unit) | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000. |
| `work` | `rm_mie_complex *` | 1 (no unit) | writable array of complex temporary values | at least `rm_mie_work_len(x)` elements; initial values do not matter. |
| `work_len` | `size_t` | elements | Number of elements available at `work`. | Must meet its array limit. |
| `out` | `double *` | as result | Required pointer to the result described below. Read it only after code 0. | Non-null; valid for one writable result. |
| `detail` | `rm_mie_error_detail *` | none | Optional pointer to caller-owned error detail. Null requests no detail. Success clears all fields. | Null, or valid for one writable detail struct. |

**Result:** Dimensionless scattering-to-extinction ratio, limited to [0, 1] after rounding. The return type is `int32_t`: 0 means success. `*out` is a `double` value. The `_f32` version uses float values and `rm_mie_complex_f32`; counts remain `size_t`.

**Errors:** `RM_MIE_INVALID_INPUT`: correct each input that breaks the limits in the table. `RM_MIE_NO_VALUE`: the calculation has no finite result; check the physical inputs and the model limits. Zero extinction or an index equal to the medium makes the ratio undefined. `RM_MIE_NULL_POINTER`: supply every required pointer. `RM_MIE_PANIC` or `RM_MIE_UNKNOWN_ERROR`: report the failure with its detail. See [Errors](#errors).

**Example:**

```c
#include "ricemath_mie.h"
#include <stdio.h>
int main(void) {
    rm_mie_complex m = {1.33, 0.01 };
    rm_mie_complex work[64];
    double result = 0;
    int32_t code = rm_mie_single_scattering_albedo(5, m, work, 64, &result, NULL);
    if (code != 0) return 1;
    printf("%.10g\n", result);
    return 0;
}
```

```text
0.9439630778
```

**Method:** Divides the scattering sum by the extinction sum.

### mean_q_ext

**In plain words:** Tells you the mean efficiency for light removed from the beam by particles of different sizes. Use it when you have chosen sizes and their weights.

**Call:**

```c
int32_t rm_mie_mean_q_ext(const double *xs, size_t xs_len, const double *weights, size_t weights_len, rm_mie_complex m, rm_mie_complex *work, size_t work_len, double *out, rm_mie_error_detail *detail);
int32_t rm_mie_mean_q_ext_f32(const float *xs, size_t xs_len, const float *weights, size_t weights_len, rm_mie_complex_f32 m, rm_mie_complex_f32 *work, size_t work_len, float *out, rm_mie_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `xs` | `const double *` | 1 (no unit) | nonempty array of dimensionless size parameters | each must be finite and meet the `x` limit of [2^-20, 1e4]. |
| `xs_len` | `size_t` | elements | Number of elements available at `xs`. | Must meet its array limit. |
| `weights` | `const double *` | one common unit | array with the same length as `xs` | finite nonnegative weights in any one common unit. |
| `weights_len` | `size_t` | elements | Number of elements available at `weights`. | Must meet its array limit. |
| `m` | `rm_mie_complex` | 1 (no unit) | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000. |
| `work` | `rm_mie_complex *` | 1 (no unit) | writable complex temporary values | at least `work_len(max(xs))` elements. |
| `work_len` | `size_t` | elements | Number of elements available at `work`. | Must meet its array limit. |
| `out` | `double *` | as result | Required pointer to the result described below. Read it only after code 0. | Non-null; valid for one writable result. |
| `detail` | `rm_mie_error_detail *` | none | Optional pointer to caller-owned error detail. Null requests no detail. Success clears all fields. | Null, or valid for one writable detail struct. |

**Result:** Dimensionless efficiency weighted by both the supplied weights and particle outline areas. The return type is `int32_t`: 0 means success. `*out` is a `double` value. The `_f32` version uses float values and `rm_mie_complex_f32`; counts remain `size_t`.

**Errors:** `RM_MIE_INVALID_INPUT`: correct each input that breaks the limits in the table. `RM_MIE_NO_VALUE`: the calculation has no finite result; check the physical inputs and the model limits. All weights are zero. The function does not choose points or estimate integration error. `RM_MIE_NULL_POINTER`: supply every required pointer. `RM_MIE_PANIC` or `RM_MIE_UNKNOWN_ERROR`: report the failure with its detail. See [Errors](#errors).

**Example:**

```c
#include "ricemath_mie.h"
#include <stdio.h>
int main(void) {
    const double xs[] = {1, 3, 5};
    const double weights[] = {1, 2, 1};
    rm_mie_complex m = {1.33, 0.01 };
    rm_mie_complex work[64];
    double result = 0;
    int32_t code = rm_mie_mean_q_ext(xs, 3, weights, 3, m, work, 64, &result, NULL);
    if (code != 0) return 1;
    printf("%.10g\n", result);
    return 0;
}
```

```text
2.710689742
```

**Method:** Sums efficiencies at the supplied quadrature points with area weights.

### mean_q_sca

**In plain words:** Tells you the mean efficiency for light redirected by particles of different sizes. Use it when you have chosen sizes and their weights.

**Call:**

```c
int32_t rm_mie_mean_q_sca(const double *xs, size_t xs_len, const double *weights, size_t weights_len, rm_mie_complex m, rm_mie_complex *work, size_t work_len, double *out, rm_mie_error_detail *detail);
int32_t rm_mie_mean_q_sca_f32(const float *xs, size_t xs_len, const float *weights, size_t weights_len, rm_mie_complex_f32 m, rm_mie_complex_f32 *work, size_t work_len, float *out, rm_mie_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `xs` | `const double *` | 1 (no unit) | nonempty array of dimensionless size parameters | each must be finite and meet the `x` limit of [2^-20, 1e4]. |
| `xs_len` | `size_t` | elements | Number of elements available at `xs`. | Must meet its array limit. |
| `weights` | `const double *` | one common unit | array with the same length as `xs` | finite nonnegative weights in any one common unit. |
| `weights_len` | `size_t` | elements | Number of elements available at `weights`. | Must meet its array limit. |
| `m` | `rm_mie_complex` | 1 (no unit) | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000. |
| `work` | `rm_mie_complex *` | 1 (no unit) | writable complex temporary values | at least `work_len(max(xs))` elements. |
| `work_len` | `size_t` | elements | Number of elements available at `work`. | Must meet its array limit. |
| `out` | `double *` | as result | Required pointer to the result described below. Read it only after code 0. | Non-null; valid for one writable result. |
| `detail` | `rm_mie_error_detail *` | none | Optional pointer to caller-owned error detail. Null requests no detail. Success clears all fields. | Null, or valid for one writable detail struct. |

**Result:** Dimensionless efficiency weighted by both the supplied weights and particle outline areas. The return type is `int32_t`: 0 means success. `*out` is a `double` value. The `_f32` version uses float values and `rm_mie_complex_f32`; counts remain `size_t`.

**Errors:** `RM_MIE_INVALID_INPUT`: correct each input that breaks the limits in the table. `RM_MIE_NO_VALUE`: the calculation has no finite result; check the physical inputs and the model limits. All weights are zero. The function does not choose points or estimate integration error. `RM_MIE_NULL_POINTER`: supply every required pointer. `RM_MIE_PANIC` or `RM_MIE_UNKNOWN_ERROR`: report the failure with its detail. See [Errors](#errors).

**Example:**

```c
#include "ricemath_mie.h"
#include <stdio.h>
int main(void) {
    const double xs[] = {1, 3, 5};
    const double weights[] = {1, 2, 1};
    rm_mie_complex m = {1.33, 0.01 };
    rm_mie_complex work[64];
    double result = 0;
    int32_t code = rm_mie_mean_q_sca(xs, 3, weights, 3, m, work, 64, &result, NULL);
    if (code != 0) return 1;
    printf("%.10g\n", result);
    return 0;
}
```

```text
2.551394803
```

**Method:** Sums efficiencies at the supplied quadrature points with area weights.

### mean_q_abs

**In plain words:** Tells you the mean efficiency for light taken in by particles of different sizes. Use it when you have chosen sizes and their weights.

**Call:**

```c
int32_t rm_mie_mean_q_abs(const double *xs, size_t xs_len, const double *weights, size_t weights_len, rm_mie_complex m, rm_mie_complex *work, size_t work_len, double *out, rm_mie_error_detail *detail);
int32_t rm_mie_mean_q_abs_f32(const float *xs, size_t xs_len, const float *weights, size_t weights_len, rm_mie_complex_f32 m, rm_mie_complex_f32 *work, size_t work_len, float *out, rm_mie_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `xs` | `const double *` | 1 (no unit) | nonempty array of dimensionless size parameters | each must be finite and meet the `x` limit of [2^-20, 1e4]. |
| `xs_len` | `size_t` | elements | Number of elements available at `xs`. | Must meet its array limit. |
| `weights` | `const double *` | one common unit | array with the same length as `xs` | finite nonnegative weights in any one common unit. |
| `weights_len` | `size_t` | elements | Number of elements available at `weights`. | Must meet its array limit. |
| `m` | `rm_mie_complex` | 1 (no unit) | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000. |
| `work` | `rm_mie_complex *` | 1 (no unit) | writable complex temporary values | at least `work_len(max(xs))` elements. |
| `work_len` | `size_t` | elements | Number of elements available at `work`. | Must meet its array limit. |
| `out` | `double *` | as result | Required pointer to the result described below. Read it only after code 0. | Non-null; valid for one writable result. |
| `detail` | `rm_mie_error_detail *` | none | Optional pointer to caller-owned error detail. Null requests no detail. Success clears all fields. | Null, or valid for one writable detail struct. |

**Result:** Dimensionless efficiency weighted by both the supplied weights and particle outline areas. The return type is `int32_t`: 0 means success. `*out` is a `double` value. The `_f32` version uses float values and `rm_mie_complex_f32`; counts remain `size_t`.

**Errors:** `RM_MIE_INVALID_INPUT`: correct each input that breaks the limits in the table. `RM_MIE_NO_VALUE`: the calculation has no finite result; check the physical inputs and the model limits. All weights are zero. The function does not choose points or estimate integration error. `RM_MIE_NULL_POINTER`: supply every required pointer. `RM_MIE_PANIC` or `RM_MIE_UNKNOWN_ERROR`: report the failure with its detail. See [Errors](#errors).

**Example:**

```c
#include "ricemath_mie.h"
#include <stdio.h>
int main(void) {
    const double xs[] = {1, 3, 5};
    const double weights[] = {1, 2, 1};
    rm_mie_complex m = {1.33, 0.01 };
    rm_mie_complex work[64];
    double result = 0;
    int32_t code = rm_mie_mean_q_abs(xs, 3, weights, 3, m, work, 64, &result, NULL);
    if (code != 0) return 1;
    printf("%.10g\n", result);
    return 0;
}
```

```text
0.1592949388
```

**Method:** Sums efficiencies at the supplied quadrature points with area weights.

### amplitude_s1

**In plain words:** Tells you the scattered wave strength and timing for light polarized perpendicular to the scattering plane. Use it at the direction you want to observe.

**Call:**

```c
int32_t rm_mie_amplitude_s1(double x, rm_mie_complex m, double mu, rm_mie_complex *work, size_t work_len, rm_mie_complex *out, rm_mie_error_detail *detail);
int32_t rm_mie_amplitude_s1_f32(float x, rm_mie_complex_f32 m, float mu, rm_mie_complex_f32 *work, size_t work_len, rm_mie_complex_f32 *out, rm_mie_error_detail *detail);
int32_t rm_mie_amplitude_s1_ratio(rm_ratio x, rm_mie_complex m, rm_ratio mu, rm_mie_complex *work, size_t work_len, rm_mie_complex *out, rm_mie_error_detail *detail);
int32_t rm_mie_amplitude_s1_i64(int64_t x, rm_mie_complex m, int64_t mu, rm_mie_complex *work, size_t work_len, rm_mie_complex *out, rm_mie_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` | 1 (no unit) | dimensionless size parameter | finite, from `2^-20` to `1e4`, inclusive. |
| `m` | `rm_mie_complex` | 1 (no unit) | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000. |
| `mu` | `double` | 1 (no unit) | dimensionless cosine of the scattering angle | finite, from -1 to 1, inclusive. |
| `work` | `rm_mie_complex *` | 1 (no unit) | writable array of complex temporary values | at least `rm_mie_work_len(x)` elements; initial values do not matter. |
| `work_len` | `size_t` | elements | Number of elements available at `work`. | Must meet its array limit. |
| `out` | `rm_mie_complex *` | as result | Required pointer to the result described below. Read it only after code 0. | Non-null; valid for one writable result. |
| `detail` | `rm_mie_error_detail *` | none | Optional pointer to caller-owned error detail. Null requests no detail. Success clears all fields. | Null, or valid for one writable detail struct. |

**Result:** A dimensionless complex amplitude. The return type is `int32_t`: 0 means success. `*out` is an `rm_mie_complex` value. Its `re` and `im` fields have the stated unit; `_f32` uses float fields. The `_f32` version uses float values and `rm_mie_complex_f32`; counts remain `size_t`.

**Errors:** `RM_MIE_INVALID_INPUT`: correct each input that breaks the limits in the table. `RM_MIE_NO_VALUE`: the calculation has no finite result; check the physical inputs and the model limits. `RM_MIE_NULL_POINTER`: supply every required pointer. `RM_MIE_PANIC` or `RM_MIE_UNKNOWN_ERROR`: report the failure with its detail. See [Errors](#errors).

**Example:**

```c
#include "ricemath_mie.h"
#include <stdio.h>
int main(void) {
    rm_mie_complex m = {1.33, 0.01 };
    rm_mie_complex work[64];
    rm_mie_complex result = {0, 0};
    int32_t code = rm_mie_amplitude_s1(5, m, 0.5, work, 64, &result, NULL);
    if (code != 0) return 1;
    printf("%.10g %.10g\n", result.re, result.im);
    return 0;
}
```

```text
-2.98607382 1.379857841
```

**Method:** Sums the angular Mie series with angular recurrences.

### amplitude_s2

**In plain words:** Tells you the scattered wave strength and timing for light polarized parallel to the scattering plane. Use it at the direction you want to observe.

**Call:**

```c
int32_t rm_mie_amplitude_s2(double x, rm_mie_complex m, double mu, rm_mie_complex *work, size_t work_len, rm_mie_complex *out, rm_mie_error_detail *detail);
int32_t rm_mie_amplitude_s2_f32(float x, rm_mie_complex_f32 m, float mu, rm_mie_complex_f32 *work, size_t work_len, rm_mie_complex_f32 *out, rm_mie_error_detail *detail);
int32_t rm_mie_amplitude_s2_ratio(rm_ratio x, rm_mie_complex m, rm_ratio mu, rm_mie_complex *work, size_t work_len, rm_mie_complex *out, rm_mie_error_detail *detail);
int32_t rm_mie_amplitude_s2_i64(int64_t x, rm_mie_complex m, int64_t mu, rm_mie_complex *work, size_t work_len, rm_mie_complex *out, rm_mie_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` | 1 (no unit) | dimensionless size parameter | finite, from `2^-20` to `1e4`, inclusive. |
| `m` | `rm_mie_complex` | 1 (no unit) | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000. |
| `mu` | `double` | 1 (no unit) | dimensionless cosine of the scattering angle | finite, from -1 to 1, inclusive. |
| `work` | `rm_mie_complex *` | 1 (no unit) | writable array of complex temporary values | at least `rm_mie_work_len(x)` elements; initial values do not matter. |
| `work_len` | `size_t` | elements | Number of elements available at `work`. | Must meet its array limit. |
| `out` | `rm_mie_complex *` | as result | Required pointer to the result described below. Read it only after code 0. | Non-null; valid for one writable result. |
| `detail` | `rm_mie_error_detail *` | none | Optional pointer to caller-owned error detail. Null requests no detail. Success clears all fields. | Null, or valid for one writable detail struct. |

**Result:** A dimensionless complex amplitude. The return type is `int32_t`: 0 means success. `*out` is an `rm_mie_complex` value. Its `re` and `im` fields have the stated unit; `_f32` uses float fields. The `_f32` version uses float values and `rm_mie_complex_f32`; counts remain `size_t`.

**Errors:** `RM_MIE_INVALID_INPUT`: correct each input that breaks the limits in the table. `RM_MIE_NO_VALUE`: the calculation has no finite result; check the physical inputs and the model limits. `RM_MIE_NULL_POINTER`: supply every required pointer. `RM_MIE_PANIC` or `RM_MIE_UNKNOWN_ERROR`: report the failure with its detail. See [Errors](#errors).

**Example:**

```c
#include "ricemath_mie.h"
#include <stdio.h>
int main(void) {
    rm_mie_complex m = {1.33, 0.01 };
    rm_mie_complex work[64];
    rm_mie_complex result = {0, 0};
    int32_t code = rm_mie_amplitude_s2(5, m, 0.5, work, 64, &result, NULL);
    if (code != 0) return 1;
    printf("%.10g %.10g\n", result.re, result.im);
    return 0;
}
```

```text
-2.456752096 1.234530044
```

**Method:** Sums the angular Mie series with angular recurrences.

### forward_amplitude

**In plain words:** Tells you the wave strength and timing straight ahead. Use it when you only need the forward direction.

**Call:**

```c
int32_t rm_mie_forward_amplitude(double x, rm_mie_complex m, rm_mie_complex *work, size_t work_len, rm_mie_complex *out, rm_mie_error_detail *detail);
int32_t rm_mie_forward_amplitude_f32(float x, rm_mie_complex_f32 m, rm_mie_complex_f32 *work, size_t work_len, rm_mie_complex_f32 *out, rm_mie_error_detail *detail);
int32_t rm_mie_forward_amplitude_ratio(rm_ratio x, rm_mie_complex m, rm_mie_complex *work, size_t work_len, rm_mie_complex *out, rm_mie_error_detail *detail);
int32_t rm_mie_forward_amplitude_i64(int64_t x, rm_mie_complex m, rm_mie_complex *work, size_t work_len, rm_mie_complex *out, rm_mie_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` | 1 (no unit) | dimensionless size parameter | finite, from `2^-20` to `1e4`, inclusive. |
| `m` | `rm_mie_complex` | 1 (no unit) | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000. |
| `work` | `rm_mie_complex *` | 1 (no unit) | writable array of complex temporary values | at least `rm_mie_work_len(x)` elements; initial values do not matter. |
| `work_len` | `size_t` | elements | Number of elements available at `work`. | Must meet its array limit. |
| `out` | `rm_mie_complex *` | as result | Required pointer to the result described below. Read it only after code 0. | Non-null; valid for one writable result. |
| `detail` | `rm_mie_error_detail *` | none | Optional pointer to caller-owned error detail. Null requests no detail. Success clears all fields. | Null, or valid for one writable detail struct. |

**Result:** Dimensionless complex amplitude, equal to both S1 and S2 in the forward direction. The return type is `int32_t`: 0 means success. `*out` is an `rm_mie_complex` value. Its `re` and `im` fields have the stated unit; `_f32` uses float fields. The `_f32` version uses float values and `rm_mie_complex_f32`; counts remain `size_t`.

**Errors:** `RM_MIE_INVALID_INPUT`: correct each input that breaks the limits in the table. `RM_MIE_NO_VALUE`: the calculation has no finite result; check the physical inputs and the model limits. `RM_MIE_NULL_POINTER`: supply every required pointer. `RM_MIE_PANIC` or `RM_MIE_UNKNOWN_ERROR`: report the failure with its detail. See [Errors](#errors).

**Example:**

```c
#include "ricemath_mie.h"
#include <stdio.h>
int main(void) {
    rm_mie_complex m = {1.33, 0.01 };
    rm_mie_complex work[64];
    rm_mie_complex result = {0, 0};
    int32_t code = rm_mie_forward_amplitude(5, m, work, 64, &result, NULL);
    if (code != 0) return 1;
    printf("%.10g %.10g\n", result.re, result.im);
    return 0;
}
```

```text
21.77592105 -8.489024934
```

**Method:** Sums coefficient pairs from highest order to lowest order.

### back_amplitude

**In plain words:** Tells you the wave strength and timing straight back toward the source. Use it when you only need the return direction.

**Call:**

```c
int32_t rm_mie_back_amplitude(double x, rm_mie_complex m, rm_mie_complex *work, size_t work_len, rm_mie_complex *out, rm_mie_error_detail *detail);
int32_t rm_mie_back_amplitude_f32(float x, rm_mie_complex_f32 m, rm_mie_complex_f32 *work, size_t work_len, rm_mie_complex_f32 *out, rm_mie_error_detail *detail);
int32_t rm_mie_back_amplitude_ratio(rm_ratio x, rm_mie_complex m, rm_mie_complex *work, size_t work_len, rm_mie_complex *out, rm_mie_error_detail *detail);
int32_t rm_mie_back_amplitude_i64(int64_t x, rm_mie_complex m, rm_mie_complex *work, size_t work_len, rm_mie_complex *out, rm_mie_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` | 1 (no unit) | dimensionless size parameter | finite, from `2^-20` to `1e4`, inclusive. |
| `m` | `rm_mie_complex` | 1 (no unit) | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000. |
| `work` | `rm_mie_complex *` | 1 (no unit) | writable array of complex temporary values | at least `rm_mie_work_len(x)` elements; initial values do not matter. |
| `work_len` | `size_t` | elements | Number of elements available at `work`. | Must meet its array limit. |
| `out` | `rm_mie_complex *` | as result | Required pointer to the result described below. Read it only after code 0. | Non-null; valid for one writable result. |
| `detail` | `rm_mie_error_detail *` | none | Optional pointer to caller-owned error detail. Null requests no detail. Success clears all fields. | Null, or valid for one writable detail struct. |

**Result:** Dimensionless complex S1 amplitude; backward S2 has the opposite sign. The return type is `int32_t`: 0 means success. `*out` is an `rm_mie_complex` value. Its `re` and `im` fields have the stated unit; `_f32` uses float fields. The `_f32` version uses float values and `rm_mie_complex_f32`; counts remain `size_t`.

**Errors:** `RM_MIE_INVALID_INPUT`: correct each input that breaks the limits in the table. `RM_MIE_NO_VALUE`: the calculation has no finite result; check the physical inputs and the model limits. `RM_MIE_NULL_POINTER`: supply every required pointer. `RM_MIE_PANIC` or `RM_MIE_UNKNOWN_ERROR`: report the failure with its detail. See [Errors](#errors).

**Example:**

```c
#include "ricemath_mie.h"
#include <stdio.h>
int main(void) {
    rm_mie_complex m = {1.33, 0.01 };
    rm_mie_complex work[64];
    rm_mie_complex result = {0, 0};
    int32_t code = rm_mie_back_amplitude(5, m, work, 64, &result, NULL);
    if (code != 0) return 1;
    printf("%.10g %.10g\n", result.re, result.im);
    return 0;
}
```

```text
0.8577723958 -0.8861395069
```

**Method:** Sums alternating coefficient differences from highest order to lowest order.

### q_ext_optical_theorem

**In plain words:** Tells you the beam loss from the wave that travels straight ahead. Use it to connect forward wave strength with total light removal.

**Call:**

```c
int32_t rm_mie_q_ext_optical_theorem(double x, rm_mie_complex m, rm_mie_complex *work, size_t work_len, double *out, rm_mie_error_detail *detail);
int32_t rm_mie_q_ext_optical_theorem_f32(float x, rm_mie_complex_f32 m, rm_mie_complex_f32 *work, size_t work_len, float *out, rm_mie_error_detail *detail);
int32_t rm_mie_q_ext_optical_theorem_ratio(rm_ratio x, rm_mie_complex m, rm_mie_complex *work, size_t work_len, double *out, rm_mie_error_detail *detail);
int32_t rm_mie_q_ext_optical_theorem_i64(int64_t x, rm_mie_complex m, rm_mie_complex *work, size_t work_len, double *out, rm_mie_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` | 1 (no unit) | dimensionless size parameter | finite, from `2^-20` to `1e4`, inclusive. |
| `m` | `rm_mie_complex` | 1 (no unit) | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000. |
| `work` | `rm_mie_complex *` | 1 (no unit) | writable array of complex temporary values | at least `rm_mie_work_len(x)` elements; initial values do not matter. |
| `work_len` | `size_t` | elements | Number of elements available at `work`. | Must meet its array limit. |
| `out` | `double *` | as result | Required pointer to the result described below. Read it only after code 0. | Non-null; valid for one writable result. |
| `detail` | `rm_mie_error_detail *` | none | Optional pointer to caller-owned error detail. Null requests no detail. Success clears all fields. | Null, or valid for one writable detail struct. |

**Result:** Dimensionless extinction efficiency. The return type is `int32_t`: 0 means success. `*out` is a `double` value. The `_f32` version uses float values and `rm_mie_complex_f32`; counts remain `size_t`.

**Errors:** `RM_MIE_INVALID_INPUT`: correct each input that breaks the limits in the table. `RM_MIE_NO_VALUE`: the calculation has no finite result; check the physical inputs and the model limits. `RM_MIE_NULL_POINTER`: supply every required pointer. `RM_MIE_PANIC` or `RM_MIE_UNKNOWN_ERROR`: report the failure with its detail. See [Errors](#errors).

**Example:**

```c
#include "ricemath_mie.h"
#include <stdio.h>
int main(void) {
    rm_mie_complex m = {1.33, 0.01 };
    rm_mie_complex work[64];
    double result = 0;
    int32_t code = rm_mie_q_ext_optical_theorem(5, m, work, 64, &result, NULL);
    if (code != 0) return 1;
    printf("%.10g\n", result);
    return 0;
}
```

```text
3.484147367
```

**Method:** Uses the real forward amplitude through the optical theorem, the relation between forward amplitude and extinction.

### mueller_s11

**In plain words:** Tells you the scattered intensity factor for light with no preferred polarization. Use it to compare brightness at different angles.

**Call:**

```c
int32_t rm_mie_mueller_s11(double x, rm_mie_complex m, double mu, rm_mie_complex *work, size_t work_len, double *out, rm_mie_error_detail *detail);
int32_t rm_mie_mueller_s11_f32(float x, rm_mie_complex_f32 m, float mu, rm_mie_complex_f32 *work, size_t work_len, float *out, rm_mie_error_detail *detail);
int32_t rm_mie_mueller_s11_ratio(rm_ratio x, rm_mie_complex m, rm_ratio mu, rm_mie_complex *work, size_t work_len, double *out, rm_mie_error_detail *detail);
int32_t rm_mie_mueller_s11_i64(int64_t x, rm_mie_complex m, int64_t mu, rm_mie_complex *work, size_t work_len, double *out, rm_mie_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` | 1 (no unit) | dimensionless size parameter | finite, from `2^-20` to `1e4`, inclusive. |
| `m` | `rm_mie_complex` | 1 (no unit) | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000. |
| `mu` | `double` | 1 (no unit) | dimensionless cosine of the scattering angle | finite, from -1 to 1, inclusive. |
| `work` | `rm_mie_complex *` | 1 (no unit) | writable array of complex temporary values | at least `rm_mie_work_len(x)` elements; initial values do not matter. |
| `work_len` | `size_t` | elements | Number of elements available at `work`. | Must meet its array limit. |
| `out` | `double *` | as result | Required pointer to the result described below. Read it only after code 0. | Non-null; valid for one writable result. |
| `detail` | `rm_mie_error_detail *` | none | Optional pointer to caller-owned error detail. Null requests no detail. Success clears all fields. | Null, or valid for one writable detail struct. |

**Result:** Dimensionless S11 intensity element. The return type is `int32_t`: 0 means success. `*out` is a `double` value. The `_f32` version uses float values and `rm_mie_complex_f32`; counts remain `size_t`.

**Errors:** `RM_MIE_INVALID_INPUT`: correct each input that breaks the limits in the table. `RM_MIE_NO_VALUE`: the calculation has no finite result; check the physical inputs and the model limits. `RM_MIE_NULL_POINTER`: supply every required pointer. `RM_MIE_PANIC` or `RM_MIE_UNKNOWN_ERROR`: report the failure with its detail. See [Errors](#errors).

**Example:**

```c
#include "ricemath_mie.h"
#include <stdio.h>
int main(void) {
    rm_mie_complex m = {1.33, 0.01 };
    rm_mie_complex work[64];
    double result = 0;
    int32_t code = rm_mie_mueller_s11(5, m, 0.5, work, 64, &result, NULL);
    if (code != 0) return 1;
    printf("%.10g\n", result);
    return 0;
}
```

```text
9.190169905
```

**Method:** Averages the two squared amplitude moduli.

### mueller_s12

**In plain words:** Tells you how two perpendicular linear polarizations differ in intensity. Use it as the S12 part of a polarization calculation.

**Call:**

```c
int32_t rm_mie_mueller_s12(double x, rm_mie_complex m, double mu, rm_mie_complex *work, size_t work_len, double *out, rm_mie_error_detail *detail);
int32_t rm_mie_mueller_s12_f32(float x, rm_mie_complex_f32 m, float mu, rm_mie_complex_f32 *work, size_t work_len, float *out, rm_mie_error_detail *detail);
int32_t rm_mie_mueller_s12_ratio(rm_ratio x, rm_mie_complex m, rm_ratio mu, rm_mie_complex *work, size_t work_len, double *out, rm_mie_error_detail *detail);
int32_t rm_mie_mueller_s12_i64(int64_t x, rm_mie_complex m, int64_t mu, rm_mie_complex *work, size_t work_len, double *out, rm_mie_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` | 1 (no unit) | dimensionless size parameter | finite, from `2^-20` to `1e4`, inclusive. |
| `m` | `rm_mie_complex` | 1 (no unit) | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000. |
| `mu` | `double` | 1 (no unit) | dimensionless cosine of the scattering angle | finite, from -1 to 1, inclusive. |
| `work` | `rm_mie_complex *` | 1 (no unit) | writable array of complex temporary values | at least `rm_mie_work_len(x)` elements; initial values do not matter. |
| `work_len` | `size_t` | elements | Number of elements available at `work`. | Must meet its array limit. |
| `out` | `double *` | as result | Required pointer to the result described below. Read it only after code 0. | Non-null; valid for one writable result. |
| `detail` | `rm_mie_error_detail *` | none | Optional pointer to caller-owned error detail. Null requests no detail. Success clears all fields. | Null, or valid for one writable detail struct. |

**Result:** Dimensionless S12 element, with the S2 intensity minus the S1 intensity convention. The return type is `int32_t`: 0 means success. `*out` is a `double` value. The `_f32` version uses float values and `rm_mie_complex_f32`; counts remain `size_t`.

**Errors:** `RM_MIE_INVALID_INPUT`: correct each input that breaks the limits in the table. `RM_MIE_NO_VALUE`: the calculation has no finite result; check the physical inputs and the model limits. `RM_MIE_NULL_POINTER`: supply every required pointer. `RM_MIE_PANIC` or `RM_MIE_UNKNOWN_ERROR`: report the failure with its detail. See [Errors](#errors).

**Example:**

```c
#include "ricemath_mie.h"
#include <stdio.h>
int main(void) {
    rm_mie_complex m = {1.33, 0.01 };
    rm_mie_complex work[64];
    double result = 0;
    int32_t code = rm_mie_mueller_s12(5, m, 0.5, work, 64, &result, NULL);
    if (code != 0) return 1;
    printf("%.10g\n", result);
    return 0;
}
```

```text
-1.630474615
```

**Method:** Takes half the difference of the squared amplitude moduli.

### mueller_s33

**In plain words:** Tells you how scattering keeps part of the relation between two polarization directions. Use it as the S33 part of a Mueller matrix.

**Call:**

```c
int32_t rm_mie_mueller_s33(double x, rm_mie_complex m, double mu, rm_mie_complex *work, size_t work_len, double *out, rm_mie_error_detail *detail);
int32_t rm_mie_mueller_s33_f32(float x, rm_mie_complex_f32 m, float mu, rm_mie_complex_f32 *work, size_t work_len, float *out, rm_mie_error_detail *detail);
int32_t rm_mie_mueller_s33_ratio(rm_ratio x, rm_mie_complex m, rm_ratio mu, rm_mie_complex *work, size_t work_len, double *out, rm_mie_error_detail *detail);
int32_t rm_mie_mueller_s33_i64(int64_t x, rm_mie_complex m, int64_t mu, rm_mie_complex *work, size_t work_len, double *out, rm_mie_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` | 1 (no unit) | dimensionless size parameter | finite, from `2^-20` to `1e4`, inclusive. |
| `m` | `rm_mie_complex` | 1 (no unit) | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000. |
| `mu` | `double` | 1 (no unit) | dimensionless cosine of the scattering angle | finite, from -1 to 1, inclusive. |
| `work` | `rm_mie_complex *` | 1 (no unit) | writable array of complex temporary values | at least `rm_mie_work_len(x)` elements; initial values do not matter. |
| `work_len` | `size_t` | elements | Number of elements available at `work`. | Must meet its array limit. |
| `out` | `double *` | as result | Required pointer to the result described below. Read it only after code 0. | Non-null; valid for one writable result. |
| `detail` | `rm_mie_error_detail *` | none | Optional pointer to caller-owned error detail. Null requests no detail. Success clears all fields. | Null, or valid for one writable detail struct. |

**Result:** Dimensionless S33 element. The return type is `int32_t`: 0 means success. `*out` is a `double` value. The `_f32` version uses float values and `rm_mie_complex_f32`; counts remain `size_t`.

**Errors:** `RM_MIE_INVALID_INPUT`: correct each input that breaks the limits in the table. `RM_MIE_NO_VALUE`: the calculation has no finite result; check the physical inputs and the model limits. `RM_MIE_NULL_POINTER`: supply every required pointer. `RM_MIE_PANIC` or `RM_MIE_UNKNOWN_ERROR`: report the failure with its detail. See [Errors](#errors).

**Example:**

```c
#include "ricemath_mie.h"
#include <stdio.h>
int main(void) {
    rm_mie_complex m = {1.33, 0.01 };
    rm_mie_complex work[64];
    double result = 0;
    int32_t code = rm_mie_mueller_s33(5, m, 0.5, work, 64, &result, NULL);
    if (code != 0) return 1;
    printf("%.10g\n", result);
    return 0;
}
```

```text
9.039519077
```

**Method:** Takes the real part of S2 times the conjugate of S1.

### mueller_s34

**In plain words:** Tells you how scattering transfers between tilted linear and circular polarization. Use it as the S34 part of a Mueller matrix.

**Call:**

```c
int32_t rm_mie_mueller_s34(double x, rm_mie_complex m, double mu, rm_mie_complex *work, size_t work_len, double *out, rm_mie_error_detail *detail);
int32_t rm_mie_mueller_s34_f32(float x, rm_mie_complex_f32 m, float mu, rm_mie_complex_f32 *work, size_t work_len, float *out, rm_mie_error_detail *detail);
int32_t rm_mie_mueller_s34_ratio(rm_ratio x, rm_mie_complex m, rm_ratio mu, rm_mie_complex *work, size_t work_len, double *out, rm_mie_error_detail *detail);
int32_t rm_mie_mueller_s34_i64(int64_t x, rm_mie_complex m, int64_t mu, rm_mie_complex *work, size_t work_len, double *out, rm_mie_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` | 1 (no unit) | dimensionless size parameter | finite, from `2^-20` to `1e4`, inclusive. |
| `m` | `rm_mie_complex` | 1 (no unit) | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000. |
| `mu` | `double` | 1 (no unit) | dimensionless cosine of the scattering angle | finite, from -1 to 1, inclusive. |
| `work` | `rm_mie_complex *` | 1 (no unit) | writable array of complex temporary values | at least `rm_mie_work_len(x)` elements; initial values do not matter. |
| `work_len` | `size_t` | elements | Number of elements available at `work`. | Must meet its array limit. |
| `out` | `double *` | as result | Required pointer to the result described below. Read it only after code 0. | Non-null; valid for one writable result. |
| `detail` | `rm_mie_error_detail *` | none | Optional pointer to caller-owned error detail. Null requests no detail. Success clears all fields. | Null, or valid for one writable detail struct. |

**Result:** Dimensionless S34 element, for time factor `exp(-i omega t)` and positive imaginary index for absorption. The return type is `int32_t`: 0 means success. `*out` is a `double` value. The `_f32` version uses float values and `rm_mie_complex_f32`; counts remain `size_t`.

**Errors:** `RM_MIE_INVALID_INPUT`: correct each input that breaks the limits in the table. `RM_MIE_NO_VALUE`: the calculation has no finite result; check the physical inputs and the model limits. `RM_MIE_NULL_POINTER`: supply every required pointer. `RM_MIE_PANIC` or `RM_MIE_UNKNOWN_ERROR`: report the failure with its detail. See [Errors](#errors).

**Example:**

```c
#include "ricemath_mie.h"
#include <stdio.h>
int main(void) {
    rm_mie_complex m = {1.33, 0.01 };
    rm_mie_complex work[64];
    double result = 0;
    int32_t code = rm_mie_mueller_s34(5, m, 0.5, work, 64, &result, NULL);
    if (code != 0) return 1;
    printf("%.10g\n", result);
    return 0;
}
```

```text
-0.2964292027
```

**Method:** Takes the imaginary part of S2 times the conjugate of S1.

### phase_function

**In plain words:** Tells you which directions scattered light is likely to take. Use it to compare directions without changing the total scattered power.

**Call:**

```c
int32_t rm_mie_phase_function(double x, rm_mie_complex m, double mu, rm_mie_complex *work, size_t work_len, double *out, rm_mie_error_detail *detail);
int32_t rm_mie_phase_function_f32(float x, rm_mie_complex_f32 m, float mu, rm_mie_complex_f32 *work, size_t work_len, float *out, rm_mie_error_detail *detail);
int32_t rm_mie_phase_function_ratio(rm_ratio x, rm_mie_complex m, rm_ratio mu, rm_mie_complex *work, size_t work_len, double *out, rm_mie_error_detail *detail);
int32_t rm_mie_phase_function_i64(int64_t x, rm_mie_complex m, int64_t mu, rm_mie_complex *work, size_t work_len, double *out, rm_mie_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` | 1 (no unit) | dimensionless size parameter | finite, from `2^-20` to `1e4`, inclusive. |
| `m` | `rm_mie_complex` | 1 (no unit) | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000. |
| `mu` | `double` | 1 (no unit) | dimensionless cosine of the scattering angle | finite, from -1 to 1, inclusive. |
| `work` | `rm_mie_complex *` | 1 (no unit) | writable array of complex temporary values | at least `rm_mie_work_len(x)` elements; initial values do not matter. |
| `work_len` | `size_t` | elements | Number of elements available at `work`. | Must meet its array limit. |
| `out` | `double *` | as result | Required pointer to the result described below. Read it only after code 0. | Non-null; valid for one writable result. |
| `detail` | `rm_mie_error_detail *` | none | Optional pointer to caller-owned error detail. Null requests no detail. Success clears all fields. | Null, or valid for one writable detail struct. |

**Result:** Phase function in sr^-1, with integral 1 over all directions for unpolarized incident light. The return type is `int32_t`: 0 means success. `*out` is a `double` value. The `_f32` version uses float values and `rm_mie_complex_f32`; counts remain `size_t`.

**Errors:** `RM_MIE_INVALID_INPUT`: correct each input that breaks the limits in the table. `RM_MIE_NO_VALUE`: the calculation has no finite result; check the physical inputs and the model limits. Zero scattering makes the function undefined. `RM_MIE_NULL_POINTER`: supply every required pointer. `RM_MIE_PANIC` or `RM_MIE_UNKNOWN_ERROR`: report the failure with its detail. See [Errors](#errors).

**Example:**

```c
#include "ricemath_mie.h"
#include <stdio.h>
int main(void) {
    rm_mie_complex m = {1.33, 0.01 };
    rm_mie_complex work[64];
    double result = 0;
    int32_t code = rm_mie_phase_function(5, m, 0.5, work, 64, &result, NULL);
    if (code != 0) return 1;
    printf("%.10g\n", result);
    return 0;
}
```

```text
0.03557804956
```

**Method:** Divides angular intensity by the total scattering normalization.

### linear_polarization

**In plain words:** Tells you how strongly scattered light prefers one linear polarization direction. Use it for light that starts with no preferred polarization.

**Call:**

```c
int32_t rm_mie_linear_polarization(double x, rm_mie_complex m, double mu, rm_mie_complex *work, size_t work_len, double *out, rm_mie_error_detail *detail);
int32_t rm_mie_linear_polarization_f32(float x, rm_mie_complex_f32 m, float mu, rm_mie_complex_f32 *work, size_t work_len, float *out, rm_mie_error_detail *detail);
int32_t rm_mie_linear_polarization_ratio(rm_ratio x, rm_mie_complex m, rm_ratio mu, rm_mie_complex *work, size_t work_len, double *out, rm_mie_error_detail *detail);
int32_t rm_mie_linear_polarization_i64(int64_t x, rm_mie_complex m, int64_t mu, rm_mie_complex *work, size_t work_len, double *out, rm_mie_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` | 1 (no unit) | dimensionless size parameter | finite, from `2^-20` to `1e4`, inclusive. |
| `m` | `rm_mie_complex` | 1 (no unit) | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000. |
| `mu` | `double` | 1 (no unit) | dimensionless cosine of the scattering angle | finite, from -1 to 1, inclusive. |
| `work` | `rm_mie_complex *` | 1 (no unit) | writable array of complex temporary values | at least `rm_mie_work_len(x)` elements; initial values do not matter. |
| `work_len` | `size_t` | elements | Number of elements available at `work`. | Must meet its array limit. |
| `out` | `double *` | as result | Required pointer to the result described below. Read it only after code 0. | Non-null; valid for one writable result. |
| `detail` | `rm_mie_error_detail *` | none | Optional pointer to caller-owned error detail. Null requests no detail. Success clears all fields. | Null, or valid for one writable detail struct. |

**Result:** Dimensionless degree of linear polarization; positive values prefer the direction perpendicular to the scattering plane. The return type is `int32_t`: 0 means success. `*out` is a `double` value. The `_f32` version uses float values and `rm_mie_complex_f32`; counts remain `size_t`.

**Errors:** `RM_MIE_INVALID_INPUT`: correct each input that breaks the limits in the table. `RM_MIE_NO_VALUE`: the calculation has no finite result; check the physical inputs and the model limits. Zero intensity makes polarization undefined. `RM_MIE_NULL_POINTER`: supply every required pointer. `RM_MIE_PANIC` or `RM_MIE_UNKNOWN_ERROR`: report the failure with its detail. See [Errors](#errors).

**Example:**

```c
#include "ricemath_mie.h"
#include <stdio.h>
int main(void) {
    rm_mie_complex m = {1.33, 0.01 };
    rm_mie_complex work[64];
    double result = 0;
    int32_t code = rm_mie_linear_polarization(5, m, 0.5, work, 64, &result, NULL);
    if (code != 0) return 1;
    printf("%.10g\n", result);
    return 0;
}
```

```text
0.1774150676
```

**Method:** Divides the difference of the S1 and S2 intensities by their sum.

### henyey_greenstein_phase

**In plain words:** Gives a simple estimate of the chance of scattering in a direction. Use it when you know the forward bias but do not need the full sphere calculation.

**Call:**

```c
int32_t rm_mie_henyey_greenstein_phase(double g, double mu, double *out, rm_mie_error_detail *detail);
int32_t rm_mie_henyey_greenstein_phase_f32(float g, float mu, float *out, rm_mie_error_detail *detail);
int32_t rm_mie_henyey_greenstein_phase_ratio(rm_ratio g, rm_ratio mu, double *out, rm_mie_error_detail *detail);
int32_t rm_mie_henyey_greenstein_phase_i64(int64_t g, int64_t mu, double *out, rm_mie_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `g` | `double` | 1 (no unit) | dimensionless forward bias | finite and strictly between -1 and 1. |
| `mu` | `double` | 1 (no unit) | dimensionless cosine of the scattering angle | finite, from -1 to 1, inclusive. |
| `out` | `double *` | as result | Required pointer to the result described below. Read it only after code 0. | Non-null; valid for one writable result. |
| `detail` | `rm_mie_error_detail *` | none | Optional pointer to caller-owned error detail. Null requests no detail. Success clears all fields. | Null, or valid for one writable detail struct. |

**Result:** Phase function in sr^-1, with integral 1 over all directions. The return type is `int32_t`: 0 means success. `*out` is a `double` value. The `_f32` version uses float values and `rm_mie_complex_f32`; counts remain `size_t`.

**Errors:** `RM_MIE_INVALID_INPUT`: correct each input that breaks the limits in the table. `RM_MIE_NO_VALUE`: the calculation has no finite result; check the physical inputs and the model limits. `RM_MIE_NULL_POINTER`: supply every required pointer. `RM_MIE_PANIC` or `RM_MIE_UNKNOWN_ERROR`: report the failure with its detail. See [Errors](#errors).

**Example:**

```c
#include "ricemath_mie.h"
#include <stdio.h>
int main(void) {
    double result = 0;
    int32_t code = rm_mie_henyey_greenstein_phase(0.7, 0.5, &result, NULL);
    if (code != 0) return 1;
    printf("%.10g\n", result);
    return 0;
}
```

```text
0.05779891356
```

**Method:** Evaluates the Henyey-Greenstein expression.

### henyey_greenstein_sample

**In plain words:** Chooses a scattering direction from a random number and a forward bias. Use it to follow light through many scattering events.

**Call:**

```c
int32_t rm_mie_henyey_greenstein_sample(double g, double u, double *out, rm_mie_error_detail *detail);
int32_t rm_mie_henyey_greenstein_sample_f32(float g, float u, float *out, rm_mie_error_detail *detail);
int32_t rm_mie_henyey_greenstein_sample_ratio(rm_ratio g, rm_ratio u, double *out, rm_mie_error_detail *detail);
int32_t rm_mie_henyey_greenstein_sample_i64(int64_t g, int64_t u, double *out, rm_mie_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `g` | `double` | 1 (no unit) | dimensionless forward bias | finite and strictly between -1 and 1. |
| `u` | `double` | 1 (no unit) | dimensionless uniform sample | finite, from 0 to 1, inclusive. |
| `out` | `double *` | as result | Required pointer to the result described below. Read it only after code 0. | Non-null; valid for one writable result. |
| `detail` | `rm_mie_error_detail *` | none | Optional pointer to caller-owned error detail. Null requests no detail. Success clears all fields. | Null, or valid for one writable detail struct. |

**Result:** Dimensionless scattering-angle cosine; sample a separate uniform azimuth to obtain a full direction. The return type is `int32_t`: 0 means success. `*out` is a `double` value. The `_f32` version uses float values and `rm_mie_complex_f32`; counts remain `size_t`.

**Errors:** `RM_MIE_INVALID_INPUT`: correct each input that breaks the limits in the table. `RM_MIE_NO_VALUE`: the calculation has no finite result; check the physical inputs and the model limits. `RM_MIE_NULL_POINTER`: supply every required pointer. `RM_MIE_PANIC` or `RM_MIE_UNKNOWN_ERROR`: report the failure with its detail. See [Errors](#errors).

**Example:**

```c
#include "ricemath_mie.h"
#include <stdio.h>
int main(void) {
    double result = 0;
    int32_t code = rm_mie_henyey_greenstein_sample(0.7, 0.25, &result, NULL);
    if (code != 0) return 1;
    printf("%.10g\n", result);
    return 0;
}
```

```text
0.624556213
```

**Method:** Inverts the cumulative Henyey-Greenstein distribution with a small-bias expansion when the bias modulus is below 0.001.

### rayleigh_phase

**In plain words:** Gives the relative chance of each direction for scattering by a very small sphere. Use it for light that starts with no preferred polarization.

**Call:**

```c
int32_t rm_mie_rayleigh_phase(double mu, double *out, rm_mie_error_detail *detail);
int32_t rm_mie_rayleigh_phase_f32(float mu, float *out, rm_mie_error_detail *detail);
int32_t rm_mie_rayleigh_phase_ratio(rm_ratio mu, double *out, rm_mie_error_detail *detail);
int32_t rm_mie_rayleigh_phase_i64(int64_t mu, double *out, rm_mie_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mu` | `double` | 1 (no unit) | dimensionless cosine of the scattering angle | finite, from -1 to 1, inclusive. |
| `out` | `double *` | as result | Required pointer to the result described below. Read it only after code 0. | Non-null; valid for one writable result. |
| `detail` | `rm_mie_error_detail *` | none | Optional pointer to caller-owned error detail. Null requests no detail. Success clears all fields. | Null, or valid for one writable detail struct. |

**Result:** Phase function in sr^-1, with integral 1 over all directions. The return type is `int32_t`: 0 means success. `*out` is a `double` value. The `_f32` version uses float values and `rm_mie_complex_f32`; counts remain `size_t`.

**Errors:** `RM_MIE_INVALID_INPUT`: correct each input that breaks the limits in the table. `RM_MIE_NO_VALUE`: the calculation has no finite result; check the physical inputs and the model limits. `RM_MIE_NULL_POINTER`: supply every required pointer. `RM_MIE_PANIC` or `RM_MIE_UNKNOWN_ERROR`: report the failure with its detail. See [Errors](#errors).

**Example:**

```c
#include "ricemath_mie.h"
#include <stdio.h>
int main(void) {
    double result = 0;
    int32_t code = rm_mie_rayleigh_phase(0.5, &result, NULL);
    if (code != 0) return 1;
    printf("%.10g\n", result);
    return 0;
}
```

```text
0.07460387957
```

**Method:** Evaluates the Rayleigh angular expression.

### rayleigh_phase_sample

**In plain words:** Chooses a scattering direction for a very small sphere from a random number. Use it to follow light through many small-particle scattering events.

**Call:**

```c
int32_t rm_mie_rayleigh_phase_sample(double u, double *out, rm_mie_error_detail *detail);
int32_t rm_mie_rayleigh_phase_sample_f32(float u, float *out, rm_mie_error_detail *detail);
int32_t rm_mie_rayleigh_phase_sample_ratio(rm_ratio u, double *out, rm_mie_error_detail *detail);
int32_t rm_mie_rayleigh_phase_sample_i64(int64_t u, double *out, rm_mie_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `u` | `double` | 1 (no unit) | dimensionless uniform sample | finite, from 0 to 1, inclusive. |
| `out` | `double *` | as result | Required pointer to the result described below. Read it only after code 0. | Non-null; valid for one writable result. |
| `detail` | `rm_mie_error_detail *` | none | Optional pointer to caller-owned error detail. Null requests no detail. Success clears all fields. | Null, or valid for one writable detail struct. |

**Result:** Dimensionless scattering-angle cosine; sample a separate uniform azimuth to obtain a full direction. The return type is `int32_t`: 0 means success. `*out` is a `double` value. The `_f32` version uses float values and `rm_mie_complex_f32`; counts remain `size_t`.

**Errors:** `RM_MIE_INVALID_INPUT`: correct each input that breaks the limits in the table. `RM_MIE_NO_VALUE`: the calculation has no finite result; check the physical inputs and the model limits. `RM_MIE_NULL_POINTER`: supply every required pointer. `RM_MIE_PANIC` or `RM_MIE_UNKNOWN_ERROR`: report the failure with its detail. See [Errors](#errors).

**Example:**

```c
#include "ricemath_mie.h"
#include <stdio.h>
int main(void) {
    double result = 0;
    int32_t code = rm_mie_rayleigh_phase_sample(0.25, &result, NULL);
    if (code != 0) return 1;
    printf("%.10g\n", result);
    return 0;
}
```

```text
-0.596071638
```

**Method:** Solves the cubic inverse of the cumulative Rayleigh distribution.

### rayleigh_q_sca

**In plain words:** Estimates how much light a very small sphere redirects. Use it when the sphere is much smaller than the wavelength.

**Call:**

```c
int32_t rm_mie_rayleigh_q_sca(double x, rm_mie_complex m, double *out, rm_mie_error_detail *detail);
int32_t rm_mie_rayleigh_q_sca_f32(float x, rm_mie_complex_f32 m, float *out, rm_mie_error_detail *detail);
int32_t rm_mie_rayleigh_q_sca_ratio(rm_ratio x, rm_mie_complex m, double *out, rm_mie_error_detail *detail);
int32_t rm_mie_rayleigh_q_sca_i64(int64_t x, rm_mie_complex m, double *out, rm_mie_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` | 1 (no unit) | dimensionless size parameter | finite and greater than 0; no upper input limit. |
| `m` | `rm_mie_complex` | 1 (no unit) | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000. |
| `out` | `double *` | as result | Required pointer to the result described below. Read it only after code 0. | Non-null; valid for one writable result. |
| `detail` | `rm_mie_error_detail *` | none | Optional pointer to caller-owned error detail. Null requests no detail. Success clears all fields. | Null, or valid for one writable detail struct. |

**Result:** Dimensionless scattering efficiency. Small-size validity is not checked. No work array is needed. The return type is `int32_t`: 0 means success. `*out` is a `double` value. The `_f32` version uses float values and `rm_mie_complex_f32`; counts remain `size_t`.

**Errors:** `RM_MIE_INVALID_INPUT`: correct each input that breaks the limits in the table. `RM_MIE_NO_VALUE`: the calculation has no finite result; check the physical inputs and the model limits. A zero denominator in the small-sphere response also gives no value. `RM_MIE_NULL_POINTER`: supply every required pointer. `RM_MIE_PANIC` or `RM_MIE_UNKNOWN_ERROR`: report the failure with its detail. See [Errors](#errors).

**Example:**

```c
#include "ricemath_mie.h"
#include <stdio.h>
int main(void) {
    rm_mie_complex m = {1.33, 0.01 };
    double result = 0;
    int32_t code = rm_mie_rayleigh_q_sca(0.05, m, &result, NULL);
    if (code != 0) return 1;
    printf("%.10g\n", result);
    return 0;
}
```

```text
6.943321468e-07
```

**Method:** Uses the Rayleigh dipole expression.

### rayleigh_q_abs

**In plain words:** Estimates how much light energy a very small sphere takes in. Use it to estimate heating in the small-sphere limit.

**Call:**

```c
int32_t rm_mie_rayleigh_q_abs(double x, rm_mie_complex m, double *out, rm_mie_error_detail *detail);
int32_t rm_mie_rayleigh_q_abs_f32(float x, rm_mie_complex_f32 m, float *out, rm_mie_error_detail *detail);
int32_t rm_mie_rayleigh_q_abs_ratio(rm_ratio x, rm_mie_complex m, double *out, rm_mie_error_detail *detail);
int32_t rm_mie_rayleigh_q_abs_i64(int64_t x, rm_mie_complex m, double *out, rm_mie_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` | 1 (no unit) | dimensionless size parameter | finite and greater than 0; no upper input limit. |
| `m` | `rm_mie_complex` | 1 (no unit) | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000. |
| `out` | `double *` | as result | Required pointer to the result described below. Read it only after code 0. | Non-null; valid for one writable result. |
| `detail` | `rm_mie_error_detail *` | none | Optional pointer to caller-owned error detail. Null requests no detail. Success clears all fields. | Null, or valid for one writable detail struct. |

**Result:** Dimensionless absorption efficiency. Small-size validity is not checked. No work array is needed. The return type is `int32_t`: 0 means success. `*out` is a `double` value. The `_f32` version uses float values and `rm_mie_complex_f32`; counts remain `size_t`.

**Errors:** `RM_MIE_INVALID_INPUT`: correct each input that breaks the limits in the table. `RM_MIE_NO_VALUE`: the calculation has no finite result; check the physical inputs and the model limits. A zero denominator in the small-sphere response also gives no value. `RM_MIE_NULL_POINTER`: supply every required pointer. `RM_MIE_PANIC` or `RM_MIE_UNKNOWN_ERROR`: report the failure with its detail. See [Errors](#errors).

**Example:**

```c
#include "ricemath_mie.h"
#include <stdio.h>
int main(void) {
    rm_mie_complex m = {1.33, 0.01 };
    double result = 0;
    int32_t code = rm_mie_rayleigh_q_abs(0.05, m, &result, NULL);
    if (code != 0) return 1;
    printf("%.10g\n", result);
    return 0;
}
```

```text
0.00112358277
```

**Method:** Uses the imaginary part of the Rayleigh dipole response.

### rayleigh_q_ext

**In plain words:** Estimates how much light a very small sphere removes from a beam. Use it when a small-sphere estimate is sufficient.

**Call:**

```c
int32_t rm_mie_rayleigh_q_ext(double x, rm_mie_complex m, double *out, rm_mie_error_detail *detail);
int32_t rm_mie_rayleigh_q_ext_f32(float x, rm_mie_complex_f32 m, float *out, rm_mie_error_detail *detail);
int32_t rm_mie_rayleigh_q_ext_ratio(rm_ratio x, rm_mie_complex m, double *out, rm_mie_error_detail *detail);
int32_t rm_mie_rayleigh_q_ext_i64(int64_t x, rm_mie_complex m, double *out, rm_mie_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` | 1 (no unit) | dimensionless size parameter | finite and greater than 0; no upper input limit. |
| `m` | `rm_mie_complex` | 1 (no unit) | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000. |
| `out` | `double *` | as result | Required pointer to the result described below. Read it only after code 0. | Non-null; valid for one writable result. |
| `detail` | `rm_mie_error_detail *` | none | Optional pointer to caller-owned error detail. Null requests no detail. Success clears all fields. | Null, or valid for one writable detail struct. |

**Result:** Dimensionless extinction efficiency. Small-size validity is not checked. No work array is needed. The return type is `int32_t`: 0 means success. `*out` is a `double` value. The `_f32` version uses float values and `rm_mie_complex_f32`; counts remain `size_t`.

**Errors:** `RM_MIE_INVALID_INPUT`: correct each input that breaks the limits in the table. `RM_MIE_NO_VALUE`: the calculation has no finite result; check the physical inputs and the model limits. A zero denominator in the small-sphere response also gives no value. `RM_MIE_NULL_POINTER`: supply every required pointer. `RM_MIE_PANIC` or `RM_MIE_UNKNOWN_ERROR`: report the failure with its detail. See [Errors](#errors).

**Example:**

```c
#include "ricemath_mie.h"
#include <stdio.h>
int main(void) {
    rm_mie_complex m = {1.33, 0.01 };
    double result = 0;
    int32_t code = rm_mie_rayleigh_q_ext(0.05, m, &result, NULL);
    if (code != 0) return 1;
    printf("%.10g\n", result);
    return 0;
}
```

```text
0.001124277102
```

**Method:** Adds the Rayleigh scattering and absorption expressions.

### rayleigh_q_back

**In plain words:** Estimates how much light a very small sphere returns toward its source. Use it for a simple return-signal calculation.

**Call:**

```c
int32_t rm_mie_rayleigh_q_back(double x, rm_mie_complex m, double *out, rm_mie_error_detail *detail);
int32_t rm_mie_rayleigh_q_back_f32(float x, rm_mie_complex_f32 m, float *out, rm_mie_error_detail *detail);
int32_t rm_mie_rayleigh_q_back_ratio(rm_ratio x, rm_mie_complex m, double *out, rm_mie_error_detail *detail);
int32_t rm_mie_rayleigh_q_back_i64(int64_t x, rm_mie_complex m, double *out, rm_mie_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` | 1 (no unit) | dimensionless size parameter | finite and greater than 0; no upper input limit. |
| `m` | `rm_mie_complex` | 1 (no unit) | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000. |
| `out` | `double *` | as result | Required pointer to the result described below. Read it only after code 0. | Non-null; valid for one writable result. |
| `detail` | `rm_mie_error_detail *` | none | Optional pointer to caller-owned error detail. Null requests no detail. Success clears all fields. | Null, or valid for one writable detail struct. |

**Result:** Dimensionless backscattering efficiency with the same convention as q_back. Small-size validity is not checked. No work array is needed. The return type is `int32_t`: 0 means success. `*out` is a `double` value. The `_f32` version uses float values and `rm_mie_complex_f32`; counts remain `size_t`.

**Errors:** `RM_MIE_INVALID_INPUT`: correct each input that breaks the limits in the table. `RM_MIE_NO_VALUE`: the calculation has no finite result; check the physical inputs and the model limits. A zero denominator in the small-sphere response also gives no value. `RM_MIE_NULL_POINTER`: supply every required pointer. `RM_MIE_PANIC` or `RM_MIE_UNKNOWN_ERROR`: report the failure with its detail. See [Errors](#errors).

**Example:**

```c
#include "ricemath_mie.h"
#include <stdio.h>
int main(void) {
    rm_mie_complex m = {1.33, 0.01 };
    double result = 0;
    int32_t code = rm_mie_rayleigh_q_back(0.05, m, &result, NULL);
    if (code != 0) return 1;
    printf("%.10g\n", result);
    return 0;
}
```

```text
1.04149822e-06
```

**Method:** Uses the backward Rayleigh dipole expression.

### rayleigh_q_ext_second_order

**In plain words:** Estimates beam loss with a correction to the simplest small-sphere model. Use it when you need that extra small-size correction.

**Call:**

```c
int32_t rm_mie_rayleigh_q_ext_second_order(double x, rm_mie_complex m, double *out, rm_mie_error_detail *detail);
int32_t rm_mie_rayleigh_q_ext_second_order_f32(float x, rm_mie_complex_f32 m, float *out, rm_mie_error_detail *detail);
int32_t rm_mie_rayleigh_q_ext_second_order_ratio(rm_ratio x, rm_mie_complex m, double *out, rm_mie_error_detail *detail);
int32_t rm_mie_rayleigh_q_ext_second_order_i64(int64_t x, rm_mie_complex m, double *out, rm_mie_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` | 1 (no unit) | dimensionless size parameter | finite and greater than 0; no upper input limit. |
| `m` | `rm_mie_complex` | 1 (no unit) | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000. |
| `out` | `double *` | as result | Required pointer to the result described below. Read it only after code 0. | Non-null; valid for one writable result. |
| `detail` | `rm_mie_error_detail *` | none | Optional pointer to caller-owned error detail. Null requests no detail. Success clears all fields. | Null, or valid for one writable detail struct. |

**Result:** Dimensionless corrected extinction efficiency. Small-size validity is not checked. No work array is needed. The return type is `int32_t`: 0 means success. `*out` is a `double` value. The `_f32` version uses float values and `rm_mie_complex_f32`; counts remain `size_t`.

**Errors:** `RM_MIE_INVALID_INPUT`: correct each input that breaks the limits in the table. `RM_MIE_NO_VALUE`: the calculation has no finite result; check the physical inputs and the model limits. A zero denominator in the small-sphere response also gives no value. `RM_MIE_NULL_POINTER`: supply every required pointer. `RM_MIE_PANIC` or `RM_MIE_UNKNOWN_ERROR`: report the failure with its detail. See [Errors](#errors).

**Example:**

```c
#include "ricemath_mie.h"
#include <stdio.h>
int main(void) {
    rm_mie_complex m = {1.33, 0.01 };
    double result = 0;
    int32_t code = rm_mie_rayleigh_q_ext_second_order(0.05, m, &result, NULL);
    if (code != 0) return 1;
    printf("%.10g\n", result);
    return 0;
}
```

```text
0.001125333874
```

**Method:** Applies the second-order Rayleigh extinction expression.

### anomalous_diffraction_q_ext

**In plain words:** Estimates how much light a large sphere removes from the beam. Use it when the particle index is close to the medium index.

**Call:**

```c
int32_t rm_mie_anomalous_diffraction_q_ext(double x, rm_mie_complex m, double *out, rm_mie_error_detail *detail);
int32_t rm_mie_anomalous_diffraction_q_ext_f32(float x, rm_mie_complex_f32 m, float *out, rm_mie_error_detail *detail);
int32_t rm_mie_anomalous_diffraction_q_ext_ratio(rm_ratio x, rm_mie_complex m, double *out, rm_mie_error_detail *detail);
int32_t rm_mie_anomalous_diffraction_q_ext_i64(int64_t x, rm_mie_complex m, double *out, rm_mie_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` | 1 (no unit) | dimensionless size parameter | finite and greater than 0; no upper input limit. |
| `m` | `rm_mie_complex` | 1 (no unit) | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000. |
| `out` | `double *` | as result | Required pointer to the result described below. Read it only after code 0. | Non-null; valid for one writable result. |
| `detail` | `rm_mie_error_detail *` | none | Optional pointer to caller-owned error detail. Null requests no detail. Success clears all fields. | Null, or valid for one writable detail struct. |

**Result:** Dimensionless efficiency. The approximation needs x much greater than 1 and an index close to 1; these conditions are not checked. The return type is `int32_t`: 0 means success. `*out` is a `double` value. The `_f32` version uses float values and `rm_mie_complex_f32`; counts remain `size_t`.

**Errors:** `RM_MIE_INVALID_INPUT`: correct each input that breaks the limits in the table. `RM_MIE_NO_VALUE`: the calculation has no finite result; check the physical inputs and the model limits. `RM_MIE_NULL_POINTER`: supply every required pointer. `RM_MIE_PANIC` or `RM_MIE_UNKNOWN_ERROR`: report the failure with its detail. See [Errors](#errors).

**Example:**

```c
#include "ricemath_mie.h"
#include <stdio.h>
int main(void) {
    rm_mie_complex m = {1.01, 0.001 };
    double result = 0;
    int32_t code = rm_mie_anomalous_diffraction_q_ext(100, m, &result, NULL);
    if (code != 0) return 1;
    printf("%.10g\n", result);
    return 0;
}
```

```text
1.613526459
```

**Method:** Evaluates the anomalous diffraction expression with a series near zero.

### anomalous_diffraction_q_abs

**In plain words:** Estimates how much light a large sphere takes in. Use it when the particle index is close to the medium index.

**Call:**

```c
int32_t rm_mie_anomalous_diffraction_q_abs(double x, rm_mie_complex m, double *out, rm_mie_error_detail *detail);
int32_t rm_mie_anomalous_diffraction_q_abs_f32(float x, rm_mie_complex_f32 m, float *out, rm_mie_error_detail *detail);
int32_t rm_mie_anomalous_diffraction_q_abs_ratio(rm_ratio x, rm_mie_complex m, double *out, rm_mie_error_detail *detail);
int32_t rm_mie_anomalous_diffraction_q_abs_i64(int64_t x, rm_mie_complex m, double *out, rm_mie_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` | 1 (no unit) | dimensionless size parameter | finite and greater than 0; no upper input limit. |
| `m` | `rm_mie_complex` | 1 (no unit) | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000. |
| `out` | `double *` | as result | Required pointer to the result described below. Read it only after code 0. | Non-null; valid for one writable result. |
| `detail` | `rm_mie_error_detail *` | none | Optional pointer to caller-owned error detail. Null requests no detail. Success clears all fields. | Null, or valid for one writable detail struct. |

**Result:** Dimensionless efficiency. The approximation needs x much greater than 1 and an index close to 1; these conditions are not checked. The return type is `int32_t`: 0 means success. `*out` is a `double` value. The `_f32` version uses float values and `rm_mie_complex_f32`; counts remain `size_t`.

**Errors:** `RM_MIE_INVALID_INPUT`: correct each input that breaks the limits in the table. `RM_MIE_NO_VALUE`: the calculation has no finite result; check the physical inputs and the model limits. `RM_MIE_NULL_POINTER`: supply every required pointer. `RM_MIE_PANIC` or `RM_MIE_UNKNOWN_ERROR`: report the failure with its detail. See [Errors](#errors).

**Example:**

```c
#include "ricemath_mie.h"
#include <stdio.h>
int main(void) {
    rm_mie_complex m = {1.01, 0.001 };
    double result = 0;
    int32_t code = rm_mie_anomalous_diffraction_q_abs(100, m, &result, NULL);
    if (code != 0) return 1;
    printf("%.10g\n", result);
    return 0;
}
```

```text
0.2306008056
```

**Method:** Evaluates the anomalous diffraction expression with a series near zero.

### size_parameter

**In plain words:** Compares the particle size with the light wavelength in its surroundings. Use it to turn measured lengths into the input for scattering functions.

**Call:**

```c
int32_t rm_mie_size_parameter(double radius, double wavelength, double n_medium, double *out, rm_mie_error_detail *detail);
int32_t rm_mie_size_parameter_f32(float radius, float wavelength, float n_medium, float *out, rm_mie_error_detail *detail);
int32_t rm_mie_size_parameter_ratio(rm_ratio radius, rm_ratio wavelength, rm_ratio n_medium, double *out, rm_mie_error_detail *detail);
int32_t rm_mie_size_parameter_i64(int64_t radius, int64_t wavelength, int64_t n_medium, double *out, rm_mie_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `radius` | `double` | length | particle radius in your chosen length unit | finite and greater than 0. |
| `wavelength` | `double` | length | vacuum wavelength in the same length unit as radius | finite and greater than 0. |
| `n_medium` | `double` | 1 (no unit) | dimensionless real index of the surrounding medium | finite and greater than 0. |
| `out` | `double *` | as result | Required pointer to the result described below. Read it only after code 0. | Non-null; valid for one writable result. |
| `detail` | `rm_mie_error_detail *` | none | Optional pointer to caller-owned error detail. Null requests no detail. Success clears all fields. | Null, or valid for one writable detail struct. |

**Result:** Dimensionless size parameter; the result is not restricted to the Mie input range. The return type is `int32_t`: 0 means success. `*out` is a `double` value. The `_f32` version uses float values and `rm_mie_complex_f32`; counts remain `size_t`.

**Errors:** `RM_MIE_INVALID_INPUT`: correct each input that breaks the limits in the table. `RM_MIE_NO_VALUE`: the calculation has no finite result; check the physical inputs and the model limits. `RM_MIE_NULL_POINTER`: supply every required pointer. `RM_MIE_PANIC` or `RM_MIE_UNKNOWN_ERROR`: report the failure with its detail. See [Errors](#errors).

**Example:**

```c
#include "ricemath_mie.h"
#include <stdio.h>
int main(void) {
    double result = 0;
    int32_t code = rm_mie_size_parameter(0.5, 0.55, 1, &result, NULL);
    if (code != 0) return 1;
    printf("%.10g\n", result);
    return 0;
}
```

```text
5.711986643
```

**Method:** Multiplies radius by two pi and medium index, then divides by vacuum wavelength.

### relative_index

**In plain words:** Compares the optical material of the particle with its surroundings. Use it before a scattering call when you have the particle and medium indices.

**Call:**

```c
int32_t rm_mie_relative_index(rm_mie_complex m, double n_medium, rm_mie_complex *out, rm_mie_error_detail *detail);
int32_t rm_mie_relative_index_f32(rm_mie_complex_f32 m, float n_medium, rm_mie_complex_f32 *out, rm_mie_error_detail *detail);
int32_t rm_mie_relative_index_ratio(rm_mie_complex m, rm_ratio n_medium, rm_mie_complex *out, rm_mie_error_detail *detail);
int32_t rm_mie_relative_index_i64(rm_mie_complex m, int64_t n_medium, rm_mie_complex *out, rm_mie_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | `rm_mie_complex` | 1 (no unit) | dimensionless particle complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000. |
| `n_medium` | `double` | 1 (no unit) | dimensionless real index of the surrounding medium | finite and greater than 0. |
| `out` | `rm_mie_complex *` | as result | Required pointer to the result described below. Read it only after code 0. | Non-null; valid for one writable result. |
| `detail` | `rm_mie_error_detail *` | none | Optional pointer to caller-owned error detail. Null requests no detail. Success clears all fields. | Null, or valid for one writable detail struct. |

**Result:** Dimensionless complex relative index; its modulus is not capped, so check its range before a Mie call. The return type is `int32_t`: 0 means success. `*out` is an `rm_mie_complex` value. Its `re` and `im` fields have the stated unit; `_f32` uses float fields. The `_f32` version uses float values and `rm_mie_complex_f32`; counts remain `size_t`.

**Errors:** `RM_MIE_INVALID_INPUT`: correct each input that breaks the limits in the table. `RM_MIE_NO_VALUE`: the calculation has no finite result; check the physical inputs and the model limits. `RM_MIE_NULL_POINTER`: supply every required pointer. `RM_MIE_PANIC` or `RM_MIE_UNKNOWN_ERROR`: report the failure with its detail. See [Errors](#errors).

**Example:**

```c
#include "ricemath_mie.h"
#include <stdio.h>
int main(void) {
    rm_mie_complex m = {1.33, 0.01 };
    rm_mie_complex result = {0, 0};
    int32_t code = rm_mie_relative_index(m, 1, &result, NULL);
    if (code != 0) return 1;
    printf("%.10g %.10g\n", result.re, result.im);
    return 0;
}
```

```text
1.33 0.01
```

**Method:** Divides each particle-index part by the real medium index.

### cross_section

**In plain words:** Turns an efficiency into an effective area. Use it to calculate how strongly one particle affects the light beam.

**Call:**

```c
int32_t rm_mie_cross_section(double q, double radius, double *out, rm_mie_error_detail *detail);
int32_t rm_mie_cross_section_f32(float q, float radius, float *out, rm_mie_error_detail *detail);
int32_t rm_mie_cross_section_ratio(rm_ratio q, rm_ratio radius, double *out, rm_mie_error_detail *detail);
int32_t rm_mie_cross_section_i64(int64_t q, int64_t radius, double *out, rm_mie_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `q` | `double` | 1 (no unit) | dimensionless efficiency | finite and at least 0. |
| `radius` | `double` | length | particle radius in your chosen length unit | finite and greater than 0. |
| `out` | `double *` | as result | Required pointer to the result described below. Read it only after code 0. | Non-null; valid for one writable result. |
| `detail` | `rm_mie_error_detail *` | none | Optional pointer to caller-owned error detail. Null requests no detail. Success clears all fields. | Null, or valid for one writable detail struct. |

**Result:** Effective area in your length unit squared. The return type is `int32_t`: 0 means success. `*out` is a `double` value. The `_f32` version uses float values and `rm_mie_complex_f32`; counts remain `size_t`.

**Errors:** `RM_MIE_INVALID_INPUT`: correct each input that breaks the limits in the table. `RM_MIE_NO_VALUE`: the calculation has no finite result; check the physical inputs and the model limits. `RM_MIE_NULL_POINTER`: supply every required pointer. `RM_MIE_PANIC` or `RM_MIE_UNKNOWN_ERROR`: report the failure with its detail. See [Errors](#errors).

**Example:**

```c
#include "ricemath_mie.h"
#include <stdio.h>
int main(void) {
    double result = 0;
    int32_t code = rm_mie_cross_section(2, 0.5, &result, NULL);
    if (code != 0) return 1;
    printf("%.10g\n", result);
    return 0;
}
```

```text
1.570796327
```

**Method:** Multiplies efficiency by the circular outline area.

### radius_from_size_parameter

**In plain words:** Tells you the particle radius for a chosen optical size. Use it when you know the wavelength and surrounding material.

**Call:**

```c
int32_t rm_mie_radius_from_size_parameter(double x, double wavelength, double n_medium, double *out, rm_mie_error_detail *detail);
int32_t rm_mie_radius_from_size_parameter_f32(float x, float wavelength, float n_medium, float *out, rm_mie_error_detail *detail);
int32_t rm_mie_radius_from_size_parameter_ratio(rm_ratio x, rm_ratio wavelength, rm_ratio n_medium, double *out, rm_mie_error_detail *detail);
int32_t rm_mie_radius_from_size_parameter_i64(int64_t x, int64_t wavelength, int64_t n_medium, double *out, rm_mie_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` | 1 (no unit) | dimensionless size parameter | finite and greater than 0; no upper input limit. |
| `wavelength` | `double` | length | vacuum wavelength in the same length unit as radius | finite and greater than 0. |
| `n_medium` | `double` | 1 (no unit) | dimensionless real index of the surrounding medium | finite and greater than 0. |
| `out` | `double *` | as result | Required pointer to the result described below. Read it only after code 0. | Non-null; valid for one writable result. |
| `detail` | `rm_mie_error_detail *` | none | Optional pointer to caller-owned error detail. Null requests no detail. Success clears all fields. | Null, or valid for one writable detail struct. |

**Result:** Radius in the wavelength length unit; no Mie size-range check is applied. The return type is `int32_t`: 0 means success. `*out` is a `double` value. The `_f32` version uses float values and `rm_mie_complex_f32`; counts remain `size_t`.

**Errors:** `RM_MIE_INVALID_INPUT`: correct each input that breaks the limits in the table. `RM_MIE_NO_VALUE`: the calculation has no finite result; check the physical inputs and the model limits. `RM_MIE_NULL_POINTER`: supply every required pointer. `RM_MIE_PANIC` or `RM_MIE_UNKNOWN_ERROR`: report the failure with its detail. See [Errors](#errors).

**Example:**

```c
#include "ricemath_mie.h"
#include <stdio.h>
int main(void) {
    double result = 0;
    int32_t code = rm_mie_radius_from_size_parameter(5, 0.55, 1, &result, NULL);
    if (code != 0) return 1;
    printf("%.10g\n", result);
    return 0;
}
```

```text
0.4376760935
```

**Method:** Inverts the size-parameter definition for radius.

### wavelength_from_size_parameter

**In plain words:** Tells you which vacuum wavelength gives a chosen optical size. Use it to choose light for a particle of known radius.

**Call:**

```c
int32_t rm_mie_wavelength_from_size_parameter(double x, double radius, double n_medium, double *out, rm_mie_error_detail *detail);
int32_t rm_mie_wavelength_from_size_parameter_f32(float x, float radius, float n_medium, float *out, rm_mie_error_detail *detail);
int32_t rm_mie_wavelength_from_size_parameter_ratio(rm_ratio x, rm_ratio radius, rm_ratio n_medium, double *out, rm_mie_error_detail *detail);
int32_t rm_mie_wavelength_from_size_parameter_i64(int64_t x, int64_t radius, int64_t n_medium, double *out, rm_mie_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` | 1 (no unit) | dimensionless size parameter | finite and greater than 0; no upper input limit. |
| `radius` | `double` | length | particle radius in your chosen length unit | finite and greater than 0. |
| `n_medium` | `double` | 1 (no unit) | dimensionless real index of the surrounding medium | finite and greater than 0. |
| `out` | `double *` | as result | Required pointer to the result described below. Read it only after code 0. | Non-null; valid for one writable result. |
| `detail` | `rm_mie_error_detail *` | none | Optional pointer to caller-owned error detail. Null requests no detail. Success clears all fields. | Null, or valid for one writable detail struct. |

**Result:** Vacuum wavelength in the radius length unit; no Mie size-range check is applied. The return type is `int32_t`: 0 means success. `*out` is a `double` value. The `_f32` version uses float values and `rm_mie_complex_f32`; counts remain `size_t`.

**Errors:** `RM_MIE_INVALID_INPUT`: correct each input that breaks the limits in the table. `RM_MIE_NO_VALUE`: the calculation has no finite result; check the physical inputs and the model limits. `RM_MIE_NULL_POINTER`: supply every required pointer. `RM_MIE_PANIC` or `RM_MIE_UNKNOWN_ERROR`: report the failure with its detail. See [Errors](#errors).

**Example:**

```c
#include "ricemath_mie.h"
#include <stdio.h>
int main(void) {
    double result = 0;
    int32_t code = rm_mie_wavelength_from_size_parameter(5, 0.5, 1, &result, NULL);
    if (code != 0) return 1;
    printf("%.10g\n", result);
    return 0;
}
```

```text
0.6283185307
```

**Method:** Inverts the size-parameter definition for wavelength.

### efficiency_from_cross_section

**In plain words:** Turns an effective area into an efficiency. Use it to compare results for particles with different radii.

**Call:**

```c
int32_t rm_mie_efficiency_from_cross_section(double c, double radius, double *out, rm_mie_error_detail *detail);
int32_t rm_mie_efficiency_from_cross_section_f32(float c, float radius, float *out, rm_mie_error_detail *detail);
int32_t rm_mie_efficiency_from_cross_section_ratio(rm_ratio c, rm_ratio radius, double *out, rm_mie_error_detail *detail);
int32_t rm_mie_efficiency_from_cross_section_i64(int64_t c, int64_t radius, double *out, rm_mie_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `c` | `double` | length² | cross section in the radius length unit squared | finite and at least 0. |
| `radius` | `double` | length | particle radius in your chosen length unit | finite and greater than 0. |
| `out` | `double *` | as result | Required pointer to the result described below. Read it only after code 0. | Non-null; valid for one writable result. |
| `detail` | `rm_mie_error_detail *` | none | Optional pointer to caller-owned error detail. Null requests no detail. Success clears all fields. | Null, or valid for one writable detail struct. |

**Result:** Dimensionless efficiency. The return type is `int32_t`: 0 means success. `*out` is a `double` value. The `_f32` version uses float values and `rm_mie_complex_f32`; counts remain `size_t`.

**Errors:** `RM_MIE_INVALID_INPUT`: correct each input that breaks the limits in the table. `RM_MIE_NO_VALUE`: the calculation has no finite result; check the physical inputs and the model limits. `RM_MIE_NULL_POINTER`: supply every required pointer. `RM_MIE_PANIC` or `RM_MIE_UNKNOWN_ERROR`: report the failure with its detail. See [Errors](#errors).

**Example:**

```c
#include "ricemath_mie.h"
#include <stdio.h>
int main(void) {
    double result = 0;
    int32_t code = rm_mie_efficiency_from_cross_section(1.5, 0.5, &result, NULL);
    if (code != 0) return 1;
    printf("%.10g\n", result);
    return 0;
}
```

```text
1.909859317
```

**Method:** Divides cross section by the circular outline area.

### mass_extinction_coefficient

**In plain words:** Tells you the beam loss per unit mass of particles. Use it when your particle amount is given as a mass.

**Call:**

```c
int32_t rm_mie_mass_extinction_coefficient(double q_ext, double radius, double density, double *out, rm_mie_error_detail *detail);
int32_t rm_mie_mass_extinction_coefficient_f32(float q_ext, float radius, float density, float *out, rm_mie_error_detail *detail);
int32_t rm_mie_mass_extinction_coefficient_ratio(rm_ratio q_ext, rm_ratio radius, rm_ratio density, rm_ratio *out, rm_mie_error_detail *detail);
int32_t rm_mie_mass_extinction_coefficient_i64(int64_t q_ext, int64_t radius, int64_t density, rm_ratio *out, rm_mie_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `q_ext` | `double` | 1 (no unit) | dimensionless extinction efficiency | finite and at least 0. |
| `radius` | `double` | length | particle radius in your chosen length unit | finite and greater than 0. |
| `density` | `double` | mass/length³ | particle material mass per volume in units consistent with radius | finite and greater than 0. |
| `out` | `double *` | as result | Required pointer to the result described below. Read it only after code 0. | Non-null; valid for one writable result. |
| `detail` | `rm_mie_error_detail *` | none | Optional pointer to caller-owned error detail. Null requests no detail. Success clears all fields. | Null, or valid for one writable detail struct. |

**Result:** Area per mass; metres and kg/m^3 give m^2/kg. The return type is `int32_t`: 0 means success. `*out` is a `double` value. The `_f32` version uses float values and `rm_mie_complex_f32`; counts remain `size_t`.

**Errors:** `RM_MIE_INVALID_INPUT`: correct each input that breaks the limits in the table. `RM_MIE_NO_VALUE`: the calculation has no finite result; check the physical inputs and the model limits. `RM_MIE_NULL_POINTER`: supply every required pointer. `RM_MIE_PANIC` or `RM_MIE_UNKNOWN_ERROR`: report the failure with its detail. See [Errors](#errors).

**Example:**

```c
#include "ricemath_mie.h"
#include <stdio.h>
int main(void) {
    double result = 0;
    int32_t code = rm_mie_mass_extinction_coefficient(2, 0.5, 1000, &result, NULL);
    if (code != 0) return 1;
    printf("%.10g\n", result);
    return 0;
}
```

```text
0.003
```

**Method:** Divides three times extinction efficiency by four times density and radius.

### error_kind

**In plain words:** Gets the kind from an error code. Use it before you decide how to handle a failed call.

**Call:**

```c
int32_t rm_mie_error_kind(int32_t code);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `code` | `int32_t` | none | A returned code. Unknown kinds are allowed. | No additional limit. |

**Result:** `int32_t`, no unit: the low 8 bits of the code.

**Errors:** None. This function has no detail pointer.

**Example:**

```c
#include "ricemath_mie.h"
#include <stdio.h>
int main(void) {
    printf("%d\n", (int)rm_mie_error_kind(257));
    return 0;
}
```

```text
1
```

**Method:** Masks the status code.

### error_kind_name

**In plain words:** Gets the name of an error kind. Use it to print a readable error.

**Call:**

```c
const char *rm_mie_error_kind_name(int32_t code);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `code` | `int32_t` | none | A returned code. Unknown kinds are allowed. | No additional limit. |

**Result:** `const char *`, no unit: a static zero-terminated UTF-8 string. Do not free or modify it. Unknown kinds give `"unknown"`.

**Errors:** None. This function has no detail pointer.

**Example:**

```c
#include "ricemath_mie.h"
#include <stdio.h>
int main(void) {
    printf("%s\n", rm_mie_error_kind_name(257));
    return 0;
}
```

```text
invalid_input
```

**Method:** Returns static library text.

### version

**In plain words:** Gets the library version. Use it to identify the library in your program.

**Call:**

```c
const char *rm_mie_version(void);
```

**Inputs:**

None.

**Result:** `const char *`, no unit: a static zero-terminated UTF-8 string. Do not free or modify it.

**Errors:** None. This function has no detail pointer.

**Example:**

```c
#include "ricemath_mie.h"
#include <stdio.h>
int main(void) {
    printf("%s\n", rm_mie_version());
    return 0;
}
```

```text
0.1.2
```

**Method:** Returns static library text.

## Errors

Code 0 (`RM_MIE_OK`) means success. Otherwise the code is
`kind + 256 * (k + 1)`, where `k` is the zero-based C argument position.
When no argument is named or its name has no C position, the code is `kind` alone.

| Kind | Constant | Name | Meaning |
|---|---|---|---|
| 0 | `RM_MIE_OK` | `ok` | Success |
| 1 | `RM_MIE_INVALID_INPUT` | `invalid_input` | Input outside its domain or a short buffer |
| 2 | `RM_MIE_NO_VALUE` | `no_value` | Valid inputs, no finite result |
| 3 | `RM_MIE_NULL_POINTER` | `null_pointer` | Required pointer is null |
| 4 | `RM_MIE_PANIC` | `panic` | Internal panic caught in the std build |
| 5 | `RM_MIE_UNKNOWN_ERROR` | `unknown_error` | Unrecognized Rust error variant |

`rm_mie_error_kind(code)` returns `code & 255`.
`rm_mie_error_kind_name(code)` returns the static C string in the table
(or `unknown` for an unrecognized kind). `rm_mie_version()` returns the library
version as a static, zero-terminated C string. Do not free either string.
The codes and struct layouts, including `rm_mie_error_detail`, are stable for
bindings of .NET, Java, Perl and Ada.

`out` is written only on success. Coefficient arrays can contain partial results after a failed calculation. Always check the code
before reading them. Null checks precede the core input checks, which follow the
Rust argument order. A std build catches unwinding panics and returns `RM_MIE_PANIC`;
no_std does not catch panics. No panic unwinds across the C boundary.
There is no shared mutable state or stored error record: separate buffers and
output locations allow concurrent calls.

Error detail fields

Every fallible call optionally writes a caller-owned `rm_mie_error_detail` last,
shared by both precisions. Null means no detail is requested. On success all fields
are zero; on error `code` equals the return code. Use one struct for each call in
progress, with no overlap with another argument or a work buffer. It is written
after outputs and panic handling; no error state is stored between calls.

The struct size is 208 bytes, with this layout:

| Field | C type | Byte offset |
|---|---|---|
| `code` | `int32_t` | 0 |
| `set` | `uint32_t` | 4 |
| `expected` | `uint64_t` | 8 |
| `found` | `uint64_t` | 16 |
| `index` | `uint64_t` | 24 |
| `expected_value` | `double` | 32 |
| `found_value` | `double` | 40 |
| `field` | `char[32]` | 48 |
| `reason` | `char[128]` | 80 |

`set` contains validity bits for numeric fields: `RM_MIE_DETAIL_EXPECTED` (1),
`RM_MIE_DETAIL_FOUND` (2), `RM_MIE_DETAIL_INDEX` (4),
`RM_MIE_DETAIL_EXPECTED_VALUE` (8), and `RM_MIE_DETAIL_FOUND_VALUE` (16).
No error of this version sets a number, so `set` is 0 and numeric fields are zero.
Read a numeric field only when its validity bit is set.

`field` gives the core argument name; the code gives the C argument position.
For a null pointer it names the C pointer; for an unnamed error it is empty.
`reason` is the core reason text, `the pointer is null`, or the panic text
`the library had an internal error`. Both strings are UTF-8, cut at a character
boundary to at most 31 or 127 bytes respectively, with a terminating zero.

## Number types

`rm_mie_<function>` uses f64 (`double`); `rm_mie_<function>_f32` uses f32 (`float`).
Each declaration lists the inputs first, then `out`, then `detail`.
An array has a pointer and an element count. Lengths and count outputs use `size_t`;
all fallible functions return an `int32_t` code. `out` points to one result.
`rm_mie_error_kind`, `rm_mie_error_kind_name` and `rm_mie_version` have no detail argument.

`rm_mie_complex` holds two consecutive
`double` fields, `re` at offset 0 and `im` at offset 8, size 16 bytes.
`rm_mie_complex_f32` has two `float` fields at offsets 0 and 4, size 8 bytes.
Complex inputs are passed by value; complex outputs use a pointer.

A work buffer needs at least `rm_mie_work_len(x)` complex elements, equal to
`2 * rm_mie_terms(x)` (obtain these counts through their `out` arguments).
Use the matching `_f32` count function for f32 calls. The buffer is scratch;
its contents after a call are unspecified. The library allocates nothing.
Give each concurrent call its own work buffer; a thread may reuse its buffer
between calls. `coefficients` instead takes two disjoint output arrays, each
with at least `terms(x)` elements, and returns the number of coefficients.

All non-null pointers must be aligned and valid for their stated extent.
Output and temporary arrays must be writable. Size and weight input arrays can be read-only.
Pointers are required even at length zero, except `detail`, which may be null.
Output arrays, work buffers, `out` and `detail` must not overlap one another.
The library checks null pointers and lengths; it cannot check pointer validity
or overlap. Do not give a length whose byte extent exceeds `isize::MAX`.

**Number forms:**

A function with a real input comes in four forms.

- `rm_mie_NAME` takes `double`. `rm_mie_NAME_f32` takes and gives `float`.
- `rm_mie_NAME_ratio` takes an `rm_ratio` for each real input. The type is
  `struct rm_ratio { int64_t num; int64_t den; }`: the number `num / den`. A `den` of 0 is an
  error. The library rounds each ratio one time to `double` and gives what the plain function gives.
  A function with an exact result, `rm_mie_mass_extinction_coefficient_ratio`, gives an `rm_ratio`.
  When that result does not fit in two `int64_t`, the call is an error (`RM_MIE_NO_VALUE`).
- `rm_mie_NAME_i64` takes an `int64_t` for each real input and gives what `_ratio` gives.
  Use it for whole numbers above 2^53. C changes an `int64_t` to `double` with no message, and it
  rounds such a number. The `_i64` form gives an error (`RM_MIE_INVALID_INPUT`) for a whole number
  that `double` cannot hold, for example 2^53 + 1. An `int32_t` goes into `_i64` with no loss.

A complex input stays an `rm_mie_complex`. The declarations are in the **Call** block of each function.

```c
#include "ricemath_mie.h"
#include <stdint.h>
#include <stdio.h>
int main(void) {
    rm_mie_error_detail detail;
    float single = 0;
    double plain = 0, exact_int = 0, too_big = 0;
    rm_ratio mass = {0, 1};
    rm_ratio half = {1, 2};
    rm_ratio index = {133, 100};
    rm_ratio q = {2, 1};
    rm_ratio radius = {1, 1000000};
    rm_ratio density = {1500, 1};
    int32_t code = rm_mie_size_parameter_f32(0.5f, 0.5f, 1.33f, &single, &detail);
    if (code != 0) return 1;
    printf("f32 %.5f\n", (double)single);
    code = rm_mie_size_parameter_ratio(half, half, index, &plain, &detail);
    if (code != 0) return 1;
    printf("ratio %.6f\n", plain);
    code = rm_mie_size_parameter_i64(1, 2, 1, &exact_int, &detail);
    if (code != 0) return 1;
    printf("i64 %.6f\n", exact_int);
    code = rm_mie_size_parameter_i64(9007199254740993, 1, 1, &too_big, &detail);
    printf("2^53+1 %d %s\n", (int)rm_mie_error_kind(code), detail.field);
    code = rm_mie_mass_extinction_coefficient_ratio(q, radius, density, &mass, &detail);
    if (code != 0) return 1;
    printf("exact %lld/%lld\n", (long long)mass.num, (long long)mass.den);
    return 0;
}
```

```text
f32 8.35664
ratio 8.356636
i64 3.141593
2^53+1 1 radius
exact 1000/1
```

These functions have no `_ratio` and `_i64` form in C: `rm_mie_mean_q_ext`, `rm_mie_mean_q_sca`
and `rm_mie_mean_q_abs` take arrays of real numbers, and the form needs a work array of `double`
that these calls do not have (the library allocates nothing). The functions for numbers with an
uncertainty (see below) and the functions that have no real input have no such form.

Input conventions:

For Mie series functions, `terms` and `work_len`, `x` must be finite and in
`[2^-20, 1e4]`. Rayleigh functions require finite `x > 0`; use these approximations
only in the small-sphere regime. Both parts of `m` must be finite and nonnegative,
with `0 < |m| <= 1000`. The time convention is `exp(-i omega t)`, so absorption
has a positive imaginary index. `mu = cos(theta)` must be finite and in `[-1, 1]`.

`radius`, vacuum `wavelength` and `n_medium` must be finite and positive;
`q` must be finite and nonnegative. Use the same length unit for radius and
wavelength. `relative_index` checks the particle index by the rule for `m`.
The physical helpers check finite results, but do not impose the Mie range
on the resulting size parameter or relative index.

## Accuracy

The core calculations were compared with reference values made at 50 decimal digits with mpmath.
They were also compared with SciPy and NumPy calculations and mathematical identities.
The [accuracy report](https://github.com/ricemath/ricemath-mie/blob/main/docs/validation-report.json) gives each function and precision.
The largest reported error is 3.597 units of the rounding scale, for single-precision extinction.
This scale is machine precision times a value scale that includes sensitivity to the inputs.
It is not a percentage error. Near a zero result, relative error can be large.
The bindings are checked against native results with equal bits in both precisions.
These checks measure numerical error. They do not measure the error of a small-sphere or large-sphere approximation.

The batch functions are available in the Rust library only.

## Release notes

Unreleased C interface: Build static and shared libraries from this checkout.
The interface provides single and double precision functions and caller-owned error detail.
Complex structs store the real part before the imaginary part.

See the [full release notes](https://github.com/ricemath/ricemath-mie/blob/main/CHANGELOG.d/_frame.md).

## Help

Report a problem or ask a question on the [issues page](https://github.com/ricemath/ricemath-mie/issues).

## Numbers with an uncertainty

Read more in [Numbers with an uncertainty](https://github.com/ricemath/ricemath-mie/blob/main/docs/guide/numbers-with-an-uncertainty.md).

The optional header `ricemath_mie_uncertain.h` adds a measured form of each plain call.
It includes `ricemath_mie.h`, which stays unchanged. The C archive holds both headers in `include/`.
A measured call takes each input as a pair `{value, std_dev}` and returns the result as
`{value, std_dev, note}`. Use `_f32_u` for `float` values.

`std_dev` is one standard deviation of the input or result. It has the same units as `value`
(a radius in micrometres has a `std_dev` in micrometres; a size parameter has none).
A `std_dev` of 0 means the input is exact. A negative, infinite or NaN `std_dev` is an error.

| Plain call | Measured call |
|---|---|
| `rm_mie_size_parameter(r, w, n, &x, &d)` | `rm_mie_size_parameter_u(r, w, n, &o, &d)` |
| `rm_mie_size_parameter_f32(r, w, n, &x, &d)` | `rm_mie_size_parameter_f32_u(r, w, n, &o, &d)` |
| `double x` | `rm_measured_out o` with `o.value`, `o.std_dev`, `o.note` |

How to check a result:

1. Read the status. A status other than 0 is an error: the output memory is unchanged and
   `rm_mie_error_kind(status)` names the reason. The new kinds are 6 `bad_std_dev`,
   7 `bad_correlation` and 8 `unavailable` (the only output has no value).
2. When the status is 0, read `note`. A `note` of 0 means nothing to report.
   Otherwise `note & 255` is the kind and `note >> 8` is the input position plus 1 (0 for none).
   `rm_mie_note_text(note)` gives a static text such as `near_limit: input 1`.
3. `near_limit` (kind 1): a corner or an input limit is within 2 standard deviations.
   The status is 0 and the value is valid, but the `std_dev` is less reliable.
4. `unavailable` (kind 2): one of several outputs has a jump. The status is 0, only that
   output has the note, and its `value` and `std_dev` are NaN. The other outputs are valid.

```c
#include "ricemath_mie_uncertain.h"
#include <stdio.h>
static void show(const char *label, int32_t status, double plain, rm_measured_out o) {
    if (status != 0) {
        printf("%s: error kind %d\n", label, (int)rm_mie_error_kind(status));
    } else if (o.note != 0) {
        printf("%s: note %s\n", label, rm_mie_note_text(o.note));
    } else {
        printf("%s: %.6f %.6f %.6f\n", label, plain, o.value, o.std_dev);
    }
}
int main(void) {
    rm_measured r = {0.5, 0.001};
    rm_measured w = {0.55, 0.001};
    rm_measured n = {1.33, 0.001};
    rm_measured_out o = {0.0, 0.0, 0};
    double plain = 0.0;
    int32_t status;
    rm_measured_complex_f32 m = {{1.5f, 3e37f}, {0.1f, 0.0f}};
    rm_measured_complex_out_f32 c;
    rm_measured_f32 n32 = {0.01f, 0.0f};
    rm_mie_size_parameter(r.value, w.value, n.value, &plain, NULL);
    status = rm_mie_size_parameter_u(r, w, n, &o, NULL);
    show("ordinary", status, plain, o);
    r.std_dev = 0.3;
    status = rm_mie_size_parameter_u(r, w, n, &o, NULL);
    show("warning", status, plain, o);
    r.std_dev = -1.0;
    status = rm_mie_size_parameter_u(r, w, n, &o, NULL);
    show("error", status, plain, o);
    c.re.note = 9;
    status = rm_mie_relative_index_f32_u(m, n32, &c, NULL);
    printf("unavailable: kind %d note %d\n", (int)rm_mie_error_kind(status), (int)c.re.note);
    return 0;
}
```

```text
ordinary: 7.596942 7.596942 0.021314
warning: note near_limit: input 1
error: error kind 6
unavailable: kind 8 note 9
```

The lower-level form works on arrays and returns the result, the `std_dev` and the gradient
at once. Each function has a `_propagate` form, for example
`rm_mie_size_parameter_propagate(values, std_devs, correlation, &value, &std_dev, &note, grad, &detail)`.
`correlation` is a row-major n by n array, or NULL for independent inputs. `grad` has one row per
output and one column per input, or NULL. The outputs are written only when the status is 0.

## Technical notes

**Forms with uncertainty that are not in this language yet**

| Name | Reason |
|---|---|
| `forward_amplitude_u` | Not exported; the C form comes with its own task. |
| `back_amplitude_u` | Not exported; the C form comes with its own task. |
| `q_ext_optical_theorem_u` | Not exported; the C form comes with its own task. |
| `amplitude_s1_u` | Not exported; the C form comes with its own task. |
| `amplitude_s2_u` | Not exported; the C form comes with its own task. |
| `asymmetry_u` | Not exported; the C form comes with its own task. |
| `q_pr_u` | Not exported; the C form comes with its own task. |
| `q_back_u` | Not exported; the C form comes with its own task. |
| `lidar_ratio_u` | Not exported; the C form comes with its own task. |
| `mean_q_ext_u` | Not exported; the C form comes with its own task. |
| `mean_q_sca_u` | Not exported; the C form comes with its own task. |
| `mean_q_abs_u` | Not exported; the C form comes with its own task. |
| `q_ext_u` | Not exported; the C form comes with its own task. |
| `q_sca_u` | Not exported; the C form comes with its own task. |
| `q_abs_u` | Not exported; the C form comes with its own task. |
| `single_scattering_albedo_u` | Not exported; the C form comes with its own task. |
| `mueller_s11_u` | Not exported; the C form comes with its own task. |
| `mueller_s12_u` | Not exported; the C form comes with its own task. |
| `mueller_s33_u` | Not exported; the C form comes with its own task. |
| `mueller_s34_u` | Not exported; the C form comes with its own task. |
| `phase_function_u` | Not exported; the C form comes with its own task. |
| `linear_polarization_u` | Not exported; the C form comes with its own task. |


The C layer calls the Rust core. It has no formulas of its own.
For a no_std static library, install the target first, then build:

```sh
cargo rustc --release -p ricemath-mie-capi --lib --crate-type staticlib --no-default-features --target thumbv7em-none-eabihf
```

The output is `target/thumbv7em-none-eabihf/release/libricemath_mie_capi.a`.
The C library supplies a panic handler on this target; it loops on panic.
Link it with the firmware's target toolchain and memory layout.

The header `capi/include/ricemath_mie.h` is generated by
`python3 -I tools/gen_capi.py`; the gate checks that it matches the exports.


Extended water-droplet example:

[The C99 example](https://github.com/ricemath/ricemath-mie/blob/main/capi/examples/example.c) models a water droplet with radius
0.5 and vacuum wavelength 0.55 micrometres, medium index 1 and particle index
1.33 + 0i. It checks its fixed work buffers, prints f64 and f32 results, and
prints the code, kind, kind name and detail field for an invalid size parameter.
The gate builds it with the static and shared libraries and compares both outputs
with the block below.

<!-- expected output of capi/examples/example.c -->
```text
size_parameter = 5.71198664289053
relative_index = 1.33 0
work_len = 46
q_ext = 3.92639210421455
q_sca = 3.92639210421455
q_abs = 0
asymmetry = 0.855569147269044
cross_section = 3.08378114742835
phase_function(-1) = 0.0102390345096381
phase_function(0) = 0.00750128811449071
phase_function(1) = 2.67545744925453
amplitude_s1(1) = 32.0263940431061 -7.14582038829476
q_ext_f32 = 3.92639
q_ext(2e4) = 257 1 invalid_input x
```

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-mie/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-mie/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
