// Package miecgo calls Rust through the C library; pure Go package mie is the default.
// It needs cgo, a C compiler, and target/release/libricemath_mie_capi.a. Functions use
// float64 and mie.Complex[float64]; F32 variants use float32 and mie.Complex[float32].
// Each concurrent call needs separate work slices. Errors use mie error types.
// With cgo disabled only documentation builds. Pure Go only functions are:
// AnomalousDiffractionQAbs, AnomalousDiffractionQExt, BackAmplitude, EfficiencyFromCrossSection, ForwardAmplitude, HenyeyGreensteinPhase, HenyeyGreensteinSample, InternalCoefficients, LidarRatio, MassExtinctionCoefficient, MeanQAbs, MeanQExt, MeanQSca, QExtOpticalTheorem, RadiusFromSizeParameter, RayleighPhase, RayleighPhaseSample, RayleighQBack, RayleighQExtSecondOrder, SingleScatteringAlbedo, WavelengthFromSizeParameter.
package miecgo
