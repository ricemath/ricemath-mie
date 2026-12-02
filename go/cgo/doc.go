// Package miecgo optionally calls Rust through the Mie C ABI. It needs cgo,
// a C compiler, and target/release/libricemath_mie_capi.a built first.
// The pure Go package mie is the default and needs no native library.
//
// Functions use float64 and mie.Complex[float64]; F32 variants use float32 and
// mie.Complex[float32]. Caller-owned slices can be reused between calls;
// concurrent calls need separate buffers. Errors use mie error types except
// C boundary failures, whose errors name the C status.
//
// All 23 numerical functions declared in ricemath_mie.h have both precisions.
// Functions without a C ABI remain available only in the pure Go package:
// abs, adaK, amplitudes.
// AnomalousDiffractionQAbs, AnomalousDiffractionQExt, asymmetrySums.
// BackAmplitude, backscatterSums, cbrt.
// checkG, checkM, checkMu.
// checkNonNegative, checkPositive, checkU.
// checkX, coefficientInputs, cos.
// edgeAmplitude, efficiency, EfficiencyFromCrossSection.
// epsilon, fill, fillWork.
// finiteComplex, fmax, fmin.
// ForwardAmplitude, fromF64, HenyeyGreensteinPhase.
// HenyeyGreensteinSample, hypot, InternalCoefficients.
// internalStep, is32, isFinite.
// isNaN, LidarRatio, logDerivative.
// logDerivativeReal, MassExtinctionCoefficient, meanEfficiency.
// MeanQAbs, MeanQExt, MeanQSca.
// nMax, positiveInputs, QExtOpticalTheorem.
// RadiusFromSizeParameter, rayleighFactor, RayleighPhase.
// RayleighPhaseSample, RayleighQBack, RayleighQExtSecondOrder.
// scalarValue, sin, SingleScatteringAlbedo.
// sqrt, WavelengthFromSizeParameter.
// With cgo disabled, only this package documentation is built.
package miecgo
