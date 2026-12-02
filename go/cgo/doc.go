// Package miecgo calls Rust through the Mie C ABI. It needs cgo, a C compiler,
// and target/release/libricemath_mie_capi.a. Pure Go package mie is the default.
// Functions use float64 and mie.Complex[float64]; F32 variants use float32 and
// mie.Complex[float32]. Concurrent calls need separate caller-owned buffers.
// Errors use mie error types; C boundary failures name the C status.
// All 23 numerical C functions have both precisions. Only documentation builds
// with cgo disabled. Functions without a C ABI remain in pure Go only:
// AnomalousDiffractionQAbs, AnomalousDiffractionQExt, BackAmplitude, EfficiencyFromCrossSection,
// ForwardAmplitude, HenyeyGreensteinPhase, HenyeyGreensteinSample, InternalCoefficients,
// LidarRatio, MassExtinctionCoefficient, MeanQAbs, MeanQExt, MeanQSca, QExtOpticalTheorem,
// RadiusFromSizeParameter, RayleighPhase, RayleighPhaseSample, RayleighQBack,
// RayleighQExtSecondOrder, SingleScatteringAlbedo, WavelengthFromSizeParameter.
package miecgo
