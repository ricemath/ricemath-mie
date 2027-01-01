# mie, for Go

[![Go Reference](https://pkg.go.dev/badge/ricemath.com/mie.svg)](https://pkg.go.dev/ricemath.com/mie)

**Languages:** [Rust](https://github.com/ricemath/ricemath-mie/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-mie/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-mie/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-mie/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-mie/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-mie/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-mie/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-mie/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-mie/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-mie/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-mie/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-mie/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-mie/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-mie/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-mie/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-mie/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-mie/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-mie/blob/main/cobol/README.md)

This library calculates what happens when light meets a round particle.
It tells you how much light changes direction and how much the particle takes in.
It also tells you which directions the light travels after it meets the particle.
Scientists and engineers use these results to study drops, dust, and small beads.
For example, you can estimate how a glass bead changes the light in a sensor.
The model treats each particle as a sphere made of one material.
The light arrives as a flat wave in a surrounding material that does not take in light.

The Go package is `mie`. It uses only the Go standard library and needs no cgo.

## Install

Install the released version v0.1.2 from the module proxy:

```sh
go get ricemath.com/mie@v0.1.2
```

To build it from a checkout instead:

```sh
git clone https://github.com/ricemath/ricemath-mie
cd ricemath-mie/go
go build ./...
```

- Use Go 1.24 or a newer version. The `go` line of [go.mod](https://github.com/ricemath/ricemath-mie/blob/main/go/go.mod) names the version.
- The package works on any platform that Go supports. The checks build it for Linux, macOS, Windows, WebAssembly and big-endian Linux.
- Import it with `import mie "ricemath.com/mie"`.

## Quick start

Save a complete program below as `example/main.go` in the checkout's `go/` folder.
Run it from that folder with `go run ./example`.

This program gets one result. `Terms` tells you how many series terms a calculation needs for a given size parameter.

```go
package main

import (
	"fmt"

	mie "ricemath.com/mie"
)

func main() {
	n, err := mie.Terms(9.999999974752427e-07)
	if err != nil {
		panic(err)
	}
	fmt.Printf("terms = %d\n", n)
}
```

```text
terms = 3
```

This program shows an error. An input outside its limit gives an `error` value that you can test.

```go
package main

import (
	"errors"
	"fmt"

	mie "ricemath.com/mie"
)

func main() {
	_, err := mie.Terms(0.0)
	fmt.Printf("invalid input = %t\n", errors.Is(err, mie.ErrInvalidInput))
	var detail *mie.InvalidInputError
	if errors.As(err, &detail) {
		fmt.Printf("argument = %s\nreason = %s\n", detail.Name, detail.Reason)
	}
	fmt.Printf("error = %v\n", err)
}
```

```text
invalid input = true
argument = x
reason = must be finite and between 2^-20 and 1e4
error = invalid input x: must be finite and between 2^-20 and 1e4
```

This snippet calculates the extinction efficiency of a water droplet: radius 0.5 and vacuum wavelength 0.55 (both in micrometres), medium index 1 and particle index 1.33. It prints the size parameter and the efficiency.

```go
x, err := mie.SizeParameter(0.5, 0.55, 1.0)
if err != nil {
	panic(err)
}
m := mie.NewComplex(1.33, 0.0)
n, err := mie.WorkLen(x)
if err != nil {
	panic(err)
}
work := make([]mie.Complex[float64], n)
q, err := mie.QExt(x, m, work)
if err != nil {
	panic(err)
}
fmt.Println(x, q)
```

```text
5.711986642890532 3.9263921042145506
```

## Functions

Every function returns a result and an `error`. Check the `error` before you use the result. Series functions need a work slice: call `WorkLen(x)`, then make a slice of that length with `make([]mie.Complex[float64], n)`. Reuse the slice between calls. Calls that run at the same time need separate slices.

| Function | Use |
|---|---|
| [`Terms`](#terms) | Tells you how many wave contributions the calculation needs. |
| [`WorkLen`](#worklen) | Tells you how much temporary memory a full scattering calculation needs. |
| [`Coefficients`](#coefficients) | Gives the separate wave contributions outside the particle. |
| [`InternalCoefficients`](#internalcoefficients) | Gives the separate wave contributions inside the particle. |
| [`QExt`](#qext) | Tells you how much light the particle removes from the original beam. |
| [`QSca`](#qsca) | Tells you how much light the particle sends into other directions. |
| [`QAbs`](#qabs) | Tells you how much light energy the particle takes in. |
| [`QBack`](#qback) | Tells you how strongly the particle returns light toward its source. |
| [`QPr`](#qpr) | Tells you how strongly light pushes the particle along the incoming beam. |
| [`Asymmetry`](#asymmetry) | Tells you whether scattered light mostly goes forward or backward. |
| [`LidarRatio`](#lidarratio) | Tells you how beam loss compares with the light returned to its source. |
| [`SingleScatteringAlbedo`](#singlescatteringalbedo) | Tells you what share of the removed light is redirected rather than taken in. |
| [`MeanQExt`](#meanqext) | Tells you the mean efficiency for light removed from the beam by particles of different sizes. |
| [`MeanQSca`](#meanqsca) | Tells you the mean efficiency for light redirected by particles of different sizes. |
| [`MeanQAbs`](#meanqabs) | Tells you the mean efficiency for light taken in by particles of different sizes. |
| [`AmplitudeS1`](#amplitudes1) | Tells you the scattered wave strength and timing for light polarized perpendicular to the scattering plane. |
| [`AmplitudeS2`](#amplitudes2) | Tells you the scattered wave strength and timing for light polarized parallel to the scattering plane. |
| [`ForwardAmplitude`](#forwardamplitude) | Tells you the wave strength and timing straight ahead. |
| [`BackAmplitude`](#backamplitude) | Tells you the wave strength and timing straight back toward the source. |
| [`QExtOpticalTheorem`](#qextopticaltheorem) | Tells you the beam loss from the wave that travels straight ahead. |
| [`MuellerS11`](#muellers11) | Tells you the scattered intensity factor for light with no preferred polarization. |
| [`MuellerS12`](#muellers12) | Tells you how two perpendicular linear polarizations differ in intensity. |
| [`MuellerS33`](#muellers33) | Tells you how scattering keeps part of the relation between two polarization directions. |
| [`MuellerS34`](#muellers34) | Tells you how scattering transfers between tilted linear and circular polarization. |
| [`PhaseFunction`](#phasefunction) | Tells you which directions scattered light is likely to take. |
| [`LinearPolarization`](#linearpolarization) | Tells you how strongly scattered light prefers one linear polarization direction. |
| [`HenyeyGreensteinPhase`](#henyeygreensteinphase) | Gives a simple estimate of the chance of scattering in a direction. |
| [`HenyeyGreensteinSample`](#henyeygreensteinsample) | Chooses a scattering direction from a random number and a forward bias. |
| [`RayleighPhase`](#rayleighphase) | Gives the relative chance of each direction for scattering by a very small sphere. |
| [`RayleighPhaseSample`](#rayleighphasesample) | Chooses a scattering direction for a very small sphere from a random number. |
| [`RayleighQSca`](#rayleighqsca) | Estimates how much light a very small sphere redirects. |
| [`RayleighQAbs`](#rayleighqabs) | Estimates how much light energy a very small sphere takes in. |
| [`RayleighQExt`](#rayleighqext) | Estimates how much light a very small sphere removes from a beam. |
| [`RayleighQBack`](#rayleighqback) | Estimates how much light a very small sphere returns toward its source. |
| [`RayleighQExtSecondOrder`](#rayleighqextsecondorder) | Estimates beam loss with a correction to the simplest small-sphere model. |
| [`AnomalousDiffractionQExt`](#anomalousdiffractionqext) | Estimates how much light a large sphere removes from the beam. |
| [`AnomalousDiffractionQAbs`](#anomalousdiffractionqabs) | Estimates how much light a large sphere takes in. |
| [`SizeParameter`](#sizeparameter) | Compares the particle size with the light wavelength in its surroundings. |
| [`RelativeIndex`](#relativeindex) | Compares the optical material of the particle with its surroundings. |
| [`CrossSection`](#crosssection) | Turns an efficiency into an effective area. |
| [`RadiusFromSizeParameter`](#radiusfromsizeparameter) | Tells you the particle radius for a chosen optical size. |
| [`WavelengthFromSizeParameter`](#wavelengthfromsizeparameter) | Tells you which vacuum wavelength gives a chosen optical size. |
| [`EfficiencyFromCrossSection`](#efficiencyfromcrosssection) | Turns an effective area into an efficiency. |
| [`MassExtinctionCoefficient`](#massextinctioncoefficient) | Tells you the beam loss per unit mass of particles. |

### `Terms`

- **In plain words:** Tells you how many wave contributions the calculation needs. Use it to size the two output slices for coefficients.

- **Call:** `func Terms[T Float](x T) (int, error)`. For single precision, call `mie.Terms[float32]` with `float32` values.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `T` | none | dimensionless size parameter | finite, from `2^-20` to `1e4`, inclusive |

- **Result:** a value of type `int`, then an `error` (`nil` on success). A `int` element count.
- **Errors:**
  - `*mie.InvalidInputError`, found with `errors.Is(err, mie.ErrInvalidInput)`: an argument is outside its limit. Read `Name` and `Reason`, then correct that argument. The size parameter breaks its limit above.
  - `*mie.NoValueError`, found with `errors.Is(err, mie.ErrNoValue)`: the inputs are valid, but the result is not finite. Use less extreme values.
- **Example:**

```go
x := 5.71198664289053
result, err := mie.Terms(x)
if err != nil {
	panic(err)
}
fmt.Println(result)
```

```text
23
```

- **Method:** Rounds down `x + 8 cbrt(x) + 3`, calculated in `f64`.

### `WorkLen`

- **In plain words:** Tells you how much temporary memory a full scattering calculation needs. Use it before you create a work slice.

- **Call:** `func WorkLen[T Float](x T) (int, error)`. For single precision, call `mie.WorkLen[float32]` with `float32` values.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `T` | none | dimensionless size parameter | finite, from `2^-20` to `1e4`, inclusive |

- **Result:** a value of type `int`, then an `error` (`nil` on success). A `int` count of complex elements, twice `terms(x)`.
- **Errors:**
  - `*mie.InvalidInputError`, found with `errors.Is(err, mie.ErrInvalidInput)`: an argument is outside its limit. Read `Name` and `Reason`, then correct that argument. The size parameter breaks its limit above.
  - `*mie.NoValueError`, found with `errors.Is(err, mie.ErrNoValue)`: the inputs are valid, but the result is not finite. Use less extreme values.
- **Example:**

```go
x := 5.71198664289053
result, err := mie.WorkLen(x)
if err != nil {
	panic(err)
}
fmt.Println(result)
```

```text
46
```

- **Method:** Doubles the term count.

### `Coefficients`

- **In plain words:** Gives the separate wave contributions outside the particle. Use them when you need to build your own scattering calculation.

- **Call:** `func Coefficients[T Float](x T, m Complex[T], a, b []Complex[T]) (int, error)`. For single precision, call `mie.Coefficients[float32]` with `float32` values.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `T` | none | dimensionless size parameter | finite, from `2^-20` to `1e4`, inclusive |
| `m` | `Complex[T]` | none | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000 |
| `a` | `[]Complex[T]` | none | writable slices of dimensionless complex output values | each needs at least `terms(x)` elements |
| `b` | `[]Complex[T]` | none | writable slices of dimensionless complex output values | each needs at least `terms(x)` elements |

- **Result:** a value of type `int`, then an `error` (`nil` on success). The number of values written to each slice; order 1 starts at index 0. Extra elements stay unchanged. On failure, the used elements can hold partial results.
- **Errors:**
  - `*mie.InvalidInputError`, found with `errors.Is(err, mie.ErrInvalidInput)`: an argument is outside its limit. Read `Name` and `Reason`, then correct that argument. An input breaks a limit above, or an intermediate value or result is not finite.
  - `*mie.NoValueError`, found with `errors.Is(err, mie.ErrNoValue)`: the inputs are valid, but the result is not finite. Use less extreme values.
- **Example:**

```go
x := 5.71198664289053
m := mie.NewComplex(1.33, 0.01)
size, err := mie.Terms(x)
if err != nil {
	panic(err)
}
a := make([]mie.Complex[float64], size)
b := make([]mie.Complex[float64], size)
result, err := mie.Coefficients(x, m, a, b)
if err != nil {
	panic(err)
}
fmt.Println(result, a[0].Re, a[0].Im)
```

```text
23 0.887336445207849 0.19377035261843759
```

- **Method:** Uses downward and upward recurrences for the Mie coefficients.

### `InternalCoefficients`

- **In plain words:** Gives the separate wave contributions inside the particle. Use them to study the light within the material.

- **Call:** `func InternalCoefficients[T Float](x T, m Complex[T], c, d []Complex[T]) (int, error)`. For single precision, call `mie.InternalCoefficients[float32]` with `float32` values.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `T` | none | dimensionless size parameter | finite, from `2^-20` to `1e4`, inclusive |
| `m` | `Complex[T]` | none | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000 |
| `c` | `[]Complex[T]` | none | writable slices of dimensionless complex output values | each needs at least `terms(x)` elements |
| `d` | `[]Complex[T]` | none | writable slices of dimensionless complex output values | each needs at least `terms(x)` elements |

- **Result:** a value of type `int`, then an `error` (`nil` on success). The number of values written to each slice, starting with order 1 at index 0. Extra elements stay unchanged. Used elements can hold partial results on failure.
- **Errors:**
  - `*mie.InvalidInputError`, found with `errors.Is(err, mie.ErrInvalidInput)`: an argument is outside its limit. Read `Name` and `Reason`, then correct that argument. An input breaks a limit above, or an intermediate value or result is not finite. A large imaginary part of the internal size can cause overflow.
  - `*mie.NoValueError`, found with `errors.Is(err, mie.ErrNoValue)`: the inputs are valid, but the result is not finite. Use less extreme values.
- **Example:**

```go
x := 5.71198664289053
m := mie.NewComplex(1.33, 0.01)
size, err := mie.Terms(x)
if err != nil {
	panic(err)
}
c := make([]mie.Complex[float64], size)
d := make([]mie.Complex[float64], size)
result, err := mie.InternalCoefficients(x, m, c, d)
if err != nil {
	panic(err)
}
fmt.Println(result, c[0].Re, c[0].Im)
```

```text
23 -0.2832491040580861 0.9120191656540553
```

- **Method:** Uses logarithmic-derivative recurrences and internal-field ratios.

### `QExt`

- **In plain words:** Tells you how much light the particle removes from the original beam. Use it to estimate the loss of light through a cloud of particles.

- **Call:** `func QExt[T Float](x T, m Complex[T], work []Complex[T]) (T, error)`. For single precision, call `mie.QExt[float32]` with `float32` values.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `T` | none | dimensionless size parameter | finite, from `2^-20` to `1e4`, inclusive |
| `m` | `Complex[T]` | none | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000 |
| `work` | `[]Complex[T]` | none | writable slice of complex temporary values | at least `work_len(x)` elements; initial values do not matter |

- **Result:** a value of type `T`, then an `error` (`nil` on success). Dimensionless extinction efficiency.
- **Errors:**
  - `*mie.InvalidInputError`, found with `errors.Is(err, mie.ErrInvalidInput)`: an argument is outside its limit. Read `Name` and `Reason`, then correct that argument. An input breaks a limit above, or an intermediate value or result is not finite.
  - `*mie.NoValueError`, found with `errors.Is(err, mie.ErrNoValue)`: the inputs are valid, but the result is not finite. Use less extreme values.
- **Example:**

```go
x := 5.71198664289053
m := mie.NewComplex(1.33, 0.01)
n, err := mie.WorkLen(x)
if err != nil {
	panic(err)
}
work := make([]mie.Complex[float64], n)
result, err := mie.QExt(x, m, work)
if err != nil {
	panic(err)
}
fmt.Println(result)
```

```text
3.774835404335792
```

- **Method:** Sums the real parts of the Mie coefficients.

### `QSca`

- **In plain words:** Tells you how much light the particle sends into other directions. Use it to separate redirected light from light taken in by the particle.

- **Call:** `func QSca[T Float](x T, m Complex[T], work []Complex[T]) (T, error)`. For single precision, call `mie.QSca[float32]` with `float32` values.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `T` | none | dimensionless size parameter | finite, from `2^-20` to `1e4`, inclusive |
| `m` | `Complex[T]` | none | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000 |
| `work` | `[]Complex[T]` | none | writable slice of complex temporary values | at least `work_len(x)` elements; initial values do not matter |

- **Result:** a value of type `T`, then an `error` (`nil` on success). Dimensionless scattering efficiency.
- **Errors:**
  - `*mie.InvalidInputError`, found with `errors.Is(err, mie.ErrInvalidInput)`: an argument is outside its limit. Read `Name` and `Reason`, then correct that argument. An input breaks a limit above, or an intermediate value or result is not finite.
  - `*mie.NoValueError`, found with `errors.Is(err, mie.ErrNoValue)`: the inputs are valid, but the result is not finite. Use less extreme values.
- **Example:**

```go
x := 5.71198664289053
m := mie.NewComplex(1.33, 0.01)
n, err := mie.WorkLen(x)
if err != nil {
	panic(err)
}
work := make([]mie.Complex[float64], n)
result, err := mie.QSca(x, m, work)
if err != nil {
	panic(err)
}
fmt.Println(result)
```

```text
3.5464911534232284
```

- **Method:** Sums squared moduli of the Mie coefficients.

### `QAbs`

- **In plain words:** Tells you how much light energy the particle takes in. Use it to estimate heating by light.

- **Call:** `func QAbs[T Float](x T, m Complex[T], work []Complex[T]) (T, error)`. For single precision, call `mie.QAbs[float32]` with `float32` values.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `T` | none | dimensionless size parameter | finite, from `2^-20` to `1e4`, inclusive |
| `m` | `Complex[T]` | none | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000 |
| `work` | `[]Complex[T]` | none | writable slice of complex temporary values | at least `work_len(x)` elements; initial values do not matter |

- **Result:** a value of type `T`, then an `error` (`nil` on success). Dimensionless absorption efficiency; rounding can give a small negative value for a nonabsorbing sphere.
- **Errors:**
  - `*mie.InvalidInputError`, found with `errors.Is(err, mie.ErrInvalidInput)`: an argument is outside its limit. Read `Name` and `Reason`, then correct that argument. An input breaks a limit above, or an intermediate value or result is not finite.
  - `*mie.NoValueError`, found with `errors.Is(err, mie.ErrNoValue)`: the inputs are valid, but the result is not finite. Use less extreme values.
- **Example:**

```go
x := 5.71198664289053
m := mie.NewComplex(1.33, 0.01)
n, err := mie.WorkLen(x)
if err != nil {
	panic(err)
}
work := make([]mie.Complex[float64], n)
result, err := mie.QAbs(x, m, work)
if err != nil {
	panic(err)
}
fmt.Println(result)
```

```text
0.22834425091256372
```

- **Method:** Subtracts the scattering sum from the extinction sum.

### `QBack`

- **In plain words:** Tells you how strongly the particle returns light toward its source. Use it for a sensor that receives light from the direction it sends it.

- **Call:** `func QBack[T Float](x T, m Complex[T], work []Complex[T]) (T, error)`. For single precision, call `mie.QBack[float32]` with `float32` values.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `T` | none | dimensionless size parameter | finite, from `2^-20` to `1e4`, inclusive |
| `m` | `Complex[T]` | none | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000 |
| `work` | `[]Complex[T]` | none | writable slice of complex temporary values | at least `work_len(x)` elements; initial values do not matter |

- **Result:** a value of type `T`, then an `error` (`nil` on success). Dimensionless backscattering efficiency: four pi times the backward cross section per steradian, divided by the circular outline area.
- **Errors:**
  - `*mie.InvalidInputError`, found with `errors.Is(err, mie.ErrInvalidInput)`: an argument is outside its limit. Read `Name` and `Reason`, then correct that argument. An input breaks a limit above, or an intermediate value or result is not finite.
  - `*mie.NoValueError`, found with `errors.Is(err, mie.ErrNoValue)`: the inputs are valid, but the result is not finite. Use less extreme values.
- **Example:**

```go
x := 5.71198664289053
m := mie.NewComplex(1.33, 0.01)
n, err := mie.WorkLen(x)
if err != nil {
	panic(err)
}
work := make([]mie.Complex[float64], n)
result, err := mie.QBack(x, m, work)
if err != nil {
	panic(err)
}
fmt.Println(result)
```

```text
0.36117591950381983
```

- **Method:** Sums alternating Mie coefficient differences and takes the squared modulus.

### `QPr`

- **In plain words:** Tells you how strongly light pushes the particle along the incoming beam. Use it to estimate force from light.

- **Call:** `func QPr[T Float](x T, m Complex[T], work []Complex[T]) (T, error)`. For single precision, call `mie.QPr[float32]` with `float32` values.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `T` | none | dimensionless size parameter | finite, from `2^-20` to `1e4`, inclusive |
| `m` | `Complex[T]` | none | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000 |
| `work` | `[]Complex[T]` | none | writable slice of complex temporary values | at least `work_len(x)` elements; initial values do not matter |

- **Result:** a value of type `T`, then an `error` (`nil` on success). Dimensionless radiation pressure efficiency.
- **Errors:**
  - `*mie.InvalidInputError`, found with `errors.Is(err, mie.ErrInvalidInput)`: an argument is outside its limit. Read `Name` and `Reason`, then correct that argument. An input breaks a limit above, or an intermediate value or result is not finite.
  - `*mie.NoValueError`, found with `errors.Is(err, mie.ErrNoValue)`: the inputs are valid, but the result is not finite. Use less extreme values.
- **Example:**

```go
x := 5.71198664289053
m := mie.NewComplex(1.33, 0.01)
n, err := mie.WorkLen(x)
if err != nil {
	panic(err)
}
work := make([]mie.Complex[float64], n)
result, err := mie.QPr(x, m, work)
if err != nil {
	panic(err)
}
fmt.Println(result)
```

```text
0.7104253826949979
```

- **Method:** Combines extinction with the direction-weighted scattering sum.

### `Asymmetry`

- **In plain words:** Tells you whether scattered light mostly goes forward or backward. Use it when a model needs one number for the direction bias.

- **Call:** `func Asymmetry[T Float](x T, m Complex[T], work []Complex[T]) (T, error)`. For single precision, call `mie.Asymmetry[float32]` with `float32` values.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `T` | none | dimensionless size parameter | finite, from `2^-20` to `1e4`, inclusive |
| `m` | `Complex[T]` | none | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000 |
| `work` | `[]Complex[T]` | none | writable slice of complex temporary values | at least `work_len(x)` elements; initial values do not matter |

- **Result:** a value of type `T`, then an `error` (`nil` on success). Dimensionless mean cosine of the scattering angle.
- **Errors:**
  - `*mie.InvalidInputError`, found with `errors.Is(err, mie.ErrInvalidInput)`: an argument is outside its limit. Read `Name` and `Reason`, then correct that argument. An input breaks a limit above, or an intermediate value or result is not finite. Zero scattering makes the mean undefined.
  - `*mie.NoValueError`, found with `errors.Is(err, mie.ErrNoValue)`: the inputs are valid, but the result is not finite. Use less extreme values.
- **Example:**

```go
x := 5.71198664289053
m := mie.NewComplex(1.33, 0.01)
n, err := mie.WorkLen(x)
if err != nil {
	panic(err)
}
work := make([]mie.Complex[float64], n)
result, err := mie.Asymmetry(x, m, work)
if err != nil {
	panic(err)
}
fmt.Println(result)
```

```text
0.8640681420233889
```

- **Method:** Divides the direction-weighted scattering sum by the scattering sum.

### `LidarRatio`

- **In plain words:** Tells you how beam loss compares with the light returned to its source. Use it to interpret a laser return from particles.

- **Call:** `func LidarRatio[T Float](x T, m Complex[T], work []Complex[T]) (T, error)`. For single precision, call `mie.LidarRatio[float32]` with `float32` values.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `T` | none | dimensionless size parameter | finite, from `2^-20` to `1e4`, inclusive |
| `m` | `Complex[T]` | none | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000 |
| `work` | `[]Complex[T]` | none | writable slice of complex temporary values | at least `work_len(x)` elements; initial values do not matter |

- **Result:** a value of type `T`, then an `error` (`nil` on success). Extinction cross section divided by the backward cross section per steradian, in sr.
- **Errors:**
  - `*mie.InvalidInputError`, found with `errors.Is(err, mie.ErrInvalidInput)`: an argument is outside its limit. Read `Name` and `Reason`, then correct that argument. An input breaks a limit above, or an intermediate value or result is not finite. Zero backward return makes the ratio undefined.
  - `*mie.NoValueError`, found with `errors.Is(err, mie.ErrNoValue)`: the inputs are valid, but the result is not finite. Use less extreme values.
- **Example:**

```go
x := 5.71198664289053
m := mie.NewComplex(1.33, 0.01)
n, err := mie.WorkLen(x)
if err != nil {
	panic(err)
}
work := make([]mie.Complex[float64], n)
result, err := mie.LidarRatio(x, m, work)
if err != nil {
	panic(err)
}
fmt.Println(result)
```

```text
131.33760623979316
```

- **Method:** Divides extinction by backscattering and multiplies by four pi.

### `SingleScatteringAlbedo`

- **In plain words:** Tells you what share of the removed light is redirected rather than taken in. Use it to distinguish reflective particles from absorbing particles.

- **Call:** `func SingleScatteringAlbedo[T Float](x T, m Complex[T], work []Complex[T]) (T, error)`. For single precision, call `mie.SingleScatteringAlbedo[float32]` with `float32` values.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `T` | none | dimensionless size parameter | finite, from `2^-20` to `1e4`, inclusive |
| `m` | `Complex[T]` | none | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000 |
| `work` | `[]Complex[T]` | none | writable slice of complex temporary values | at least `work_len(x)` elements; initial values do not matter |

- **Result:** a value of type `T`, then an `error` (`nil` on success). Dimensionless scattering-to-extinction ratio, limited to [0, 1] after rounding.
- **Errors:**
  - `*mie.InvalidInputError`, found with `errors.Is(err, mie.ErrInvalidInput)`: an argument is outside its limit. Read `Name` and `Reason`, then correct that argument. An input breaks a limit above, or an intermediate value or result is not finite. Zero extinction or an index equal to the medium makes the ratio undefined.
  - `*mie.NoValueError`, found with `errors.Is(err, mie.ErrNoValue)`: the inputs are valid, but the result is not finite. Use less extreme values.
- **Example:**

```go
x := 5.71198664289053
m := mie.NewComplex(1.33, 0.01)
n, err := mie.WorkLen(x)
if err != nil {
	panic(err)
}
work := make([]mie.Complex[float64], n)
result, err := mie.SingleScatteringAlbedo(x, m, work)
if err != nil {
	panic(err)
}
fmt.Println(result)
```

```text
0.9395088192056569
```

- **Method:** Divides the scattering sum by the extinction sum.

### `MeanQExt`

- **In plain words:** Tells you the mean efficiency for light removed from the beam by particles of different sizes. Use it when you have chosen sizes and their weights.

- **Call:** `func MeanQExt[T Float](xs, weights []T, m Complex[T], work []Complex[T]) (T, error)`. For single precision, call `mie.MeanQExt[float32]` with `float32` values.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `xs` | `[]T` | none | nonempty slice of dimensionless size parameters | each must be finite and meet the `x` limit of [2^-20, 1e4] |
| `weights` | `[]T` | none | slice with the same length as `xs` | finite nonnegative weights in any one common unit |
| `m` | `Complex[T]` | none | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000 |
| `work` | `[]Complex[T]` | none | writable complex temporary values | at least `work_len(max(xs))` elements |

- **Result:** a value of type `T`, then an `error` (`nil` on success). Dimensionless efficiency weighted by both the supplied weights and particle outline areas.
- **Errors:**
  - `*mie.InvalidInputError`, found with `errors.Is(err, mie.ErrInvalidInput)`: an argument is outside its limit. Read `Name` and `Reason`, then correct that argument. An input breaks a limit above, or an intermediate value or result is not finite. All weights are zero. The function does not choose points or estimate integration error.
  - `*mie.NoValueError`, found with `errors.Is(err, mie.ErrNoValue)`: the inputs are valid, but the result is not finite. Use less extreme values.
- **Example:**

```go
xs := []float64{4.0, 5.0, 6.0}
weights := []float64{0.2, 0.5, 0.3}
m := mie.NewComplex(1.33, 0.01)
n, err := mie.WorkLen(xs[2])
if err != nil {
	panic(err)
}
work := make([]mie.Complex[float64], n)
result, err := mie.MeanQExt(xs, weights, m, work)
if err != nil {
	panic(err)
}
fmt.Println(result)
```

```text
3.506883295084161
```

- **Method:** Sums efficiencies at the supplied quadrature points with area weights.

### `MeanQSca`

- **In plain words:** Tells you the mean efficiency for light redirected by particles of different sizes. Use it when you have chosen sizes and their weights.

- **Call:** `func MeanQSca[T Float](xs, weights []T, m Complex[T], work []Complex[T]) (T, error)`. For single precision, call `mie.MeanQSca[float32]` with `float32` values.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `xs` | `[]T` | none | nonempty slice of dimensionless size parameters | each must be finite and meet the `x` limit of [2^-20, 1e4] |
| `weights` | `[]T` | none | slice with the same length as `xs` | finite nonnegative weights in any one common unit |
| `m` | `Complex[T]` | none | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000 |
| `work` | `[]Complex[T]` | none | writable complex temporary values | at least `work_len(max(xs))` elements |

- **Result:** a value of type `T`, then an `error` (`nil` on success). Dimensionless efficiency weighted by both the supplied weights and particle outline areas.
- **Errors:**
  - `*mie.InvalidInputError`, found with `errors.Is(err, mie.ErrInvalidInput)`: an argument is outside its limit. Read `Name` and `Reason`, then correct that argument. An input breaks a limit above, or an intermediate value or result is not finite. All weights are zero. The function does not choose points or estimate integration error.
  - `*mie.NoValueError`, found with `errors.Is(err, mie.ErrNoValue)`: the inputs are valid, but the result is not finite. Use less extreme values.
- **Example:**

```go
xs := []float64{4.0, 5.0, 6.0}
weights := []float64{0.2, 0.5, 0.3}
m := mie.NewComplex(1.33, 0.01)
n, err := mie.WorkLen(xs[2])
if err != nil {
	panic(err)
}
work := make([]mie.Complex[float64], n)
result, err := mie.MeanQSca(xs, weights, m, work)
if err != nil {
	panic(err)
}
fmt.Println(result)
```

```text
3.301313649523748
```

- **Method:** Sums efficiencies at the supplied quadrature points with area weights.

### `MeanQAbs`

- **In plain words:** Tells you the mean efficiency for light taken in by particles of different sizes. Use it when you have chosen sizes and their weights.

- **Call:** `func MeanQAbs[T Float](xs, weights []T, m Complex[T], work []Complex[T]) (T, error)`. For single precision, call `mie.MeanQAbs[float32]` with `float32` values.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `xs` | `[]T` | none | nonempty slice of dimensionless size parameters | each must be finite and meet the `x` limit of [2^-20, 1e4] |
| `weights` | `[]T` | none | slice with the same length as `xs` | finite nonnegative weights in any one common unit |
| `m` | `Complex[T]` | none | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000 |
| `work` | `[]Complex[T]` | none | writable complex temporary values | at least `work_len(max(xs))` elements |

- **Result:** a value of type `T`, then an `error` (`nil` on success). Dimensionless efficiency weighted by both the supplied weights and particle outline areas.
- **Errors:**
  - `*mie.InvalidInputError`, found with `errors.Is(err, mie.ErrInvalidInput)`: an argument is outside its limit. Read `Name` and `Reason`, then correct that argument. An input breaks a limit above, or an intermediate value or result is not finite. All weights are zero. The function does not choose points or estimate integration error.
  - `*mie.NoValueError`, found with `errors.Is(err, mie.ErrNoValue)`: the inputs are valid, but the result is not finite. Use less extreme values.
- **Example:**

```go
xs := []float64{4.0, 5.0, 6.0}
weights := []float64{0.2, 0.5, 0.3}
m := mie.NewComplex(1.33, 0.01)
n, err := mie.WorkLen(xs[2])
if err != nil {
	panic(err)
}
work := make([]mie.Complex[float64], n)
result, err := mie.MeanQAbs(xs, weights, m, work)
if err != nil {
	panic(err)
}
fmt.Println(result)
```

```text
0.20556964556041285
```

- **Method:** Sums efficiencies at the supplied quadrature points with area weights.

### `AmplitudeS1`

- **In plain words:** Tells you the scattered wave strength and timing for light polarized perpendicular to the scattering plane. Use it at the direction you want to observe.

- **Call:** `func AmplitudeS1[T Float](x T, m Complex[T], mu T, work []Complex[T]) (Complex[T], error)`. For single precision, call `mie.AmplitudeS1[float32]` with `float32` values.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `T` | none | dimensionless size parameter | finite, from `2^-20` to `1e4`, inclusive |
| `m` | `Complex[T]` | none | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000 |
| `mu` | `T` | none | dimensionless cosine of the scattering angle | finite, from -1 to 1, inclusive |
| `work` | `[]Complex[T]` | none | writable slice of complex temporary values | at least `work_len(x)` elements; initial values do not matter |

- **Result:** a value of type `Complex[T]`, then an `error` (`nil` on success). A dimensionless complex amplitude.
- **Errors:**
  - `*mie.InvalidInputError`, found with `errors.Is(err, mie.ErrInvalidInput)`: an argument is outside its limit. Read `Name` and `Reason`, then correct that argument. An input breaks a limit above, or an intermediate value or result is not finite.
  - `*mie.NoValueError`, found with `errors.Is(err, mie.ErrNoValue)`: the inputs are valid, but the result is not finite. Use less extreme values.
- **Example:**

```go
x := 5.71198664289053
m := mie.NewComplex(1.33, 0.01)
mu := 0.5
n, err := mie.WorkLen(x)
if err != nil {
	panic(err)
}
work := make([]mie.Complex[float64], n)
result, err := mie.AmplitudeS1(x, m, mu, work)
if err != nil {
	panic(err)
}
fmt.Println(result.Re, result.Im)
```

```text
-2.7977570370331204 0.006277831774371389
```

- **Method:** Sums the angular Mie series with angular recurrences.

### `AmplitudeS2`

- **In plain words:** Tells you the scattered wave strength and timing for light polarized parallel to the scattering plane. Use it at the direction you want to observe.

- **Call:** `func AmplitudeS2[T Float](x T, m Complex[T], mu T, work []Complex[T]) (Complex[T], error)`. For single precision, call `mie.AmplitudeS2[float32]` with `float32` values.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `T` | none | dimensionless size parameter | finite, from `2^-20` to `1e4`, inclusive |
| `m` | `Complex[T]` | none | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000 |
| `mu` | `T` | none | dimensionless cosine of the scattering angle | finite, from -1 to 1, inclusive |
| `work` | `[]Complex[T]` | none | writable slice of complex temporary values | at least `work_len(x)` elements; initial values do not matter |

- **Result:** a value of type `Complex[T]`, then an `error` (`nil` on success). A dimensionless complex amplitude.
- **Errors:**
  - `*mie.InvalidInputError`, found with `errors.Is(err, mie.ErrInvalidInput)`: an argument is outside its limit. Read `Name` and `Reason`, then correct that argument. An input breaks a limit above, or an intermediate value or result is not finite.
  - `*mie.NoValueError`, found with `errors.Is(err, mie.ErrNoValue)`: the inputs are valid, but the result is not finite. Use less extreme values.
- **Example:**

```go
x := 5.71198664289053
m := mie.NewComplex(1.33, 0.01)
mu := 0.5
n, err := mie.WorkLen(x)
if err != nil {
	panic(err)
}
work := make([]mie.Complex[float64], n)
result, err := mie.AmplitudeS2(x, m, mu, work)
if err != nil {
	panic(err)
}
fmt.Println(result.Re, result.Im)
```

```text
-3.019071349469802 -0.8677520402103379
```

- **Method:** Sums the angular Mie series with angular recurrences.

### `ForwardAmplitude`

- **In plain words:** Tells you the wave strength and timing straight ahead. Use it when you only need the forward direction.

- **Call:** `func ForwardAmplitude[T Float](x T, m Complex[T], work []Complex[T]) (Complex[T], error)`. For single precision, call `mie.ForwardAmplitude[float32]` with `float32` values.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `T` | none | dimensionless size parameter | finite, from `2^-20` to `1e4`, inclusive |
| `m` | `Complex[T]` | none | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000 |
| `work` | `[]Complex[T]` | none | writable slice of complex temporary values | at least `work_len(x)` elements; initial values do not matter |

- **Result:** a value of type `Complex[T]`, then an `error` (`nil` on success). Dimensionless complex amplitude, equal to both S1 and S2 in the forward direction.
- **Errors:**
  - `*mie.InvalidInputError`, found with `errors.Is(err, mie.ErrInvalidInput)`: an argument is outside its limit. Read `Name` and `Reason`, then correct that argument. An input breaks a limit above, or an intermediate value or result is not finite.
  - `*mie.NoValueError`, found with `errors.Is(err, mie.ErrNoValue)`: the inputs are valid, but the result is not finite. Use less extreme values.
- **Example:**

```go
x := 5.71198664289053
m := mie.NewComplex(1.33, 0.01)
n, err := mie.WorkLen(x)
if err != nil {
	panic(err)
}
work := make([]mie.Complex[float64], n)
result, err := mie.ForwardAmplitude(x, m, work)
if err != nil {
	panic(err)
}
fmt.Println(result.Re, result.Im)
```

```text
30.790191834727615 -6.661546729394668
```

- **Method:** Sums coefficient pairs from highest order to lowest order.

### `BackAmplitude`

- **In plain words:** Tells you the wave strength and timing straight back toward the source. Use it when you only need the return direction.

- **Call:** `func BackAmplitude[T Float](x T, m Complex[T], work []Complex[T]) (Complex[T], error)`. For single precision, call `mie.BackAmplitude[float32]` with `float32` values.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `T` | none | dimensionless size parameter | finite, from `2^-20` to `1e4`, inclusive |
| `m` | `Complex[T]` | none | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000 |
| `work` | `[]Complex[T]` | none | writable slice of complex temporary values | at least `work_len(x)` elements; initial values do not matter |

- **Result:** a value of type `Complex[T]`, then an `error` (`nil` on success). Dimensionless complex S1 amplitude; backward S2 has the opposite sign.
- **Errors:**
  - `*mie.InvalidInputError`, found with `errors.Is(err, mie.ErrInvalidInput)`: an argument is outside its limit. Read `Name` and `Reason`, then correct that argument. An input breaks a limit above, or an intermediate value or result is not finite.
  - `*mie.NoValueError`, found with `errors.Is(err, mie.ErrNoValue)`: the inputs are valid, but the result is not finite. Use less extreme values.
- **Example:**

```go
x := 5.71198664289053
m := mie.NewComplex(1.33, 0.01)
n, err := mie.WorkLen(x)
if err != nil {
	panic(err)
}
work := make([]mie.Complex[float64], n)
result, err := mie.BackAmplitude(x, m, work)
if err != nil {
	panic(err)
}
fmt.Println(result.Re, result.Im)
```

```text
-1.1287049720431133 1.293069191090189
```

- **Method:** Sums alternating coefficient differences from highest order to lowest order.

### `QExtOpticalTheorem`

- **In plain words:** Tells you the beam loss from the wave that travels straight ahead. Use it to connect forward wave strength with total light removal.

- **Call:** `func QExtOpticalTheorem[T Float](x T, m Complex[T], work []Complex[T]) (T, error)`. For single precision, call `mie.QExtOpticalTheorem[float32]` with `float32` values.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `T` | none | dimensionless size parameter | finite, from `2^-20` to `1e4`, inclusive |
| `m` | `Complex[T]` | none | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000 |
| `work` | `[]Complex[T]` | none | writable slice of complex temporary values | at least `work_len(x)` elements; initial values do not matter |

- **Result:** a value of type `T`, then an `error` (`nil` on success). Dimensionless extinction efficiency.
- **Errors:**
  - `*mie.InvalidInputError`, found with `errors.Is(err, mie.ErrInvalidInput)`: an argument is outside its limit. Read `Name` and `Reason`, then correct that argument. An input breaks a limit above, or an intermediate value or result is not finite.
  - `*mie.NoValueError`, found with `errors.Is(err, mie.ErrNoValue)`: the inputs are valid, but the result is not finite. Use less extreme values.
- **Example:**

```go
x := 5.71198664289053
m := mie.NewComplex(1.33, 0.01)
n, err := mie.WorkLen(x)
if err != nil {
	panic(err)
}
work := make([]mie.Complex[float64], n)
result, err := mie.QExtOpticalTheorem(x, m, work)
if err != nil {
	panic(err)
}
fmt.Println(result)
```

```text
3.7748354043357915
```

- **Method:** Uses the real forward amplitude through the optical theorem, the relation between forward amplitude and extinction.

### `MuellerS11`

- **In plain words:** Tells you the scattered intensity factor for light with no preferred polarization. Use it to compare brightness at different angles.

- **Call:** `func MuellerS11[T Float](x T, m Complex[T], mu T, work []Complex[T]) (T, error)`. For single precision, call `mie.MuellerS11[float32]` with `float32` values.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `T` | none | dimensionless size parameter | finite, from `2^-20` to `1e4`, inclusive |
| `m` | `Complex[T]` | none | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000 |
| `mu` | `T` | none | dimensionless cosine of the scattering angle | finite, from -1 to 1, inclusive |
| `work` | `[]Complex[T]` | none | writable slice of complex temporary values | at least `work_len(x)` elements; initial values do not matter |

- **Result:** a value of type `T`, then an `error` (`nil` on success). Dimensionless S11 intensity element.
- **Errors:**
  - `*mie.InvalidInputError`, found with `errors.Is(err, mie.ErrInvalidInput)`: an argument is outside its limit. Read `Name` and `Reason`, then correct that argument. An input breaks a limit above, or an intermediate value or result is not finite.
  - `*mie.NoValueError`, found with `errors.Is(err, mie.ErrNoValue)`: the inputs are valid, but the result is not finite. Use less extreme values.
- **Example:**

```go
x := 5.71198664289053
m := mie.NewComplex(1.33, 0.01)
mu := 0.5
n, err := mie.WorkLen(x)
if err != nil {
	panic(err)
}
work := make([]mie.Complex[float64], n)
result, err := mie.MuellerS11(x, m, mu, work)
if err != nil {
	panic(err)
}
fmt.Println(result)
```

```text
8.847634632959373
```

- **Method:** Averages the two squared amplitude moduli.

### `MuellerS12`

- **In plain words:** Tells you how two perpendicular linear polarizations differ in intensity. Use it as the S12 part of a polarization calculation.

- **Call:** `func MuellerS12[T Float](x T, m Complex[T], mu T, work []Complex[T]) (T, error)`. For single precision, call `mie.MuellerS12[float32]` with `float32` values.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `T` | none | dimensionless size parameter | finite, from `2^-20` to `1e4`, inclusive |
| `m` | `Complex[T]` | none | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000 |
| `mu` | `T` | none | dimensionless cosine of the scattering angle | finite, from -1 to 1, inclusive |
| `work` | `[]Complex[T]` | none | writable slice of complex temporary values | at least `work_len(x)` elements; initial values do not matter |

- **Result:** a value of type `T`, then an `error` (`nil` on success). Dimensionless S12 element, with the S2 intensity minus the S1 intensity convention.
- **Errors:**
  - `*mie.InvalidInputError`, found with `errors.Is(err, mie.ErrInvalidInput)`: an argument is outside its limit. Read `Name` and `Reason`, then correct that argument. An input breaks a limit above, or an intermediate value or result is not finite.
  - `*mie.NoValueError`, found with `errors.Is(err, mie.ErrNoValue)`: the inputs are valid, but the result is not finite. Use less extreme values.
- **Example:**

```go
x := 5.71198664289053
m := mie.NewComplex(1.33, 0.01)
mu := 0.5
n, err := mie.WorkLen(x)
if err != nil {
	panic(err)
}
work := make([]mie.Complex[float64], n)
result, err := mie.MuellerS12(x, m, mu, work)
if err != nil {
	panic(err)
}
fmt.Println(result)
```

```text
1.0201507835192403
```

- **Method:** Takes half the difference of the squared amplitude moduli.

### `MuellerS33`

- **In plain words:** Tells you how scattering keeps part of the relation between two polarization directions. Use it as the S33 part of a Mueller matrix.

- **Call:** `func MuellerS33[T Float](x T, m Complex[T], mu T, work []Complex[T]) (T, error)`. For single precision, call `mie.MuellerS33[float32]` with `float32` values.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `T` | none | dimensionless size parameter | finite, from `2^-20` to `1e4`, inclusive |
| `m` | `Complex[T]` | none | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000 |
| `mu` | `T` | none | dimensionless cosine of the scattering angle | finite, from -1 to 1, inclusive |
| `work` | `[]Complex[T]` | none | writable slice of complex temporary values | at least `work_len(x)` elements; initial values do not matter |

- **Result:** a value of type `T`, then an `error` (`nil` on success). Dimensionless S33 element.
- **Errors:**
  - `*mie.InvalidInputError`, found with `errors.Is(err, mie.ErrInvalidInput)`: an argument is outside its limit. Read `Name` and `Reason`, then correct that argument. An input breaks a limit above, or an intermediate value or result is not finite.
  - `*mie.NoValueError`, found with `errors.Is(err, mie.ErrNoValue)`: the inputs are valid, but the result is not finite. Use less extreme values.
- **Example:**

```go
x := 5.71198664289053
m := mie.NewComplex(1.33, 0.01)
mu := 0.5
n, err := mie.WorkLen(x)
if err != nil {
	panic(err)
}
work := make([]mie.Complex[float64], n)
result, err := mie.MuellerS33(x, m, mu, work)
if err != nil {
	panic(err)
}
fmt.Println(result)
```

```text
8.441180511953908
```

- **Method:** Takes the real part of S2 times the conjugate of S1.

### `MuellerS34`

- **In plain words:** Tells you how scattering transfers between tilted linear and circular polarization. Use it as the S34 part of a Mueller matrix.

- **Call:** `func MuellerS34[T Float](x T, m Complex[T], mu T, work []Complex[T]) (T, error)`. For single precision, call `mie.MuellerS34[float32]` with `float32` values.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `T` | none | dimensionless size parameter | finite, from `2^-20` to `1e4`, inclusive |
| `m` | `Complex[T]` | none | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000 |
| `mu` | `T` | none | dimensionless cosine of the scattering angle | finite, from -1 to 1, inclusive |
| `work` | `[]Complex[T]` | none | writable slice of complex temporary values | at least `work_len(x)` elements; initial values do not matter |

- **Result:** a value of type `T`, then an `error` (`nil` on success). Dimensionless S34 element, for time factor `exp(-i omega t)` and positive imaginary index for absorption.
- **Errors:**
  - `*mie.InvalidInputError`, found with `errors.Is(err, mie.ErrInvalidInput)`: an argument is outside its limit. Read `Name` and `Reason`, then correct that argument. An input breaks a limit above, or an intermediate value or result is not finite.
  - `*mie.NoValueError`, found with `errors.Is(err, mie.ErrNoValue)`: the inputs are valid, but the result is not finite. Use less extreme values.
- **Example:**

```go
x := 5.71198664289053
m := mie.NewComplex(1.33, 0.01)
mu := 0.5
n, err := mie.WorkLen(x)
if err != nil {
	panic(err)
}
work := make([]mie.Complex[float64], n)
result, err := mie.MuellerS34(x, m, mu, work)
if err != nil {
	panic(err)
}
fmt.Println(result)
```

```text
2.446712598945116
```

- **Method:** Takes the imaginary part of S2 times the conjugate of S1.

### `PhaseFunction`

- **In plain words:** Tells you which directions scattered light is likely to take. Use it to compare directions without changing the total scattered power.

- **Call:** `func PhaseFunction[T Float](x T, m Complex[T], mu T, work []Complex[T]) (T, error)`. For single precision, call `mie.PhaseFunction[float32]` with `float32` values.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `T` | none | dimensionless size parameter | finite, from `2^-20` to `1e4`, inclusive |
| `m` | `Complex[T]` | none | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000 |
| `mu` | `T` | none | dimensionless cosine of the scattering angle | finite, from -1 to 1, inclusive |
| `work` | `[]Complex[T]` | none | writable slice of complex temporary values | at least `work_len(x)` elements; initial values do not matter |

- **Result:** a value of type `T`, then an `error` (`nil` on success). Phase function in sr^-1, with integral 1 over all directions for unpolarized incident light.
- **Errors:**
  - `*mie.InvalidInputError`, found with `errors.Is(err, mie.ErrInvalidInput)`: an argument is outside its limit. Read `Name` and `Reason`, then correct that argument. An input breaks a limit above, or an intermediate value or result is not finite. Zero scattering makes the function undefined.
  - `*mie.NoValueError`, found with `errors.Is(err, mie.ErrNoValue)`: the inputs are valid, but the result is not finite. Use less extreme values.
- **Example:**

```go
x := 5.71198664289053
m := mie.NewComplex(1.33, 0.01)
mu := 0.5
n, err := mie.WorkLen(x)
if err != nil {
	panic(err)
}
work := make([]mie.Complex[float64], n)
result, err := mie.PhaseFunction(x, m, mu, work)
if err != nil {
	panic(err)
}
fmt.Println(result)
```

```text
0.024339074497451457
```

- **Method:** Divides angular intensity by the total scattering normalization.

### `LinearPolarization`

- **In plain words:** Tells you how strongly scattered light prefers one linear polarization direction. Use it for light that starts with no preferred polarization.

- **Call:** `func LinearPolarization[T Float](x T, m Complex[T], mu T, work []Complex[T]) (T, error)`. For single precision, call `mie.LinearPolarization[float32]` with `float32` values.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `T` | none | dimensionless size parameter | finite, from `2^-20` to `1e4`, inclusive |
| `m` | `Complex[T]` | none | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000 |
| `mu` | `T` | none | dimensionless cosine of the scattering angle | finite, from -1 to 1, inclusive |
| `work` | `[]Complex[T]` | none | writable slice of complex temporary values | at least `work_len(x)` elements; initial values do not matter |

- **Result:** a value of type `T`, then an `error` (`nil` on success). Dimensionless degree of linear polarization; positive values prefer the direction perpendicular to the scattering plane.
- **Errors:**
  - `*mie.InvalidInputError`, found with `errors.Is(err, mie.ErrInvalidInput)`: an argument is outside its limit. Read `Name` and `Reason`, then correct that argument. An input breaks a limit above, or an intermediate value or result is not finite. Zero intensity makes polarization undefined.
  - `*mie.NoValueError`, found with `errors.Is(err, mie.ErrNoValue)`: the inputs are valid, but the result is not finite. Use less extreme values.
- **Example:**

```go
x := 5.71198664289053
m := mie.NewComplex(1.33, 0.01)
mu := 0.5
n, err := mie.WorkLen(x)
if err != nil {
	panic(err)
}
work := make([]mie.Complex[float64], n)
result, err := mie.LinearPolarization(x, m, mu, work)
if err != nil {
	panic(err)
}
fmt.Println(result)
```

```text
-0.11530209212289978
```

- **Method:** Divides the difference of the S1 and S2 intensities by their sum.

### `HenyeyGreensteinPhase`

- **In plain words:** Gives a simple estimate of the chance of scattering in a direction. Use it when you know the forward bias but do not need the full sphere calculation.

- **Call:** `func HenyeyGreensteinPhase[T Float](g, mu T) (T, error)`. For single precision, call `mie.HenyeyGreensteinPhase[float32]` with `float32` values.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `g` | `T` | none | dimensionless forward bias | finite and strictly between -1 and 1 |
| `mu` | `T` | none | dimensionless cosine of the scattering angle | finite, from -1 to 1, inclusive |

- **Result:** a value of type `T`, then an `error` (`nil` on success). Phase function in sr^-1, with integral 1 over all directions.
- **Errors:**
  - `*mie.InvalidInputError`, found with `errors.Is(err, mie.ErrInvalidInput)`: an argument is outside its limit. Read `Name` and `Reason`, then correct that argument. An input breaks a limit above, or an intermediate value or result is not finite.
  - `*mie.NoValueError`, found with `errors.Is(err, mie.ErrNoValue)`: the inputs are valid, but the result is not finite. Use less extreme values.
- **Example:**

```go
g := 0.7
mu := 0.5
result, err := mie.HenyeyGreensteinPhase(g, mu)
if err != nil {
	panic(err)
}
fmt.Println(result)
```

```text
0.05779891356397675
```

- **Method:** Evaluates the Henyey-Greenstein expression.

### `HenyeyGreensteinSample`

- **In plain words:** Chooses a scattering direction from a random number and a forward bias. Use it to follow light through many scattering events.

- **Call:** `func HenyeyGreensteinSample[T Float](g, u T) (T, error)`. For single precision, call `mie.HenyeyGreensteinSample[float32]` with `float32` values.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `g` | `T` | none | dimensionless forward bias | finite and strictly between -1 and 1 |
| `u` | `T` | none | dimensionless uniform sample | finite, from 0 to 1, inclusive |

- **Result:** a value of type `T`, then an `error` (`nil` on success). Dimensionless scattering-angle cosine; sample a separate uniform azimuth to obtain a full direction.
- **Errors:**
  - `*mie.InvalidInputError`, found with `errors.Is(err, mie.ErrInvalidInput)`: an argument is outside its limit. Read `Name` and `Reason`, then correct that argument. An input breaks a limit above, or an intermediate value or result is not finite.
  - `*mie.NoValueError`, found with `errors.Is(err, mie.ErrNoValue)`: the inputs are valid, but the result is not finite. Use less extreme values.
- **Example:**

```go
g := 0.7
u := 0.25
result, err := mie.HenyeyGreensteinSample(g, u)
if err != nil {
	panic(err)
}
fmt.Println(result)
```

```text
0.6245562130177514
```

- **Method:** Inverts the cumulative Henyey-Greenstein distribution with a small-bias expansion when the bias modulus is below 0.001.

### `RayleighPhase`

- **In plain words:** Gives the relative chance of each direction for scattering by a very small sphere. Use it for light that starts with no preferred polarization.

- **Call:** `func RayleighPhase[T Float](mu T) (T, error)`. For single precision, call `mie.RayleighPhase[float32]` with `float32` values.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mu` | `T` | none | dimensionless cosine of the scattering angle | finite, from -1 to 1, inclusive |

- **Result:** a value of type `T`, then an `error` (`nil` on success). Phase function in sr^-1, with integral 1 over all directions.
- **Errors:**
  - `*mie.InvalidInputError`, found with `errors.Is(err, mie.ErrInvalidInput)`: an argument is outside its limit. Read `Name` and `Reason`, then correct that argument. An input breaks a limit above, or an intermediate value or result is not finite.
  - `*mie.NoValueError`, found with `errors.Is(err, mie.ErrNoValue)`: the inputs are valid, but the result is not finite. Use less extreme values.
- **Example:**

```go
mu := 0.5
result, err := mie.RayleighPhase(mu)
if err != nil {
	panic(err)
}
fmt.Println(result)
```

```text
0.07460387957432595
```

- **Method:** Evaluates the Rayleigh angular expression.

### `RayleighPhaseSample`

- **In plain words:** Chooses a scattering direction for a very small sphere from a random number. Use it to follow light through many small-particle scattering events.

- **Call:** `func RayleighPhaseSample[T Float](u T) (T, error)`. For single precision, call `mie.RayleighPhaseSample[float32]` with `float32` values.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `u` | `T` | none | dimensionless uniform sample | finite, from 0 to 1, inclusive |

- **Result:** a value of type `T`, then an `error` (`nil` on success). Dimensionless scattering-angle cosine; sample a separate uniform azimuth to obtain a full direction.
- **Errors:**
  - `*mie.InvalidInputError`, found with `errors.Is(err, mie.ErrInvalidInput)`: an argument is outside its limit. Read `Name` and `Reason`, then correct that argument. An input breaks a limit above, or an intermediate value or result is not finite.
  - `*mie.NoValueError`, found with `errors.Is(err, mie.ErrNoValue)`: the inputs are valid, but the result is not finite. Use less extreme values.
- **Example:**

```go
u := 0.25
result, err := mie.RayleighPhaseSample(u)
if err != nil {
	panic(err)
}
fmt.Println(result)
```

```text
-0.5960716379833215
```

- **Method:** Solves the cubic inverse of the cumulative Rayleigh distribution.

### `RayleighQSca`

- **In plain words:** Estimates how much light a very small sphere redirects. Use it when the sphere is much smaller than the wavelength.

- **Call:** `func RayleighQSca[T Float](x T, m Complex[T]) (T, error)`. For single precision, call `mie.RayleighQSca[float32]` with `float32` values.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `T` | none | dimensionless size parameter | finite and greater than 0; no upper input limit |
| `m` | `Complex[T]` | none | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000 |

- **Result:** a value of type `T`, then an `error` (`nil` on success). Dimensionless scattering efficiency. Small-size validity is not checked. No work slice is needed.
- **Errors:**
  - `*mie.InvalidInputError`, found with `errors.Is(err, mie.ErrInvalidInput)`: an argument is outside its limit. Read `Name` and `Reason`, then correct that argument. An input breaks a limit above, or an intermediate value or result is not finite. A zero denominator in the small-sphere response also gives no value.
  - `*mie.NoValueError`, found with `errors.Is(err, mie.ErrNoValue)`: the inputs are valid, but the result is not finite. Use less extreme values.
- **Example:**

```go
x := 0.1
m := mie.NewComplex(1.33, 0.01)
result, err := mie.RayleighQSca(x, m)
if err != nil {
	panic(err)
}
fmt.Println(result)
```

```text
1.110931434863305e-05
```

- **Method:** Uses the Rayleigh dipole expression.

### `RayleighQAbs`

- **In plain words:** Estimates how much light energy a very small sphere takes in. Use it to estimate heating in the small-sphere limit.

- **Call:** `func RayleighQAbs[T Float](x T, m Complex[T]) (T, error)`. For single precision, call `mie.RayleighQAbs[float32]` with `float32` values.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `T` | none | dimensionless size parameter | finite and greater than 0; no upper input limit |
| `m` | `Complex[T]` | none | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000 |

- **Result:** a value of type `T`, then an `error` (`nil` on success). Dimensionless absorption efficiency. Small-size validity is not checked. No work slice is needed.
- **Errors:**
  - `*mie.InvalidInputError`, found with `errors.Is(err, mie.ErrInvalidInput)`: an argument is outside its limit. Read `Name` and `Reason`, then correct that argument. An input breaks a limit above, or an intermediate value or result is not finite. A zero denominator in the small-sphere response also gives no value.
  - `*mie.NoValueError`, found with `errors.Is(err, mie.ErrNoValue)`: the inputs are valid, but the result is not finite. Use less extreme values.
- **Example:**

```go
x := 0.1
m := mie.NewComplex(1.33, 0.01)
result, err := mie.RayleighQAbs(x, m)
if err != nil {
	panic(err)
}
fmt.Println(result)
```

```text
0.002247165540702032
```

- **Method:** Uses the imaginary part of the Rayleigh dipole response.

### `RayleighQExt`

- **In plain words:** Estimates how much light a very small sphere removes from a beam. Use it when a small-sphere estimate is sufficient.

- **Call:** `func RayleighQExt[T Float](x T, m Complex[T]) (T, error)`. For single precision, call `mie.RayleighQExt[float32]` with `float32` values.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `T` | none | dimensionless size parameter | finite and greater than 0; no upper input limit |
| `m` | `Complex[T]` | none | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000 |

- **Result:** a value of type `T`, then an `error` (`nil` on success). Dimensionless extinction efficiency. Small-size validity is not checked. No work slice is needed.
- **Errors:**
  - `*mie.InvalidInputError`, found with `errors.Is(err, mie.ErrInvalidInput)`: an argument is outside its limit. Read `Name` and `Reason`, then correct that argument. An input breaks a limit above, or an intermediate value or result is not finite. A zero denominator in the small-sphere response also gives no value.
  - `*mie.NoValueError`, found with `errors.Is(err, mie.ErrNoValue)`: the inputs are valid, but the result is not finite. Use less extreme values.
- **Example:**

```go
x := 0.1
m := mie.NewComplex(1.33, 0.01)
result, err := mie.RayleighQExt(x, m)
if err != nil {
	panic(err)
}
fmt.Println(result)
```

```text
0.002258274855050665
```

- **Method:** Adds the Rayleigh scattering and absorption expressions.

### `RayleighQBack`

- **In plain words:** Estimates how much light a very small sphere returns toward its source. Use it for a simple return-signal calculation.

- **Call:** `func RayleighQBack[T Float](x T, m Complex[T]) (T, error)`. For single precision, call `mie.RayleighQBack[float32]` with `float32` values.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `T` | none | dimensionless size parameter | finite and greater than 0; no upper input limit |
| `m` | `Complex[T]` | none | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000 |

- **Result:** a value of type `T`, then an `error` (`nil` on success). Dimensionless backscattering efficiency with the same convention as q_back. Small-size validity is not checked. No work slice is needed.
- **Errors:**
  - `*mie.InvalidInputError`, found with `errors.Is(err, mie.ErrInvalidInput)`: an argument is outside its limit. Read `Name` and `Reason`, then correct that argument. An input breaks a limit above, or an intermediate value or result is not finite. A zero denominator in the small-sphere response also gives no value.
  - `*mie.NoValueError`, found with `errors.Is(err, mie.ErrNoValue)`: the inputs are valid, but the result is not finite. Use less extreme values.
- **Example:**

```go
x := 0.1
m := mie.NewComplex(1.33, 0.01)
result, err := mie.RayleighQBack(x, m)
if err != nil {
	panic(err)
}
fmt.Println(result)
```

```text
1.6663971522949575e-05
```

- **Method:** Uses the backward Rayleigh dipole expression.

### `RayleighQExtSecondOrder`

- **In plain words:** Estimates beam loss with a correction to the simplest small-sphere model. Use it when you need that extra small-size correction.

- **Call:** `func RayleighQExtSecondOrder[T Float](x T, m Complex[T]) (T, error)`. For single precision, call `mie.RayleighQExtSecondOrder[float32]` with `float32` values.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `T` | none | dimensionless size parameter | finite and greater than 0; no upper input limit |
| `m` | `Complex[T]` | none | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000 |

- **Result:** a value of type `T`, then an `error` (`nil` on success). Dimensionless corrected extinction efficiency. Small-size validity is not checked. No work slice is needed.
- **Errors:**
  - `*mie.InvalidInputError`, found with `errors.Is(err, mie.ErrInvalidInput)`: an argument is outside its limit. Read `Name` and `Reason`, then correct that argument. An input breaks a limit above, or an intermediate value or result is not finite. A zero denominator in the small-sphere response also gives no value.
  - `*mie.NoValueError`, found with `errors.Is(err, mie.ErrNoValue)`: the inputs are valid, but the result is not finite. Use less extreme values.
- **Example:**

```go
x := 0.1
m := mie.NewComplex(1.33, 0.01)
result, err := mie.RayleighQExtSecondOrder(x, m)
if err != nil {
	panic(err)
}
fmt.Println(result)
```

```text
0.002266720607884915
```

- **Method:** Applies the second-order Rayleigh extinction expression.

### `AnomalousDiffractionQExt`

- **In plain words:** Estimates how much light a large sphere removes from the beam. Use it when the particle index is close to the medium index.

- **Call:** `func AnomalousDiffractionQExt[T Float](x T, m Complex[T]) (T, error)`. For single precision, call `mie.AnomalousDiffractionQExt[float32]` with `float32` values.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `T` | none | dimensionless size parameter | finite and greater than 0; no upper input limit |
| `m` | `Complex[T]` | none | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000 |

- **Result:** a value of type `T`, then an `error` (`nil` on success). Dimensionless efficiency. The approximation needs x much greater than 1 and an index close to 1; these conditions are not checked.
- **Errors:**
  - `*mie.InvalidInputError`, found with `errors.Is(err, mie.ErrInvalidInput)`: an argument is outside its limit. Read `Name` and `Reason`, then correct that argument. An input breaks a limit above, or an intermediate value or result is not finite.
  - `*mie.NoValueError`, found with `errors.Is(err, mie.ErrNoValue)`: the inputs are valid, but the result is not finite. Use less extreme values.
- **Example:**

```go
x := 5.71198664289053
m := mie.NewComplex(1.33, 0.01)
result, err := mie.AnomalousDiffractionQExt(x, m)
if err != nil {
	panic(err)
}
fmt.Println(result)
```

```text
3.0247959735453493
```

- **Method:** Evaluates the anomalous diffraction expression with a series near zero.

### `AnomalousDiffractionQAbs`

- **In plain words:** Estimates how much light a large sphere takes in. Use it when the particle index is close to the medium index.

- **Call:** `func AnomalousDiffractionQAbs[T Float](x T, m Complex[T]) (T, error)`. For single precision, call `mie.AnomalousDiffractionQAbs[float32]` with `float32` values.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `T` | none | dimensionless size parameter | finite and greater than 0; no upper input limit |
| `m` | `Complex[T]` | none | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000 |

- **Result:** a value of type `T`, then an `error` (`nil` on success). Dimensionless efficiency. The approximation needs x much greater than 1 and an index close to 1; these conditions are not checked.
- **Errors:**
  - `*mie.InvalidInputError`, found with `errors.Is(err, mie.ErrInvalidInput)`: an argument is outside its limit. Read `Name` and `Reason`, then correct that argument. An input breaks a limit above, or an intermediate value or result is not finite.
  - `*mie.NoValueError`, found with `errors.Is(err, mie.ErrNoValue)`: the inputs are valid, but the result is not finite. Use less extreme values.
- **Example:**

```go
x := 5.71198664289053
m := mie.NewComplex(1.33, 0.01)
result, err := mie.AnomalousDiffractionQAbs(x, m)
if err != nil {
	panic(err)
}
fmt.Println(result)
```

```text
0.1400276647637252
```

- **Method:** Evaluates the anomalous diffraction expression with a series near zero.

### `SizeParameter`

- **In plain words:** Compares the particle size with the light wavelength in its surroundings. Use it to turn measured lengths into the input for scattering functions.

- **Call:** `func SizeParameter[T Float](radius, wavelength, nMedium T) (T, error)`. For single precision, call `mie.SizeParameter[float32]` with `float32` values.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `radius` | `T` | length | particle radius in your chosen length unit | finite and greater than 0 |
| `wavelength` | `T` | length | vacuum wavelength in the same length unit as radius | finite and greater than 0 |
| `nMedium` | `T` | none | dimensionless real index of the surrounding medium | finite and greater than 0 |

- **Result:** a value of type `T`, then an `error` (`nil` on success). Dimensionless size parameter; the result is not restricted to the Mie input range.
- **Errors:**
  - `*mie.InvalidInputError`, found with `errors.Is(err, mie.ErrInvalidInput)`: an argument is outside its limit. Read `Name` and `Reason`, then correct that argument. An input breaks a limit above, or an intermediate value or result is not finite.
  - `*mie.NoValueError`, found with `errors.Is(err, mie.ErrNoValue)`: the inputs are valid, but the result is not finite. Use less extreme values.
- **Example:**

```go
radius := 0.5
wavelength := 0.55
nMedium := 1.0
result, err := mie.SizeParameter(radius, wavelength, nMedium)
if err != nil {
	panic(err)
}
fmt.Println(result)
```

```text
5.711986642890532
```

- **Method:** Multiplies radius by two pi and medium index, then divides by vacuum wavelength.

### `RelativeIndex`

- **In plain words:** Compares the optical material of the particle with its surroundings. Use it before a scattering call when you have the particle and medium indices.

- **Call:** `func RelativeIndex[T Float](mParticle Complex[T], nMedium T) (Complex[T], error)`. For single precision, call `mie.RelativeIndex[float32]` with `float32` values.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mParticle` | `Complex[T]` | none | dimensionless particle complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000 |
| `nMedium` | `T` | none | dimensionless real index of the surrounding medium | finite and greater than 0 |

- **Result:** a value of type `Complex[T]`, then an `error` (`nil` on success). Dimensionless complex relative index; its modulus is not capped, so check its range before a Mie call.
- **Errors:**
  - `*mie.InvalidInputError`, found with `errors.Is(err, mie.ErrInvalidInput)`: an argument is outside its limit. Read `Name` and `Reason`, then correct that argument. An input breaks a limit above, or an intermediate value or result is not finite.
  - `*mie.NoValueError`, found with `errors.Is(err, mie.ErrNoValue)`: the inputs are valid, but the result is not finite. Use less extreme values.
- **Example:**

```go
mParticle := mie.NewComplex(1.33, 0.01)
nMedium := 1.0
result, err := mie.RelativeIndex(mParticle, nMedium)
if err != nil {
	panic(err)
}
fmt.Println(result.Re, result.Im)
```

```text
1.33 0.01
```

- **Method:** Divides each particle-index part by the real medium index.

### `CrossSection`

- **In plain words:** Turns an efficiency into an effective area. Use it to calculate how strongly one particle affects the light beam.

- **Call:** `func CrossSection[T Float](q, radius T) (T, error)`. For single precision, call `mie.CrossSection[float32]` with `float32` values.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `q` | `T` | none | dimensionless efficiency | finite and at least 0 |
| `radius` | `T` | length | particle radius in your chosen length unit | finite and greater than 0 |

- **Result:** a value of type `T`, then an `error` (`nil` on success). Effective area in your length unit squared.
- **Errors:**
  - `*mie.InvalidInputError`, found with `errors.Is(err, mie.ErrInvalidInput)`: an argument is outside its limit. Read `Name` and `Reason`, then correct that argument. An input breaks a limit above, or an intermediate value or result is not finite.
  - `*mie.NoValueError`, found with `errors.Is(err, mie.ErrNoValue)`: the inputs are valid, but the result is not finite. Use less extreme values.
- **Example:**

```go
q := 3.9
radius := 0.5
result, err := mie.CrossSection(q, radius)
if err != nil {
	panic(err)
}
fmt.Println(result)
```

```text
3.0630528372500483
```

- **Method:** Multiplies efficiency by the circular outline area.

### `RadiusFromSizeParameter`

- **In plain words:** Tells you the particle radius for a chosen optical size. Use it when you know the wavelength and surrounding material.

- **Call:** `func RadiusFromSizeParameter[T Float](x, wavelength, nMedium T) (T, error)`. For single precision, call `mie.RadiusFromSizeParameter[float32]` with `float32` values.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `T` | none | dimensionless size parameter | finite and greater than 0; no upper input limit |
| `wavelength` | `T` | length | vacuum wavelength in the same length unit as radius | finite and greater than 0 |
| `nMedium` | `T` | none | dimensionless real index of the surrounding medium | finite and greater than 0 |

- **Result:** a value of type `T`, then an `error` (`nil` on success). Radius in the wavelength length unit; no Mie size-range check is applied.
- **Errors:**
  - `*mie.InvalidInputError`, found with `errors.Is(err, mie.ErrInvalidInput)`: an argument is outside its limit. Read `Name` and `Reason`, then correct that argument. An input breaks a limit above, or an intermediate value or result is not finite.
  - `*mie.NoValueError`, found with `errors.Is(err, mie.ErrNoValue)`: the inputs are valid, but the result is not finite. Use less extreme values.
- **Example:**

```go
x := 5.71198664289053
wavelength := 0.55
nMedium := 1.0
result, err := mie.RadiusFromSizeParameter(x, wavelength, nMedium)
if err != nil {
	panic(err)
}
fmt.Println(result)
```

```text
0.4999999999999998
```

- **Method:** Inverts the size-parameter definition for radius.

### `WavelengthFromSizeParameter`

- **In plain words:** Tells you which vacuum wavelength gives a chosen optical size. Use it to choose light for a particle of known radius.

- **Call:** `func WavelengthFromSizeParameter[T Float](x, radius, nMedium T) (T, error)`. For single precision, call `mie.WavelengthFromSizeParameter[float32]` with `float32` values.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `T` | none | dimensionless size parameter | finite and greater than 0; no upper input limit |
| `radius` | `T` | length | particle radius in your chosen length unit | finite and greater than 0 |
| `nMedium` | `T` | none | dimensionless real index of the surrounding medium | finite and greater than 0 |

- **Result:** a value of type `T`, then an `error` (`nil` on success). Vacuum wavelength in the radius length unit; no Mie size-range check is applied.
- **Errors:**
  - `*mie.InvalidInputError`, found with `errors.Is(err, mie.ErrInvalidInput)`: an argument is outside its limit. Read `Name` and `Reason`, then correct that argument. An input breaks a limit above, or an intermediate value or result is not finite.
  - `*mie.NoValueError`, found with `errors.Is(err, mie.ErrNoValue)`: the inputs are valid, but the result is not finite. Use less extreme values.
- **Example:**

```go
x := 5.71198664289053
radius := 0.5
nMedium := 1.0
result, err := mie.WavelengthFromSizeParameter(x, radius, nMedium)
if err != nil {
	panic(err)
}
fmt.Println(result)
```

```text
0.5500000000000003
```

- **Method:** Inverts the size-parameter definition for wavelength.

### `EfficiencyFromCrossSection`

- **In plain words:** Turns an effective area into an efficiency. Use it to compare results for particles with different radii.

- **Call:** `func EfficiencyFromCrossSection[T Float](c, radius T) (T, error)`. For single precision, call `mie.EfficiencyFromCrossSection[float32]` with `float32` values.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `c` | `T` | length squared | cross section in the radius length unit squared | finite and at least 0 |
| `radius` | `T` | length | particle radius in your chosen length unit | finite and greater than 0 |

- **Result:** a value of type `T`, then an `error` (`nil` on success). Dimensionless efficiency.
- **Errors:**
  - `*mie.InvalidInputError`, found with `errors.Is(err, mie.ErrInvalidInput)`: an argument is outside its limit. Read `Name` and `Reason`, then correct that argument. An input breaks a limit above, or an intermediate value or result is not finite.
  - `*mie.NoValueError`, found with `errors.Is(err, mie.ErrNoValue)`: the inputs are valid, but the result is not finite. Use less extreme values.
- **Example:**

```go
c := 3.0
radius := 0.5
result, err := mie.EfficiencyFromCrossSection(c, radius)
if err != nil {
	panic(err)
}
fmt.Println(result)
```

```text
3.819718634205488
```

- **Method:** Divides cross section by the circular outline area.

### `MassExtinctionCoefficient`

- **In plain words:** Tells you the beam loss per unit mass of particles. Use it when your particle amount is given as a mass.

- **Call:** `func MassExtinctionCoefficient[T Float](qExt, radius, density T) (T, error)`. For single precision, call `mie.MassExtinctionCoefficient[float32]` with `float32` values.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `qExt` | `T` | none | dimensionless extinction efficiency | finite and at least 0 |
| `radius` | `T` | length | particle radius in your chosen length unit | finite and greater than 0 |
| `density` | `T` | mass per length cubed | particle material mass per volume in units consistent with radius | finite and greater than 0 |

- **Result:** a value of type `T`, then an `error` (`nil` on success). Area per mass; metres and kg/m^3 give m^2/kg.
- **Errors:**
  - `*mie.InvalidInputError`, found with `errors.Is(err, mie.ErrInvalidInput)`: an argument is outside its limit. Read `Name` and `Reason`, then correct that argument. An input breaks a limit above, or an intermediate value or result is not finite.
  - `*mie.NoValueError`, found with `errors.Is(err, mie.ErrNoValue)`: the inputs are valid, but the result is not finite. Use less extreme values.
- **Example:**

```go
qExt := 3.9
radius := 0.5
density := 1000.0
result, err := mie.MassExtinctionCoefficient(qExt, radius, density)
if err != nil {
	panic(err)
}
fmt.Println(result)
```

```text
0.005849999999999999
```

- **Method:** Divides three times extinction efficiency by four times density and radius.

## Errors

Each function returns an `error`. There are two kinds:

- `*mie.InvalidInputError`: an argument is outside its limit, or a slice is too short. It has the fields `Name` (the argument) and `Reason`. Test it with `errors.Is(err, mie.ErrInvalidInput)`.
- `*mie.NoValueError`: the inputs are valid, but the result is not finite. It has the field `Reason`. Test it with `errors.Is(err, mie.ErrNoValue)`.

Use `errors.Is` for the kind and `errors.As` with a `*mie.InvalidInputError` or `*mie.NoValueError` variable for the details. Both work with wrapped errors. The error texts are:

```text
invalid input {name}: {reason}
no value: {reason}
```

## Number types

- `Float` is the set of types `~float32 | ~float64`. Every function is generic: use `float64` for double precision and `float32` for single precision. The result has the type of the inputs.
- `Complex[T]` holds a complex number in two fields, `Re` and `Im`. Make one with `mie.NewComplex(re, im)`, or with `mie.ComplexReal(re)` for a real number. The helper functions are `Conj`, `NormSqr`, `Abs`, `Scale`, `IsFinite`, `Add`, `Sub`, `Mul`, `Div` and `Neg`.
- Counts are `int`.
- `Version` is the version of the package, as a string constant.

Not in this language: Complex::new, Complex::real, Complex::conj, Complex::norm_sqr, Complex::abs, Complex::scale, Complex::is_finite, Float::from_f64, Float::to_f64, Float::abs, Float::min, Float::max, Float::sqrt, Float::cbrt, Float::sin, Float::cos, Float::hypot, Float::is_nan, Float::is_finite, size_parameter_u, size_parameter_propagate, relative_index_u, relative_index_propagate, rayleigh_phase_u, rayleigh_phase_propagate, henyey_greenstein_phase_u, henyey_greenstein_phase_propagate, henyey_greenstein_sample_u, henyey_greenstein_sample_propagate, rayleigh_phase_sample_u, rayleigh_phase_sample_propagate, anomalous_diffraction_q_ext_u, anomalous_diffraction_q_ext_propagate, anomalous_diffraction_q_abs_u, anomalous_diffraction_q_abs_propagate, cross_section_u, cross_section_propagate, radius_from_size_parameter_u, radius_from_size_parameter_propagate, wavelength_from_size_parameter_u, wavelength_from_size_parameter_propagate, efficiency_from_cross_section_u, efficiency_from_cross_section_propagate, mass_extinction_coefficient_u, mass_extinction_coefficient_propagate, rayleigh_q_sca_u, rayleigh_q_sca_propagate, rayleigh_q_abs_u, rayleigh_q_abs_propagate, rayleigh_q_ext_u, rayleigh_q_ext_propagate, rayleigh_q_back_u, rayleigh_q_back_propagate, rayleigh_q_ext_second_order_u, rayleigh_q_ext_second_order_propagate

## Accuracy

The Go code follows the steps of the Rust code. It does not give the same last bits, because the `math` functions of Go are not the algorithms of the Rust `libm` library. Go also computes `float32` functions such as sine in `float64`, then rounds back.

The tests compared each Go result with reference values from mpmath, scipy and numpy. They accepted a result only inside the bound of its reference row. These are the same bounds that the Rust tests use.

The Rust validation report covers 46 entries (functions in `f64` and `f32`) and 16,075 rows. Its largest error is 3.597 in units of `eps * scale` (machine epsilon times the reference scale). The bound applies to the tested rows only. It is no promise for all inputs.

The batch functions are available in the Rust library only.

## Release notes

- **Released:** the Go package v0.1.2 has all 44 numerical functions of the Rust library, in `float32` and `float64`. Install it with `go get ricemath.com/mie@v0.1.2`, or build it from a checkout, as the Install section shows.
- Version v0 makes no promise that the interface stays the same.
- For the Rust, Python and JavaScript releases, see the full [CHANGELOG.md](https://github.com/ricemath/ricemath-mie/blob/main/CHANGELOG.d/_frame.md).

## Help

Report a fault or ask a question on the [issues page](https://github.com/ricemath/ricemath-mie/issues).

## Technical notes
### Forms with uncertainty that are not in this language yet

| Name | Reason |
|---|---|
| `forward_amplitude_u` | Not exported; the Go form comes with its own task. |
| `back_amplitude_u` | Not exported; the Go form comes with its own task. |
| `q_ext_optical_theorem_u` | Not exported; the Go form comes with its own task. |
| `amplitude_s1_u` | Not exported; the Go form comes with its own task. |
| `amplitude_s2_u` | Not exported; the Go form comes with its own task. |
| `asymmetry_u` | Not exported; the Go form comes with its own task. |
| `q_pr_u` | Not exported; the Go form comes with its own task. |
| `q_back_u` | Not exported; the Go form comes with its own task. |
| `lidar_ratio_u` | Not exported; the Go form comes with its own task. |
| `mean_q_ext_u` | Not exported; the Go form comes with its own task. |
| `mean_q_sca_u` | Not exported; the Go form comes with its own task. |
| `mean_q_abs_u` | Not exported; the Go form comes with its own task. |
| `q_ext_u` | Not exported; the Go form comes with its own task. |
| `q_sca_u` | Not exported; the Go form comes with its own task. |
| `q_abs_u` | Not exported; the Go form comes with its own task. |
| `single_scattering_albedo_u` | Not exported; the Go form comes with its own task. |
| `mueller_s11_u` | Not exported; the Go form comes with its own task. |
| `mueller_s12_u` | Not exported; the Go form comes with its own task. |
| `mueller_s33_u` | Not exported; the Go form comes with its own task. |
| `mueller_s34_u` | Not exported; the Go form comes with its own task. |
| `phase_function_u` | Not exported; the Go form comes with its own task. |
| `linear_polarization_u` | Not exported; the Go form comes with its own task. |


- Each release is the git tag `go/vX.Y.Z`, and the version is the version of the Rust crate. Version v0 makes no stability promise.
- The documentation is at https://pkg.go.dev/ricemath.com/mie and in [the Go document](https://github.com/ricemath/ricemath-mie/blob/main/docs/go.md). That document holds the binding notes, the test list, the build checks and the `cgo` package, which calls the C library for Rust results.
- Licence files: [LICENSE-MIT](https://github.com/ricemath/ricemath-mie/blob/main/LICENSE-MIT) and [LICENSE-APACHE](https://github.com/ricemath/ricemath-mie/blob/main/LICENSE-APACHE).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-mie/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-mie/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
