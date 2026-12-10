# mie

[![Go Reference](https://pkg.go.dev/badge/ricemath.com/mie.svg)](https://pkg.go.dev/ricemath.com/mie)

Package `mie` calculates Mie scattering of light by a homogeneous sphere: efficiencies, amplitudes, phase functions and more. It is a port of the Rust crate of this repository.

## Install

```sh
go get ricemath.com/mie@latest
```

Use the Go version of the `go` line in [go.mod](go.mod) or a later version. The package needs no cgo and no other module.

## Example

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

## Functions

| Name | Use |
|---|---|
| `Terms`, `WorkLen` | Number of series terms and length of the work slice |
| `Coefficients`, `InternalCoefficients` | Mie coefficients `a`, `b` and internal coefficients `c`, `d` |
| `QExt`, `QSca`, `QAbs`, `SingleScatteringAlbedo` | Efficiencies and albedo |
| `MeanQExt`, `MeanQSca`, `MeanQAbs` | Mean efficiencies for a size distribution |
| `AnomalousDiffractionQExt`, `AnomalousDiffractionQAbs` | Anomalous diffraction approximation |
| `ForwardAmplitude`, `BackAmplitude`, `AmplitudeS1`, `AmplitudeS2`, `QExtOpticalTheorem` | Amplitudes and the optical theorem |
| `Asymmetry`, `QPr`, `QBack`, `LidarRatio` | Asymmetry, radiation pressure, backscatter and lidar ratio |
| `MuellerS11`, `MuellerS12`, `MuellerS33`, `MuellerS34` | Mueller matrix elements |
| `PhaseFunction`, `LinearPolarization` | Phase function and polarization |
| `HenyeyGreensteinPhase`, `HenyeyGreensteinSample`, `RayleighPhase`, `RayleighPhaseSample` | Phase functions and sampling |
| `RayleighQSca`, `RayleighQAbs`, `RayleighQExt`, `RayleighQBack`, `RayleighQExtSecondOrder` | Rayleigh efficiencies |
| `SizeParameter`, `RelativeIndex`, `CrossSection`, `RadiusFromSizeParameter`, `WavelengthFromSizeParameter`, `EfficiencyFromCrossSection`, `MassExtinctionCoefficient` | Physical helpers |
| `Float`, `Complex[T]`, `NewComplex`, `ComplexReal`, `Version` | Types and the version constant |

## Errors

Each function returns an `error`. Use `errors.Is(err, mie.ErrInvalidInput)` or `errors.Is(err, mie.ErrNoValue)` to find the kind. Use `errors.As` with `*mie.InvalidInputError` or `*mie.NoValueError` to read the details. The error texts are the same as the Rust `Display` texts.

## Accuracy

Go takes the steps of the Rust code. The `math` functions of Go are not the Rust `libm` algorithms. Go computes `float32` transcendentals in `float64`. Results can differ in the last bits and are not bit-identical to Rust. The Go tests hold each replayed result within the tolerance of its fixture row.

## Versions

Each release is the git tag `go/vX.Y.Z`. The version is the version of the Rust crate. Version v0 makes no stability promise. See [CHANGELOG.md](CHANGELOG.md).

## Documentation

- https://pkg.go.dev/ricemath.com/mie
- https://github.com/ricemath/ricemath-mie/blob/HEAD/docs/go.md

## Licence

MIT OR Apache-2.0. See [LICENSE-MIT](LICENSE-MIT) and [LICENSE-APACHE](LICENSE-APACHE).
