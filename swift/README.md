# ricemath-mie for Swift

**Languages:** [Rust](https://github.com/ricemath/ricemath-mie/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-mie/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-mie/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-mie/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-mie/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-mie/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-mie/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-mie/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-mie/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-mie/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-mie/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-mie/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-mie/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-mie/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-mie/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-mie/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-mie/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-mie/blob/main/cobol/README.md)

This library calculates what happens when light meets a round particle.
It tells you how much light changes direction and how much the particle takes in.
The particle is a sphere of one material in a medium that does not absorb light.

This page is for Swift 6 on Linux. The package calls the C library of this project.
The parts for iPhone and Mac are not in this release.

## Install

You need Swift 6 or later and Rust with `cargo`. The package is not in a package index.
Build it from the source. Run these steps from a copy of this repository:

```sh
cargo build --release -p ricemath-mie-capi
```

This makes the C library `target/release/libricemath_mie_capi.so`.
Then use the `swift/` folder as a path dependency in the `Package.swift` of your program.
The package name of a path dependency is the name of its folder, `swift`:

```swift
// swift-tools-version: 6.0
import PackageDescription

let package = Package(
    name: "App",
    dependencies: [.package(path: "../ricemath-mie/swift")],
    targets: [
        .executableTarget(
            name: "App",
            dependencies: [.product(name: "RiceMathMie", package: "swift")]
        ),
    ]
)
```

Build and run with the folder of the C library on the linker path and in the run path.
Replace `LIB` with the full path of `target/release`:

```sh
LIB=/path/to/ricemath-mie/target/release
swift build -Xlinker -L -Xlinker $LIB -Xlinker -rpath -Xlinker $LIB
swift run -Xlinker -L -Xlinker $LIB -Xlinker -rpath -Xlinker $LIB App
```

The package has no other dependency. The Swift 6 language mode is on, and all result types are `Sendable`.

## Quick start

Save this complete program as `Sources/App/main.swift`. Radius and wavelength use micrometres.
It makes one calculation, shows one error, and shows one result with a standard deviation.

```swift
import Foundation
import RiceMathMie

// Radius and wavelength use micrometres.
let x = try sizeParameter(0.5, 0.55, 1.0)
let q = try qExt(x, Complex(1.33, 0.0))
print(String(format: "x = %.6f", x))
print(String(format: "q_ext = %.6f", q))
print(String(format: "cross_section = %.6f um^2", try crossSection(q, 0.5)))

do {
    _ = try qExt(0.0, Complex(1.33, 0.0))
} catch let error as MieError {
    print("\(error.kind) \(error.field)")
    print(error.reason)
}

let measured = try sizeParameterU(Measured(0.5, stdDev: 0.01), Measured(0.55), Measured(1.0))
print(String(format: "x = %.6f +- %.6f", measured.value, measured.stdDev))
print("note = \(measured.noteText ?? "none")")
```

Output:

```text
x = 5.711987
q_ext = 3.926392
cross_section = 3.083781 um^2
invalidInput x
must be finite and between 2^-20 and 1e4
x = 5.711987 +- 0.114240
note = none
```

## Errors

Every calculation that can fail has `throws`. No calculation returns a status code.
The error is a `MieError`. Its `kind` is the enum `MieErrorKind`: `invalidInput`, `noValue`,
`nullPointer`, `panic`, `unknownError`, `badStdDev`, `badCorrelation` or `unavailable`.
`kindName` is the name that the C library uses, for example `invalid_input`.
`field` names the argument and `reason` says what is wrong. `position` is the zero-based position
of the argument, or -1 when the error names none. The values `set`, `expected`, `found`, `index`,
`expectedValue` and `foundValue` keep all details of the C error. Bits 1, 2, 4, 8 and 16 of `set`
tell which of these five values are present, in that order.
A call does not change its result when it fails.

```swift
do {
    _ = try qExt(0.0, Complex(1.33, 0.0))
} catch let error as MieError {
    print(error.kind, error.field, error.reason)
}
```

## Results with a standard deviation

The `...U` calls take numbers with a standard deviation. A `Measured` holds a value and a standard
deviation: `Measured(0.5, stdDev: 0.01)`. A complex input is a `MeasuredComplex` of two `Measured` values.
The result is a `MeasuredResult` with `value`, `stdDev` and `note`. A complex result has `re` and `im`,
each a `MeasuredResult`. The inputs are independent.

Always read `note`, also when the call succeeds. A warning keeps a valid result.
`note` is 0 when there is nothing to report. `noteText` gives the text of the note, or `nil`.
Note kind 1 means that an input is near a limit. Note kind 2 means that the result is unavailable:
`value` and `stdDev` are not numbers, and `isUnavailable` is true.
A negative or not finite standard deviation throws `MieError` with the kind `badStdDev`.

The `...Propagate` calls take arrays of values and standard deviations, and an optional
correlation matrix (`n` times `n` numbers, row by row). They return a `PropagateResult`:
`values`, `stdDevs`, `notes` and the `gradient`, one row for each result and one column for each input.
The `Double` forms and the `Float` forms of the `U` calls use `Measured` and `MeasuredF32`.

## Functions

Each calculation has a `Double` form and a `Float` form. Use `Complex` with `Double` and `ComplexF32`
with `Float`. Counts are `Int`. The temporary work arrays are made for you.
Means take `(xs, weights, m)`. `coefficients` and `internalCoefficients` return a `Coefficients`
value with two arrays, from order 1. Calls on different threads can run at the same time.
The Swift functions cover every function of the C header. No C function is left out.
The table has one line for each function. The `Float` form, the `U` form and the `Propagate` form
share the line of their function. Inputs show their units. Radius, wavelength and similar
lengths use one length unit that you choose.

<!-- swift-functions:begin -->
| Function | Forms | Inputs | Result |
|---|---|---|---|
| `terms` | Double, Float | `x`: dimensionless size parameter | An `Int` element count. |
| `workLen` | Double, Float | `x`: dimensionless size parameter | An `Int` count of complex elements, twice `terms(x)`. |
| `coefficients` | Double, Float | `x`: dimensionless size parameter; `m`: dimensionless relative complex index | A `Coefficients` value: the arrays `a` and `b`, from order 1. |
| `sizeParameter` | Double, Float, Measured (`U`), Propagate | `radius`: particle radius in your chosen length unit; `wavelength`: vacuum wavelength in the same length unit as radius; `nMedium`: dimensionless real index of the surrounding medium | Dimensionless size parameter; the result is not restricted to the Mie input range. |
| `relativeIndex` | Double, Float, Measured (`U`), Propagate | `m`: dimensionless particle complex index; `nMedium`: dimensionless real index of the surrounding medium | Dimensionless complex relative index; its modulus is not capped, so check its range before a Mie call. |
| `crossSection` | Double, Float, Measured (`U`), Propagate | `q`: dimensionless efficiency; `radius`: particle radius in your chosen length unit | Effective area in your length unit squared. |
| `rayleighQSca` | Double, Float, Measured (`U`), Propagate | `x`: dimensionless size parameter; `m`: dimensionless relative complex index | Dimensionless scattering efficiency. Small-size validity is not checked. |
| `rayleighQAbs` | Double, Float, Measured (`U`), Propagate | `x`: dimensionless size parameter; `m`: dimensionless relative complex index | Dimensionless absorption efficiency. Small-size validity is not checked. |
| `rayleighQExt` | Double, Float, Measured (`U`), Propagate | `x`: dimensionless size parameter; `m`: dimensionless relative complex index | Dimensionless extinction efficiency. Small-size validity is not checked. |
| `qExt` | Double, Float | `x`: dimensionless size parameter; `m`: dimensionless relative complex index | Dimensionless extinction efficiency. |
| `qSca` | Double, Float | `x`: dimensionless size parameter; `m`: dimensionless relative complex index | Dimensionless scattering efficiency. |
| `qAbs` | Double, Float | `x`: dimensionless size parameter; `m`: dimensionless relative complex index | Dimensionless absorption efficiency; rounding can give a small negative value for a nonabsorbing sphere. |
| `asymmetry` | Double, Float | `x`: dimensionless size parameter; `m`: dimensionless relative complex index | Dimensionless mean cosine of the scattering angle. |
| `qPr` | Double, Float | `x`: dimensionless size parameter; `m`: dimensionless relative complex index | Dimensionless radiation pressure efficiency. |
| `qBack` | Double, Float | `x`: dimensionless size parameter; `m`: dimensionless relative complex index | Dimensionless backscattering efficiency: four pi times the backward cross section per steradian, divided by the circular outline area. |
| `amplitudeS1` | Double, Float | `x`: dimensionless size parameter; `m`: dimensionless relative complex index; `mu`: dimensionless cosine of the scattering angle | A dimensionless complex amplitude. |
| `amplitudeS2` | Double, Float | `x`: dimensionless size parameter; `m`: dimensionless relative complex index; `mu`: dimensionless cosine of the scattering angle | A dimensionless complex amplitude. |
| `muellerS11` | Double, Float | `x`: dimensionless size parameter; `m`: dimensionless relative complex index; `mu`: dimensionless cosine of the scattering angle | Dimensionless S11 intensity element. |
| `muellerS12` | Double, Float | `x`: dimensionless size parameter; `m`: dimensionless relative complex index; `mu`: dimensionless cosine of the scattering angle | Dimensionless S12 element, with the S2 intensity minus the S1 intensity convention. |
| `muellerS33` | Double, Float | `x`: dimensionless size parameter; `m`: dimensionless relative complex index; `mu`: dimensionless cosine of the scattering angle | Dimensionless S33 element. |
| `muellerS34` | Double, Float | `x`: dimensionless size parameter; `m`: dimensionless relative complex index; `mu`: dimensionless cosine of the scattering angle | Dimensionless S34 element, for time factor `exp(-i omega t)` and positive imaginary index for absorption. |
| `phaseFunction` | Double, Float | `x`: dimensionless size parameter; `m`: dimensionless relative complex index; `mu`: dimensionless cosine of the scattering angle | Phase function in sr^-1, with integral 1 over all directions for unpolarized incident light. |
| `linearPolarization` | Double, Float | `x`: dimensionless size parameter; `m`: dimensionless relative complex index; `mu`: dimensionless cosine of the scattering angle | Dimensionless degree of linear polarization; positive values prefer the direction perpendicular to the scattering plane. |
| `internalCoefficients` | Double, Float | `x`: dimensionless size parameter; `m`: dimensionless relative complex index | A `Coefficients` value: the arrays `a` and `b` of the internal field, from order 1. |
| `forwardAmplitude` | Double, Float | `x`: dimensionless size parameter; `m`: dimensionless relative complex index | Dimensionless complex amplitude, equal to both S1 and S2 in the forward direction. |
| `backAmplitude` | Double, Float | `x`: dimensionless size parameter; `m`: dimensionless relative complex index | Dimensionless complex S1 amplitude; backward S2 has the opposite sign. |
| `qExtOpticalTheorem` | Double, Float | `x`: dimensionless size parameter; `m`: dimensionless relative complex index | Dimensionless extinction efficiency. |
| `lidarRatio` | Double, Float | `x`: dimensionless size parameter; `m`: dimensionless relative complex index | Extinction cross section divided by the backward cross section per steradian, in sr. |
| `singleScatteringAlbedo` | Double, Float | `x`: dimensionless size parameter; `m`: dimensionless relative complex index | Dimensionless scattering-to-extinction ratio, limited to [0, 1] after rounding. |
| `anomalousDiffractionQExt` | Double, Float, Measured (`U`), Propagate | `x`: dimensionless size parameter; `m`: dimensionless relative complex index | Dimensionless efficiency. The approximation needs x much greater than 1 and an index close to 1; these conditions are not checked. |
| `anomalousDiffractionQAbs` | Double, Float, Measured (`U`), Propagate | `x`: dimensionless size parameter; `m`: dimensionless relative complex index | Dimensionless efficiency. The approximation needs x much greater than 1 and an index close to 1; these conditions are not checked. |
| `meanQExt` | Double, Float | `xs`: nonempty array of dimensionless size parameters; `weights`: array with the same length as `xs`; `m`: dimensionless relative complex index | Dimensionless efficiency weighted by both the supplied weights and particle outline areas. |
| `meanQSca` | Double, Float | `xs`: nonempty array of dimensionless size parameters; `weights`: array with the same length as `xs`; `m`: dimensionless relative complex index | Dimensionless efficiency weighted by both the supplied weights and particle outline areas. |
| `meanQAbs` | Double, Float | `xs`: nonempty array of dimensionless size parameters; `weights`: array with the same length as `xs`; `m`: dimensionless relative complex index | Dimensionless efficiency weighted by both the supplied weights and particle outline areas. |
| `henyeyGreensteinPhase` | Double, Float, Measured (`U`), Propagate | `g`: dimensionless forward bias; `mu`: dimensionless cosine of the scattering angle | Phase function in sr^-1, with integral 1 over all directions. |
| `henyeyGreensteinSample` | Double, Float, Measured (`U`), Propagate | `g`: dimensionless forward bias; `u`: dimensionless uniform sample | Dimensionless scattering-angle cosine; sample a separate uniform azimuth to obtain a full direction. |
| `rayleighPhase` | Double, Float, Measured (`U`), Propagate | `mu`: dimensionless cosine of the scattering angle | Phase function in sr^-1, with integral 1 over all directions. |
| `rayleighPhaseSample` | Double, Float, Measured (`U`), Propagate | `u`: dimensionless uniform sample | Dimensionless scattering-angle cosine; sample a separate uniform azimuth to obtain a full direction. |
| `radiusFromSizeParameter` | Double, Float, Measured (`U`), Propagate | `x`: dimensionless size parameter; `wavelength`: vacuum wavelength in the same length unit as radius; `nMedium`: dimensionless real index of the surrounding medium | Radius in the wavelength length unit; no Mie size-range check is applied. |
| `wavelengthFromSizeParameter` | Double, Float, Measured (`U`), Propagate | `x`: dimensionless size parameter; `radius`: particle radius in your chosen length unit; `nMedium`: dimensionless real index of the surrounding medium | Vacuum wavelength in the radius length unit; no Mie size-range check is applied. |
| `efficiencyFromCrossSection` | Double, Float, Measured (`U`), Propagate | `c`: cross section in the radius length unit squared; `radius`: particle radius in your chosen length unit | Dimensionless efficiency. |
| `massExtinctionCoefficient` | Double, Float, Measured (`U`), Propagate | `qExt`: dimensionless extinction efficiency; `radius`: particle radius in your chosen length unit; `density`: particle material mass per volume in units consistent with radius | Area per mass; metres and kg/m^3 give m^2/kg. |
| `rayleighQBack` | Double, Float, Measured (`U`), Propagate | `x`: dimensionless size parameter; `m`: dimensionless relative complex index | Dimensionless backscattering efficiency with the same convention as qBack. Small-size validity is not checked. |
| `rayleighQExtSecondOrder` | Double, Float, Measured (`U`), Propagate | `x`: dimensionless size parameter; `m`: dimensionless relative complex index | Dimensionless corrected extinction efficiency. Small-size validity is not checked. |
| `version` | Function | none | A string with the library version. |
| `noteText` | Function | `note`: the note code | The text of the note, or nil for 0. |

Not in this language: Complex::new, Complex::real, Complex::conj, Complex::norm_sqr, Complex::abs, Complex::scale, Complex::is_finite, Float::from_f64, Float::to_f64, Float::abs, Float::min, Float::max, Float::sqrt, Float::cbrt, Float::sin, Float::cos, Float::hypot, Float::is_nan, Float::is_finite, rayleigh_q_sca_batch, rayleigh_q_abs_batch, rayleigh_q_ext_batch, batch_kernel, forward_amplitude_u, back_amplitude_u, q_ext_optical_theorem_u, amplitude_s1_u, amplitude_s2_u, asymmetry_u, q_pr_u, q_back_u, lidar_ratio_u, mean_q_ext_u, mean_q_sca_u, mean_q_abs_u, q_ext_u, q_sca_u, q_abs_u, single_scattering_albedo_u, mueller_s11_u, mueller_s12_u, mueller_s33_u, mueller_s34_u, phase_function_u, linear_polarization_u

These names are generic Rust helpers or Rust batch calls. The C library has no function for them.

### terms

**In plain words:** Tells you how many wave contributions the calculation needs. Use it to size the two output slices for coefficients.

**Swift:** `terms(_ x: Double) throws -> Int`

### workLen

**In plain words:** Tells you how much temporary memory a full scattering calculation needs. Use it before you create a work slice.

**Swift:** `workLen(_ x: Double) throws -> Int`

### coefficients

**In plain words:** Gives the separate wave contributions outside the particle. Use them when you need to build your own scattering calculation.

**Swift:** `coefficients(_ x: Double, _ m: Complex) throws -> Coefficients`

### sizeParameter

**In plain words:** Compares the particle size with the light wavelength in its surroundings. Use it to turn measured lengths into the input for scattering functions.

**Swift:** `sizeParameter(_ radius: Double, _ wavelength: Double, _ nMedium: Double) throws -> Double`

### sizeParameterU

**In plain words:** Gives the size parameter and its standard deviation from a measured radius, wavelength and medium index.

**Swift:** `sizeParameterU(_ radius: Measured, _ wavelength: Measured, _ nMedium: Measured) throws -> MeasuredResult`

### sizeParameterPropagate

**In plain words:** Gives the same result as `size_parameter_u` from arrays, with an optional correlation matrix, and also the gradient.

**Swift:** `sizeParameterPropagate(_ values: [Double], _ stdDevs: [Double], correlation: [Double]? = nil) throws -> PropagateResult`

### relativeIndex

**In plain words:** Compares the optical material of the particle with its surroundings. Use it before a scattering call when you have the particle and medium indices.

**Swift:** `relativeIndex(_ m: Complex, _ nMedium: Double) throws -> Complex`

### relativeIndexU

**In plain words:** Gives the relative refractive index and its standard deviations from a measured particle index and medium index.

**Swift:** `relativeIndexU(_ m: MeasuredComplex, _ nMedium: Measured) throws -> MeasuredComplexResult`

### relativeIndexPropagate

**In plain words:** Gives the same result as `relative_index_u` from arrays, with an optional correlation matrix, and also the gradients.

**Swift:** `relativeIndexPropagate(_ values: [Double], _ stdDevs: [Double], correlation: [Double]? = nil) throws -> PropagateResult`

### crossSection

**In plain words:** Turns an efficiency into an effective area. Use it to calculate how strongly one particle affects the light beam.

**Swift:** `crossSection(_ q: Double, _ radius: Double) throws -> Double`

### crossSectionU

**In plain words:** Gives a cross section and its standard deviation from measured inputs.

**Swift:** `crossSectionU(_ q: Measured, _ radius: Measured) throws -> MeasuredResult`

### crossSectionPropagate

**In plain words:** Gives the same result as `cross_section_u` from arrays, with an optional correlation matrix, and also the gradient.

**Swift:** `crossSectionPropagate(_ values: [Double], _ stdDevs: [Double], correlation: [Double]? = nil) throws -> PropagateResult`

### rayleighQSca

**In plain words:** Estimates how much light a very small sphere redirects. Use it when the sphere is much smaller than the wavelength.

**Swift:** `rayleighQSca(_ x: Double, _ m: Complex) throws -> Double`

### rayleighQScaU

**In plain words:** Gives the scattering efficiency and its standard deviation from measured inputs.

**Swift:** `rayleighQScaU(_ x: Measured, _ m: MeasuredComplex) throws -> MeasuredResult`

### rayleighQScaPropagate

**In plain words:** Gives the same result as `rayleigh_q_sca_u` from arrays, with an optional correlation matrix, and also the gradient.

**Swift:** `rayleighQScaPropagate(_ values: [Double], _ stdDevs: [Double], correlation: [Double]? = nil) throws -> PropagateResult`

### rayleighQAbs

**In plain words:** Estimates how much light energy a very small sphere takes in. Use it to estimate heating in the small-sphere limit.

**Swift:** `rayleighQAbs(_ x: Double, _ m: Complex) throws -> Double`

### rayleighQAbsU

**In plain words:** Gives the absorption efficiency and its standard deviation from measured inputs.

**Swift:** `rayleighQAbsU(_ x: Measured, _ m: MeasuredComplex) throws -> MeasuredResult`

### rayleighQAbsPropagate

**In plain words:** Gives the same result as `rayleigh_q_abs_u` from arrays, with an optional correlation matrix, and also the gradient.

**Swift:** `rayleighQAbsPropagate(_ values: [Double], _ stdDevs: [Double], correlation: [Double]? = nil) throws -> PropagateResult`

### rayleighQExt

**In plain words:** Estimates how much light a very small sphere removes from a beam. Use it when a small-sphere estimate is sufficient.

**Swift:** `rayleighQExt(_ x: Double, _ m: Complex) throws -> Double`

### rayleighQExtU

**In plain words:** Gives the extinction efficiency and its standard deviation from measured inputs.

**Swift:** `rayleighQExtU(_ x: Measured, _ m: MeasuredComplex) throws -> MeasuredResult`

### rayleighQExtPropagate

**In plain words:** Gives the same result as `rayleigh_q_ext_u` from arrays, with an optional correlation matrix, and also the gradient.

**Swift:** `rayleighQExtPropagate(_ values: [Double], _ stdDevs: [Double], correlation: [Double]? = nil) throws -> PropagateResult`

### qExt

**In plain words:** Tells you how much light the particle removes from the original beam. Use it to estimate the loss of light through a cloud of particles.

**Swift:** `qExt(_ x: Double, _ m: Complex) throws -> Double`

### qSca

**In plain words:** Tells you how much light the particle sends into other directions. Use it to separate redirected light from light taken in by the particle.

**Swift:** `qSca(_ x: Double, _ m: Complex) throws -> Double`

### qAbs

**In plain words:** Tells you how much light energy the particle takes in. Use it to estimate heating by light.

**Swift:** `qAbs(_ x: Double, _ m: Complex) throws -> Double`

### asymmetry

**In plain words:** Tells you whether scattered light mostly goes forward or backward. Use it when a model needs one number for the direction bias.

**Swift:** `asymmetry(_ x: Double, _ m: Complex) throws -> Double`

### qPr

**In plain words:** Tells you how strongly light pushes the particle along the incoming beam. Use it to estimate force from light.

**Swift:** `qPr(_ x: Double, _ m: Complex) throws -> Double`

### qBack

**In plain words:** Tells you how strongly the particle returns light toward its source. Use it for a sensor that receives light from the direction it sends it.

**Swift:** `qBack(_ x: Double, _ m: Complex) throws -> Double`

### amplitudeS1

**In plain words:** Tells you the scattered wave strength and timing for light polarized perpendicular to the scattering plane. Use it at the direction you want to observe.

**Swift:** `amplitudeS1(_ x: Double, _ m: Complex, _ mu: Double) throws -> Complex`

### amplitudeS2

**In plain words:** Tells you the scattered wave strength and timing for light polarized parallel to the scattering plane. Use it at the direction you want to observe.

**Swift:** `amplitudeS2(_ x: Double, _ m: Complex, _ mu: Double) throws -> Complex`

### muellerS11

**In plain words:** Tells you the scattered intensity factor for light with no preferred polarization. Use it to compare brightness at different angles.

**Swift:** `muellerS11(_ x: Double, _ m: Complex, _ mu: Double) throws -> Double`

### muellerS12

**In plain words:** Tells you how two perpendicular linear polarizations differ in intensity. Use it as the S12 part of a polarization calculation.

**Swift:** `muellerS12(_ x: Double, _ m: Complex, _ mu: Double) throws -> Double`

### muellerS33

**In plain words:** Tells you how scattering keeps part of the relation between two polarization directions. Use it as the S33 part of a Mueller matrix.

**Swift:** `muellerS33(_ x: Double, _ m: Complex, _ mu: Double) throws -> Double`

### muellerS34

**In plain words:** Tells you how scattering transfers between tilted linear and circular polarization. Use it as the S34 part of a Mueller matrix.

**Swift:** `muellerS34(_ x: Double, _ m: Complex, _ mu: Double) throws -> Double`

### phaseFunction

**In plain words:** Tells you which directions scattered light is likely to take. Use it to compare directions without changing the total scattered power.

**Swift:** `phaseFunction(_ x: Double, _ m: Complex, _ mu: Double) throws -> Double`

### linearPolarization

**In plain words:** Tells you how strongly scattered light prefers one linear polarization direction. Use it for light that starts with no preferred polarization.

**Swift:** `linearPolarization(_ x: Double, _ m: Complex, _ mu: Double) throws -> Double`

### internalCoefficients

**In plain words:** Gives the separate wave contributions inside the particle. Use them to study the light within the material.

**Swift:** `internalCoefficients(_ x: Double, _ m: Complex) throws -> Coefficients`

### forwardAmplitude

**In plain words:** Tells you the wave strength and timing straight ahead. Use it when you only need the forward direction.

**Swift:** `forwardAmplitude(_ x: Double, _ m: Complex) throws -> Complex`

### backAmplitude

**In plain words:** Tells you the wave strength and timing straight back toward the source. Use it when you only need the return direction.

**Swift:** `backAmplitude(_ x: Double, _ m: Complex) throws -> Complex`

### qExtOpticalTheorem

**In plain words:** Tells you the beam loss from the wave that travels straight ahead. Use it to connect forward wave strength with total light removal.

**Swift:** `qExtOpticalTheorem(_ x: Double, _ m: Complex) throws -> Double`

### lidarRatio

**In plain words:** Tells you how beam loss compares with the light returned to its source. Use it to interpret a laser return from particles.

**Swift:** `lidarRatio(_ x: Double, _ m: Complex) throws -> Double`

### singleScatteringAlbedo

**In plain words:** Tells you what share of the removed light is redirected rather than taken in. Use it to distinguish reflective particles from absorbing particles.

**Swift:** `singleScatteringAlbedo(_ x: Double, _ m: Complex) throws -> Double`

### anomalousDiffractionQExt

**In plain words:** Estimates how much light a large sphere removes from the beam. Use it when the particle index is close to the medium index.

**Swift:** `anomalousDiffractionQExt(_ x: Double, _ m: Complex) throws -> Double`

### anomalousDiffractionQExtU

**In plain words:** Gives the result of `anomalous_diffraction_q_ext` with its standard deviation from measured `x`, `m.re` and `m.im`.

**Swift:** `anomalousDiffractionQExtU(_ x: Measured, _ m: MeasuredComplex) throws -> MeasuredResult`

### anomalousDiffractionQExtPropagate

**In plain words:** Gives the same result as `anomalous_diffraction_q_ext_u` from arrays, with an optional correlation matrix, and also the gradient.

**Swift:** `anomalousDiffractionQExtPropagate(_ values: [Double], _ stdDevs: [Double], correlation: [Double]? = nil) throws -> PropagateResult`

### anomalousDiffractionQAbs

**In plain words:** Estimates how much light a large sphere takes in. Use it when the particle index is close to the medium index.

**Swift:** `anomalousDiffractionQAbs(_ x: Double, _ m: Complex) throws -> Double`

### anomalousDiffractionQAbsU

**In plain words:** Gives the result of `anomalous_diffraction_q_abs` with its standard deviation from measured `x`, `m.re` and `m.im`.

**Swift:** `anomalousDiffractionQAbsU(_ x: Measured, _ m: MeasuredComplex) throws -> MeasuredResult`

### anomalousDiffractionQAbsPropagate

**In plain words:** Gives the same result as `anomalous_diffraction_q_abs_u` from arrays, with an optional correlation matrix, and also the gradient.

**Swift:** `anomalousDiffractionQAbsPropagate(_ values: [Double], _ stdDevs: [Double], correlation: [Double]? = nil) throws -> PropagateResult`

### meanQExt

**In plain words:** Tells you the mean efficiency for light removed from the beam by particles of different sizes. Use it when you have chosen sizes and their weights.

**Swift:** `meanQExt(_ xs: [Double], _ weights: [Double], _ m: Complex) throws -> Double`

### meanQSca

**In plain words:** Tells you the mean efficiency for light redirected by particles of different sizes. Use it when you have chosen sizes and their weights.

**Swift:** `meanQSca(_ xs: [Double], _ weights: [Double], _ m: Complex) throws -> Double`

### meanQAbs

**In plain words:** Tells you the mean efficiency for light taken in by particles of different sizes. Use it when you have chosen sizes and their weights.

**Swift:** `meanQAbs(_ xs: [Double], _ weights: [Double], _ m: Complex) throws -> Double`

### henyeyGreensteinPhase

**In plain words:** Gives a simple estimate of the chance of scattering in a direction. Use it when you know the forward bias but do not need the full sphere calculation.

**Swift:** `henyeyGreensteinPhase(_ g: Double, _ mu: Double) throws -> Double`

### henyeyGreensteinPhaseU

**In plain words:** Gives the Henyey-Greenstein phase density and its standard deviation from a measured mean cosine and scattering cosine.

**Swift:** `henyeyGreensteinPhaseU(_ g: Measured, _ mu: Measured) throws -> MeasuredResult`

### henyeyGreensteinPhasePropagate

**In plain words:** Gives the same result as `henyey_greenstein_phase_u` from arrays, with an optional correlation matrix, and also the gradient.

**Swift:** `henyeyGreensteinPhasePropagate(_ values: [Double], _ stdDevs: [Double], correlation: [Double]? = nil) throws -> PropagateResult`

### henyeyGreensteinSample

**In plain words:** Chooses a scattering direction from a random number and a forward bias. Use it to follow light through many scattering events.

**Swift:** `henyeyGreensteinSample(_ g: Double, _ u: Double) throws -> Double`

### henyeyGreensteinSampleU

**In plain words:** Gives a sampled scattering cosine and its standard deviation from a measured mean cosine and a measured uniform number.

**Swift:** `henyeyGreensteinSampleU(_ g: Measured, _ u: Measured) throws -> MeasuredResult`

### henyeyGreensteinSamplePropagate

**In plain words:** Gives the same result as `henyey_greenstein_sample_u` from arrays, with an optional correlation matrix, and also the gradient.

**Swift:** `henyeyGreensteinSamplePropagate(_ values: [Double], _ stdDevs: [Double], correlation: [Double]? = nil) throws -> PropagateResult`

### rayleighPhase

**In plain words:** Gives the relative chance of each direction for scattering by a very small sphere. Use it for light that starts with no preferred polarization.

**Swift:** `rayleighPhase(_ mu: Double) throws -> Double`

### rayleighPhaseU

**In plain words:** Gives the Rayleigh phase density and its standard deviation from a measured scattering cosine.

**Swift:** `rayleighPhaseU(_ mu: Measured) throws -> MeasuredResult`

### rayleighPhasePropagate

**In plain words:** Gives the same result as `rayleigh_phase_u` from arrays, and also the gradient.

**Swift:** `rayleighPhasePropagate(_ values: [Double], _ stdDevs: [Double], correlation: [Double]? = nil) throws -> PropagateResult`

### rayleighPhaseSample

**In plain words:** Chooses a scattering direction for a very small sphere from a random number. Use it to follow light through many small-particle scattering events.

**Swift:** `rayleighPhaseSample(_ u: Double) throws -> Double`

### rayleighPhaseSampleU

**In plain words:** Gives a sampled scattering cosine and its standard deviation from a measured uniform number.

**Swift:** `rayleighPhaseSampleU(_ u: Measured) throws -> MeasuredResult`

### rayleighPhaseSamplePropagate

**In plain words:** Gives the same result as `rayleigh_phase_sample_u` from arrays, and also the gradient.

**Swift:** `rayleighPhaseSamplePropagate(_ values: [Double], _ stdDevs: [Double], correlation: [Double]? = nil) throws -> PropagateResult`

### radiusFromSizeParameter

**In plain words:** Tells you the particle radius for a chosen optical size. Use it when you know the wavelength and surrounding material.

**Swift:** `radiusFromSizeParameter(_ x: Double, _ wavelength: Double, _ nMedium: Double) throws -> Double`

### radiusFromSizeParameterU

**In plain words:** Gives a radius and its standard deviation from measured inputs.

**Swift:** `radiusFromSizeParameterU(_ x: Measured, _ wavelength: Measured, _ nMedium: Measured) throws -> MeasuredResult`

### radiusFromSizeParameterPropagate

**In plain words:** Gives the same result as `radius_from_size_parameter_u` from arrays, with an optional correlation matrix, and also the gradient.

**Swift:** `radiusFromSizeParameterPropagate(_ values: [Double], _ stdDevs: [Double], correlation: [Double]? = nil) throws -> PropagateResult`

### wavelengthFromSizeParameter

**In plain words:** Tells you which vacuum wavelength gives a chosen optical size. Use it to choose light for a particle of known radius.

**Swift:** `wavelengthFromSizeParameter(_ x: Double, _ radius: Double, _ nMedium: Double) throws -> Double`

### wavelengthFromSizeParameterU

**In plain words:** Gives a vacuum wavelength and its standard deviation from measured inputs.

**Swift:** `wavelengthFromSizeParameterU(_ x: Measured, _ radius: Measured, _ nMedium: Measured) throws -> MeasuredResult`

### wavelengthFromSizeParameterPropagate

**In plain words:** Gives the same result as `wavelength_from_size_parameter_u` from arrays, with an optional correlation matrix, and also the gradient.

**Swift:** `wavelengthFromSizeParameterPropagate(_ values: [Double], _ stdDevs: [Double], correlation: [Double]? = nil) throws -> PropagateResult`

### efficiencyFromCrossSection

**In plain words:** Turns an effective area into an efficiency. Use it to compare results for particles with different radii.

**Swift:** `efficiencyFromCrossSection(_ c: Double, _ radius: Double) throws -> Double`

### efficiencyFromCrossSectionU

**In plain words:** Gives an efficiency and its standard deviation from measured inputs.

**Swift:** `efficiencyFromCrossSectionU(_ c: Measured, _ radius: Measured) throws -> MeasuredResult`

### efficiencyFromCrossSectionPropagate

**In plain words:** Gives the same result as `efficiency_from_cross_section_u` from arrays, with an optional correlation matrix, and also the gradient.

**Swift:** `efficiencyFromCrossSectionPropagate(_ values: [Double], _ stdDevs: [Double], correlation: [Double]? = nil) throws -> PropagateResult`

### massExtinctionCoefficient

**In plain words:** Tells you the beam loss per unit mass of particles. Use it when your particle amount is given as a mass.

**Swift:** `massExtinctionCoefficient(_ qExt: Double, _ radius: Double, _ density: Double) throws -> Double`

### massExtinctionCoefficientU

**In plain words:** Gives a mass extinction coefficient and its standard deviation from measured inputs.

**Swift:** `massExtinctionCoefficientU(_ qExt: Measured, _ radius: Measured, _ density: Measured) throws -> MeasuredResult`

### massExtinctionCoefficientPropagate

**In plain words:** Gives the same result as `mass_extinction_coefficient_u` from arrays, with an optional correlation matrix, and also the gradient.

**Swift:** `massExtinctionCoefficientPropagate(_ values: [Double], _ stdDevs: [Double], correlation: [Double]? = nil) throws -> PropagateResult`

### rayleighQBack

**In plain words:** Estimates how much light a very small sphere returns toward its source. Use it for a simple return-signal calculation.

**Swift:** `rayleighQBack(_ x: Double, _ m: Complex) throws -> Double`

### rayleighQBackU

**In plain words:** Gives the backscattering efficiency and its standard deviation from measured inputs.

**Swift:** `rayleighQBackU(_ x: Measured, _ m: MeasuredComplex) throws -> MeasuredResult`

### rayleighQBackPropagate

**In plain words:** Gives the same result as `rayleigh_q_back_u` from arrays, with an optional correlation matrix, and also the gradient.

**Swift:** `rayleighQBackPropagate(_ values: [Double], _ stdDevs: [Double], correlation: [Double]? = nil) throws -> PropagateResult`

### rayleighQExtSecondOrder

**In plain words:** Estimates beam loss with a correction to the simplest small-sphere model. Use it when you need that extra small-size correction.

**Swift:** `rayleighQExtSecondOrder(_ x: Double, _ m: Complex) throws -> Double`

### rayleighQExtSecondOrderU

**In plain words:** Gives the extinction efficiency with the second-order term and its standard deviation from measured inputs.

**Swift:** `rayleighQExtSecondOrderU(_ x: Measured, _ m: MeasuredComplex) throws -> MeasuredResult`

### rayleighQExtSecondOrderPropagate

**In plain words:** Gives the same result as `rayleigh_q_ext_second_order_u` from arrays, with an optional correlation matrix, and also the gradient.

**Swift:** `rayleighQExtSecondOrderPropagate(_ values: [Double], _ stdDevs: [Double], correlation: [Double]? = nil) throws -> PropagateResult`

<!-- swift-functions:end -->

## Release notes

No release yet.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-mie/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-mie/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
