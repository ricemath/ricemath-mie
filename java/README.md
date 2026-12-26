# ricemath-mie for Java

**Languages:** [Rust](https://github.com/ricemath/ricemath-mie/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-mie/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-mie/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-mie/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-mie/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-mie/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-mie/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-mie/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-mie/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-mie/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-mie/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-mie/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-mie/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-mie/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-mie/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-mie/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-mie/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-mie/blob/main/cobol/README.md)

This library calculates what happens when light meets a round particle.
It tells you how much light changes direction and how much the particle takes in.
The particle is a sphere of one material in a medium that does not absorb light.

## Install

You need Java 22 or later. The package is not on Maven Central yet.

Until then, build it from the source. Run these steps from a copy of this repository:

```sh
cargo build --release -p ricemath-mie-capi
mkdir classes
javac --release 22 -d classes java/src/main/java/com/ricemath/mie/*.java
jar --create --file ricemath-mie.jar -C classes .
```

Put `ricemath-mie.jar` on your class path. Name the C library with the system property
`-Dricemath.mie.lib=<full path of the file in target/release/>`. You can use the environment variable
`RICEMATH_MIE_LIB` instead.

When the package is on Maven Central, this command installs it. The jar from Maven Central holds the C library
for each platform, so there is no C library to install and no third-party Java package.

Maven:

```xml
<dependency>
  <groupId>com.ricemath</groupId>
  <artifactId>ricemath-mie</artifactId>
  <version>0.1.2</version>
</dependency>
```

Gradle:

```groovy
implementation 'com.ricemath:ricemath-mie:0.1.2'
```

Platforms in the jar (`native/<os>-<arch>/<file>`):

- `linux-x86_64` and `linux-aarch64` (`libricemath_mie_capi.so`)
- `macos-x86_64` and `macos-aarch64` (`libricemath_mie_capi.dylib`)
- `windows-x86_64` (`ricemath_mie_capi.dll`)

Run Java with `--enable-native-access=ALL-UNNAMED`.
The loader uses `-Dricemath.mie.lib`, then `RICEMATH_MIE_LIB`, then the jar file for your platform,
then the system library path (`java.library.path`).
It writes the jar file to a private temporary folder and removes it when the process ends.
On a platform that the jar does not hold, the error names the platform and the property `ricemath.mie.lib`.

## Quick start

Save this complete program as `Example.java`. Radius and wavelength use micrometres.

```java
import com.ricemath.mie.Mie;
import java.util.Locale;

public final class Example {
    public static void main(String[] args) {
        double x = Mie.sizeParameter(0.5, 0.55, 1.0);
        double q = Mie.qExt(x, new Mie.Complex(1.33, 0.0));
        System.out.printf(Locale.ROOT, "x = %.6f%n", x);
        System.out.printf(Locale.ROOT, "q_ext = %.6f%n", q);
        System.out.printf(Locale.ROOT, "cross_section = %.6f um^2%n", Mie.crossSection(q, 0.5));
    }
}
```

Compile and run it (use `;` instead of `:` on Windows):

```sh
javac --release 22 -cp ricemath-mie.jar Example.java
java --enable-native-access=ALL-UNNAMED -cp ricemath-mie.jar:. Example
```

Output:

```text
x = 5.711987
q_ext = 3.926392
cross_section = 3.083781 um^2
```

## Errors

A native failure throws the unchecked `MieException`. No calculation returns a status code.
`kind` is an enum: `INVALID_INPUT`, `NO_VALUE`, `NULL_POINTER`, `PANIC`, or `UNKNOWN_ERROR`.
`field` and `reason` explain the failure. `position` is the zero-based C argument position,
or -1 when absent. The fields `set`, `expected`, `found`, `index`, `expectedValue`, and
`foundValue` preserve all C error details. Bits 1, 2, 4, 8, and 16 of `set` mark those
five values as present, in that order. Counts and indices are Java `long` values.

```java
try {
    Mie.qExt(0.0, new Mie.Complex(1.33, 0.0));
} catch (com.ricemath.mie.MieException error) {
    System.out.println(error.kind + " " + error.field);
    System.out.println(error.reason);
}
```

Output:

```text
INVALID_INPUT x
must be finite and between 2^-20 and 1e4
```

## Functions

Call static methods on `Mie`. Each calculation has a `double` overload and a `float`
overload. Use `Mie.Complex` with double inputs and `Mie.ComplexF32` with float inputs.
These records have `re()` and `im()` accessors. Complex results are records too.
Counts return `long`. Arrays are `double[]` or `float[]` according to the overload.
For `coefficients` and `internalCoefficients`, pass two output arrays of at least
`2 * terms(x)` numbers. Real and imaginary parts alternate in each array.
The returned count is the number of complex values written, starting at order 1.
Array contents change only after a successful call. An odd output array length raises
`IllegalArgumentException`; a null array or complex input raises `NullPointerException`.
Means take `(xs, weights, m)`. Other method arguments follow the order shown below,
except that temporary work arrays are allocated for you.
All temporary native memory belongs to a confined Arena and is released before return.
Separate calls can run on separate threads; do not share mutable output arrays between calls.
There are no callbacks in this C header.

The Java methods cover every function in the C header. There are no C function omissions.
The generic Rust type operations below are not C functions:
Not in this language: Complex::new, Complex::real, Complex::conj, Complex::norm_sqr, Complex::abs, Complex::scale, Complex::is_finite, Float::from_f64, Float::to_f64, Float::abs, Float::min, Float::max, Float::sqrt, Float::cbrt, Float::sin, Float::cos, Float::hypot, Float::is_nan, Float::is_finite, rayleigh_q_sca_batch, rayleigh_q_abs_batch, rayleigh_q_ext_batch, batch_kernel, size_parameter_u, size_parameter_propagate, relative_index_u, relative_index_propagate, rayleigh_phase_u, rayleigh_phase_propagate, henyey_greenstein_phase_u, henyey_greenstein_phase_propagate, henyey_greenstein_sample_u, henyey_greenstein_sample_propagate, rayleigh_phase_sample_u, rayleigh_phase_sample_propagate, anomalous_diffraction_q_ext_u, anomalous_diffraction_q_ext_propagate, anomalous_diffraction_q_abs_u, anomalous_diffraction_q_abs_propagate, cross_section_u, cross_section_propagate, radius_from_size_parameter_u, radius_from_size_parameter_propagate, wavelength_from_size_parameter_u, wavelength_from_size_parameter_propagate, efficiency_from_cross_section_u, efficiency_from_cross_section_propagate, mass_extinction_coefficient_u, mass_extinction_coefficient_propagate, rayleigh_q_sca_u, rayleigh_q_sca_propagate, rayleigh_q_abs_u, rayleigh_q_abs_propagate, rayleigh_q_ext_u, rayleigh_q_ext_propagate, rayleigh_q_back_u, rayleigh_q_back_propagate, rayleigh_q_ext_second_order_u, rayleigh_q_ext_second_order_propagate

### terms

**In plain words:** Tells you how many wave contributions the calculation needs. Use it to size the two output slices for coefficients.

**Inputs:**

- `x`: dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.

**Result:** A Java `long` element count.

**It fails when:** The size parameter breaks its limit above.

**Method:** Rounds down `x + 8 cbrt(x) + 3`, calculated in `f64`.

### workLen

**In plain words:** Tells you how much temporary memory a full scattering calculation needs. Use it before you create a work slice.

**Inputs:**

- `x`: dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.

**Result:** A Java `long` count of complex elements, twice `terms(x)`.

**It fails when:** The size parameter breaks its limit above.

**Method:** Doubles the term count.

### coefficients

**In plain words:** Gives the separate wave contributions outside the particle. Use them when you need to build your own scattering calculation.

**Inputs:**

- `x`: dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.
- `a`, `b`: writable arrays of interleaved dimensionless real and imaginary parts; each needs at least `2 * terms(x)` numbers.

**Result:** The number of values written to each slice; order 1 starts at index 0. Extra elements stay unchanged. On failure, the Java output arrays stay unchanged.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

**Method:** Uses downward and upward recurrences for the Mie coefficients.

### internalCoefficients

**In plain words:** Gives the separate wave contributions inside the particle. Use them to study the light within the material.

**Inputs:**

- `x`: dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.
- `c`, `d`: writable arrays of interleaved dimensionless real and imaginary parts; each needs at least `2 * terms(x)` numbers.

**Result:** The number of values written to each slice, starting with order 1 at index 0. Extra elements stay unchanged. On failure, the Java output arrays stay unchanged.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite. A large imaginary part of the internal size can cause overflow.

**Method:** Uses logarithmic-derivative recurrences and internal-field ratios.

### qExt

**In plain words:** Tells you how much light the particle removes from the original beam. Use it to estimate the loss of light through a cloud of particles.

**Inputs:**

- `x`: dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.

**Result:** Dimensionless extinction efficiency.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

**Method:** Sums the real parts of the Mie coefficients.

### qSca

**In plain words:** Tells you how much light the particle sends into other directions. Use it to separate redirected light from light taken in by the particle.

**Inputs:**

- `x`: dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.

**Result:** Dimensionless scattering efficiency.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

**Method:** Sums squared moduli of the Mie coefficients.

### qAbs

**In plain words:** Tells you how much light energy the particle takes in. Use it to estimate heating by light.

**Inputs:**

- `x`: dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.

**Result:** Dimensionless absorption efficiency; rounding can give a small negative value for a nonabsorbing sphere.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

**Method:** Subtracts the scattering sum from the extinction sum.

### qBack

**In plain words:** Tells you how strongly the particle returns light toward its source. Use it for a sensor that receives light from the direction it sends it.

**Inputs:**

- `x`: dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.

**Result:** Dimensionless backscattering efficiency: four pi times the backward cross section per steradian, divided by the circular outline area.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

**Method:** Sums alternating Mie coefficient differences and takes the squared modulus.

### qPr

**In plain words:** Tells you how strongly light pushes the particle along the incoming beam. Use it to estimate force from light.

**Inputs:**

- `x`: dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.

**Result:** Dimensionless radiation pressure efficiency.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

**Method:** Combines extinction with the direction-weighted scattering sum.

### asymmetry

**In plain words:** Tells you whether scattered light mostly goes forward or backward. Use it when a model needs one number for the direction bias.

**Inputs:**

- `x`: dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.

**Result:** Dimensionless mean cosine of the scattering angle.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite. Zero scattering makes the mean undefined.

**Method:** Divides the direction-weighted scattering sum by the scattering sum.

### lidarRatio

**In plain words:** Tells you how beam loss compares with the light returned to its source. Use it to interpret a laser return from particles.

**Inputs:**

- `x`: dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.

**Result:** Extinction cross section divided by the backward cross section per steradian, in sr.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite. Zero backward return makes the ratio undefined.

**Method:** Divides extinction by backscattering and multiplies by four pi.

### singleScatteringAlbedo

**In plain words:** Tells you what share of the removed light is redirected rather than taken in. Use it to distinguish reflective particles from absorbing particles.

**Inputs:**

- `x`: dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.

**Result:** Dimensionless scattering-to-extinction ratio, limited to [0, 1] after rounding.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite. Zero extinction or an index equal to the medium makes the ratio undefined.

**Method:** Divides the scattering sum by the extinction sum.

### meanQExt

**In plain words:** Tells you the mean efficiency for light removed from the beam by particles of different sizes. Use it when you have chosen sizes and their weights.

**Inputs:**

- `xs`: nonempty slice of dimensionless size parameters; each must be finite and meet the `x` limit of [2^-20, 1e4].
- `weights`: slice with the same length as `xs`; finite nonnegative weights in any one common unit.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.

**Result:** Dimensionless efficiency weighted by both the supplied weights and particle outline areas.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite. All weights are zero. The function does not choose points or estimate integration error.

**Method:** Sums efficiencies at the supplied quadrature points with area weights.

### meanQSca

**In plain words:** Tells you the mean efficiency for light redirected by particles of different sizes. Use it when you have chosen sizes and their weights.

**Inputs:**

- `xs`: nonempty slice of dimensionless size parameters; each must be finite and meet the `x` limit of [2^-20, 1e4].
- `weights`: slice with the same length as `xs`; finite nonnegative weights in any one common unit.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.

**Result:** Dimensionless efficiency weighted by both the supplied weights and particle outline areas.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite. All weights are zero. The function does not choose points or estimate integration error.

**Method:** Sums efficiencies at the supplied quadrature points with area weights.

### meanQAbs

**In plain words:** Tells you the mean efficiency for light taken in by particles of different sizes. Use it when you have chosen sizes and their weights.

**Inputs:**

- `xs`: nonempty slice of dimensionless size parameters; each must be finite and meet the `x` limit of [2^-20, 1e4].
- `weights`: slice with the same length as `xs`; finite nonnegative weights in any one common unit.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.

**Result:** Dimensionless efficiency weighted by both the supplied weights and particle outline areas.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite. All weights are zero. The function does not choose points or estimate integration error.

**Method:** Sums efficiencies at the supplied quadrature points with area weights.

### amplitudeS1

**In plain words:** Tells you the scattered wave strength and timing for light polarized perpendicular to the scattering plane. Use it at the direction you want to observe.

**Inputs:**

- `x`: dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.
- `mu`: dimensionless cosine of the scattering angle; finite, from -1 to 1, inclusive.

**Result:** A dimensionless complex amplitude.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

**Method:** Sums the angular Mie series with angular recurrences.

### amplitudeS2

**In plain words:** Tells you the scattered wave strength and timing for light polarized parallel to the scattering plane. Use it at the direction you want to observe.

**Inputs:**

- `x`: dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.
- `mu`: dimensionless cosine of the scattering angle; finite, from -1 to 1, inclusive.

**Result:** A dimensionless complex amplitude.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

**Method:** Sums the angular Mie series with angular recurrences.

### forwardAmplitude

**In plain words:** Tells you the wave strength and timing straight ahead. Use it when you only need the forward direction.

**Inputs:**

- `x`: dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.

**Result:** Dimensionless complex amplitude, equal to both S1 and S2 in the forward direction.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

**Method:** Sums coefficient pairs from highest order to lowest order.

### backAmplitude

**In plain words:** Tells you the wave strength and timing straight back toward the source. Use it when you only need the return direction.

**Inputs:**

- `x`: dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.

**Result:** Dimensionless complex S1 amplitude; backward S2 has the opposite sign.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

**Method:** Sums alternating coefficient differences from highest order to lowest order.

### qExtOpticalTheorem

**In plain words:** Tells you the beam loss from the wave that travels straight ahead. Use it to connect forward wave strength with total light removal.

**Inputs:**

- `x`: dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.

**Result:** Dimensionless extinction efficiency.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

**Method:** Uses the real forward amplitude through the optical theorem, the relation between forward amplitude and extinction.

### muellerS11

**In plain words:** Tells you the scattered intensity factor for light with no preferred polarization. Use it to compare brightness at different angles.

**Inputs:**

- `x`: dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.
- `mu`: dimensionless cosine of the scattering angle; finite, from -1 to 1, inclusive.

**Result:** Dimensionless S11 intensity element.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

**Method:** Averages the two squared amplitude moduli.

### muellerS12

**In plain words:** Tells you how two perpendicular linear polarizations differ in intensity. Use it as the S12 part of a polarization calculation.

**Inputs:**

- `x`: dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.
- `mu`: dimensionless cosine of the scattering angle; finite, from -1 to 1, inclusive.

**Result:** Dimensionless S12 element, with the S2 intensity minus the S1 intensity convention.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

**Method:** Takes half the difference of the squared amplitude moduli.

### muellerS33

**In plain words:** Tells you how scattering keeps part of the relation between two polarization directions. Use it as the S33 part of a Mueller matrix.

**Inputs:**

- `x`: dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.
- `mu`: dimensionless cosine of the scattering angle; finite, from -1 to 1, inclusive.

**Result:** Dimensionless S33 element.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

**Method:** Takes the real part of S2 times the conjugate of S1.

### muellerS34

**In plain words:** Tells you how scattering transfers between tilted linear and circular polarization. Use it as the S34 part of a Mueller matrix.

**Inputs:**

- `x`: dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.
- `mu`: dimensionless cosine of the scattering angle; finite, from -1 to 1, inclusive.

**Result:** Dimensionless S34 element, for time factor `exp(-i omega t)` and positive imaginary index for absorption.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

**Method:** Takes the imaginary part of S2 times the conjugate of S1.

### phaseFunction

**In plain words:** Tells you which directions scattered light is likely to take. Use it to compare directions without changing the total scattered power.

**Inputs:**

- `x`: dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.
- `mu`: dimensionless cosine of the scattering angle; finite, from -1 to 1, inclusive.

**Result:** Phase function in sr^-1, with integral 1 over all directions for unpolarized incident light.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite. Zero scattering makes the function undefined.

**Method:** Divides angular intensity by the total scattering normalization.

### linearPolarization

**In plain words:** Tells you how strongly scattered light prefers one linear polarization direction. Use it for light that starts with no preferred polarization.

**Inputs:**

- `x`: dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.
- `mu`: dimensionless cosine of the scattering angle; finite, from -1 to 1, inclusive.

**Result:** Dimensionless degree of linear polarization; positive values prefer the direction perpendicular to the scattering plane.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite. Zero intensity makes polarization undefined.

**Method:** Divides the difference of the S1 and S2 intensities by their sum.

### henyeyGreensteinPhase

**In plain words:** Gives a simple estimate of the chance of scattering in a direction. Use it when you know the forward bias but do not need the full sphere calculation.

**Inputs:**

- `g`: dimensionless forward bias; finite and strictly between -1 and 1.
- `mu`: dimensionless cosine of the scattering angle; finite, from -1 to 1, inclusive.

**Result:** Phase function in sr^-1, with integral 1 over all directions.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

**Method:** Evaluates the Henyey-Greenstein expression.

### henyeyGreensteinSample

**In plain words:** Chooses a scattering direction from a random number and a forward bias. Use it to follow light through many scattering events.

**Inputs:**

- `g`: dimensionless forward bias; finite and strictly between -1 and 1.
- `u`: dimensionless uniform sample; finite, from 0 to 1, inclusive.

**Result:** Dimensionless scattering-angle cosine; sample a separate uniform azimuth to obtain a full direction.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

**Method:** Inverts the cumulative Henyey-Greenstein distribution with a small-bias expansion when the bias modulus is below 0.001.

### rayleighPhase

**In plain words:** Gives the relative chance of each direction for scattering by a very small sphere. Use it for light that starts with no preferred polarization.

**Inputs:**

- `mu`: dimensionless cosine of the scattering angle; finite, from -1 to 1, inclusive.

**Result:** Phase function in sr^-1, with integral 1 over all directions.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

**Method:** Evaluates the Rayleigh angular expression.

### rayleighPhaseSample

**In plain words:** Chooses a scattering direction for a very small sphere from a random number. Use it to follow light through many small-particle scattering events.

**Inputs:**

- `u`: dimensionless uniform sample; finite, from 0 to 1, inclusive.

**Result:** Dimensionless scattering-angle cosine; sample a separate uniform azimuth to obtain a full direction.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

**Method:** Solves the cubic inverse of the cumulative Rayleigh distribution.

### rayleighQSca

**In plain words:** Estimates how much light a very small sphere redirects. Use it when the sphere is much smaller than the wavelength.

**Inputs:**

- `x`: dimensionless size parameter; finite and greater than 0; no upper input limit.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.

**Result:** Dimensionless scattering efficiency. Small-size validity is not checked. No work slice is needed.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite. A zero denominator in the small-sphere response also gives no value.

**Method:** Uses the Rayleigh dipole expression.

### rayleighQAbs

**In plain words:** Estimates how much light energy a very small sphere takes in. Use it to estimate heating in the small-sphere limit.

**Inputs:**

- `x`: dimensionless size parameter; finite and greater than 0; no upper input limit.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.

**Result:** Dimensionless absorption efficiency. Small-size validity is not checked. No work slice is needed.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite. A zero denominator in the small-sphere response also gives no value.

**Method:** Uses the imaginary part of the Rayleigh dipole response.

### rayleighQExt

**In plain words:** Estimates how much light a very small sphere removes from a beam. Use it when a small-sphere estimate is sufficient.

**Inputs:**

- `x`: dimensionless size parameter; finite and greater than 0; no upper input limit.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.

**Result:** Dimensionless extinction efficiency. Small-size validity is not checked. No work slice is needed.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite. A zero denominator in the small-sphere response also gives no value.

**Method:** Adds the Rayleigh scattering and absorption expressions.

### rayleighQBack

**In plain words:** Estimates how much light a very small sphere returns toward its source. Use it for a simple return-signal calculation.

**Inputs:**

- `x`: dimensionless size parameter; finite and greater than 0; no upper input limit.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.

**Result:** Dimensionless backscattering efficiency with the same convention as q_back. Small-size validity is not checked. No work slice is needed.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite. A zero denominator in the small-sphere response also gives no value.

**Method:** Uses the backward Rayleigh dipole expression.

### rayleighQExtSecondOrder

**In plain words:** Estimates beam loss with a correction to the simplest small-sphere model. Use it when you need that extra small-size correction.

**Inputs:**

- `x`: dimensionless size parameter; finite and greater than 0; no upper input limit.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.

**Result:** Dimensionless corrected extinction efficiency. Small-size validity is not checked. No work slice is needed.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite. A zero denominator in the small-sphere response also gives no value.

**Method:** Applies the second-order Rayleigh extinction expression.

### anomalousDiffractionQExt

**In plain words:** Estimates how much light a large sphere removes from the beam. Use it when the particle index is close to the medium index.

**Inputs:**

- `x`: dimensionless size parameter; finite and greater than 0; no upper input limit.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.

**Result:** Dimensionless efficiency. The approximation needs x much greater than 1 and an index close to 1; these conditions are not checked.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

**Method:** Evaluates the anomalous diffraction expression with a series near zero.

### anomalousDiffractionQAbs

**In plain words:** Estimates how much light a large sphere takes in. Use it when the particle index is close to the medium index.

**Inputs:**

- `x`: dimensionless size parameter; finite and greater than 0; no upper input limit.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.

**Result:** Dimensionless efficiency. The approximation needs x much greater than 1 and an index close to 1; these conditions are not checked.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

**Method:** Evaluates the anomalous diffraction expression with a series near zero.

### sizeParameter

**In plain words:** Compares the particle size with the light wavelength in its surroundings. Use it to turn measured lengths into the input for scattering functions.

**Inputs:**

- `radius`: particle radius in your chosen length unit; finite and greater than 0.
- `wavelength`: vacuum wavelength in the same length unit as radius; finite and greater than 0.
- `n_medium`: dimensionless real index of the surrounding medium; finite and greater than 0.

**Result:** Dimensionless size parameter; the result is not restricted to the Mie input range.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

**Method:** Multiplies radius by two pi and medium index, then divides by vacuum wavelength.

### relativeIndex

**In plain words:** Compares the optical material of the particle with its surroundings. Use it before a scattering call when you have the particle and medium indices.

**Inputs:**

- `m_particle`: dimensionless particle complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.
- `n_medium`: dimensionless real index of the surrounding medium; finite and greater than 0.

**Result:** Dimensionless complex relative index; its modulus is not capped, so check its range before a Mie call.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

**Method:** Divides each particle-index part by the real medium index.

### crossSection

**In plain words:** Turns an efficiency into an effective area. Use it to calculate how strongly one particle affects the light beam.

**Inputs:**

- `q`: dimensionless efficiency; finite and at least 0.
- `radius`: particle radius in your chosen length unit; finite and greater than 0.

**Result:** Effective area in your length unit squared.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

**Method:** Multiplies efficiency by the circular outline area.

### radiusFromSizeParameter

**In plain words:** Tells you the particle radius for a chosen optical size. Use it when you know the wavelength and surrounding material.

**Inputs:**

- `x`: dimensionless size parameter; finite and greater than 0; no upper input limit.
- `wavelength`: vacuum wavelength in the same length unit as radius; finite and greater than 0.
- `n_medium`: dimensionless real index of the surrounding medium; finite and greater than 0.

**Result:** Radius in the wavelength length unit; no Mie size-range check is applied.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

**Method:** Inverts the size-parameter definition for radius.

### wavelengthFromSizeParameter

**In plain words:** Tells you which vacuum wavelength gives a chosen optical size. Use it to choose light for a particle of known radius.

**Inputs:**

- `x`: dimensionless size parameter; finite and greater than 0; no upper input limit.
- `radius`: particle radius in your chosen length unit; finite and greater than 0.
- `n_medium`: dimensionless real index of the surrounding medium; finite and greater than 0.

**Result:** Vacuum wavelength in the radius length unit; no Mie size-range check is applied.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

**Method:** Inverts the size-parameter definition for wavelength.

### efficiencyFromCrossSection

**In plain words:** Turns an effective area into an efficiency. Use it to compare results for particles with different radii.

**Inputs:**

- `c`: cross section in the radius length unit squared; finite and at least 0.
- `radius`: particle radius in your chosen length unit; finite and greater than 0.

**Result:** Dimensionless efficiency.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

**Method:** Divides cross section by the circular outline area.

### massExtinctionCoefficient

**In plain words:** Tells you the beam loss per unit mass of particles. Use it when your particle amount is given as a mass.

**Inputs:**

- `qExt`: dimensionless extinction efficiency; finite and at least 0.
- `radius`: particle radius in your chosen length unit; finite and greater than 0.
- `density`: particle material mass per volume in units consistent with radius; finite and greater than 0.

**Result:** Area per mass; metres and kg/m^3 give m^2/kg.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

**Method:** Divides three times extinction efficiency by four times density and radius.

### version

`version` takes no inputs and returns the C library version string.

### errorKind

`errorKind` takes an encoded C error as an `int` and returns `MieException.Kind`.
It is a decoder for use with existing C callers. Calculation methods throw exceptions.

### errorKindName

`errorKindName` takes an encoded C error as an `int` and returns its native kind name.

## Measured inputs

Read more in [Numbers with an uncertainty](https://github.com/ricemath/ricemath-mie/blob/main/docs/guide/numbers-with-an-uncertainty.md).

Each in-scope method also takes measured numbers. A `Measured` holds a value and a standard
deviation. The result is a `MeasuredResult` with the value, the standard deviation, the gradient
and any warnings. Each method also has a `...Propagate` form that takes arrays of values and
standard deviations and an optional correlation matrix.

**Plain calls do not change.** A call with plain numbers has the same signature, the same errors
and the same result bits as before. The measured path starts only when you pass `Measured`.

The two calls side by side:

| Call | Result |
|---|---|
| `Mie.sizeParameter(0.5, 0.55, 1.0)` | a `double` |
| `Mie.sizeParameter(new Measured(0.5, 0.01), Measured.exact(0.55), Measured.exact(1.0))` | a `MeasuredResult` |

```java
double x = Mie.sizeParameter(0.5, 0.55, 1.0);
MeasuredResult r = Mie.sizeParameter(new Measured(0.5, 0.01), Measured.exact(0.55), Measured.exact(1.0));
System.out.println(x == r.value());
System.out.println(r.stdDev());
```

A result close to the edge of the valid range carries a `near_limit` warning in `warnings()`.
Reading an output that is not available throws `MieException` with kind `UNAVAILABLE`.

## Release notes

Version 0.1.2 provides Java 22 methods for all C functions in both precisions,
call-local memory, structured exceptions, and concurrent calls.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-mie/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-mie/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
