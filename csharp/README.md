# ricemath-mie for C# and .NET

**Languages:** [Rust](https://github.com/ricemath/ricemath-mie/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-mie/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-mie/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-mie/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-mie/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-mie/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-mie/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-mie/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-mie/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-mie/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-mie/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-mie/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-mie/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-mie/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-mie/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-mie/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-mie/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-mie/blob/main/cobol/README.md)

RiceMath.Mie calculates how light scatters off a sphere (Mie theory). Give it the size of the sphere, its refractive index and the wavelength. It returns efficiencies, scattering amplitudes, Mueller elements and the phase function. It runs on .NET 10 and later, calls the ricemath-mie C library, and has no other dependency.

## Install

Build the library from the source. These steps work today. Run them from a copy of this repository:

```sh
cargo build --release -p ricemath-mie-capi
dotnet build csharp/src/RiceMath.Mie.csproj
dotnet add <your project> reference csharp/src/RiceMath.Mie.csproj
```

Then set the environment variable `RICEMATH_MIE_LIB` to the full path of the C library that Cargo built in `target/release/`. The file name is in the list below.

When the package is on NuGet, this command installs it:

```sh
dotnet add package RiceMath.Mie
```

When you use the NuGet package, it carries the C library in `runtimes/<rid>/native/` for these platforms: linux-x64, linux-arm64, osx-x64, osx-arm64 and win-x64. The platform win-arm64 is not built, so the package has no library for it. On a platform that is not in the list, build the C library yourself and set `RICEMATH_MIE_LIB`.

The library file is `libricemath_mie_capi.so` on Linux, `libricemath_mie_capi.dylib` on macOS and `ricemath_mie_capi.dll` on Windows. The loader looks in this order:

1. The file that the environment variable `RICEMATH_MIE_LIB` names.
2. The `runtimes/<rid>/native/` folder beside the assembly (the NuGet package puts the file there).
3. The system search path.

If none works, the exception names `RICEMATH_MIE_LIB` and the expected file name.

## Quick start

```csharp
using RiceMath.Mie;

var m = new Complex(1.5, 0.01);
double x = Scattering.SizeParameter(0.5, 1.0, 1.0);
Console.WriteLine($"x = {x:F4}");
Console.WriteLine($"Qext = {Scattering.QExt(x, m):F6}");
Console.WriteLine($"Qsca = {Scattering.QSca(x, m):F6}");
Console.WriteLine($"g = {Scattering.Asymmetry(x, m):F6}");
```

<!-- output of the complete example -->
```text
x = 3.1416
Qext = 3.437239
Qsca = 3.295080
g = 0.737776
```

### F#

```fsharp
open RiceMath.Mie

let m = Complex(1.5, 0.01)
let x = Scattering.SizeParameter(0.5, 1.0, 1.0)
printfn "Qext = %.6f" (Scattering.QExt(x, m))
```

### Visual Basic

```vb
Imports RiceMath.Mie

Dim m As New Complex(1.5, 0.01)
Dim x As Double = Scattering.SizeParameter(0.5, 1.0, 1.0)
Console.WriteLine("Qext = " & Scattering.QExt(x, m).ToString("F6"))
```

## Errors

When the C library rejects an input, the method throws `MieException`. It has `Kind` (`MieErrorKind`: `InvalidInput`, `NoValue`, `NullPointer`, `Panic` or `UnknownError`), `Field` (the name of the wrong argument), `Reason`, `Position`, `Set`, `Expected`, `Found`, `Index`, `ExpectedValue` and `FoundValue`. The bits of `Set` tell which of the last five are valid: 1, 2, 4, 8 and 16. The process goes on. A status code of the C library is never returned as a number.

```csharp
try
{
    Scattering.QExt(0.0, new Complex(1.5, 0.0));
}
catch (MieException e)
{
    Console.WriteLine($"{e.Kind} in {e.Field}: {e.Reason}");
}
```

<!-- output of the error example -->
```text
InvalidInput in x: must be finite and between 2^-20 and 1e4
```

## Functions

Call static methods on `Scattering`. Each calculation has a `double` overload and a `float` overload. Write `0.5`, not `0`: an integer literal picks the `float` overload. Use `Complex` with `double` and `ComplexF32` with `float`. Counts are `long`. Temporary work memory is allocated for you. Slices are `ReadOnlySpan<double>` or `ReadOnlySpan<float>`; output buffers are `Span<Complex>` or `Span<ComplexF32>`. `Version()` returns the version of the C library. Calls are safe on several threads.

The C header has no callback, so no method takes a delegate.

These C functions have no method:

- `rm_mie_error_kind`: the exception gives the kind as `MieException.Kind`, so a status code never reaches you.
- `rm_mie_error_kind_name`: the name of the kind is the name of the enum value.

Not in this language: Complex::new, Complex::real, Complex::conj, Complex::norm_sqr, Complex::abs, Complex::scale, Complex::is_finite, Float::from_f64, Float::to_f64, Float::abs, Float::min, Float::max, Float::sqrt, Float::cbrt, Float::sin, Float::cos, Float::hypot, Float::is_nan, Float::is_finite, rayleigh_q_sca_batch, rayleigh_q_abs_batch, rayleigh_q_ext_batch, batch_kernel, size_parameter_u, size_parameter_propagate, relative_index_u, relative_index_propagate, rayleigh_phase_u, rayleigh_phase_propagate, henyey_greenstein_phase_u, henyey_greenstein_phase_propagate, henyey_greenstein_sample_u, henyey_greenstein_sample_propagate, rayleigh_phase_sample_u, rayleigh_phase_sample_propagate, anomalous_diffraction_q_ext_u, anomalous_diffraction_q_ext_propagate, anomalous_diffraction_q_abs_u, anomalous_diffraction_q_abs_propagate, cross_section_u, cross_section_propagate, radius_from_size_parameter_u, radius_from_size_parameter_propagate, wavelength_from_size_parameter_u, wavelength_from_size_parameter_propagate, efficiency_from_cross_section_u, efficiency_from_cross_section_propagate, mass_extinction_coefficient_u, mass_extinction_coefficient_propagate, rayleigh_q_sca_u, rayleigh_q_sca_propagate, rayleigh_q_abs_u, rayleigh_q_abs_propagate, rayleigh_q_ext_u, rayleigh_q_ext_propagate, rayleigh_q_back_u, rayleigh_q_back_propagate, rayleigh_q_ext_second_order_u, rayleigh_q_ext_second_order_propagate

### Version

**In plain words:** Returns the version of the native library as text.

**Inputs:** none.

**Result:** A string such as `1.2.3`.

**It fails when:** It does not fail.

### Terms

```csharp
long Terms(double x)
long Terms(float x)
```

**In plain words:** Tells you how many wave contributions the calculation needs. Use it to size the two output slices for coefficients.

**More detail:** The result counts the wave orders retained in the [Mie series](https://en.wikipedia.org/wiki/Mie_scattering).
The term rule takes the integer part of the size parameter plus eight times its cube root plus three.
It uses `f64` even for `f32` inputs, so the count avoids rounding in the narrower type.

**How it fits:** Call this before [`Coefficients`](#coefficients) to size each output slice; use [`WorkLen`](#worklen) for temporary storage.

**Inputs:**

- `x`: dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.

**Result:** A `usize` element count.

**It fails when:** The size parameter breaks its limit above.

**Method:** Rounds down `x + 8 cbrt(x) + 3`, calculated in `f64`.

### WorkLen

```csharp
long WorkLen(double x)
long WorkLen(float x)
```

**In plain words:** Tells you how much temporary memory a full scattering calculation needs. Use it before you create a work slice.

**More detail:** The result counts temporary complex values rather than bytes.
The [Mie series](https://en.wikipedia.org/wiki/Mie_scattering) method stores one sequence for each of its two coefficient families, so it doubles the term count.
The integer result uses the same checked size range as the term rule.

**How it fits:** Call this before [`QExt`](#qext) or [`AmplitudeS1`](#amplitudes1), then supply that many complex values as work storage.

**Inputs:**

- `x`: dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.

**Result:** A `usize` count of complex elements, twice `terms(x)`.

**It fails when:** The size parameter breaks its limit above.

**Method:** Doubles the term count.

### Coefficients

```csharp
long Coefficients(double x, Complex m, Span<Complex> a, Span<Complex> b)
long Coefficients(float x, ComplexF32 m, Span<ComplexF32> a, Span<ComplexF32> b)
```

**In plain words:** Gives the separate wave contributions outside the particle. Use them when you need to build your own scattering calculation.

**More detail:** The two output sequences give the electric and magnetic multipole contributions outside the sphere.
The [Riccati-Bessel recurrence](https://en.wikipedia.org/wiki/Bessel_function#Riccati%E2%80%93Bessel_functions) method matches the fields at the sphere surface through ratios of radial wave functions.
It computes logarithmic derivatives downward and switches to radial ratios above the size parameter to avoid loss of small values in an upward recurrence.
Arithmetic stays in the chosen float type, apart from the term count; a nonfinite coefficient gives `NoValue`.

**How it fits:** Size each output with [`Terms`](#terms); use [`InternalCoefficients`](#internalcoefficients) for fields inside the sphere, or [`QSca`](#qsca) for a summed result.

**Inputs:**

- `x`: dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.
- `a`, `b`: writable slices of dimensionless complex output values; each needs at least `terms(x)` elements.

**Result:** The number of values written to each slice; order 1 starts at index 0. Extra elements stay unchanged. On failure, the used elements can hold partial results.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

**Method:** Uses downward and upward recurrences for the Mie coefficients.

### SizeParameter

```csharp
double SizeParameter(double radius, double wavelength, double nMedium)
float SizeParameter(float radius, float wavelength, float nMedium)
```

**In plain words:** Compares the particle size with the light wavelength in its surroundings. Use it to turn measured lengths into the input for scattering functions.

**More detail:** The result compares the sphere radius with the wavelength inside the surrounding medium.
The [size-parameter definition](https://en.wikipedia.org/wiki/Size_parameter) multiplies radius by two pi and medium index, then divides by vacuum wavelength.
The two lengths must share a unit; the output can lie outside the range accepted by the Mie functions.

**How it fits:** Pair it with [`RelativeIndex`](#relativeindex) before [`QExt`](#qext); use [`RadiusFromSizeParameter`](#radiusfromsizeparameter) to reverse the conversion.

**Inputs:**

- `radius`: particle radius in your chosen length unit; finite and greater than 0.
- `wavelength`: vacuum wavelength in the same length unit as radius; finite and greater than 0.
- `nMedium`: dimensionless real index of the surrounding medium; finite and greater than 0.

**Result:** Dimensionless size parameter; the result is not restricted to the Mie input range.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

**Method:** Multiplies radius by two pi and medium index, then divides by vacuum wavelength.

### RelativeIndex

```csharp
Complex RelativeIndex(Complex m, double nMedium)
ComplexF32 RelativeIndex(ComplexF32 m, float nMedium)
```

**In plain words:** Compares the optical material of the particle with its surroundings. Use it before a scattering call when you have the particle and medium indices.

**More detail:** The result expresses the particle optical index relative to its surroundings.
The [relative refractive index](https://en.wikipedia.org/wiki/Refractive_index) method divides both complex parts of the particle index by the positive real medium index.
It checks the particle index first, but does not cap the modulus of the divided result for a subsequent Mie call.

**How it fits:** Use it with [`SizeParameter`](#sizeparameter) before [`Coefficients`](#coefficients) or another Mie result function.

**Inputs:**

- `mParticle`: dimensionless particle complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.
- `nMedium`: dimensionless real index of the surrounding medium; finite and greater than 0.

**Result:** Dimensionless complex relative index; its modulus is not capped, so check its range before a Mie call.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

**Method:** Divides each particle-index part by the real medium index.

### CrossSection

```csharp
double CrossSection(double q, double radius)
float CrossSection(float q, float radius)
```

**In plain words:** Turns an efficiency into an effective area. Use it to calculate how strongly one particle affects the light beam.

**More detail:** The result expresses the light interaction as an effective area.
The [scattering cross-section definition](https://en.wikipedia.org/wiki/Scattering_cross_section) multiplies efficiency by pi times radius squared.
The function accepts only nonnegative efficiency, so a small negative absorption value from rounding must be resolved before conversion.

**How it fits:** Feed it an efficiency from [`QExt`](#qext) or [`QSca`](#qsca); reverse the conversion with [`EfficiencyFromCrossSection`](#efficiencyfromcrosssection).

**Inputs:**

- `q`: dimensionless efficiency; finite and at least 0.
- `radius`: particle radius in your chosen length unit; finite and greater than 0.

**Result:** Effective area in your length unit squared.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

**Method:** Multiplies efficiency by the circular outline area.

### RayleighQSca

```csharp
double RayleighQSca(double x, Complex m)
float RayleighQSca(float x, ComplexF32 m)
```

**In plain words:** Estimates how much light a very small sphere redirects. Use it when the sphere is much smaller than the wavelength.

**More detail:** The result estimates total scattering efficiency from the sphere dipole response.
The [Rayleigh method](https://en.wikipedia.org/wiki/Rayleigh_scattering) multiplies the squared modulus of the index response by size to the fourth power and eight thirds.
Both size and index modulus times size must be much smaller than one for the approximation; the implementation checks positive size but does not enforce those conditions.

**How it fits:** Use [`QSca`](#qsca) for the full Mie series, or combine with [`RayleighQAbs`](#rayleighqabs) through [`RayleighQExt`](#rayleighqext).

**Inputs:**

- `x`: dimensionless size parameter; finite and greater than 0; no upper input limit.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.

**Result:** Dimensionless scattering efficiency. Small-size validity is not checked. No work slice is needed.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite. A zero denominator in the small-sphere response also gives no value.

**Method:** Uses the Rayleigh dipole expression.

### RayleighQAbs

```csharp
double RayleighQAbs(double x, Complex m)
float RayleighQAbs(float x, ComplexF32 m)
```

**In plain words:** Estimates how much light energy a very small sphere takes in. Use it to estimate heating in the small-sphere limit.

**More detail:** The result estimates absorption efficiency from the sphere dipole response.
The [Rayleigh method](https://en.wikipedia.org/wiki/Rayleigh_scattering) multiplies the imaginary part of the index response by four times size.
The approximation needs both size and index modulus times size much smaller than one; a pole of the response or overflow gives `NoValue`.

**How it fits:** Use [`QAbs`](#qabs) for the full Mie series, or [`RayleighQExt`](#rayleighqext) to include small-sphere scattering.

**Inputs:**

- `x`: dimensionless size parameter; finite and greater than 0; no upper input limit.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.

**Result:** Dimensionless absorption efficiency. Small-size validity is not checked. No work slice is needed.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite. A zero denominator in the small-sphere response also gives no value.

**Method:** Uses the imaginary part of the Rayleigh dipole response.

### RayleighQExt

```csharp
double RayleighQExt(double x, Complex m)
float RayleighQExt(float x, ComplexF32 m)
```

**In plain words:** Estimates how much light a very small sphere removes from a beam. Use it when a small-sphere estimate is sufficient.

**More detail:** The result estimates beam removal as dipole scattering plus dipole absorption.
The [Rayleigh method](https://en.wikipedia.org/wiki/Rayleigh_scattering) adds the size-to-the-fourth scattering contribution and the size-linear absorption contribution from the same index response.
Small-size validity is the caller responsibility, and the result is checked for finiteness.

**How it fits:** Use [`RayleighQSca`](#rayleighqsca) and [`RayleighQAbs`](#rayleighqabs) for the parts, or [`QExt`](#qext) outside the small-sphere limit.

**Inputs:**

- `x`: dimensionless size parameter; finite and greater than 0; no upper input limit.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.

**Result:** Dimensionless extinction efficiency. Small-size validity is not checked. No work slice is needed.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite. A zero denominator in the small-sphere response also gives no value.

**Method:** Adds the Rayleigh scattering and absorption expressions.

### QExt

```csharp
double QExt(double x, Complex m)
float QExt(float x, ComplexF32 m)
```

**In plain words:** Tells you how much light the particle removes from the original beam. Use it to estimate the loss of light through a cloud of particles.

**More detail:** The result measures removal from the incoming beam relative to the sphere outline area.
The [Mie series](https://en.wikipedia.org/wiki/Mie_scattering) weights the real part of each coefficient pair by twice its order plus one, then scales the sum by two divided by size squared.
The full series uses the stated Mie input range and arithmetic in the selected float type.

**How it fits:** Prepare storage with [`WorkLen`](#worklen), then compare with [`QSca`](#qsca) and [`QAbs`](#qabs) or convert the result with [`CrossSection`](#crosssection).

**Inputs:**

- `x`: dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.
- `work`: writable slice of complex temporary values; at least `work_len(x)` elements; initial values do not matter.

**Result:** Dimensionless extinction efficiency.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

**Method:** Sums the real parts of the Mie coefficients.

### QSca

```csharp
double QSca(double x, Complex m)
float QSca(float x, ComplexF32 m)
```

**In plain words:** Tells you how much light the particle sends into other directions. Use it to separate redirected light from light taken in by the particle.

**More detail:** The result measures power redirected into all outgoing directions relative to the sphere outline area.
The [Mie series](https://en.wikipedia.org/wiki/Mie_scattering) weights the squared moduli of both coefficient families by twice their order plus one and scales their sum by two divided by size squared.
It uses the full checked Mie range rather than a small-sphere approximation.

**How it fits:** Use [`WorkLen`](#worklen) first; combine this result with [`QAbs`](#qabs) to interpret [`QExt`](#qext).

**Inputs:**

- `x`: dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.
- `work`: writable slice of complex temporary values; at least `work_len(x)` elements; initial values do not matter.

**Result:** Dimensionless scattering efficiency.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

**Method:** Sums squared moduli of the Mie coefficients.

### QAbs

```csharp
double QAbs(double x, Complex m)
float QAbs(float x, ComplexF32 m)
```

**In plain words:** Tells you how much light energy the particle takes in. Use it to estimate heating by light.

**More detail:** The result measures energy retained by the sphere relative to its outline area.
The [Mie series](https://en.wikipedia.org/wiki/Mie_scattering) subtracts the scattering sum from the extinction sum before applying their common size factor.
Cancellation can leave a small negative result for a nonabsorbing sphere; the implementation does not clamp it.

**How it fits:** Compare with [`QExt`](#qext) and [`QSca`](#qsca); use [`RayleighQAbs`](#rayleighqabs) when the small-sphere conditions apply.

**Inputs:**

- `x`: dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.
- `work`: writable slice of complex temporary values; at least `work_len(x)` elements; initial values do not matter.

**Result:** Dimensionless absorption efficiency; rounding can give a small negative value for a nonabsorbing sphere.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

**Method:** Subtracts the scattering sum from the extinction sum.

### Asymmetry

```csharp
double Asymmetry(double x, Complex m)
float Asymmetry(float x, ComplexF32 m)
```

**In plain words:** Tells you whether scattered light mostly goes forward or backward. Use it when a model needs one number for the direction bias.

**More detail:** The result is the average outgoing angle cosine, weighted by scattered power.
The [Mie series](https://en.wikipedia.org/wiki/Mie_scattering) combines products from neighboring wave orders and the two coefficient families, then divides by total scattering.
Zero scattering makes the ratio undefined, and the finite-result check returns `NoValue`.

**How it fits:** Use it with [`QSca`](#qsca) to interpret [`QPr`](#qpr), or as a bias for the approximate [`HenyeyGreensteinPhase`](#henyeygreensteinphase).

**Inputs:**

- `x`: dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.
- `work`: writable slice of complex temporary values; at least `work_len(x)` elements; initial values do not matter.

**Result:** Dimensionless mean cosine of the scattering angle.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite. Zero scattering makes the mean undefined.

**Method:** Divides the direction-weighted scattering sum by the scattering sum.

### QPr

```csharp
double QPr(double x, Complex m)
float QPr(float x, ComplexF32 m)
```

**In plain words:** Tells you how strongly light pushes the particle along the incoming beam. Use it to estimate force from light.

**More detail:** The result measures the momentum transferred along the incoming beam relative to the incident momentum on the sphere outline.
The [Mie series](https://en.wikipedia.org/wiki/Mie_scattering) subtracts direction-weighted scattering from extinction, equivalent to extinction minus asymmetry times scattering efficiency.
It computes this combination directly from the sums, so it does not divide by a possibly zero scattering efficiency.

**How it fits:** Compare with [`Asymmetry`](#asymmetry), [`QExt`](#qext) and [`QSca`](#qsca) to separate beam loss from the effect of scattering direction.

**Inputs:**

- `x`: dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.
- `work`: writable slice of complex temporary values; at least `work_len(x)` elements; initial values do not matter.

**Result:** Dimensionless radiation pressure efficiency.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

**Method:** Combines extinction with the direction-weighted scattering sum.

### QBack

```csharp
double QBack(double x, Complex m)
float QBack(float x, ComplexF32 m)
```

**In plain words:** Tells you how strongly the particle returns light toward its source. Use it for a sensor that receives light from the direction it sends it.

**More detail:** The result measures the return in exactly the backward direction using the stated four-pi convention.
The [Mie series](https://en.wikipedia.org/wiki/Mie_scattering) alternates signs between wave orders in the difference of the coefficient families, then squares the sum modulus and divides by size squared.
It uses the full checked Mie range; small backward returns can be sensitive to cancellation.

**How it fits:** Use [`BackAmplitude`](#backamplitude) for the complex return wave, or [`LidarRatio`](#lidarratio) to compare that return with beam loss.

**Inputs:**

- `x`: dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.
- `work`: writable slice of complex temporary values; at least `work_len(x)` elements; initial values do not matter.

**Result:** Dimensionless backscattering efficiency: four pi times the backward cross section per steradian, divided by the circular outline area.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

**Method:** Sums alternating Mie coefficient differences and takes the squared modulus.

### AmplitudeS1

```csharp
Complex AmplitudeS1(double x, Complex m, double mu)
ComplexF32 AmplitudeS1(float x, ComplexF32 m, float mu)
```

**In plain words:** Tells you the scattered wave strength and timing for light polarized perpendicular to the scattering plane. Use it at the direction you want to observe.

**More detail:** The complex result describes the outgoing wave for the perpendicular polarization component.
The [Mie series](https://en.wikipedia.org/wiki/Mie_scattering) combines both coefficient families with angle-dependent factors generated by recurrence.
The cosine range includes both endpoints, and arithmetic uses the chosen float type.

**How it fits:** Call [`WorkLen`](#worklen) first; pair this with [`AmplitudeS2`](#amplitudes2) or use [`MuellerS11`](#muellers11) for unpolarized intensity.

**Inputs:**

- `x`: dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.
- `mu`: dimensionless cosine of the scattering angle; finite, from -1 to 1, inclusive.
- `work`: writable slice of complex temporary values; at least `work_len(x)` elements; initial values do not matter.

**Result:** A dimensionless complex amplitude.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

**Method:** Sums the angular Mie series with angular recurrences.

### AmplitudeS2

```csharp
Complex AmplitudeS2(double x, Complex m, double mu)
ComplexF32 AmplitudeS2(float x, ComplexF32 m, float mu)
```

**In plain words:** Tells you the scattered wave strength and timing for light polarized parallel to the scattering plane. Use it at the direction you want to observe.

**More detail:** The complex result describes the outgoing wave for the parallel polarization component.
The [Mie series](https://en.wikipedia.org/wiki/Mie_scattering) exchanges the angular factors attached to the two coefficient families compared with the perpendicular amplitude.
The cosine range includes both endpoints, and arithmetic uses the chosen float type.

**How it fits:** Pair it with [`AmplitudeS1`](#amplitudes1) for polarization calculations; use [`ForwardAmplitude`](#forwardamplitude) when only the forward direction matters.

**Inputs:**

- `x`: dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.
- `mu`: dimensionless cosine of the scattering angle; finite, from -1 to 1, inclusive.
- `work`: writable slice of complex temporary values; at least `work_len(x)` elements; initial values do not matter.

**Result:** A dimensionless complex amplitude.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

**Method:** Sums the angular Mie series with angular recurrences.

### MuellerS11

```csharp
double MuellerS11(double x, Complex m, double mu)
float MuellerS11(float x, ComplexF32 m, float mu)
```

**In plain words:** Tells you the scattered intensity factor for light with no preferred polarization. Use it to compare brightness at different angles.

**More detail:** The result gives the intensity factor for incident light with no preferred polarization.
The [Mueller calculus](https://en.wikipedia.org/wiki/Mueller_calculus) method averages the squared moduli of the two amplitudes.
It inherits the Mie size and index limits and checks the final intensity for finiteness.

**How it fits:** Use [`AmplitudeS1`](#amplitudes1) and [`AmplitudeS2`](#amplitudes2) for wave information, or [`PhaseFunction`](#phasefunction) for a normalized angular density.

**Inputs:**

- `x`: dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.
- `mu`: dimensionless cosine of the scattering angle; finite, from -1 to 1, inclusive.
- `work`: writable slice of complex temporary values; at least `work_len(x)` elements; initial values do not matter.

**Result:** Dimensionless S11 intensity element.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

**Method:** Averages the two squared amplitude moduli.

### MuellerS12

```csharp
double MuellerS12(double x, Complex m, double mu)
float MuellerS12(float x, ComplexF32 m, float mu)
```

**In plain words:** Tells you how two perpendicular linear polarizations differ in intensity. Use it as the S12 part of a polarization calculation.

**More detail:** The result records the signed difference between the two linear polarization intensity factors.
The [Mueller calculus](https://en.wikipedia.org/wiki/Mueller_calculus) method subtracts the perpendicular squared amplitude from the parallel one and halves the difference.
Cancellation can reduce precision when the two intensities nearly agree; the full Mie input limits still apply.

**How it fits:** Read it with [`MuellerS11`](#muellers11); [`LinearPolarization`](#linearpolarization) returns the corresponding perpendicular preference as a ratio.

**Inputs:**

- `x`: dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.
- `mu`: dimensionless cosine of the scattering angle; finite, from -1 to 1, inclusive.
- `work`: writable slice of complex temporary values; at least `work_len(x)` elements; initial values do not matter.

**Result:** Dimensionless S12 element, with the S2 intensity minus the S1 intensity convention.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

**Method:** Takes half the difference of the squared amplitude moduli.

### MuellerS33

```csharp
double MuellerS33(double x, Complex m, double mu)
float MuellerS33(float x, ComplexF32 m, float mu)
```

**In plain words:** Tells you how scattering keeps part of the relation between two polarization directions. Use it as the S33 part of a Mueller matrix.

**More detail:** The result retains information about the relative timing of the two polarization components.
The [Mueller calculus](https://en.wikipedia.org/wiki/Mueller_calculus) method takes the real part of the parallel amplitude times the conjugate of the perpendicular amplitude.
The amplitude input limits apply, and a nonfinite product gives `NoValue`.

**How it fits:** Use [`MuellerS34`](#muellers34) for the imaginary part of the same product, together with [`MuellerS11`](#muellers11) and [`MuellerS12`](#muellers12).

**Inputs:**

- `x`: dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.
- `mu`: dimensionless cosine of the scattering angle; finite, from -1 to 1, inclusive.
- `work`: writable slice of complex temporary values; at least `work_len(x)` elements; initial values do not matter.

**Result:** Dimensionless S33 element.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

**Method:** Takes the real part of S2 times the conjugate of S1.

### MuellerS34

```csharp
double MuellerS34(double x, Complex m, double mu)
float MuellerS34(float x, ComplexF32 m, float mu)
```

**In plain words:** Tells you how scattering transfers between tilted linear and circular polarization. Use it as the S34 part of a Mueller matrix.

**More detail:** The result describes coupling between tilted linear and circular polarization components.
The [Mueller calculus](https://en.wikipedia.org/wiki/Mueller_calculus) method takes the imaginary part of the parallel amplitude times the conjugate of the perpendicular amplitude.
Its sign follows the stated time convention; a nonfinite product gives `NoValue`.

**How it fits:** Pair it with [`MuellerS33`](#muellers33) for the real part, or inspect [`AmplitudeS1`](#amplitudes1) and [`AmplitudeS2`](#amplitudes2) directly.

**Inputs:**

- `x`: dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.
- `mu`: dimensionless cosine of the scattering angle; finite, from -1 to 1, inclusive.
- `work`: writable slice of complex temporary values; at least `work_len(x)` elements; initial values do not matter.

**Result:** Dimensionless S34 element, for time factor `exp(-i omega t)` and positive imaginary index for absorption.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

**Method:** Takes the imaginary part of S2 times the conjugate of S1.

### PhaseFunction

```csharp
double PhaseFunction(double x, Complex m, double mu)
float PhaseFunction(float x, ComplexF32 m, float mu)
```

**In plain words:** Tells you which directions scattered light is likely to take. Use it to compare directions without changing the total scattered power.

**More detail:** The result is an angular probability density whose integral over the sphere is one.
The [Mie series](https://en.wikipedia.org/wiki/Mie_scattering) method divides the sum of squared amplitudes by four pi times the scattering sum.
The normalization is undefined when scattering vanishes, so a nonfinite ratio gives `NoValue`.

**How it fits:** Use [`MuellerS11`](#muellers11) for the intensity before normalization, or [`HenyeyGreensteinPhase`](#henyeygreensteinphase) for a simpler angular model.

**Inputs:**

- `x`: dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.
- `mu`: dimensionless cosine of the scattering angle; finite, from -1 to 1, inclusive.
- `work`: writable slice of complex temporary values; at least `work_len(x)` elements; initial values do not matter.

**Result:** Phase function in sr^-1, with integral 1 over all directions for unpolarized incident light.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite. Zero scattering makes the function undefined.

**Method:** Divides angular intensity by the total scattering normalization.

### LinearPolarization

```csharp
double LinearPolarization(double x, Complex m, double mu)
float LinearPolarization(float x, ComplexF32 m, float mu)
```

**In plain words:** Tells you how strongly scattered light prefers one linear polarization direction. Use it for light that starts with no preferred polarization.

**More detail:** The result measures preference for perpendicular over parallel linear polarization.
The [Mueller calculus](https://en.wikipedia.org/wiki/Mueller_calculus) method divides the perpendicular-minus-parallel intensity difference by their sum.
A direction with zero total intensity has no defined polarization ratio and gives `NoValue`.

**How it fits:** Compare [`MuellerS12`](#muellers12) with [`MuellerS11`](#muellers11), remembering the opposite sign of the S12 difference.

**Inputs:**

- `x`: dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.
- `mu`: dimensionless cosine of the scattering angle; finite, from -1 to 1, inclusive.
- `work`: writable slice of complex temporary values; at least `work_len(x)` elements; initial values do not matter.

**Result:** Dimensionless degree of linear polarization; positive values prefer the direction perpendicular to the scattering plane.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite. Zero intensity makes polarization undefined.

**Method:** Divides the difference of the S1 and S2 intensities by their sum.

### InternalCoefficients

```csharp
long InternalCoefficients(double x, Complex m, Span<Complex> a, Span<Complex> b)
long InternalCoefficients(float x, ComplexF32 m, Span<ComplexF32> a, Span<ComplexF32> b)
```

**In plain words:** Gives the separate wave contributions inside the particle. Use them to study the light within the material.

**More detail:** The output sequences describe the wave inside the sphere rather than the wave sent outward.
The [Riccati-Bessel recurrence](https://en.wikipedia.org/wiki/Bessel_function#Riccati%E2%80%93Bessel_functions) method combines logarithmic derivatives with ratios that enforce the surface conditions.
Its internal radial functions can overflow for a large imaginary part of the index times size, so valid inputs can still give `NoValue`.

**How it fits:** Use [`Terms`](#terms) for the two output lengths; choose [`Coefficients`](#coefficients) when you need the external scattering contributions.

**Inputs:**

- `x`: dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.
- `c`, `d`: writable slices of dimensionless complex output values; each needs at least `terms(x)` elements.

**Result:** The number of values written to each slice, starting with order 1 at index 0. Extra elements stay unchanged. Used elements can hold partial results on failure.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite. A large imaginary part of the internal size can cause overflow.

**Method:** Uses logarithmic-derivative recurrences and internal-field ratios.

### ForwardAmplitude

```csharp
Complex ForwardAmplitude(double x, Complex m)
ComplexF32 ForwardAmplitude(float x, ComplexF32 m)
```

**In plain words:** Tells you the wave strength and timing straight ahead. Use it when you only need the forward direction.

**More detail:** The result is the common value of the two amplitudes straight ahead.
The endpoint [Mie series](https://en.wikipedia.org/wiki/Mie_scattering) sums coefficient pairs with half their wave-order weight, from highest order to lowest.
This avoids the angular recurrence at the endpoint but still uses the full Mie range and work storage.

**How it fits:** Use [`AmplitudeS1`](#amplitudes1) for other directions, or [`QExtOpticalTheorem`](#qextopticaltheorem) to turn the forward wave into extinction.

**Inputs:**

- `x`: dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.
- `work`: writable slice of complex temporary values; at least `work_len(x)` elements; initial values do not matter.

**Result:** Dimensionless complex amplitude, equal to both S1 and S2 in the forward direction.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

**Method:** Sums coefficient pairs from highest order to lowest order.

### BackAmplitude

```csharp
Complex BackAmplitude(double x, Complex m)
ComplexF32 BackAmplitude(float x, ComplexF32 m)
```

**In plain words:** Tells you the wave strength and timing straight back toward the source. Use it when you only need the return direction.

**More detail:** The result is the perpendicular amplitude straight back toward the source.
The endpoint [Mie series](https://en.wikipedia.org/wiki/Mie_scattering) sums alternating coefficient differences with half their wave-order weight, from highest order to lowest.
The parallel amplitude has the opposite sign there; both use the same full Mie input range.

**How it fits:** Use [`AmplitudeS2`](#amplitudes2) for the parallel wave at an arbitrary angle, or [`QBack`](#qback) for backward power efficiency.

**Inputs:**

- `x`: dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.
- `work`: writable slice of complex temporary values; at least `work_len(x)` elements; initial values do not matter.

**Result:** Dimensionless complex S1 amplitude; backward S2 has the opposite sign.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

**Method:** Sums alternating coefficient differences from highest order to lowest order.

### QExtOpticalTheorem

```csharp
double QExtOpticalTheorem(double x, Complex m)
float QExtOpticalTheorem(float x, ComplexF32 m)
```

**In plain words:** Tells you the beam loss from the wave that travels straight ahead. Use it to connect forward wave strength with total light removal.

**More detail:** The result is extinction recovered from the forward scattered wave.
The [optical theorem](https://en.wikipedia.org/wiki/Optical_theorem) uses four times the real forward amplitude divided by size squared in this library convention.
It inherits the forward-amplitude input checks and finite-result checks.

**How it fits:** Compare with [`QExt`](#qext) as a consistency check; use [`ForwardAmplitude`](#forwardamplitude) when you need the complex wave itself.

**Inputs:**

- `x`: dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.
- `work`: writable slice of complex temporary values; at least `work_len(x)` elements; initial values do not matter.

**Result:** Dimensionless extinction efficiency.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

**Method:** Uses the real forward amplitude through the optical theorem, the relation between forward amplitude and extinction.

### LidarRatio

```csharp
double LidarRatio(double x, Complex m)
float LidarRatio(float x, ComplexF32 m)
```

**In plain words:** Tells you how beam loss compares with the light returned to its source. Use it to interpret a laser return from particles.

**More detail:** The result compares removal from a beam with the return per unit solid angle toward its source.
The [Mie series](https://en.wikipedia.org/wiki/Mie_scattering) forms extinction and the alternating backward sum, then divides their corresponding powers with the four-pi factor.
A zero backward return cannot define the ratio and gives `NoValue`.

**How it fits:** Use [`QExt`](#qext) for the beam-loss efficiency alone, or [`QBack`](#qback) for the backward efficiency alone.

**Inputs:**

- `x`: dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.
- `work`: writable slice of complex temporary values; at least `work_len(x)` elements; initial values do not matter.

**Result:** Extinction cross section divided by the backward cross section per steradian, in sr.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite. Zero backward return makes the ratio undefined.

**Method:** Divides extinction by backscattering and multiplies by four pi.

### SingleScatteringAlbedo

```csharp
double SingleScatteringAlbedo(double x, Complex m)
float SingleScatteringAlbedo(float x, ComplexF32 m)
```

**In plain words:** Tells you what share of the removed light is redirected rather than taken in. Use it to distinguish reflective particles from absorbing particles.

**More detail:** The result is the fraction of removed power that is scattered rather than absorbed.
The [Mie series](https://en.wikipedia.org/wiki/Mie_scattering) divides its scattering sum by its extinction sum.
It rejects zero extinction and an index equal to the medium, then clamps a finite ratio to the physical interval after rounding.

**How it fits:** Compare [`QSca`](#qsca) with [`QExt`](#qext) to see the two parts of this ratio; use [`QAbs`](#qabs) for absorbed power.

**Inputs:**

- `x`: dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.
- `work`: writable slice of complex temporary values; at least `work_len(x)` elements; initial values do not matter.

**Result:** Dimensionless scattering-to-extinction ratio, limited to [0, 1] after rounding.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite. Zero extinction or an index equal to the medium makes the ratio undefined.

**Method:** Divides the scattering sum by the extinction sum.

### AnomalousDiffractionQExt

```csharp
double AnomalousDiffractionQExt(double x, Complex m)
float AnomalousDiffractionQExt(float x, ComplexF32 m)
```

**In plain words:** Estimates how much light a large sphere removes from the beam. Use it when the particle index is close to the medium index.

**More detail:** The result estimates beam removal for a large sphere with a relative index close to one.
The [anomalous diffraction method](https://en.wikipedia.org/wiki/Anomalous_diffraction_theory) combines attenuation and the wave delay across the sphere in a complex expression.
The implementation switches to a Taylor series near zero to avoid cancellation, but does not check the physical approximation conditions.

**How it fits:** Use [`AnomalousDiffractionQAbs`](#anomalousdiffractionqabs) for the absorbed part, or [`QExt`](#qext) for the full Mie series within its range.

**Inputs:**

- `x`: dimensionless size parameter; finite and greater than 0; no upper input limit.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.

**Result:** Dimensionless efficiency. The approximation needs x much greater than 1 and an index close to 1; these conditions are not checked.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

**Method:** Evaluates the anomalous diffraction expression with a series near zero.

### AnomalousDiffractionQAbs

```csharp
double AnomalousDiffractionQAbs(double x, Complex m)
float AnomalousDiffractionQAbs(float x, ComplexF32 m)
```

**In plain words:** Estimates how much light a large sphere takes in. Use it when the particle index is close to the medium index.

**More detail:** The result estimates absorption for a large sphere whose relative index is close to one.
The [anomalous diffraction method](https://en.wikipedia.org/wiki/Anomalous_diffraction_theory) uses an attenuation argument of four times size times the imaginary index.
A Taylor series handles arguments near zero; positive size alone does not ensure that this approximation is physically suitable.

**How it fits:** Pair it with [`AnomalousDiffractionQExt`](#anomalousdiffractionqext), or use [`QAbs`](#qabs) for the full Mie calculation within its range.

**Inputs:**

- `x`: dimensionless size parameter; finite and greater than 0; no upper input limit.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.

**Result:** Dimensionless efficiency. The approximation needs x much greater than 1 and an index close to 1; these conditions are not checked.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

**Method:** Evaluates the anomalous diffraction expression with a series near zero.

### MeanQExt

```csharp
double MeanQExt(ReadOnlySpan<double> xs, ReadOnlySpan<double> weights, Complex m)
float MeanQExt(ReadOnlySpan<float> xs, ReadOnlySpan<float> weights, ComplexF32 m)
```

**In plain words:** Tells you the mean efficiency for light removed from the beam by particles of different sizes. Use it when you have chosen sizes and their weights.

**More detail:** The result averages the efficiency for light removed from the beam, giving larger particle outlines more weight.
The [quadrature method](https://en.wikipedia.org/wiki/Numerical_integration) multiplies each supplied weight by size squared and its individual efficiency, then divides by the sum of area weights.
Weights are scaled by their largest value before summing to reduce overflow risk, but the caller must assess the integration error.

**How it fits:** Use [`QExt`](#qext) for one size, and [`WorkLen`](#worklen) at the largest size to prepare shared storage.

**Inputs:**

- `xs`: nonempty slice of dimensionless size parameters; each must be finite and meet the `x` limit of [2^-20, 1e4].
- `weights`: slice with the same length as `xs`; finite nonnegative weights in any one common unit.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.
- `work`: writable complex temporary values; at least `work_len(max(xs))` elements.

**Result:** Dimensionless efficiency weighted by both the supplied weights and particle outline areas.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite. All weights are zero. The function does not choose points or estimate integration error.

**Method:** Sums efficiencies at the supplied quadrature points with area weights.

### MeanQSca

```csharp
double MeanQSca(ReadOnlySpan<double> xs, ReadOnlySpan<double> weights, Complex m)
float MeanQSca(ReadOnlySpan<float> xs, ReadOnlySpan<float> weights, ComplexF32 m)
```

**In plain words:** Tells you the mean efficiency for light redirected by particles of different sizes. Use it when you have chosen sizes and their weights.

**More detail:** The result averages the efficiency for light redirected, giving larger particle outlines more weight.
The [quadrature method](https://en.wikipedia.org/wiki/Numerical_integration) multiplies each supplied weight by size squared and its individual efficiency, then divides by the sum of area weights.
Weights are scaled by their largest value before summing to reduce overflow risk, but the caller must assess the integration error.

**How it fits:** Use [`QSca`](#qsca) for one size, and [`WorkLen`](#worklen) at the largest size to prepare shared storage.

**Inputs:**

- `xs`: nonempty slice of dimensionless size parameters; each must be finite and meet the `x` limit of [2^-20, 1e4].
- `weights`: slice with the same length as `xs`; finite nonnegative weights in any one common unit.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.
- `work`: writable complex temporary values; at least `work_len(max(xs))` elements.

**Result:** Dimensionless efficiency weighted by both the supplied weights and particle outline areas.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite. All weights are zero. The function does not choose points or estimate integration error.

**Method:** Sums efficiencies at the supplied quadrature points with area weights.

### MeanQAbs

```csharp
double MeanQAbs(ReadOnlySpan<double> xs, ReadOnlySpan<double> weights, Complex m)
float MeanQAbs(ReadOnlySpan<float> xs, ReadOnlySpan<float> weights, ComplexF32 m)
```

**In plain words:** Tells you the mean efficiency for light taken in by particles of different sizes. Use it when you have chosen sizes and their weights.

**More detail:** The result averages the efficiency for light absorbed, giving larger particle outlines more weight.
The [quadrature method](https://en.wikipedia.org/wiki/Numerical_integration) multiplies each supplied weight by size squared and its individual efficiency, then divides by the sum of area weights.
Weights are scaled by their largest value before summing to reduce overflow risk, but the caller must assess the integration error.

**How it fits:** Use [`QAbs`](#qabs) for one size, and [`WorkLen`](#worklen) at the largest size to prepare shared storage.

**Inputs:**

- `xs`: nonempty slice of dimensionless size parameters; each must be finite and meet the `x` limit of [2^-20, 1e4].
- `weights`: slice with the same length as `xs`; finite nonnegative weights in any one common unit.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.
- `work`: writable complex temporary values; at least `work_len(max(xs))` elements.

**Result:** Dimensionless efficiency weighted by both the supplied weights and particle outline areas.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite. All weights are zero. The function does not choose points or estimate integration error.

**Method:** Sums efficiencies at the supplied quadrature points with area weights.

### HenyeyGreensteinPhase

```csharp
double HenyeyGreensteinPhase(double g, double mu)
float HenyeyGreensteinPhase(float g, float mu)
```

**In plain words:** Gives a simple estimate of the chance of scattering in a direction. Use it when you know the forward bias but do not need the full sphere calculation.

**More detail:** The result is an angular probability density specified by one mean-cosine parameter.
The [Henyey-Greenstein method](https://en.wikipedia.org/wiki/Henyey%E2%80%93Greenstein_phase_function) divides one minus bias squared by four pi times an angle-dependent factor raised to the three-halves power.
The implementation requires bias strictly between the endpoints; it does not reproduce all details of a Mie angular pattern.

**How it fits:** Use [`Asymmetry`](#asymmetry) to obtain a sphere bias, [`HenyeyGreensteinSample`](#henyeygreensteinsample) to draw directions, or [`PhaseFunction`](#phasefunction) for the Mie pattern.

**Inputs:**

- `g`: dimensionless forward bias; finite and strictly between -1 and 1.
- `mu`: dimensionless cosine of the scattering angle; finite, from -1 to 1, inclusive.

**Result:** Phase function in sr^-1, with integral 1 over all directions.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

**Method:** Evaluates the Henyey-Greenstein expression.

### HenyeyGreensteinSample

```csharp
double HenyeyGreensteinSample(double g, double u)
float HenyeyGreensteinSample(float g, float u)
```

**In plain words:** Chooses a scattering direction from a random number and a forward bias. Use it to follow light through many scattering events.

**More detail:** The result turns a uniform random number into an outgoing angle cosine with the requested forward bias.
The [inverse transform sampling](https://en.wikipedia.org/wiki/Inverse_transform_sampling) method solves the cumulative Henyey-Greenstein distribution.
It uses a first-order expansion for bias modulus below 0.001 to avoid cancellation near zero bias, and returns the backward and forward endpoints exactly for the two uniform endpoints.

**How it fits:** Use [`HenyeyGreensteinPhase`](#henyeygreensteinphase) to evaluate the density; choose [`RayleighPhaseSample`](#rayleighphasesample) for the small-sphere angular model.

**Inputs:**

- `g`: dimensionless forward bias; finite and strictly between -1 and 1.
- `u`: dimensionless uniform sample; finite, from 0 to 1, inclusive.

**Result:** Dimensionless scattering-angle cosine; sample a separate uniform azimuth to obtain a full direction.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

**Method:** Inverts the cumulative Henyey-Greenstein distribution with a small-bias expansion when the bias modulus is below 0.001.

### RayleighPhase

```csharp
double RayleighPhase(double mu)
float RayleighPhase(float mu)
```

**In plain words:** Gives the relative chance of each direction for scattering by a very small sphere. Use it for light that starts with no preferred polarization.

**More detail:** The result is the angular density for unpolarized light in the dipole limit.
The [Rayleigh scattering](https://en.wikipedia.org/wiki/Rayleigh_scattering) method multiplies one plus cosine squared by three divided by sixteen pi.
It checks the cosine interval but takes no size or index, so the caller must decide whether the dipole model applies.

**How it fits:** Use [`RayleighPhaseSample`](#rayleighphasesample) to draw an angle from this density, or [`PhaseFunction`](#phasefunction) for the full sphere calculation.

**Inputs:**

- `mu`: dimensionless cosine of the scattering angle; finite, from -1 to 1, inclusive.

**Result:** Phase function in sr^-1, with integral 1 over all directions.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

**Method:** Evaluates the Rayleigh angular expression.

### RayleighPhaseSample

```csharp
double RayleighPhaseSample(double u)
float RayleighPhaseSample(float u)
```

**In plain words:** Chooses a scattering direction for a very small sphere from a random number. Use it to follow light through many small-particle scattering events.

**More detail:** The result is an angle cosine drawn from the unpolarized dipole angular distribution.
The [inverse transform sampling](https://en.wikipedia.org/wiki/Inverse_transform_sampling) method solves its cubic cumulative equation using square and cube roots.
A rearranged expression avoids subtracting nearly equal roots near the middle, and the uniform input includes both endpoints.

**How it fits:** Use [`RayleighPhase`](#rayleighphase) to evaluate this density, or [`HenyeyGreensteinSample`](#henyeygreensteinsample) for a model with adjustable forward bias.

**Inputs:**

- `u`: dimensionless uniform sample; finite, from 0 to 1, inclusive.

**Result:** Dimensionless scattering-angle cosine; sample a separate uniform azimuth to obtain a full direction.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

**Method:** Solves the cubic inverse of the cumulative Rayleigh distribution.

### RadiusFromSizeParameter

```csharp
double RadiusFromSizeParameter(double x, double wavelength, double nMedium)
float RadiusFromSizeParameter(float x, float wavelength, float nMedium)
```

**In plain words:** Tells you the particle radius for a chosen optical size. Use it when you know the wavelength and surrounding material.

**More detail:** The result recovers the sphere radius in the same length unit as the vacuum wavelength.
The [size-parameter definition](https://en.wikipedia.org/wiki/Size_parameter) is rearranged to divide size times wavelength by two pi times the medium index.
Every input must be positive and finite, but size is not limited to the full Mie range.

**How it fits:** Use [`SizeParameter`](#sizeparameter) to check the reverse conversion, or [`WavelengthFromSizeParameter`](#wavelengthfromsizeparameter) when wavelength is unknown.

**Inputs:**

- `x`: dimensionless size parameter; finite and greater than 0; no upper input limit.
- `wavelength`: vacuum wavelength in the same length unit as radius; finite and greater than 0.
- `nMedium`: dimensionless real index of the surrounding medium; finite and greater than 0.

**Result:** Radius in the wavelength length unit; no Mie size-range check is applied.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

**Method:** Inverts the size-parameter definition for radius.

### WavelengthFromSizeParameter

```csharp
double WavelengthFromSizeParameter(double x, double radius, double nMedium)
float WavelengthFromSizeParameter(float x, float radius, float nMedium)
```

**In plain words:** Tells you which vacuum wavelength gives a chosen optical size. Use it to choose light for a particle of known radius.

**More detail:** The result recovers the vacuum wavelength in the radius length unit.
The [size-parameter definition](https://en.wikipedia.org/wiki/Size_parameter) is rearranged to divide two pi times radius times medium index by size.
Positive finite inputs are required, and overflow of the computed wavelength gives `NoValue`.

**How it fits:** Use [`SizeParameter`](#sizeparameter) for the forward conversion, or [`RadiusFromSizeParameter`](#radiusfromsizeparameter) when radius is unknown.

**Inputs:**

- `x`: dimensionless size parameter; finite and greater than 0; no upper input limit.
- `radius`: particle radius in your chosen length unit; finite and greater than 0.
- `nMedium`: dimensionless real index of the surrounding medium; finite and greater than 0.

**Result:** Vacuum wavelength in the radius length unit; no Mie size-range check is applied.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

**Method:** Inverts the size-parameter definition for wavelength.

### EfficiencyFromCrossSection

```csharp
double EfficiencyFromCrossSection(double c, double radius)
float EfficiencyFromCrossSection(float c, float radius)
```

**In plain words:** Turns an effective area into an efficiency. Use it to compare results for particles with different radii.

**More detail:** The result removes the geometric area scale from an effective cross section.
The [scattering cross-section definition](https://en.wikipedia.org/wiki/Scattering_cross_section) divides the supplied area by pi times radius squared.
The area must use the square of the radius unit, and overflow or division producing a nonfinite result gives `NoValue`.

**How it fits:** Use [`CrossSection`](#crosssection) for the reverse conversion; compare the resulting efficiency with [`QExt`](#qext) or [`QSca`](#qsca).

**Inputs:**

- `c`: cross section in the radius length unit squared; finite and at least 0.
- `radius`: particle radius in your chosen length unit; finite and greater than 0.

**Result:** Dimensionless efficiency.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

**Method:** Divides cross section by the circular outline area.

### MassExtinctionCoefficient

```csharp
double MassExtinctionCoefficient(double qExt, double radius, double density)
float MassExtinctionCoefficient(float qExt, float radius, float density)
```

**In plain words:** Tells you the beam loss per unit mass of particles. Use it when your particle amount is given as a mass.

**More detail:** The result measures beam-removal area per unit particle mass.
The [mass attenuation coefficient](https://en.wikipedia.org/wiki/Mass_attenuation_coefficient) method divides the sphere extinction area by its mass, giving three times efficiency divided by four times density times radius.
Consistent length and density units are required, and the calculation assumes one uniform sphere.

**How it fits:** Obtain the efficiency with [`QExt`](#qext); use [`CrossSection`](#crosssection) when area per particle is the desired result.

**Inputs:**

- `QExt`: dimensionless extinction efficiency; finite and at least 0.
- `radius`: particle radius in your chosen length unit; finite and greater than 0.
- `density`: particle material mass per volume in units consistent with radius; finite and greater than 0.

**Result:** Area per mass; metres and kg/m^3 give m^2/kg.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

**Method:** Divides three times extinction efficiency by four times density and radius.

### RayleighQBack

```csharp
double RayleighQBack(double x, Complex m)
float RayleighQBack(float x, ComplexF32 m)
```

**In plain words:** Estimates how much light a very small sphere returns toward its source. Use it for a simple return-signal calculation.

**More detail:** The result estimates backward efficiency with the same convention as the full-series backward result.
The [Rayleigh method](https://en.wikipedia.org/wiki/Rayleigh_scattering) multiplies the squared modulus of the index response by four times size to the fourth power.
It needs size and index modulus times size much smaller than one, although the function does not enforce that regime.

**How it fits:** Compare with [`RayleighQSca`](#rayleighqsca) for all directions, or use [`QBack`](#qback) for the full Mie result.

**Inputs:**

- `x`: dimensionless size parameter; finite and greater than 0; no upper input limit.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.

**Result:** Dimensionless backscattering efficiency with the same convention as q_back. Small-size validity is not checked. No work slice is needed.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite. A zero denominator in the small-sphere response also gives no value.

**Method:** Uses the backward Rayleigh dipole expression.

### RayleighQExtSecondOrder

```csharp
double RayleighQExtSecondOrder(double x, Complex m)
float RayleighQExtSecondOrder(float x, ComplexF32 m)
```

**In plain words:** Estimates beam loss with a correction to the simplest small-sphere model. Use it when you need that extra small-size correction.

**More detail:** The result refines the leading small-sphere extinction estimate.
The [Rayleigh expansion](https://en.wikipedia.org/wiki/Rayleigh_scattering) adds a size-squared correction to the absorption response before including the dipole scattering contribution.
It remains a small-size approximation rather than an error estimate, and its validity is not checked automatically.

**How it fits:** Compare with [`RayleighQExt`](#rayleighqext), or choose [`QExt`](#qext) when the full series is needed.

**Inputs:**

- `x`: dimensionless size parameter; finite and greater than 0; no upper input limit.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.

**Result:** Dimensionless corrected extinction efficiency. Small-size validity is not checked. No work slice is needed.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite. A zero denominator in the small-sphere response also gives no value.

**Method:** Applies the second-order Rayleigh extinction expression.

## Numbers with an uncertainty

Each method of the table below has a second form with the same name. Plain calls do not change: they keep their signature, their result bits and their error messages. To go from the plain call to the uncertain call, give each input as `Measured(value, stdDev)`, in the order of the plain method. `Measured.Exact(x)` is an exact input, a complex input is a `MeasuredComplex` of two `Measured`, and the result is a `MeasuredResult`.

```csharp
double plain = Scattering.SizeParameter(0.5, 1.0, 1.0);
MeasuredResult measured = Scattering.SizeParameter(new Measured(0.5, 0.01), Measured.Exact(1.0), Measured.Exact(1.0));
Console.WriteLine($"plain x = {plain:F4}");
Console.WriteLine($"uncertain x = {measured.Value:F4} +/- {measured.StdDev:F4}");
```

<!-- output of the uncertain example -->
```text
plain x = 3.1416
uncertain x = 3.1416 +/- 0.0628
```

`Value` has the same bits as the plain result. `StdDev` is the square root of the sum over i and j of g[i] g[j] u[i] u[j] r[i][j]: g the partial derivatives, u the standard deviations, r the correlation matrix (the identity for the overloads). `Gradient` holds g. Methods with the ending `Propagate` take spans of values and standard deviations and an optional row-major correlation matrix. A `StdDev` of 0 is an exact input.

A warning is not a failure. When an input plus or minus 2 standard deviations leaves its range, the result is complete and `Warnings` names the input. `ToString` shows the warnings.

```csharp
MeasuredResult result = Scattering.HenyeyGreensteinPhase(new Measured(0.99, 0.01), Measured.Exact(0.2));
Console.WriteLine($"phase = {result.Value:F6} +/- {result.StdDev:F6}");
Console.WriteLine("warning: " + string.Join("; ", result.Warnings));
```

<!-- output of the warning example -->
```text
phase = 0.000794 +/- 0.000802
warning: near_limit: input g
```

An output with no usable standard deviation (a jump of the formula near the inputs) has `IsAvailable` false, and reading `Value` throws `MieException` with `Kind` `Unavailable` and the reason. A `StdDev` that is negative, infinite or NaN throws `MieException` with `Kind` `BadStdDev` and `Field` `std_dev`; a bad correlation matrix gives `BadCorrelation`. The methods are `SizeParameter`, `RelativeIndex`, `CrossSection`, `RadiusFromSizeParameter`, `WavelengthFromSizeParameter`, `EfficiencyFromCrossSection`, `MassExtinctionCoefficient`, `RayleighQSca`, `RayleighQAbs`, `RayleighQExt`, `RayleighQBack`, `RayleighQExtSecondOrder`, `AnomalousDiffractionQExt`, `AnomalousDiffractionQAbs`, `HenyeyGreensteinPhase`, `HenyeyGreensteinSample`, `RayleighPhase` and `RayleighPhaseSample`. They take `double` values; plain calls with `float` do not change.

## Release notes

Version 0.1.2 provides C# methods for all C functions that return values, in both precisions, with structured exceptions and safe concurrent calls.

Source and issues: https://github.com/ricemath/ricemath-mie/tree/main/csharp

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-mie/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-mie/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
