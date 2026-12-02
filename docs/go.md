# Pure Go package

`go/` ports every public numerical function of the Rust crate to package `mie`.
It uses the Go standard library only and needs no Rust library or C compiler.
The package is not published.

## Status

| Part | Content | Status |
|---|---|---|
| 1 | Module, float and complex types, errors, fixture reader | done |
| 2 | Bessel recurrences and coefficients | done |
| 3 | Efficiencies and size distributions | done |
| 4 | Amplitudes, asymmetry and backscattering | done |
| 5 | Mueller matrix elements | done |
| 6 | Phase functions, polarization and sampling | done |
| 7 | Physical helpers and Rayleigh functions; all 44 ports | done |
| 8 | Document, checked Go examples and README | done |
| 9 | cgo package | planned |

## Use

Use Go 1.24 or newer. The module path is
`github.com/ricemath/ricemath-mie-rust/go`; its package name is `mie`.
There are no third-party modules, `require` directives or `go.sum` in the library.
Until publication, use a clone and a local `replace` line in your application’s `go.mod`:

```go.mod
module example.com/scattering

go 1.24

require github.com/ricemath/ricemath-mie-rust/go v0.0.0

replace github.com/ricemath/ricemath-mie-rust/go => ../ricemath-mie-rust/go
```

Replace the local path with the location of the clone. Import it as:

```go
import "github.com/ricemath/ricemath-mie-rust/go"
```

For series calls, first call `WorkLen(x)`, check the error, and allocate
`make([]mie.Complex[float64], n)` with the returned count. Reuse this scratch
slice between calls; each concurrent call needs its own slice. Numerical functions
use caller-owned slices. `Coefficients` takes separate `a` and `b` output slices,
and `InternalCoefficients` takes `c` and `d`; each needs at least `Terms(x)` elements.
Counts are Go `int` values. Numerical calls return a value and an `error`;
check the error before using the value. No error record is stored between calls.

## API

`Float` is the type set `~float32 | ~float64`: use either precision, or a named
type with one of those underlying types. For example, `Terms(float32(1))`
selects single precision. All arguments of a call share its type parameter.
`Complex[T]` has public `Re` and `Im` fields, rather than Go’s built-in complex type.

| Rust type, variant or member | Go name |
|---|---|
| `Float` | `Float` |
| `Complex<T>`; `re`, `im` | `Complex[T]`; `Re`, `Im` |
| `Complex::new`, `Complex::real` | `NewComplex`, `ComplexReal` |
| `conj`, `norm_sqr`, `abs`, `scale`, `is_finite` | `Conj`, `NormSqr`, `Abs`, `Scale`, `IsFinite` |
| Complex operators `+`, `-`, `*`, `/`, unary `-` | `Add`, `Sub`, `Mul`, `Div`, `Neg` |
| `Error` | `error` interface |
| `Error::InvalidInput { name, reason }` | `*InvalidInputError { Name, Reason }`; sentinel `ErrInvalidInput` |
| `Error::NoValue { reason }` | `*NoValueError { Reason }`; sentinel `ErrNoValue` |
| Crate version | `Version` |

The table below lists all 44 numerical functions. Except for counts and physical
units stated below, inputs and outputs are dimensionless. `x` is the size parameter,
`m` the relative refractive index, and `mu = cos(theta)` the scattering-angle cosine.
Amplitudes and Mueller elements follow the Rust normalization. Phase functions are
per steradian (`sr^-1`), normalized to integrate to one over the sphere; sampled
cosines and linear polarization are dimensionless. Positive polarization is perpendicular.

