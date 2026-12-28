# ricemath-mie for Visual Basic

**Languages:** [Rust](https://github.com/ricemath/ricemath-mie/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-mie/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-mie/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-mie/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-mie/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-mie/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-mie/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-mie/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-mie/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-mie/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-mie/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-mie/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-mie/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-mie/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-mie/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-mie/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-mie/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-mie/blob/main/cobol/README.md)

RiceMath.Mie calculates how light scatters off a sphere (Mie theory). Give it the size of the sphere, its refractive index and the wavelength. It returns efficiencies, scattering amplitudes, Mueller elements and the phase function. This page is for VB.NET on .NET 10 or newer. Visual Basic has no wrapper of its own: it calls the assembly `RiceMath.Mie` of the C# package, which calls the ricemath-mie C library.

VBA in Office (Excel, Word and others) is not covered by this page. For Excel, use the page [Excel](../docs/excel.md).

## Install

Build the C library and the assembly from the source. Run these steps from a copy of this repository:

```sh
cargo build --release -p ricemath-mie-capi
dotnet build csharp/src/RiceMath.Mie.csproj
```

Add a project reference to the assembly in your `.vbproj` file:

```xml
<ItemGroup>
  <ProjectReference Include="path/to/csharp/src/RiceMath.Mie.csproj" />
</ItemGroup>
```

Then set the environment variable `RICEMATH_MIE_LIB` to the full path of the C library that Cargo built in `target/release/`. The file is `libricemath_mie_capi.so` on Linux, `libricemath_mie_capi.dylib` on macOS and `ricemath_mie_capi.dll` on Windows. If the library is not found, the exception names `RICEMATH_MIE_LIB` and the expected file name.

## Quick start

This is a complete program. Use `Option Strict On` and `Option Explicit On`.

```vb
Imports System.Globalization
Imports RiceMath.Mie

Module Program
    Sub Main()
        Dim m As New Complex(1.5, 0.01)
        Dim x As Double = Scattering.SizeParameter(0.5, 1.0, 1.0)
        Console.WriteLine("x = " & x.ToString("F4", CultureInfo.InvariantCulture))
        Console.WriteLine("Qext = " & Scattering.QExt(x, m).ToString("F6", CultureInfo.InvariantCulture))
        Console.WriteLine("Qsca = " & Scattering.QSca(x, m).ToString("F6", CultureInfo.InvariantCulture))
        Console.WriteLine("g = " & Scattering.Asymmetry(x, m).ToString("F6", CultureInfo.InvariantCulture))
    End Sub
End Module
```

<!-- output of the complete example -->
```text
x = 3.1416
Qext = 3.437239
Qsca = 3.295080
g = 0.737776
```

Write `0.5`, not `0`: an integer literal picks the `Single` overload.

## Errors

When the C library rejects an input, the call throws `MieException`. Read `Kind` (`InvalidInput`, `NoValue`, `NullPointer`, `Panic` or `UnknownError`), `Field` (the name of the wrong argument) and `Reason`. The exception also has `Position`, `Set`, `Expected`, `Found`, `Index`, `ExpectedValue` and `FoundValue`. The program goes on after you catch it.

```vb
Try
    Scattering.QExt(0.0, New Complex(1.5, 0.0))
Catch e As MieException
    Console.WriteLine(e.Kind.ToString() & " in " & e.Field & ": " & e.Reason)
End Try
```

<!-- output of the error example -->
```text
InvalidInput in x: must be finite and between 2^-20 and 1e4
```

## Functions

Call the shared methods of `Scattering`. Each calculation has a `Double` overload and a `Single` overload. Use `Complex` with `Double` and `ComplexF32` with `Single`. Counts are `Long`. Pass an array where the C# method takes a slice. `Version()` returns the version of the C library. Calls are safe on several threads. The names and the results are the same as in the [C# page](../csharp/README.md); this table has one line for each function.

| Function | What it does |
| --- | --- |
| [`Version`](#version) | Returns the version of the native library as text. |
| [`Terms`](#terms) | Tells you how many wave contributions the calculation needs. Use it to size the two output slices for coefficients. |
| [`WorkLen`](#worklen) | Tells you how much temporary memory a full scattering calculation needs. Use it before you create a work slice. |
| [`Coefficients`](#coefficients) | Gives the separate wave contributions outside the particle. Use them when you need to build your own scattering calculation. |
| [`SizeParameter`](#sizeparameter) | Compares the particle size with the light wavelength in its surroundings. Use it to turn measured lengths into the input for scattering functions. |
| [`RelativeIndex`](#relativeindex) | Compares the optical material of the particle with its surroundings. Use it before a scattering call when you have the particle and medium indices. |
| [`CrossSection`](#crosssection) | Turns an efficiency into an effective area. Use it to calculate how strongly one particle affects the light beam. |
| [`RayleighQSca`](#rayleighqsca) | Estimates how much light a very small sphere redirects. Use it when the sphere is much smaller than the wavelength. |
| [`RayleighQAbs`](#rayleighqabs) | Estimates how much light energy a very small sphere takes in. Use it to estimate heating in the small-sphere limit. |
| [`RayleighQExt`](#rayleighqext) | Estimates how much light a very small sphere removes from a beam. Use it when a small-sphere estimate is sufficient. |
| [`QExt`](#qext) | Tells you how much light the particle removes from the original beam. Use it to estimate the loss of light through a cloud of particles. |
| [`QSca`](#qsca) | Tells you how much light the particle sends into other directions. Use it to separate redirected light from light taken in by the particle. |
| [`QAbs`](#qabs) | Tells you how much light energy the particle takes in. Use it to estimate heating by light. |
| [`Asymmetry`](#asymmetry) | Tells you whether scattered light mostly goes forward or backward. Use it when a model needs one number for the direction bias. |
| [`QPr`](#qpr) | Tells you how strongly light pushes the particle along the incoming beam. Use it to estimate force from light. |
| [`QBack`](#qback) | Tells you how strongly the particle returns light toward its source. Use it for a sensor that receives light from the direction it sends it. |
| [`AmplitudeS1`](#amplitudes1) | Tells you the scattered wave strength and timing for light polarized perpendicular to the scattering plane. Use it at the direction you want to observe. |
| [`AmplitudeS2`](#amplitudes2) | Tells you the scattered wave strength and timing for light polarized parallel to the scattering plane. Use it at the direction you want to observe. |
| [`MuellerS11`](#muellers11) | Tells you the scattered intensity factor for light with no preferred polarization. Use it to compare brightness at different angles. |
| [`MuellerS12`](#muellers12) | Tells you how two perpendicular linear polarizations differ in intensity. Use it as the S12 part of a polarization calculation. |
| [`MuellerS33`](#muellers33) | Tells you how scattering keeps part of the relation between two polarization directions. Use it as the S33 part of a Mueller matrix. |
| [`MuellerS34`](#muellers34) | Tells you how scattering transfers between tilted linear and circular polarization. Use it as the S34 part of a Mueller matrix. |
| [`PhaseFunction`](#phasefunction) | Tells you which directions scattered light is likely to take. Use it to compare directions without changing the total scattered power. |
| [`LinearPolarization`](#linearpolarization) | Tells you how strongly scattered light prefers one linear polarization direction. Use it for light that starts with no preferred polarization. |
| [`InternalCoefficients`](#internalcoefficients) | Gives the separate wave contributions inside the particle. Use them to study the light within the material. |
| [`ForwardAmplitude`](#forwardamplitude) | Tells you the wave strength and timing straight ahead. Use it when you only need the forward direction. |
| [`BackAmplitude`](#backamplitude) | Tells you the wave strength and timing straight back toward the source. Use it when you only need the return direction. |
| [`QExtOpticalTheorem`](#qextopticaltheorem) | Tells you the beam loss from the wave that travels straight ahead. Use it to connect forward wave strength with total light removal. |
| [`LidarRatio`](#lidarratio) | Tells you how beam loss compares with the light returned to its source. Use it to interpret a laser return from particles. |
| [`SingleScatteringAlbedo`](#singlescatteringalbedo) | Tells you what share of the removed light is redirected rather than taken in. Use it to distinguish reflective particles from absorbing particles. |
| [`AnomalousDiffractionQExt`](#anomalousdiffractionqext) | Estimates how much light a large sphere removes from the beam. Use it when the particle index is close to the medium index. |
| [`AnomalousDiffractionQAbs`](#anomalousdiffractionqabs) | Estimates how much light a large sphere takes in. Use it when the particle index is close to the medium index. |
| [`MeanQExt`](#meanqext) | Tells you the mean efficiency for light removed from the beam by particles of different sizes. Use it when you have chosen sizes and their weights. |
| [`MeanQSca`](#meanqsca) | Tells you the mean efficiency for light redirected by particles of different sizes. Use it when you have chosen sizes and their weights. |
| [`MeanQAbs`](#meanqabs) | Tells you the mean efficiency for light taken in by particles of different sizes. Use it when you have chosen sizes and their weights. |
| [`HenyeyGreensteinPhase`](#henyeygreensteinphase) | Gives a simple estimate of the chance of scattering in a direction. Use it when you know the forward bias but do not need the full sphere calculation. |
| [`HenyeyGreensteinSample`](#henyeygreensteinsample) | Chooses a scattering direction from a random number and a forward bias. Use it to follow light through many scattering events. |
| [`RayleighPhase`](#rayleighphase) | Gives the relative chance of each direction for scattering by a very small sphere. Use it for light that starts with no preferred polarization. |
| [`RayleighPhaseSample`](#rayleighphasesample) | Chooses a scattering direction for a very small sphere from a random number. Use it to follow light through many small-particle scattering events. |
| [`RadiusFromSizeParameter`](#radiusfromsizeparameter) | Tells you the particle radius for a chosen optical size. Use it when you know the wavelength and surrounding material. |
| [`WavelengthFromSizeParameter`](#wavelengthfromsizeparameter) | Tells you which vacuum wavelength gives a chosen optical size. Use it to choose light for a particle of known radius. |
| [`EfficiencyFromCrossSection`](#efficiencyfromcrosssection) | Turns an effective area into an efficiency. Use it to compare results for particles with different radii. |
| [`MassExtinctionCoefficient`](#massextinctioncoefficient) | Tells you the beam loss per unit mass of particles. Use it when your particle amount is given as a mass. |
| [`RayleighQBack`](#rayleighqback) | Estimates how much light a very small sphere returns toward its source. Use it for a simple return-signal calculation. |
| [`RayleighQExtSecondOrder`](#rayleighqextsecondorder) | Estimates beam loss with a correction to the simplest small-sphere model. Use it when you need that extra small-size correction. |

These C functions have no method:

- `rm_mie_error_kind`: the exception gives the kind as `MieException.Kind`, so a status code never reaches you.
- `rm_mie_error_kind_name`: the name of the kind is the name of the enum value.

Not in this language: Complex::new, Complex::real, Complex::conj, Complex::norm_sqr, Complex::abs, Complex::scale, Complex::is_finite, Float::from_f64, Float::to_f64, Float::abs, Float::min, Float::max, Float::sqrt, Float::cbrt, Float::sin, Float::cos, Float::hypot, Float::is_nan, Float::is_finite, rayleigh_q_sca_batch, rayleigh_q_abs_batch, rayleigh_q_ext_batch, batch_kernel, size_parameter_u, size_parameter_propagate, relative_index_u, relative_index_propagate, rayleigh_phase_u, rayleigh_phase_propagate, henyey_greenstein_phase_u, henyey_greenstein_phase_propagate, henyey_greenstein_sample_u, henyey_greenstein_sample_propagate, rayleigh_phase_sample_u, rayleigh_phase_sample_propagate, anomalous_diffraction_q_ext_u, anomalous_diffraction_q_ext_propagate, anomalous_diffraction_q_abs_u, anomalous_diffraction_q_abs_propagate, cross_section_u, cross_section_propagate, radius_from_size_parameter_u, radius_from_size_parameter_propagate, wavelength_from_size_parameter_u, wavelength_from_size_parameter_propagate, efficiency_from_cross_section_u, efficiency_from_cross_section_propagate, mass_extinction_coefficient_u, mass_extinction_coefficient_propagate, rayleigh_q_sca_u, rayleigh_q_sca_propagate, rayleigh_q_abs_u, rayleigh_q_abs_propagate, rayleigh_q_ext_u, rayleigh_q_ext_propagate, rayleigh_q_back_u, rayleigh_q_back_propagate, rayleigh_q_ext_second_order_u, rayleigh_q_ext_second_order_propagate

### Version

**In plain words:** Returns the version of the native library as text.

**Inputs and result:** see `Version` in the [C# page](../csharp/README.md#version); the names and types are the same in Visual Basic, and `Double` and `Single` choose the precision.

**It fails when:** It does not fail.

### Terms

**In plain words:** Tells you how many wave contributions the calculation needs. Use it to size the two output slices for coefficients.

**Inputs and result:** see `Terms` in the [C# page](../csharp/README.md#terms); the names and types are the same in Visual Basic, and `Double` and `Single` choose the precision.

**It fails when:** The size parameter breaks its limit above.

### WorkLen

**In plain words:** Tells you how much temporary memory a full scattering calculation needs. Use it before you create a work slice.

**Inputs and result:** see `WorkLen` in the [C# page](../csharp/README.md#worklen); the names and types are the same in Visual Basic, and `Double` and `Single` choose the precision.

**It fails when:** The size parameter breaks its limit above.

### Coefficients

**In plain words:** Gives the separate wave contributions outside the particle. Use them when you need to build your own scattering calculation.

**Inputs and result:** see `Coefficients` in the [C# page](../csharp/README.md#coefficients); the names and types are the same in Visual Basic, and `Double` and `Single` choose the precision.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

### SizeParameter

**In plain words:** Compares the particle size with the light wavelength in its surroundings. Use it to turn measured lengths into the input for scattering functions.

**Inputs and result:** see `SizeParameter` in the [C# page](../csharp/README.md#sizeparameter); the names and types are the same in Visual Basic, and `Double` and `Single` choose the precision.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

### RelativeIndex

**In plain words:** Compares the optical material of the particle with its surroundings. Use it before a scattering call when you have the particle and medium indices.

**Inputs and result:** see `RelativeIndex` in the [C# page](../csharp/README.md#relativeindex); the names and types are the same in Visual Basic, and `Double` and `Single` choose the precision.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

### CrossSection

**In plain words:** Turns an efficiency into an effective area. Use it to calculate how strongly one particle affects the light beam.

**Inputs and result:** see `CrossSection` in the [C# page](../csharp/README.md#crosssection); the names and types are the same in Visual Basic, and `Double` and `Single` choose the precision.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

### RayleighQSca

**In plain words:** Estimates how much light a very small sphere redirects. Use it when the sphere is much smaller than the wavelength.

**Inputs and result:** see `RayleighQSca` in the [C# page](../csharp/README.md#rayleighqsca); the names and types are the same in Visual Basic, and `Double` and `Single` choose the precision.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite. A zero denominator in the small-sphere response also gives no value.

### RayleighQAbs

**In plain words:** Estimates how much light energy a very small sphere takes in. Use it to estimate heating in the small-sphere limit.

**Inputs and result:** see `RayleighQAbs` in the [C# page](../csharp/README.md#rayleighqabs); the names and types are the same in Visual Basic, and `Double` and `Single` choose the precision.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite. A zero denominator in the small-sphere response also gives no value.

### RayleighQExt

**In plain words:** Estimates how much light a very small sphere removes from a beam. Use it when a small-sphere estimate is sufficient.

**Inputs and result:** see `RayleighQExt` in the [C# page](../csharp/README.md#rayleighqext); the names and types are the same in Visual Basic, and `Double` and `Single` choose the precision.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite. A zero denominator in the small-sphere response also gives no value.

### QExt

**In plain words:** Tells you how much light the particle removes from the original beam. Use it to estimate the loss of light through a cloud of particles.

**Inputs and result:** see `QExt` in the [C# page](../csharp/README.md#qext); the names and types are the same in Visual Basic, and `Double` and `Single` choose the precision.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

### QSca

**In plain words:** Tells you how much light the particle sends into other directions. Use it to separate redirected light from light taken in by the particle.

**Inputs and result:** see `QSca` in the [C# page](../csharp/README.md#qsca); the names and types are the same in Visual Basic, and `Double` and `Single` choose the precision.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

### QAbs

**In plain words:** Tells you how much light energy the particle takes in. Use it to estimate heating by light.

**Inputs and result:** see `QAbs` in the [C# page](../csharp/README.md#qabs); the names and types are the same in Visual Basic, and `Double` and `Single` choose the precision.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

### Asymmetry

**In plain words:** Tells you whether scattered light mostly goes forward or backward. Use it when a model needs one number for the direction bias.

**Inputs and result:** see `Asymmetry` in the [C# page](../csharp/README.md#asymmetry); the names and types are the same in Visual Basic, and `Double` and `Single` choose the precision.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite. Zero scattering makes the mean undefined.

### QPr

**In plain words:** Tells you how strongly light pushes the particle along the incoming beam. Use it to estimate force from light.

**Inputs and result:** see `QPr` in the [C# page](../csharp/README.md#qpr); the names and types are the same in Visual Basic, and `Double` and `Single` choose the precision.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

### QBack

**In plain words:** Tells you how strongly the particle returns light toward its source. Use it for a sensor that receives light from the direction it sends it.

**Inputs and result:** see `QBack` in the [C# page](../csharp/README.md#qback); the names and types are the same in Visual Basic, and `Double` and `Single` choose the precision.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

### AmplitudeS1

**In plain words:** Tells you the scattered wave strength and timing for light polarized perpendicular to the scattering plane. Use it at the direction you want to observe.

**Inputs and result:** see `AmplitudeS1` in the [C# page](../csharp/README.md#amplitudes1); the names and types are the same in Visual Basic, and `Double` and `Single` choose the precision.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

### AmplitudeS2

**In plain words:** Tells you the scattered wave strength and timing for light polarized parallel to the scattering plane. Use it at the direction you want to observe.

**Inputs and result:** see `AmplitudeS2` in the [C# page](../csharp/README.md#amplitudes2); the names and types are the same in Visual Basic, and `Double` and `Single` choose the precision.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

### MuellerS11

**In plain words:** Tells you the scattered intensity factor for light with no preferred polarization. Use it to compare brightness at different angles.

**Inputs and result:** see `MuellerS11` in the [C# page](../csharp/README.md#muellers11); the names and types are the same in Visual Basic, and `Double` and `Single` choose the precision.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

### MuellerS12

**In plain words:** Tells you how two perpendicular linear polarizations differ in intensity. Use it as the S12 part of a polarization calculation.

**Inputs and result:** see `MuellerS12` in the [C# page](../csharp/README.md#muellers12); the names and types are the same in Visual Basic, and `Double` and `Single` choose the precision.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

### MuellerS33

**In plain words:** Tells you how scattering keeps part of the relation between two polarization directions. Use it as the S33 part of a Mueller matrix.

**Inputs and result:** see `MuellerS33` in the [C# page](../csharp/README.md#muellers33); the names and types are the same in Visual Basic, and `Double` and `Single` choose the precision.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

### MuellerS34

**In plain words:** Tells you how scattering transfers between tilted linear and circular polarization. Use it as the S34 part of a Mueller matrix.

**Inputs and result:** see `MuellerS34` in the [C# page](../csharp/README.md#muellers34); the names and types are the same in Visual Basic, and `Double` and `Single` choose the precision.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

### PhaseFunction

**In plain words:** Tells you which directions scattered light is likely to take. Use it to compare directions without changing the total scattered power.

**Inputs and result:** see `PhaseFunction` in the [C# page](../csharp/README.md#phasefunction); the names and types are the same in Visual Basic, and `Double` and `Single` choose the precision.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite. Zero scattering makes the function undefined.

### LinearPolarization

**In plain words:** Tells you how strongly scattered light prefers one linear polarization direction. Use it for light that starts with no preferred polarization.

**Inputs and result:** see `LinearPolarization` in the [C# page](../csharp/README.md#linearpolarization); the names and types are the same in Visual Basic, and `Double` and `Single` choose the precision.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite. Zero intensity makes polarization undefined.

### InternalCoefficients

**In plain words:** Gives the separate wave contributions inside the particle. Use them to study the light within the material.

**Inputs and result:** see `InternalCoefficients` in the [C# page](../csharp/README.md#internalcoefficients); the names and types are the same in Visual Basic, and `Double` and `Single` choose the precision.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite. A large imaginary part of the internal size can cause overflow.

### ForwardAmplitude

**In plain words:** Tells you the wave strength and timing straight ahead. Use it when you only need the forward direction.

**Inputs and result:** see `ForwardAmplitude` in the [C# page](../csharp/README.md#forwardamplitude); the names and types are the same in Visual Basic, and `Double` and `Single` choose the precision.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

### BackAmplitude

**In plain words:** Tells you the wave strength and timing straight back toward the source. Use it when you only need the return direction.

**Inputs and result:** see `BackAmplitude` in the [C# page](../csharp/README.md#backamplitude); the names and types are the same in Visual Basic, and `Double` and `Single` choose the precision.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

### QExtOpticalTheorem

**In plain words:** Tells you the beam loss from the wave that travels straight ahead. Use it to connect forward wave strength with total light removal.

**Inputs and result:** see `QExtOpticalTheorem` in the [C# page](../csharp/README.md#qextopticaltheorem); the names and types are the same in Visual Basic, and `Double` and `Single` choose the precision.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

### LidarRatio

**In plain words:** Tells you how beam loss compares with the light returned to its source. Use it to interpret a laser return from particles.

**Inputs and result:** see `LidarRatio` in the [C# page](../csharp/README.md#lidarratio); the names and types are the same in Visual Basic, and `Double` and `Single` choose the precision.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite. Zero backward return makes the ratio undefined.

### SingleScatteringAlbedo

**In plain words:** Tells you what share of the removed light is redirected rather than taken in. Use it to distinguish reflective particles from absorbing particles.

**Inputs and result:** see `SingleScatteringAlbedo` in the [C# page](../csharp/README.md#singlescatteringalbedo); the names and types are the same in Visual Basic, and `Double` and `Single` choose the precision.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite. Zero extinction or an index equal to the medium makes the ratio undefined.

### AnomalousDiffractionQExt

**In plain words:** Estimates how much light a large sphere removes from the beam. Use it when the particle index is close to the medium index.

**Inputs and result:** see `AnomalousDiffractionQExt` in the [C# page](../csharp/README.md#anomalousdiffractionqext); the names and types are the same in Visual Basic, and `Double` and `Single` choose the precision.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

### AnomalousDiffractionQAbs

**In plain words:** Estimates how much light a large sphere takes in. Use it when the particle index is close to the medium index.

**Inputs and result:** see `AnomalousDiffractionQAbs` in the [C# page](../csharp/README.md#anomalousdiffractionqabs); the names and types are the same in Visual Basic, and `Double` and `Single` choose the precision.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

### MeanQExt

**In plain words:** Tells you the mean efficiency for light removed from the beam by particles of different sizes. Use it when you have chosen sizes and their weights.

**Inputs and result:** see `MeanQExt` in the [C# page](../csharp/README.md#meanqext); the names and types are the same in Visual Basic, and `Double` and `Single` choose the precision.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite. All weights are zero. The function does not choose points or estimate integration error.

### MeanQSca

**In plain words:** Tells you the mean efficiency for light redirected by particles of different sizes. Use it when you have chosen sizes and their weights.

**Inputs and result:** see `MeanQSca` in the [C# page](../csharp/README.md#meanqsca); the names and types are the same in Visual Basic, and `Double` and `Single` choose the precision.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite. All weights are zero. The function does not choose points or estimate integration error.

### MeanQAbs

**In plain words:** Tells you the mean efficiency for light taken in by particles of different sizes. Use it when you have chosen sizes and their weights.

**Inputs and result:** see `MeanQAbs` in the [C# page](../csharp/README.md#meanqabs); the names and types are the same in Visual Basic, and `Double` and `Single` choose the precision.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite. All weights are zero. The function does not choose points or estimate integration error.

### HenyeyGreensteinPhase

**In plain words:** Gives a simple estimate of the chance of scattering in a direction. Use it when you know the forward bias but do not need the full sphere calculation.

**Inputs and result:** see `HenyeyGreensteinPhase` in the [C# page](../csharp/README.md#henyeygreensteinphase); the names and types are the same in Visual Basic, and `Double` and `Single` choose the precision.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

### HenyeyGreensteinSample

**In plain words:** Chooses a scattering direction from a random number and a forward bias. Use it to follow light through many scattering events.

**Inputs and result:** see `HenyeyGreensteinSample` in the [C# page](../csharp/README.md#henyeygreensteinsample); the names and types are the same in Visual Basic, and `Double` and `Single` choose the precision.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

### RayleighPhase

**In plain words:** Gives the relative chance of each direction for scattering by a very small sphere. Use it for light that starts with no preferred polarization.

**Inputs and result:** see `RayleighPhase` in the [C# page](../csharp/README.md#rayleighphase); the names and types are the same in Visual Basic, and `Double` and `Single` choose the precision.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

### RayleighPhaseSample

**In plain words:** Chooses a scattering direction for a very small sphere from a random number. Use it to follow light through many small-particle scattering events.

**Inputs and result:** see `RayleighPhaseSample` in the [C# page](../csharp/README.md#rayleighphasesample); the names and types are the same in Visual Basic, and `Double` and `Single` choose the precision.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

### RadiusFromSizeParameter

**In plain words:** Tells you the particle radius for a chosen optical size. Use it when you know the wavelength and surrounding material.

**Inputs and result:** see `RadiusFromSizeParameter` in the [C# page](../csharp/README.md#radiusfromsizeparameter); the names and types are the same in Visual Basic, and `Double` and `Single` choose the precision.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

### WavelengthFromSizeParameter

**In plain words:** Tells you which vacuum wavelength gives a chosen optical size. Use it to choose light for a particle of known radius.

**Inputs and result:** see `WavelengthFromSizeParameter` in the [C# page](../csharp/README.md#wavelengthfromsizeparameter); the names and types are the same in Visual Basic, and `Double` and `Single` choose the precision.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

### EfficiencyFromCrossSection

**In plain words:** Turns an effective area into an efficiency. Use it to compare results for particles with different radii.

**Inputs and result:** see `EfficiencyFromCrossSection` in the [C# page](../csharp/README.md#efficiencyfromcrosssection); the names and types are the same in Visual Basic, and `Double` and `Single` choose the precision.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

### MassExtinctionCoefficient

**In plain words:** Tells you the beam loss per unit mass of particles. Use it when your particle amount is given as a mass.

**Inputs and result:** see `MassExtinctionCoefficient` in the [C# page](../csharp/README.md#massextinctioncoefficient); the names and types are the same in Visual Basic, and `Double` and `Single` choose the precision.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

### RayleighQBack

**In plain words:** Estimates how much light a very small sphere returns toward its source. Use it for a simple return-signal calculation.

**Inputs and result:** see `RayleighQBack` in the [C# page](../csharp/README.md#rayleighqback); the names and types are the same in Visual Basic, and `Double` and `Single` choose the precision.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite. A zero denominator in the small-sphere response also gives no value.

### RayleighQExtSecondOrder

**In plain words:** Estimates beam loss with a correction to the simplest small-sphere model. Use it when you need that extra small-size correction.

**Inputs and result:** see `RayleighQExtSecondOrder` in the [C# page](../csharp/README.md#rayleighqextsecondorder); the names and types are the same in Visual Basic, and `Double` and `Single` choose the precision.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite. A zero denominator in the small-sphere response also gives no value.

## Numbers with an uncertainty

Each method of the table has a second form with the same name. Give each input as `Measured(value, stdDev)`. A result is a `MeasuredResult`. `Value` has the same bits as the plain result. `StdDev` is the standard deviation of the result. `Gradient` holds the partial derivatives.

```vb
Dim plain As Double = Scattering.SizeParameter(0.5, 1.0, 1.0)
Dim measured As MeasuredResult = Scattering.SizeParameter(New Measured(0.5, 0.01), Measured.Exact(1.0), Measured.Exact(1.0))
Console.WriteLine("plain x = " & plain.ToString("F4", CultureInfo.InvariantCulture))
Console.WriteLine("uncertain x = " & measured.Value.ToString("F4", CultureInfo.InvariantCulture) & " +/- " & measured.StdDev.ToString("F4", CultureInfo.InvariantCulture))
```

<!-- output of the uncertain example -->
```text
plain x = 3.1416
uncertain x = 3.1416 +/- 0.0628
```

A warning is not a failure. When an input plus or minus 2 standard deviations leaves its range, the result is complete and `Warnings` names the input.

```vb
Dim result As MeasuredResult = Scattering.HenyeyGreensteinPhase(New Measured(0.99, 0.01), Measured.Exact(0.2))
Console.WriteLine("phase = " & result.Value.ToString("F6", CultureInfo.InvariantCulture) & " +/- " & result.StdDev.ToString("F6", CultureInfo.InvariantCulture))
Console.WriteLine("warning: " & String.Join("; ", result.Warnings))
```

<!-- output of the warning example -->
```text
phase = 0.000794 +/- 0.000802
warning: near_limit: input g
```

An output with no usable standard deviation has `IsAvailable` false, and reading `Value` throws `MieException` with `Kind` `Unavailable`. A `StdDev` that is negative, infinite or NaN throws `MieException` with `Kind` `BadStdDev` and `Field` `std_dev`.

## Release notes

Version 0.1.2 provides Visual Basic access to all C functions that return values, through the C# assembly. The package is built from this source folder.

Source and issues: https://github.com/ricemath/ricemath-mie/tree/main/vb

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-mie/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-mie/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
