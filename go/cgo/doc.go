// Package miecgo calls Rust through the C library; pure Go package mie is the default.
// It needs cgo, a C compiler, and target/release/libricemath_mie_capi.a. Functions use
// float64 and mie.Complex[float64]; F32 variants use float32 and mie.Complex[float32].
// Each concurrent call needs separate work slices. Errors use mie error types.
// This package is for tests in a clone of the repository. Build the C library first
// (cargo build --release of the capi crate, as tools/gate.sh does), then run
// go test -tags ricemath_capi ./cgo/... in go/. It does not work from the module cache.
// Without cgo or without the ricemath_capi tag only documentation builds. Pure Go only functions are:
// AnomalousDiffractionQAbs, AnomalousDiffractionQExt, BackAmplitude, EfficiencyFromCrossSection, ForwardAmplitude, HenyeyGreensteinPhase, HenyeyGreensteinSample, InternalCoefficients, LidarRatio, MassExtinctionCoefficient, MeanQAbs, MeanQExt, MeanQSca, QExtOpticalTheorem, RadiusFromSizeParameter, RayleighPhase, RayleighPhaseSample, RayleighQBack, RayleighQExtSecondOrder, SingleScatteringAlbedo, WavelengthFromSizeParameter.
package miecgo