| Rust function | Go function |
|---|---|
| `forward_amplitude` | `ForwardAmplitude` |
| `back_amplitude` | `BackAmplitude` |
| `q_ext_optical_theorem` | `QExtOpticalTheorem` |
| `amplitude_s1` | `AmplitudeS1` |
| `amplitude_s2` | `AmplitudeS2` |
| `asymmetry` | `Asymmetry` |
| `q_pr` | `QPr` |
| `q_back` | `QBack` |
| `lidar_ratio` | `LidarRatio` |
| `terms` | `Terms` |
| `work_len` | `WorkLen` |
| `coefficients` | `Coefficients` |
| `internal_coefficients` | `InternalCoefficients` |
| `q_ext` | `QExt` |
| `q_sca` | `QSca` |
| `q_abs` | `QAbs` |
| `single_scattering_albedo` | `SingleScatteringAlbedo` |
| `mean_q_ext` | `MeanQExt` |
| `mean_q_sca` | `MeanQSca` |
| `mean_q_abs` | `MeanQAbs` |
| `anomalous_diffraction_q_ext` | `AnomalousDiffractionQExt` |
| `anomalous_diffraction_q_abs` | `AnomalousDiffractionQAbs` |
| `mueller_s11` | `MuellerS11` |
| `mueller_s12` | `MuellerS12` |
| `mueller_s33` | `MuellerS33` |
| `mueller_s34` | `MuellerS34` |
| `phase_function` | `PhaseFunction` |
| `linear_polarization` | `LinearPolarization` |
| `henyey_greenstein_phase` | `HenyeyGreensteinPhase` |
| `henyey_greenstein_sample` | `HenyeyGreensteinSample` |
| `rayleigh_phase` | `RayleighPhase` |
| `rayleigh_phase_sample` | `RayleighPhaseSample` |
| `size_parameter` | `SizeParameter` |
| `relative_index` | `RelativeIndex` |
| `cross_section` | `CrossSection` |
| `radius_from_size_parameter` | `RadiusFromSizeParameter` |
| `wavelength_from_size_parameter` | `WavelengthFromSizeParameter` |
| `efficiency_from_cross_section` | `EfficiencyFromCrossSection` |
| `mass_extinction_coefficient` | `MassExtinctionCoefficient` |
| `rayleigh_q_sca` | `RayleighQSca` |
| `rayleigh_q_abs` | `RayleighQAbs` |
| `rayleigh_q_ext` | `RayleighQExt` |
| `rayleigh_q_back` | `RayleighQBack` |
| `rayleigh_q_ext_second_order` | `RayleighQExtSecondOrder` |

Radius and vacuum wavelength use the same length unit. `SizeParameter` and
`RelativeIndex` return dimensionless values. `RadiusFromSizeParameter` returns
wavelength units; `WavelengthFromSizeParameter` returns radius units.
`CrossSection` returns radius units squared; `EfficiencyFromCrossSection` takes
that same area unit and returns a dimensionless efficiency.
`MassExtinctionCoefficient` returns area per mass when density uses mass per
cubed length and radius uses that length unit. The mean efficiencies use
nonnegative weights and size parameters; their output remains dimensionless.

Mie series calls require finite `x` in `[2^-20, 1e4]`. Rayleigh calls require
finite positive `x`; use them only when `x` and `|m|*x` are small.
Both parts of `m` must be finite and nonnegative, with `0 < |m| <= 1000`.
The time convention is `exp(-i omega t)`, so an absorbing index has positive
imaginary part. Angular calls require finite `mu` in `[-1, 1]`.
Henyey–Greenstein calls require finite `|g| < 1`; sampling requires `u` in `[0, 1]`.
Physical lengths and medium index must be finite and positive; efficiencies and
cross sections must be finite and nonnegative. Physical helpers do not impose
the Mie range on their results. See the Go function comments for each input order
and the approximation domains of anomalous diffraction and Rayleigh functions.

## Errors

`ErrInvalidInput` and `ErrNoValue` are the two sentinels. Use
`errors.Is(err, mie.ErrInvalidInput)` or `errors.Is(err, mie.ErrNoValue)` to test
the kind, including through wrapped errors. Use `errors.As` with a
`*mie.InvalidInputError` or `*mie.NoValueError` variable to read its details.
`InvalidInputError` gives `Name` and `Reason`; `NoValueError` gives `Reason`.
Input errors include short slices. Valid inputs with a nonfinite or undefined
result return `NoValueError`, including zero scattering in a phase function.
Checks follow Rust argument order; the first invalid argument supplies `Name`.

The error texts match the Rust `Display` templates exactly:

