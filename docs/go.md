# Pure Go package

`go/` ports all 44 public numerical functions to package `mie`, using only the Go standard library. It is not published.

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

Use Go 1.24 or newer. The module is `github.com/ricemath/ricemath-mie-rust/go`, package `mie`.
Use a clone until publication; add a local `replace` to your application's `go.mod`:

```go.mod
module example.com/scattering
go 1.24
require github.com/ricemath/ricemath-mie-rust/go v0.0.0
replace github.com/ricemath/ricemath-mie-rust/go => ../ricemath-mie-rust/go
```

Import `"github.com/ricemath/ricemath-mie-rust/go"`. Adjust the replacement path to your clone.
Call `WorkLen(x)`, check the error, then allocate `make([]mie.Complex[float64], n)` for series calls.
Reuse scratch between calls; concurrent calls need separate slices. `Coefficients` takes `a`, `b` and
`InternalCoefficients` takes `c`, `d`, each at least `Terms(x)` elements. Counts are `int`.
Check the returned `error` before using a result. No error record is stored between calls.

## API

`Float` is the type set `~float32 | ~float64`, including named types with those underlying types.
For example, `Terms(float32(1))` selects single precision. A call's numeric inputs share its type parameter.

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

All 44 numerical functions map as follows:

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

Unless stated otherwise, inputs and outputs are dimensionless. `x` is the size parameter, `m` the relative
index and `mu = cos(theta)` the scattering-angle cosine. Amplitudes and Mueller elements follow Rust normalization.
Phase functions are per steradian, normalized to one over the sphere; positive polarization is perpendicular.
Radius and vacuum wavelength share a length unit. Radius/wavelength conversions return that unit.
Cross sections use length squared; efficiencies are dimensionless. Mass extinction uses area per mass,
with density in mass per cubed length. Mean efficiencies take nonnegative weights and size parameters.
Mie series require finite `x` in `[2^-20, 1e4]`; Rayleigh requires positive `x`, with `x` and `|m|*x` small.
Both index parts must be finite and nonnegative, with `0 < |m| <= 1000`. The time factor is `exp(-i omega t)`.
Angles require `mu` in `[-1, 1]`; Henyey–Greenstein requires `|g| < 1`; sampling takes `u` in `[0, 1]`.
Lengths and medium index must be finite and positive, efficiencies and areas finite and nonnegative.
Physical helpers do not impose the Mie range on results. See function comments for argument order and approximation domains.

## Errors

The sentinels are `ErrInvalidInput` and `ErrNoValue`. Test kinds with `errors.Is(err, mie.ErrInvalidInput)`
or `errors.Is(err, mie.ErrNoValue)`, including wrapped errors. Use `errors.As` with a `*mie.InvalidInputError`
or `*mie.NoValueError` variable for details. The former has `Name`, `Reason`; the latter has `Reason`.
Short slices are invalid inputs; undefined or nonfinite results return `NoValueError`.
Checks follow Rust argument order. Error texts match Rust `Display`:

```text
invalid input {name}: {reason}
no value: {reason}
```

## Results and bits

Go takes the steps of the Rust code, but Go's `math` transcendentals are not the Rust `libm` algorithms.
Go computes `float32` transcendentals in `float64`, then converts back. Results can differ in the last bits;
they are not bit-identical to Rust. Go tests hold every replayed result within its fixture row's tolerance,
using the same bounds as Rust tests. These bounds give no universal relative-error guarantee.
Products feeding a sum use `T(x*y) + z`: explicit rounding prevents fusion into an FMA (fused multiply-add)
on any architecture. This rule also applies to subtraction and complex arithmetic.

## Tests

Tests replay `tests/fixtures/values.tsv`, `values_f32.tsv` and the `tests/data/` fixture pairs:
`internal_coefficients`, `anomalous_diffraction`, `size_distribution`, `edge_amplitudes`, `lidar_ratio`,
`phase_sampling`, `physical_more`, `rayleigh_more` (`.tsv` for float64, `_f32.tsv` for float32).
`TestDocsGoHoldsTheExample` checks the marked code and output, reporting output mismatch line numbers.
`TestDocsGoNamesEveryFunction` checks the 44-function map in `TestEveryRustFunctionHasAGoFunction`.
From the root run `nice -n 10 tools/gate.sh`. Its Go steps are below; optional missing tools are skipped:

```sh
gofumpt -l go
goimports -l go
cd go
go build ./...
go vet ./...
staticcheck ./...
golangci-lint run ./...  # uses go/.golangci.yml
CGO_ENABLED=1 go test -race -count=1 ./...
CGO_ENABLED=1 go test -run '^$' -bench . -benchtime 1x ./...
for pair in linux/arm64 darwin/arm64 windows/amd64 js/wasm linux/s390x; do
    CGO_ENABLED=0 GOOS="${pair%/*}" GOARCH="${pair#*/}" go build ./...
done
CGO_ENABLED=0 GOOS=linux GOARCH=s390x go vet ./...
```

Formatters must print nothing. Without a C compiler, tests and benchmarks use `CGO_ENABLED=0` without `-race`.
The cross builds include big-endian linux/s390x. Focused checks: `cd go && go test -race -run 'Example|Docs' -v ./...`.

## Example

These marked bodies come from [go/example_test.go](../go/example_test.go); place each inside a function.
Import `fmt`, `errors` and `"github.com/ricemath/ricemath-mie-rust/go"` as needed.
`ExampleTerms` uses the first good `terms` row of `values.tsv`; `Example_errors` uses its first error row
(`terms`, `InvalidInput:x`). `ExampleQExt` and `ExampleMuellerS11` use their first good rows.
There is no `forward_amplitude` row: `ExampleForwardAmplitude` uses the first `amplitude_s1` row at `mu = 1`.
All five examples have checked `// Output:` blocks; numerical values print ten significant digits.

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
