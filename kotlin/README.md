# ricemath-mie for Kotlin

**Languages:** [Rust](https://github.com/ricemath/ricemath-mie/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-mie/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-mie/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-mie/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-mie/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-mie/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-mie/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-mie/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-mie/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-mie/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-mie/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-mie/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-mie/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-mie/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-mie/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-mie/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-mie/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-mie/blob/main/cobol/README.md)

This library calculates what happens when light meets a round particle.
It tells you how much light changes direction and how much the particle takes in.
The particle is a sphere of one material in a medium that does not absorb light.

The Kotlin package is a thin layer over the Java package. It has named arguments, default arguments
and results with field names. It does no calculation: each call goes to the C library through the
Java classes. Use it on the desktop and server JVM with Java 22 or later. It does not run on Android.

## Install

You need Java 22 or later, `kotlinc` and `javac`. The package is not on a package index.
Build it from the source folder. Run these steps from a copy of this repository:

```sh
cargo build --release -p ricemath-mie-capi
mkdir classes
javac --release 22 -d classes java/src/main/java/com/ricemath/mie/*.java
kotlinc -jvm-target 22 -cp classes -d classes kotlin/src/main/kotlin/com/ricemath/mie/kotlin/*.kt
```

Put the folder `classes` on your class path, together with `kotlin-stdlib.jar` from your Kotlin
installation. Name the C library with the system property
`-Dricemath.mie.lib=<full path of the file in target/release/>`. You can use the environment variable
`RICEMATH_MIE_LIB` instead. Run Java with `--enable-native-access=ALL-UNNAMED`.

## Quick start

Save this complete program as `Example.kt`. Radius and wavelength use micrometres.

```kotlin
import com.ricemath.mie.kotlin.Complex
import com.ricemath.mie.kotlin.crossSection
import com.ricemath.mie.kotlin.qExt
import com.ricemath.mie.kotlin.sizeParameter
import java.util.Locale

fun main() {
    val x = sizeParameter(radius = 0.5, wavelength = 0.55)
    val q = qExt(x, Complex(1.33, 0.0))
    println("x = %.6f".format(Locale.ROOT, x))
    println("q_ext = %.6f".format(Locale.ROOT, q))
    println("cross_section = %.6f um^2".format(Locale.ROOT, crossSection(q, radius = 0.5)))
}
```

Compile and run it (use `;` instead of `:` on Windows):

```sh
kotlinc -jvm-target 22 -cp classes -d out Example.kt
java --enable-native-access=ALL-UNNAMED -cp classes:out:kotlin-stdlib.jar ExampleKt
```

Output:

```text
x = 5.711987
q_ext = 3.926392
cross_section = 3.083781 um^2
```

## Errors

A failed call throws the unchecked `MieException`. No calculation returns a status code.
`kind` is `INVALID_INPUT`, `NO_VALUE`, `NULL_POINTER`, `PANIC`, or `UNKNOWN_ERROR`.
`field` names the input and `reason` explains the failure.

```kotlin
try {
    qExt(0.0, Complex(1.33, 0.0))
} catch (error: MieException) {
    println("${error.kind} ${error.field}")
    println(error.reason)
}
```

Output:

```text
INVALID_INPUT x
must be finite and between 2^-20 and 1e4
```

## Numbers with a standard deviation

Pass `Measured(value, stdDev)` to get a `MeasuredResult`. Call `exact(x)` for an input that has no
error. Read the result with `value()`, `stdDev()` and `gradient()`. The gradient has one number for
each input in call order. `warnings()` holds the notes of the library, for example `near_limit` for a
result close to the edge of the valid range. A result that is not available throws `MieException`
when you read it; check `isAvailable()` first.

```kotlin
val r = sizeParameter(Measured(0.5, 0.01), exact(0.55))
println(r.value())
println(r.stdDev())
println(r.warnings())
```

Each function with measured inputs also has a form with the name ending in `Propagate`. It takes
arrays of values and standard deviations, and an optional correlation matrix.

## Functions

Call the functions of the package `com.ricemath.mie.kotlin`. Each calculation has a `Double` form
and a `Float` form. Use `Complex` with `Double` and `ComplexF32` with `Float`. Counts are `Long`.
`nMedium` has the default 1.0. The table has one line for each function.
For `coefficients` and `internalCoefficients`, pass two output arrays of at least
`2 * terms(x)` numbers. Real and imaginary parts alternate in each array.

<!-- kotlin-functions:begin -->

| Function | Forms | Inputs and units | Result and unit |
|---|---|---|---|
| `version` | no input | none | The version of the C library, text |
| `errorKind` | `Int` | `code` (error code, whole number) | The error kind, an enum |
| `errorKindName` | `Int` | `code` (error code, whole number) | The name of the error kind, text |
| `terms` | `Double`, `Float` | `x` (dimensionless size parameter) | A `Long` element count |
| `workLen` | `Double`, `Float` | `x` (dimensionless size parameter) | A `Long` count of complex elements, twice `terms(x)` |
| `coefficients` | `Double`, `Float` | `x` (dimensionless size parameter), `m` (dimensionless relative complex index), `a`, `b` (writable arrays of dimensionless complex output values) | The number of values written to each array; order 1 starts at index 0. Extra elements stay unchanged |
| `sizeParameter` | `Double`, `Float`, `Measured` | `radius` (particle radius in your chosen length unit), `wavelength` (vacuum wavelength in the same length unit as radius), `n_medium` (dimensionless real index of the surrounding medium) | Dimensionless size parameter; the result is not restricted to the Mie input range |
| `relativeIndex` | `Double`, `Float`, `Measured` | `m_particle` (dimensionless particle complex index), `n_medium` (dimensionless real index of the surrounding medium) | Dimensionless complex relative index; its modulus is not capped, so check its range before a Mie call |
| `crossSection` | `Double`, `Float`, `Measured` | `q` (dimensionless efficiency), `radius` (particle radius in your chosen length unit) | Effective area in your length unit squared |
| `rayleighQSca` | `Double`, `Float`, `Measured` | `x` (dimensionless size parameter), `m` (dimensionless relative complex index) | Dimensionless scattering efficiency |
| `rayleighQAbs` | `Double`, `Float`, `Measured` | `x` (dimensionless size parameter), `m` (dimensionless relative complex index) | Dimensionless absorption efficiency |
| `rayleighQExt` | `Double`, `Float`, `Measured` | `x` (dimensionless size parameter), `m` (dimensionless relative complex index) | Dimensionless extinction efficiency |
| `qExt` | `Double`, `Float` | `x` (dimensionless size parameter), `m` (dimensionless relative complex index), `work` (writable array of complex temporary values) | Dimensionless extinction efficiency |
| `qSca` | `Double`, `Float` | `x` (dimensionless size parameter), `m` (dimensionless relative complex index), `work` (writable array of complex temporary values) | Dimensionless scattering efficiency |
| `qAbs` | `Double`, `Float` | `x` (dimensionless size parameter), `m` (dimensionless relative complex index), `work` (writable array of complex temporary values) | Dimensionless absorption efficiency; rounding can give a small negative value for a nonabsorbing sphere |
| `asymmetry` | `Double`, `Float` | `x` (dimensionless size parameter), `m` (dimensionless relative complex index), `work` (writable array of complex temporary values) | Dimensionless mean cosine of the scattering angle |
| `qPr` | `Double`, `Float` | `x` (dimensionless size parameter), `m` (dimensionless relative complex index), `work` (writable array of complex temporary values) | Dimensionless radiation pressure efficiency |
| `qBack` | `Double`, `Float` | `x` (dimensionless size parameter), `m` (dimensionless relative complex index), `work` (writable array of complex temporary values) | Dimensionless backscattering efficiency: four pi times the backward cross section per steradian, divided by the circular outline area |
| `amplitudeS1` | `Double`, `Float` | `x` (dimensionless size parameter), `m` (dimensionless relative complex index), `mu` (dimensionless cosine of the scattering angle), `work` (writable array of complex temporary values) | A dimensionless complex amplitude |
| `amplitudeS2` | `Double`, `Float` | `x` (dimensionless size parameter), `m` (dimensionless relative complex index), `mu` (dimensionless cosine of the scattering angle), `work` (writable array of complex temporary values) | A dimensionless complex amplitude |
| `muellerS11` | `Double`, `Float` | `x` (dimensionless size parameter), `m` (dimensionless relative complex index), `mu` (dimensionless cosine of the scattering angle), `work` (writable array of complex temporary values) | Dimensionless S11 intensity element |
| `muellerS12` | `Double`, `Float` | `x` (dimensionless size parameter), `m` (dimensionless relative complex index), `mu` (dimensionless cosine of the scattering angle), `work` (writable array of complex temporary values) | Dimensionless S12 element, with the S2 intensity minus the S1 intensity convention |
| `muellerS33` | `Double`, `Float` | `x` (dimensionless size parameter), `m` (dimensionless relative complex index), `mu` (dimensionless cosine of the scattering angle), `work` (writable array of complex temporary values) | Dimensionless S33 element |
| `muellerS34` | `Double`, `Float` | `x` (dimensionless size parameter), `m` (dimensionless relative complex index), `mu` (dimensionless cosine of the scattering angle), `work` (writable array of complex temporary values) | Dimensionless S34 element, for time factor `exp(-i omega t)` and positive imaginary index for absorption |
| `phaseFunction` | `Double`, `Float` | `x` (dimensionless size parameter), `m` (dimensionless relative complex index), `mu` (dimensionless cosine of the scattering angle), `work` (writable array of complex temporary values) | Phase function in sr^-1, with integral 1 over all directions for unpolarized incident light |
| `linearPolarization` | `Double`, `Float` | `x` (dimensionless size parameter), `m` (dimensionless relative complex index), `mu` (dimensionless cosine of the scattering angle), `work` (writable array of complex temporary values) | Dimensionless degree of linear polarization; positive values prefer the direction perpendicular to the scattering plane |
| `internalCoefficients` | `Double`, `Float` | `x` (dimensionless size parameter), `m` (dimensionless relative complex index), `c`, `d` (writable arrays of dimensionless complex output values) | The number of values written to each array, starting with order 1 at index 0. Extra elements stay unchanged |
| `forwardAmplitude` | `Double`, `Float` | `x` (dimensionless size parameter), `m` (dimensionless relative complex index), `work` (writable array of complex temporary values) | Dimensionless complex amplitude, equal to both S1 and S2 in the forward direction |
| `backAmplitude` | `Double`, `Float` | `x` (dimensionless size parameter), `m` (dimensionless relative complex index), `work` (writable array of complex temporary values) | Dimensionless complex S1 amplitude; backward S2 has the opposite sign |
| `qExtOpticalTheorem` | `Double`, `Float` | `x` (dimensionless size parameter), `m` (dimensionless relative complex index), `work` (writable array of complex temporary values) | Dimensionless extinction efficiency |
| `lidarRatio` | `Double`, `Float` | `x` (dimensionless size parameter), `m` (dimensionless relative complex index), `work` (writable array of complex temporary values) | Extinction cross section divided by the backward cross section per steradian, in sr |
| `singleScatteringAlbedo` | `Double`, `Float` | `x` (dimensionless size parameter), `m` (dimensionless relative complex index), `work` (writable array of complex temporary values) | Dimensionless scattering-to-extinction ratio, limited to [0, 1] after rounding |
| `anomalousDiffractionQExt` | `Double`, `Float`, `Measured` | `x` (dimensionless size parameter), `m` (dimensionless relative complex index) | Dimensionless efficiency |
| `anomalousDiffractionQAbs` | `Double`, `Float`, `Measured` | `x` (dimensionless size parameter), `m` (dimensionless relative complex index) | Dimensionless efficiency |
| `meanQExt` | `Double`, `Float` | `xs` (nonempty array of dimensionless size parameters), `weights` (array with the same length as `xs`), `m` (dimensionless relative complex index), `work` (writable complex temporary values) | Dimensionless efficiency weighted by both the supplied weights and particle outline areas |
| `meanQSca` | `Double`, `Float` | `xs` (nonempty array of dimensionless size parameters), `weights` (array with the same length as `xs`), `m` (dimensionless relative complex index), `work` (writable complex temporary values) | Dimensionless efficiency weighted by both the supplied weights and particle outline areas |
| `meanQAbs` | `Double`, `Float` | `xs` (nonempty array of dimensionless size parameters), `weights` (array with the same length as `xs`), `m` (dimensionless relative complex index), `work` (writable complex temporary values) | Dimensionless efficiency weighted by both the supplied weights and particle outline areas |
| `henyeyGreensteinPhase` | `Double`, `Float`, `Measured` | `g` (dimensionless forward bias), `mu` (dimensionless cosine of the scattering angle) | Phase function in sr^-1, with integral 1 over all directions |
| `henyeyGreensteinSample` | `Double`, `Float`, `Measured` | `g` (dimensionless forward bias), `u` (dimensionless uniform sample) | Dimensionless scattering-angle cosine; sample a separate uniform azimuth to obtain a full direction |
| `rayleighPhase` | `Double`, `Float`, `Measured` | `mu` (dimensionless cosine of the scattering angle) | Phase function in sr^-1, with integral 1 over all directions |
| `rayleighPhaseSample` | `Double`, `Float`, `Measured` | `u` (dimensionless uniform sample) | Dimensionless scattering-angle cosine; sample a separate uniform azimuth to obtain a full direction |
| `radiusFromSizeParameter` | `Double`, `Float`, `Measured` | `x` (dimensionless size parameter), `wavelength` (vacuum wavelength in the same length unit as radius), `n_medium` (dimensionless real index of the surrounding medium) | Radius in the wavelength length unit; no Mie size-range check is applied |
| `wavelengthFromSizeParameter` | `Double`, `Float`, `Measured` | `x` (dimensionless size parameter), `radius` (particle radius in your chosen length unit), `n_medium` (dimensionless real index of the surrounding medium) | Vacuum wavelength in the radius length unit; no Mie size-range check is applied |
| `efficiencyFromCrossSection` | `Double`, `Float`, `Measured` | `c` (cross section in the radius length unit squared), `radius` (particle radius in your chosen length unit) | Dimensionless efficiency |
| `massExtinctionCoefficient` | `Double`, `Float`, `Measured` | `q_ext` (dimensionless extinction efficiency), `radius` (particle radius in your chosen length unit), `density` (particle material mass per volume in units consistent with radius) | Area per mass; metres and kg/m^3 give m^2/kg |
| `rayleighQBack` | `Double`, `Float`, `Measured` | `x` (dimensionless size parameter), `m` (dimensionless relative complex index) | Dimensionless backscattering efficiency with the same convention as q_back |
| `rayleighQExtSecondOrder` | `Double`, `Float`, `Measured` | `x` (dimensionless size parameter), `m` (dimensionless relative complex index) | Dimensionless corrected extinction efficiency |
| `sizeParameterPropagate` | arrays | `values` (radius, wavelength and medium index, as in the plain call), `std_devs` (one standard deviation for each value), `correlation` (none, or a symmetric matrix with a diagonal of 1 that is positive semidefinite) | The output with its standard deviation and the gradient of three numbers |
| `relativeIndexPropagate` | arrays | `values` (real part, imaginary part and medium index), `std_devs` (one standard deviation for each value), `correlation` (none, or a symmetric matrix with a diagonal of 1 that is positive semidefinite) | Two outputs with their gradients |
| `crossSectionPropagate` | arrays | `values` (the inputs, as in the plain call), `std_devs` (one standard deviation for each value), `correlation` (none, or a symmetric matrix with a diagonal of 1 that is positive semidefinite) | The output with its standard deviation and the gradient of 2 numbers |
| `radiusFromSizeParameterPropagate` | arrays | `values` (the inputs, as in the plain call), `std_devs` (one standard deviation for each value), `correlation` (none, or a symmetric matrix with a diagonal of 1 that is positive semidefinite) | The output with its standard deviation and the gradient of 3 numbers |
| `wavelengthFromSizeParameterPropagate` | arrays | `values` (the inputs, as in the plain call), `std_devs` (one standard deviation for each value), `correlation` (none, or a symmetric matrix with a diagonal of 1 that is positive semidefinite) | The output with its standard deviation and the gradient of 3 numbers |
| `efficiencyFromCrossSectionPropagate` | arrays | `values` (the inputs, as in the plain call), `std_devs` (one standard deviation for each value), `correlation` (none, or a symmetric matrix with a diagonal of 1 that is positive semidefinite) | The output with its standard deviation and the gradient of 2 numbers |
| `massExtinctionCoefficientPropagate` | arrays | `values` (the inputs, as in the plain call), `std_devs` (one standard deviation for each value), `correlation` (none, or a symmetric matrix with a diagonal of 1 that is positive semidefinite) | The output with its standard deviation and the gradient of 3 numbers |
| `rayleighQScaPropagate` | arrays | `values` (the inputs, as in the plain call), `std_devs` (one standard deviation for each value), `correlation` (none, or a symmetric matrix with a diagonal of 1 that is positive semidefinite) | The output with its standard deviation and the gradient of 3 numbers |
| `rayleighQAbsPropagate` | arrays | `values` (the inputs, as in the plain call), `std_devs` (one standard deviation for each value), `correlation` (none, or a symmetric matrix with a diagonal of 1 that is positive semidefinite) | The output with its standard deviation and the gradient of 3 numbers |
| `rayleighQExtPropagate` | arrays | `values` (the inputs, as in the plain call), `std_devs` (one standard deviation for each value), `correlation` (none, or a symmetric matrix with a diagonal of 1 that is positive semidefinite) | The output with its standard deviation and the gradient of 3 numbers |
| `rayleighQBackPropagate` | arrays | `values` (the inputs, as in the plain call), `std_devs` (one standard deviation for each value), `correlation` (none, or a symmetric matrix with a diagonal of 1 that is positive semidefinite) | The output with its standard deviation and the gradient of 3 numbers |
| `rayleighQExtSecondOrderPropagate` | arrays | `values` (the inputs, as in the plain call), `std_devs` (one standard deviation for each value), `correlation` (none, or a symmetric matrix with a diagonal of 1 that is positive semidefinite) | The output with its standard deviation and the gradient of 3 numbers |
| `anomalousDiffractionQExtPropagate` | arrays | `values` (`x`, `m), `std_devs` (one standard deviation for each value), `correlation` (none, or a symmetric matrix with a diagonal of 1 that is positive semidefinite) | The output with its standard deviation and the gradient of three numbers |
| `anomalousDiffractionQAbsPropagate` | arrays | `values` (`x`, `m), `std_devs` (one standard deviation for each value), `correlation` (none, or a symmetric matrix with a diagonal of 1 that is positive semidefinite) | The output with its standard deviation and the gradient of three numbers |
| `henyeyGreensteinPhasePropagate` | arrays | `values` (`g` and `mu`), `std_devs` (one standard deviation for each value), `correlation` (none, or a symmetric matrix with a diagonal of 1 that is positive semidefinite) | The output with its standard deviation and the gradient of two numbers |
| `henyeyGreensteinSamplePropagate` | arrays | `values` (`g` and `u`), `std_devs` (one standard deviation for each value), `correlation` (none, or a symmetric matrix with a diagonal of 1 that is positive semidefinite) | The output with its standard deviation and the gradient of two numbers |
| `rayleighPhasePropagate` | arrays | `values` (the cosine in an array of one), `std_devs` (its standard deviation in an array of one), `correlation` (none, or the matrix with one entry, 1) | The output with its standard deviation and the gradient of one number |
| `rayleighPhaseSamplePropagate` | arrays | `values` (the uniform number in an array of one), `std_devs` (its standard deviation in an array of one), `correlation` (none, or the matrix with one entry, 1) | The output with its standard deviation and the gradient of one number |

### version

**In plain words:** Get the native library version.

**Forms:** no input. **C function:** `rm_mie_version`.

### errorKind

**In plain words:** Decode a C error code, for interoperability with existing C callers.

**Forms:** `Int`. **C function:** `rm_mie_error_kind`.

### errorKindName

**In plain words:** Get the native name for a C error kind.

**Forms:** `Int`. **C function:** `rm_mie_error_kind_name`.

### terms

**In plain words:** Tells you how many wave contributions the calculation needs. Use it to size the two output slices for coefficients.

**Forms:** `Double`, `Float`. **C function:** `rm_mie_terms`, `rm_mie_terms_f32`.

### workLen

**In plain words:** Tells you how much temporary memory a full scattering calculation needs. Use it before you create a work slice.

**Forms:** `Double`, `Float`. **C function:** `rm_mie_work_len`, `rm_mie_work_len_f32`.

### coefficients

**In plain words:** Gives the separate wave contributions outside the particle. Use them when you need to build your own scattering calculation.

**Forms:** `Double`, `Float`. **C function:** `rm_mie_coefficients`, `rm_mie_coefficients_f32`.

### sizeParameter

**In plain words:** Compares the particle size with the light wavelength in its surroundings. Use it to turn measured lengths into the input for scattering functions.

**Forms:** `Double`, `Float`, `Measured`. **C function:** `rm_mie_size_parameter`, `rm_mie_size_parameter_f32`, `rm_mie_size_parameter_propagate`.

### relativeIndex

**In plain words:** Compares the optical material of the particle with its surroundings. Use it before a scattering call when you have the particle and medium indices.

**Forms:** `Double`, `Float`, `Measured`. **C function:** `rm_mie_relative_index`, `rm_mie_relative_index_f32`.

### crossSection

**In plain words:** Turns an efficiency into an effective area. Use it to calculate how strongly one particle affects the light beam.

**Forms:** `Double`, `Float`, `Measured`. **C function:** `rm_mie_cross_section`, `rm_mie_cross_section_f32`, `rm_mie_cross_section_propagate`.

### rayleighQSca

**In plain words:** Estimates how much light a very small sphere redirects. Use it when the sphere is much smaller than the wavelength.

**Forms:** `Double`, `Float`, `Measured`. **C function:** `rm_mie_rayleigh_q_sca`, `rm_mie_rayleigh_q_sca_f32`, `rm_mie_rayleigh_q_sca_propagate`.

### rayleighQAbs

**In plain words:** Estimates how much light energy a very small sphere takes in. Use it to estimate heating in the small-sphere limit.

**Forms:** `Double`, `Float`, `Measured`. **C function:** `rm_mie_rayleigh_q_abs`, `rm_mie_rayleigh_q_abs_f32`, `rm_mie_rayleigh_q_abs_propagate`.

### rayleighQExt

**In plain words:** Estimates how much light a very small sphere removes from a beam. Use it when a small-sphere estimate is sufficient.

**Forms:** `Double`, `Float`, `Measured`. **C function:** `rm_mie_rayleigh_q_ext`, `rm_mie_rayleigh_q_ext_f32`, `rm_mie_rayleigh_q_ext_propagate`.

### qExt

**In plain words:** Tells you how much light the particle removes from the original beam. Use it to estimate the loss of light through a cloud of particles.

**Forms:** `Double`, `Float`. **C function:** `rm_mie_q_ext`, `rm_mie_q_ext_f32`.

### qSca

**In plain words:** Tells you how much light the particle sends into other directions. Use it to separate redirected light from light taken in by the particle.

**Forms:** `Double`, `Float`. **C function:** `rm_mie_q_sca`, `rm_mie_q_sca_f32`.

### qAbs

**In plain words:** Tells you how much light energy the particle takes in. Use it to estimate heating by light.

**Forms:** `Double`, `Float`. **C function:** `rm_mie_q_abs`, `rm_mie_q_abs_f32`.

### asymmetry

**In plain words:** Tells you whether scattered light mostly goes forward or backward. Use it when a model needs one number for the direction bias.

**Forms:** `Double`, `Float`. **C function:** `rm_mie_asymmetry`, `rm_mie_asymmetry_f32`.

### qPr

**In plain words:** Tells you how strongly light pushes the particle along the incoming beam. Use it to estimate force from light.

**Forms:** `Double`, `Float`. **C function:** `rm_mie_q_pr`, `rm_mie_q_pr_f32`.

### qBack

**In plain words:** Tells you how strongly the particle returns light toward its source. Use it for a sensor that receives light from the direction it sends it.

**Forms:** `Double`, `Float`. **C function:** `rm_mie_q_back`, `rm_mie_q_back_f32`.

### amplitudeS1

**In plain words:** Tells you the scattered wave strength and timing for light polarized perpendicular to the scattering plane. Use it at the direction you want to observe.

**Forms:** `Double`, `Float`. **C function:** `rm_mie_amplitude_s1`, `rm_mie_amplitude_s1_f32`.

### amplitudeS2

**In plain words:** Tells you the scattered wave strength and timing for light polarized parallel to the scattering plane. Use it at the direction you want to observe.

**Forms:** `Double`, `Float`. **C function:** `rm_mie_amplitude_s2`, `rm_mie_amplitude_s2_f32`.

### muellerS11

**In plain words:** Tells you the scattered intensity factor for light with no preferred polarization. Use it to compare brightness at different angles.

**Forms:** `Double`, `Float`. **C function:** `rm_mie_mueller_s11`, `rm_mie_mueller_s11_f32`.

### muellerS12

**In plain words:** Tells you how two perpendicular linear polarizations differ in intensity. Use it as the S12 part of a polarization calculation.

**Forms:** `Double`, `Float`. **C function:** `rm_mie_mueller_s12`, `rm_mie_mueller_s12_f32`.

### muellerS33

**In plain words:** Tells you how scattering keeps part of the relation between two polarization directions. Use it as the S33 part of a Mueller matrix.

**Forms:** `Double`, `Float`. **C function:** `rm_mie_mueller_s33`, `rm_mie_mueller_s33_f32`.

### muellerS34

**In plain words:** Tells you how scattering transfers between tilted linear and circular polarization. Use it as the S34 part of a Mueller matrix.

**Forms:** `Double`, `Float`. **C function:** `rm_mie_mueller_s34`, `rm_mie_mueller_s34_f32`.

### phaseFunction

**In plain words:** Tells you which directions scattered light is likely to take. Use it to compare directions without changing the total scattered power.

**Forms:** `Double`, `Float`. **C function:** `rm_mie_phase_function`, `rm_mie_phase_function_f32`.

### linearPolarization

**In plain words:** Tells you how strongly scattered light prefers one linear polarization direction. Use it for light that starts with no preferred polarization.

**Forms:** `Double`, `Float`. **C function:** `rm_mie_linear_polarization`, `rm_mie_linear_polarization_f32`.

### internalCoefficients

**In plain words:** Gives the separate wave contributions inside the particle. Use them to study the light within the material.

**Forms:** `Double`, `Float`. **C function:** `rm_mie_internal_coefficients`, `rm_mie_internal_coefficients_f32`.

### forwardAmplitude

**In plain words:** Tells you the wave strength and timing straight ahead. Use it when you only need the forward direction.

**Forms:** `Double`, `Float`. **C function:** `rm_mie_forward_amplitude`, `rm_mie_forward_amplitude_f32`.

### backAmplitude

**In plain words:** Tells you the wave strength and timing straight back toward the source. Use it when you only need the return direction.

**Forms:** `Double`, `Float`. **C function:** `rm_mie_back_amplitude`, `rm_mie_back_amplitude_f32`.

### qExtOpticalTheorem

**In plain words:** Tells you the beam loss from the wave that travels straight ahead. Use it to connect forward wave strength with total light removal.

**Forms:** `Double`, `Float`. **C function:** `rm_mie_q_ext_optical_theorem`, `rm_mie_q_ext_optical_theorem_f32`.

### lidarRatio

**In plain words:** Tells you how beam loss compares with the light returned to its source. Use it to interpret a laser return from particles.

**Forms:** `Double`, `Float`. **C function:** `rm_mie_lidar_ratio`, `rm_mie_lidar_ratio_f32`.

### singleScatteringAlbedo

**In plain words:** Tells you what share of the removed light is redirected rather than taken in. Use it to distinguish reflective particles from absorbing particles.

**Forms:** `Double`, `Float`. **C function:** `rm_mie_single_scattering_albedo`, `rm_mie_single_scattering_albedo_f32`.

### anomalousDiffractionQExt

**In plain words:** Estimates how much light a large sphere removes from the beam. Use it when the particle index is close to the medium index.

**Forms:** `Double`, `Float`, `Measured`. **C function:** `rm_mie_anomalous_diffraction_q_ext`, `rm_mie_anomalous_diffraction_q_ext_f32`, `rm_mie_anomalous_diffraction_q_ext_propagate`.

### anomalousDiffractionQAbs

**In plain words:** Estimates how much light a large sphere takes in. Use it when the particle index is close to the medium index.

**Forms:** `Double`, `Float`, `Measured`. **C function:** `rm_mie_anomalous_diffraction_q_abs`, `rm_mie_anomalous_diffraction_q_abs_f32`, `rm_mie_anomalous_diffraction_q_abs_propagate`.

### meanQExt

**In plain words:** Tells you the mean efficiency for light removed from the beam by particles of different sizes. Use it when you have chosen sizes and their weights.

**Forms:** `Double`, `Float`. **C function:** `rm_mie_mean_q_ext`, `rm_mie_mean_q_ext_f32`.

### meanQSca

**In plain words:** Tells you the mean efficiency for light redirected by particles of different sizes. Use it when you have chosen sizes and their weights.

**Forms:** `Double`, `Float`. **C function:** `rm_mie_mean_q_sca`, `rm_mie_mean_q_sca_f32`.

### meanQAbs

**In plain words:** Tells you the mean efficiency for light taken in by particles of different sizes. Use it when you have chosen sizes and their weights.

**Forms:** `Double`, `Float`. **C function:** `rm_mie_mean_q_abs`, `rm_mie_mean_q_abs_f32`.

### henyeyGreensteinPhase

**In plain words:** Gives a simple estimate of the chance of scattering in a direction. Use it when you know the forward bias but do not need the full sphere calculation.

**Forms:** `Double`, `Float`, `Measured`. **C function:** `rm_mie_henyey_greenstein_phase`, `rm_mie_henyey_greenstein_phase_f32`, `rm_mie_henyey_greenstein_phase_propagate`.

### henyeyGreensteinSample

**In plain words:** Chooses a scattering direction from a random number and a forward bias. Use it to follow light through many scattering events.

**Forms:** `Double`, `Float`, `Measured`. **C function:** `rm_mie_henyey_greenstein_sample`, `rm_mie_henyey_greenstein_sample_f32`, `rm_mie_henyey_greenstein_sample_propagate`.

### rayleighPhase

**In plain words:** Gives the relative chance of each direction for scattering by a very small sphere. Use it for light that starts with no preferred polarization.

**Forms:** `Double`, `Float`, `Measured`. **C function:** `rm_mie_rayleigh_phase`, `rm_mie_rayleigh_phase_f32`, `rm_mie_rayleigh_phase_propagate`.

### rayleighPhaseSample

**In plain words:** Chooses a scattering direction for a very small sphere from a random number. Use it to follow light through many small-particle scattering events.

**Forms:** `Double`, `Float`, `Measured`. **C function:** `rm_mie_rayleigh_phase_sample`, `rm_mie_rayleigh_phase_sample_f32`, `rm_mie_rayleigh_phase_sample_propagate`.

### radiusFromSizeParameter

**In plain words:** Tells you the particle radius for a chosen optical size. Use it when you know the wavelength and surrounding material.

**Forms:** `Double`, `Float`, `Measured`. **C function:** `rm_mie_radius_from_size_parameter`, `rm_mie_radius_from_size_parameter_f32`, `rm_mie_radius_from_size_parameter_propagate`.

### wavelengthFromSizeParameter

**In plain words:** Tells you which vacuum wavelength gives a chosen optical size. Use it to choose light for a particle of known radius.

**Forms:** `Double`, `Float`, `Measured`. **C function:** `rm_mie_wavelength_from_size_parameter`, `rm_mie_wavelength_from_size_parameter_f32`, `rm_mie_wavelength_from_size_parameter_propagate`.

### efficiencyFromCrossSection

**In plain words:** Turns an effective area into an efficiency. Use it to compare results for particles with different radii.

**Forms:** `Double`, `Float`, `Measured`. **C function:** `rm_mie_efficiency_from_cross_section`, `rm_mie_efficiency_from_cross_section_f32`, `rm_mie_efficiency_from_cross_section_propagate`.

### massExtinctionCoefficient

**In plain words:** Tells you the beam loss per unit mass of particles. Use it when your particle amount is given as a mass.

**Forms:** `Double`, `Float`, `Measured`. **C function:** `rm_mie_mass_extinction_coefficient`, `rm_mie_mass_extinction_coefficient_f32`, `rm_mie_mass_extinction_coefficient_propagate`.

### rayleighQBack

**In plain words:** Estimates how much light a very small sphere returns toward its source. Use it for a simple return-signal calculation.

**Forms:** `Double`, `Float`, `Measured`. **C function:** `rm_mie_rayleigh_q_back`, `rm_mie_rayleigh_q_back_f32`, `rm_mie_rayleigh_q_back_propagate`.

### rayleighQExtSecondOrder

**In plain words:** Estimates beam loss with a correction to the simplest small-sphere model. Use it when you need that extra small-size correction.

**Forms:** `Double`, `Float`, `Measured`. **C function:** `rm_mie_rayleigh_q_ext_second_order`, `rm_mie_rayleigh_q_ext_second_order_f32`, `rm_mie_rayleigh_q_ext_second_order_propagate`.

### sizeParameterPropagate

**In plain words:** Gives the same result as `size_parameter_u` from arrays, with an optional correlation matrix, and also the gradient.

**Forms:** arrays. **C function:** `rm_mie_size_parameter_propagate`.

### relativeIndexPropagate

**In plain words:** Gives the same result as `relative_index_u` from arrays, with an optional correlation matrix, and also the gradients.

**Forms:** arrays. **C function:** `rm_mie_relative_index_propagate`.

### crossSectionPropagate

**In plain words:** Gives the same result as `cross_section_u` from arrays, with an optional correlation matrix, and also the gradient.

**Forms:** arrays. **C function:** `rm_mie_cross_section_propagate`.

### radiusFromSizeParameterPropagate

**In plain words:** Gives the same result as `radius_from_size_parameter_u` from arrays, with an optional correlation matrix, and also the gradient.

**Forms:** arrays. **C function:** `rm_mie_radius_from_size_parameter_propagate`.

### wavelengthFromSizeParameterPropagate

**In plain words:** Gives the same result as `wavelength_from_size_parameter_u` from arrays, with an optional correlation matrix, and also the gradient.

**Forms:** arrays. **C function:** `rm_mie_wavelength_from_size_parameter_propagate`.

### efficiencyFromCrossSectionPropagate

**In plain words:** Gives the same result as `efficiency_from_cross_section_u` from arrays, with an optional correlation matrix, and also the gradient.

**Forms:** arrays. **C function:** `rm_mie_efficiency_from_cross_section_propagate`.

### massExtinctionCoefficientPropagate

**In plain words:** Gives the same result as `mass_extinction_coefficient_u` from arrays, with an optional correlation matrix, and also the gradient.

**Forms:** arrays. **C function:** `rm_mie_mass_extinction_coefficient_propagate`.

### rayleighQScaPropagate

**In plain words:** Gives the same result as `rayleigh_q_sca_u` from arrays, with an optional correlation matrix, and also the gradient.

**Forms:** arrays. **C function:** `rm_mie_rayleigh_q_sca_propagate`.

### rayleighQAbsPropagate

**In plain words:** Gives the same result as `rayleigh_q_abs_u` from arrays, with an optional correlation matrix, and also the gradient.

**Forms:** arrays. **C function:** `rm_mie_rayleigh_q_abs_propagate`.

### rayleighQExtPropagate

**In plain words:** Gives the same result as `rayleigh_q_ext_u` from arrays, with an optional correlation matrix, and also the gradient.

**Forms:** arrays. **C function:** `rm_mie_rayleigh_q_ext_propagate`.

### rayleighQBackPropagate

**In plain words:** Gives the same result as `rayleigh_q_back_u` from arrays, with an optional correlation matrix, and also the gradient.

**Forms:** arrays. **C function:** `rm_mie_rayleigh_q_back_propagate`.

### rayleighQExtSecondOrderPropagate

**In plain words:** Gives the same result as `rayleigh_q_ext_second_order_u` from arrays, with an optional correlation matrix, and also the gradient.

**Forms:** arrays. **C function:** `rm_mie_rayleigh_q_ext_second_order_propagate`.

### anomalousDiffractionQExtPropagate

**In plain words:** Gives the same result as `anomalous_diffraction_q_ext_u` from arrays, with an optional correlation matrix, and also the gradient.

**Forms:** arrays. **C function:** `rm_mie_anomalous_diffraction_q_ext_propagate`.

### anomalousDiffractionQAbsPropagate

**In plain words:** Gives the same result as `anomalous_diffraction_q_abs_u` from arrays, with an optional correlation matrix, and also the gradient.

**Forms:** arrays. **C function:** `rm_mie_anomalous_diffraction_q_abs_propagate`.

### henyeyGreensteinPhasePropagate

**In plain words:** Gives the same result as `henyey_greenstein_phase_u` from arrays, with an optional correlation matrix, and also the gradient.

**Forms:** arrays. **C function:** `rm_mie_henyey_greenstein_phase_propagate`.

### henyeyGreensteinSamplePropagate

**In plain words:** Gives the same result as `henyey_greenstein_sample_u` from arrays, with an optional correlation matrix, and also the gradient.

**Forms:** arrays. **C function:** `rm_mie_henyey_greenstein_sample_propagate`.

### rayleighPhasePropagate

**In plain words:** Gives the same result as `rayleigh_phase_u` from arrays, and also the gradient.

**Forms:** arrays. **C function:** `rm_mie_rayleigh_phase_propagate`.

### rayleighPhaseSamplePropagate

**In plain words:** Gives the same result as `rayleigh_phase_sample_u` from arrays, and also the gradient.

**Forms:** arrays. **C function:** `rm_mie_rayleigh_phase_sample_propagate`.

Not in this language: Complex::abs, Complex::conj, Complex::is_finite, Complex::new, Complex::norm_sqr, Complex::real, Complex::scale, Float::abs, Float::cbrt, Float::cos, Float::from_f64, Float::hypot, Float::is_finite, Float::is_nan, Float::max, Float::min, Float::sin, Float::sqrt, Float::to_f64, anomalous_diffraction_q_abs_u, anomalous_diffraction_q_ext_u, cross_section_u, efficiency_from_cross_section_u, henyey_greenstein_phase_u, henyey_greenstein_sample_u, mass_extinction_coefficient_u, radius_from_size_parameter_u, rayleigh_phase_sample_u, rayleigh_phase_u, rayleigh_q_abs_u, rayleigh_q_back_u, rayleigh_q_ext_second_order_u, rayleigh_q_ext_u, rayleigh_q_sca_u, relative_index_u, size_parameter_u, wavelength_from_size_parameter_u

### C functions that this package does not have

- `rm_mie_amplitude_s1_i64`: The forms of this language come with its own task.
- `rm_mie_amplitude_s1_ratio`: The forms of this language come with its own task.
- `rm_mie_amplitude_s2_i64`: The forms of this language come with its own task.
- `rm_mie_amplitude_s2_ratio`: The forms of this language come with its own task.
- `rm_mie_anomalous_diffraction_q_abs_f32_u`: The Java package reaches the measured form through its propagate function.
- `rm_mie_anomalous_diffraction_q_abs_i64`: The forms of this language come with its own task.
- `rm_mie_anomalous_diffraction_q_abs_ratio`: The forms of this language come with its own task.
- `rm_mie_anomalous_diffraction_q_abs_u`: The Java package reaches the measured form through its propagate function.
- `rm_mie_anomalous_diffraction_q_ext_f32_u`: The Java package reaches the measured form through its propagate function.
- `rm_mie_anomalous_diffraction_q_ext_i64`: The forms of this language come with its own task.
- `rm_mie_anomalous_diffraction_q_ext_ratio`: The forms of this language come with its own task.
- `rm_mie_anomalous_diffraction_q_ext_u`: The Java package reaches the measured form through its propagate function.
- `rm_mie_asymmetry_i64`: The forms of this language come with its own task.
- `rm_mie_asymmetry_ratio`: The forms of this language come with its own task.
- `rm_mie_back_amplitude_i64`: The forms of this language come with its own task.
- `rm_mie_back_amplitude_ratio`: The forms of this language come with its own task.
- `rm_mie_coefficients_i64`: The forms of this language come with its own task.
- `rm_mie_coefficients_ratio`: The forms of this language come with its own task.
- `rm_mie_cross_section_f32_u`: The Java package reaches the measured form through its propagate function.
- `rm_mie_cross_section_i64`: The forms of this language come with its own task.
- `rm_mie_cross_section_ratio`: The forms of this language come with its own task.
- `rm_mie_cross_section_u`: The Java package reaches the measured form through its propagate function.
- `rm_mie_efficiency_from_cross_section_f32_u`: The Java package reaches the measured form through its propagate function.
- `rm_mie_efficiency_from_cross_section_i64`: The forms of this language come with its own task.
- `rm_mie_efficiency_from_cross_section_ratio`: The forms of this language come with its own task.
- `rm_mie_efficiency_from_cross_section_u`: The Java package reaches the measured form through its propagate function.
- `rm_mie_forward_amplitude_i64`: The forms of this language come with its own task.
- `rm_mie_forward_amplitude_ratio`: The forms of this language come with its own task.
- `rm_mie_henyey_greenstein_phase_f32_u`: The Java package reaches the measured form through its propagate function.
- `rm_mie_henyey_greenstein_phase_i64`: The forms of this language come with its own task.
- `rm_mie_henyey_greenstein_phase_ratio`: The forms of this language come with its own task.
- `rm_mie_henyey_greenstein_phase_u`: The Java package reaches the measured form through its propagate function.
- `rm_mie_henyey_greenstein_sample_f32_u`: The Java package reaches the measured form through its propagate function.
- `rm_mie_henyey_greenstein_sample_i64`: The forms of this language come with its own task.
- `rm_mie_henyey_greenstein_sample_ratio`: The forms of this language come with its own task.
- `rm_mie_henyey_greenstein_sample_u`: The Java package reaches the measured form through its propagate function.
- `rm_mie_internal_coefficients_i64`: The forms of this language come with its own task.
- `rm_mie_internal_coefficients_ratio`: The forms of this language come with its own task.
- `rm_mie_lidar_ratio_i64`: The forms of this language come with its own task.
- `rm_mie_lidar_ratio_ratio`: The forms of this language come with its own task.
- `rm_mie_linear_polarization_i64`: The forms of this language come with its own task.
- `rm_mie_linear_polarization_ratio`: The forms of this language come with its own task.
- `rm_mie_mass_extinction_coefficient_f32_u`: The Java package reaches the measured form through its propagate function.
- `rm_mie_mass_extinction_coefficient_i64`: The forms of this language come with its own task.
- `rm_mie_mass_extinction_coefficient_ratio`: The forms of this language come with its own task.
- `rm_mie_mass_extinction_coefficient_u`: The Java package reaches the measured form through its propagate function.
- `rm_mie_mueller_s11_i64`: The forms of this language come with its own task.
- `rm_mie_mueller_s11_ratio`: The forms of this language come with its own task.
- `rm_mie_mueller_s12_i64`: The forms of this language come with its own task.
- `rm_mie_mueller_s12_ratio`: The forms of this language come with its own task.
- `rm_mie_mueller_s33_i64`: The forms of this language come with its own task.
- `rm_mie_mueller_s33_ratio`: The forms of this language come with its own task.
- `rm_mie_mueller_s34_i64`: The forms of this language come with its own task.
- `rm_mie_mueller_s34_ratio`: The forms of this language come with its own task.
- `rm_mie_note_text`: The Java package reads the note text itself for each warning.
- `rm_mie_phase_function_i64`: The forms of this language come with its own task.
- `rm_mie_phase_function_ratio`: The forms of this language come with its own task.
- `rm_mie_q_abs_i64`: The forms of this language come with its own task.
- `rm_mie_q_abs_ratio`: The forms of this language come with its own task.
- `rm_mie_q_back_i64`: The forms of this language come with its own task.
- `rm_mie_q_back_ratio`: The forms of this language come with its own task.
- `rm_mie_q_ext_i64`: The forms of this language come with its own task.
- `rm_mie_q_ext_optical_theorem_i64`: The forms of this language come with its own task.
- `rm_mie_q_ext_optical_theorem_ratio`: The forms of this language come with its own task.
- `rm_mie_q_ext_ratio`: The forms of this language come with its own task.
- `rm_mie_q_pr_i64`: The forms of this language come with its own task.
- `rm_mie_q_pr_ratio`: The forms of this language come with its own task.
- `rm_mie_q_sca_i64`: The forms of this language come with its own task.
- `rm_mie_q_sca_ratio`: The forms of this language come with its own task.
- `rm_mie_radius_from_size_parameter_f32_u`: The Java package reaches the measured form through its propagate function.
- `rm_mie_radius_from_size_parameter_i64`: The forms of this language come with its own task.
- `rm_mie_radius_from_size_parameter_ratio`: The forms of this language come with its own task.
- `rm_mie_radius_from_size_parameter_u`: The Java package reaches the measured form through its propagate function.
- `rm_mie_rayleigh_phase_f32_u`: The Java package reaches the measured form through its propagate function.
- `rm_mie_rayleigh_phase_i64`: The forms of this language come with its own task.
- `rm_mie_rayleigh_phase_ratio`: The forms of this language come with its own task.
- `rm_mie_rayleigh_phase_sample_f32_u`: The Java package reaches the measured form through its propagate function.
- `rm_mie_rayleigh_phase_sample_i64`: The forms of this language come with its own task.
- `rm_mie_rayleigh_phase_sample_ratio`: The forms of this language come with its own task.
- `rm_mie_rayleigh_phase_sample_u`: The Java package reaches the measured form through its propagate function.
- `rm_mie_rayleigh_phase_u`: The Java package reaches the measured form through its propagate function.
- `rm_mie_rayleigh_q_abs_f32_u`: The Java package reaches the measured form through its propagate function.
- `rm_mie_rayleigh_q_abs_i64`: The forms of this language come with its own task.
- `rm_mie_rayleigh_q_abs_ratio`: The forms of this language come with its own task.
- `rm_mie_rayleigh_q_abs_u`: The Java package reaches the measured form through its propagate function.
- `rm_mie_rayleigh_q_back_f32_u`: The Java package reaches the measured form through its propagate function.
- `rm_mie_rayleigh_q_back_i64`: The forms of this language come with its own task.
- `rm_mie_rayleigh_q_back_ratio`: The forms of this language come with its own task.
- `rm_mie_rayleigh_q_back_u`: The Java package reaches the measured form through its propagate function.
- `rm_mie_rayleigh_q_ext_f32_u`: The Java package reaches the measured form through its propagate function.
- `rm_mie_rayleigh_q_ext_i64`: The forms of this language come with its own task.
- `rm_mie_rayleigh_q_ext_ratio`: The forms of this language come with its own task.
- `rm_mie_rayleigh_q_ext_second_order_f32_u`: The Java package reaches the measured form through its propagate function.
- `rm_mie_rayleigh_q_ext_second_order_i64`: The forms of this language come with its own task.
- `rm_mie_rayleigh_q_ext_second_order_ratio`: The forms of this language come with its own task.
- `rm_mie_rayleigh_q_ext_second_order_u`: The Java package reaches the measured form through its propagate function.
- `rm_mie_rayleigh_q_ext_u`: The Java package reaches the measured form through its propagate function.
- `rm_mie_rayleigh_q_sca_f32_u`: The Java package reaches the measured form through its propagate function.
- `rm_mie_rayleigh_q_sca_i64`: The forms of this language come with its own task.
- `rm_mie_rayleigh_q_sca_ratio`: The forms of this language come with its own task.
- `rm_mie_rayleigh_q_sca_u`: The Java package reaches the measured form through its propagate function.
- `rm_mie_relative_index_f32_u`: The Java package reaches the measured form through its propagate function.
- `rm_mie_relative_index_i64`: The forms of this language come with its own task.
- `rm_mie_relative_index_ratio`: The forms of this language come with its own task.
- `rm_mie_relative_index_u`: The Java package reaches the measured form through its propagate function.
- `rm_mie_single_scattering_albedo_i64`: The forms of this language come with its own task.
- `rm_mie_single_scattering_albedo_ratio`: The forms of this language come with its own task.
- `rm_mie_size_parameter_f32_u`: The Java package reaches the measured form through its propagate function.
- `rm_mie_size_parameter_i64`: The forms of this language come with its own task.
- `rm_mie_size_parameter_ratio`: The forms of this language come with its own task.
- `rm_mie_size_parameter_u`: The Java package reaches the measured form through its propagate function.
- `rm_mie_terms_i64`: The forms of this language come with its own task.
- `rm_mie_terms_ratio`: The forms of this language come with its own task.
- `rm_mie_wavelength_from_size_parameter_f32_u`: The Java package reaches the measured form through its propagate function.
- `rm_mie_wavelength_from_size_parameter_i64`: The forms of this language come with its own task.
- `rm_mie_wavelength_from_size_parameter_ratio`: The forms of this language come with its own task.
- `rm_mie_wavelength_from_size_parameter_u`: The Java package reaches the measured form through its propagate function.
- `rm_mie_work_len_i64`: The forms of this language come with its own task.
- `rm_mie_work_len_ratio`: The forms of this language come with its own task.

<!-- kotlin-functions:end -->

## Release notes

No release yet.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-mie/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-mie/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