```text
invalid input {name}: {reason}
no value: {reason}
```

## Results and bits

Go functions take the steps of the Rust code. Go’s `math` transcendental
functions are not the Rust `libm` algorithms; Go computes the `float32`
transcendentals in `float64` and converts the result back. Go results can differ
from Rust results in the last bits: they are not bit-identical to Rust.
The Go tests hold every replayed result within the tolerance of its fixture row,
using the same bounds as the Rust tests. These are per-row bounds, not a universal
relative-error guarantee for arbitrary inputs.

Products that feed a sum are written `T(x*y) + z`. The explicit conversion
forces rounding of the product so no architecture fuses it into an FMA
(fused multiply-add). The same rule applies to subtraction and complex arithmetic.

## Tests

The tests replay `tests/fixtures/values.tsv` and `values_f32.tsv`, plus the
`tests/data/` pairs (plain `.tsv` for float64 and `_f32.tsv` for float32):
`internal_coefficients`, `anomalous_diffraction`, `size_distribution`,
`edge_amplitudes`, `lidar_ratio`, `phase_sampling`, `physical_more` and `rayleigh_more`.
Fixtures come from the repository generators; examples below are checked by
Go’s `// Output:` mechanism. `TestDocsGoHoldsTheExample` checks the marked code
and output against this document and reports the line of an output mismatch.
`TestDocsGoNamesEveryFunction` checks the 44-function port map used by
`TestEveryRustFunctionHasAGoFunction` against the API table.

From the repository root, `nice -n 10 tools/gate.sh` runs the project gate.
Its Go steps use the following commands (lint tools are installed separately;
the gate skips an unavailable optional tool):

```sh
gofumpt -l go
goimports -l go
cd go
go build ./...
go vet ./...
staticcheck ./...
golangci-lint run ./...  # reads go/.golangci.yml from this directory
CGO_ENABLED=1 go test -race -count=1 ./...
CGO_ENABLED=1 go test -run '^$' -bench . -benchtime 1x ./...
```

The formatting commands must print nothing. Without a C compiler the gate runs
`CGO_ENABLED=0 go test -count=1 ./...` and the benchmarks without the race detector.
It also cross-builds without cgo for linux/arm64, darwin/arm64, windows/amd64,
js/wasm and big-endian linux/s390x (the Go architecture name ends in `x`):

```sh
# Run in go/.
for pair in linux/arm64 darwin/arm64 windows/amd64 js/wasm linux/s390x; do
    CGO_ENABLED=0 GOOS="${pair%/*}" GOARCH="${pair#*/}" go build ./...
done
CGO_ENABLED=0 GOOS=linux GOARCH=s390x go vet ./...
go test -race -run 'Example|Docs' -v ./...
```

## Example

These snippets are the marked bodies in [go/example_test.go](../go/example_test.go).
Put each in a function with imports `fmt`, `errors` and
`"github.com/ricemath/ricemath-mie-rust/go"` as needed.
`ExampleTerms` uses the first good `terms` row in `values.tsv`;
`Example_errors` uses its first error row (`terms`, `InvalidInput:x`).
The same file also checks `ExampleQExt` and `ExampleMuellerS11` on their first
good rows. There is no `forward_amplitude` row in `values.tsv`;
`ExampleForwardAmplitude` uses the first `amplitude_s1` row, at `mu = 1`.
Numerical outputs use ten significant digits.

```go
n, err := mie.Terms(9.999999974752427e-07)
if err != nil {
	panic(err)
}
fmt.Printf("terms = %d\n", n)
```

```go
_, err := mie.Terms(0.0)
fmt.Printf("invalid input = %t\n", errors.Is(err, mie.ErrInvalidInput))
var detail *mie.InvalidInputError
if errors.As(err, &detail) {
	fmt.Printf("argument = %s\nreason = %s\n", detail.Name, detail.Reason)
}
fmt.Printf("error = %v\n", err)
```

<!-- expected output of go/example_test.go -->
```text
terms = 3
invalid input = true
argument = x
reason = must be finite and between 2^-20 and 1e4
error = invalid input x: must be finite and between 2^-20 and 1e4
```
