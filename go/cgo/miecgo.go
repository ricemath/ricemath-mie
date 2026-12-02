//go:build cgo

package miecgo

/*
#cgo CFLAGS: -I${SRCDIR}/../../capi/include
#cgo LDFLAGS: ${SRCDIR}/../../target/release/libricemath_mie_capi.a -ldl -lpthread -lm
#include "ricemath_mie.h"
// The dispatcher keeps each result and error record local to one synchronous call.
typedef struct { double re, im; size_t count; int32_t code; rm_mie_error_detail detail; } result;
#define DISPATCH(T, Z, SUFFIX) \
static result dispatch##SUFFIX(int op, T x, Z m, T mu, Z *a, size_t na, Z *b, size_t nb) { \
    result r = {0}; Z z = {0}; T v = 0; \
    switch (op) { \
    case 0: r.code = rm_mie_terms##SUFFIX(x, &r.count, &r.detail); break; \
    case 1: r.code = rm_mie_work_len##SUFFIX(x, &r.count, &r.detail); break; \
    case 2: r.code = rm_mie_coefficients##SUFFIX(x, m, a, na, b, nb, &r.count, &r.detail); break; \
    case 3: r.code = rm_mie_size_parameter##SUFFIX(x, m.re, mu, &v, &r.detail); break; \
    case 4: r.code = rm_mie_relative_index##SUFFIX(m, x, &z, &r.detail); break; \
    case 5: r.code = rm_mie_cross_section##SUFFIX(x, mu, &v, &r.detail); break; \
    case 6: r.code = rm_mie_rayleigh_q_sca##SUFFIX(x, m, &v, &r.detail); break; \
    case 7: r.code = rm_mie_rayleigh_q_abs##SUFFIX(x, m, &v, &r.detail); break; \
    case 8: r.code = rm_mie_rayleigh_q_ext##SUFFIX(x, m, &v, &r.detail); break; \
    case 9: r.code = rm_mie_q_ext##SUFFIX(x, m, a, na, &v, &r.detail); break; \
    case 10: r.code = rm_mie_q_sca##SUFFIX(x, m, a, na, &v, &r.detail); break; \
    case 11: r.code = rm_mie_q_abs##SUFFIX(x, m, a, na, &v, &r.detail); break; \
    case 12: r.code = rm_mie_asymmetry##SUFFIX(x, m, a, na, &v, &r.detail); break; \
    case 13: r.code = rm_mie_q_pr##SUFFIX(x, m, a, na, &v, &r.detail); break; \
    case 14: r.code = rm_mie_q_back##SUFFIX(x, m, a, na, &v, &r.detail); break; \
    case 15: r.code = rm_mie_amplitude_s1##SUFFIX(x, m, mu, a, na, &z, &r.detail); break; \
    case 16: r.code = rm_mie_amplitude_s2##SUFFIX(x, m, mu, a, na, &z, &r.detail); break; \
    case 17: r.code = rm_mie_mueller_s11##SUFFIX(x, m, mu, a, na, &v, &r.detail); break; \
    case 18: r.code = rm_mie_mueller_s12##SUFFIX(x, m, mu, a, na, &v, &r.detail); break; \
    case 19: r.code = rm_mie_mueller_s33##SUFFIX(x, m, mu, a, na, &v, &r.detail); break; \
    case 20: r.code = rm_mie_mueller_s34##SUFFIX(x, m, mu, a, na, &v, &r.detail); break; \
    case 21: r.code = rm_mie_phase_function##SUFFIX(x, m, mu, a, na, &v, &r.detail); break; \
    case 22: r.code = rm_mie_linear_polarization##SUFFIX(x, m, mu, a, na, &v, &r.detail); break; \
    default: r.code = RM_MIE_UNKNOWN_ERROR; \
    } \
    r.re = (op == 4 || op == 15 || op == 16) ? z.re : v; r.im = z.im; return r; \
}
DISPATCH(double, rm_mie_complex, )
DISPATCH(float, rm_mie_complex_f32, _f32)
*/
import "C"

import (
	"fmt"
	"unsafe"

	mie "github.com/ricemath/ricemath-mie-rust/go"
)

// call borrows pointer-free complex slices; C never retains their pointers.
func call[T mie.Float](op int, x T, m mie.Complex[T], mu T, a, b []mie.Complex[T]) (mie.Complex[T], int, error) {
	// Non-null aligned storage is required by the ABI even for empty slices.
	empty := mie.Complex[T]{}
	pa, pb := &empty, &empty
	if len(a) > 0 {
		pa = &a[0]
	}
	if len(b) > 0 {
		pb = &b[0]
	}
	var r C.result
	if unsafe.Sizeof(x) == 4 {
		r = C.dispatch_f32(C.int(op), C.float(x),
			C.rm_mie_complex_f32{re: C.float(m.Re), im: C.float(m.Im)}, C.float(mu),
			(*C.rm_mie_complex_f32)(unsafe.Pointer(pa)), C.size_t(len(a)),
			(*C.rm_mie_complex_f32)(unsafe.Pointer(pb)), C.size_t(len(b)))
	} else {
		r = C.dispatch(C.int(op), C.double(x),
			C.rm_mie_complex{re: C.double(m.Re), im: C.double(m.Im)}, C.double(mu),
			(*C.rm_mie_complex)(unsafe.Pointer(pa)), C.size_t(len(a)),
			(*C.rm_mie_complex)(unsafe.Pointer(pb)), C.size_t(len(b)))
	}
	var err error
	reason := C.GoString(&r.detail.reason[0])
	switch r.code & 255 {
	case C.RM_MIE_OK:
	case C.RM_MIE_INVALID_INPUT:
		err = &mie.InvalidInputError{Name: C.GoString(&r.detail.field[0]), Reason: reason}
	case C.RM_MIE_NO_VALUE:
		err = &mie.NoValueError{Reason: reason}
	default:
		err = fmt.Errorf("mie cgo: %s (status %d): %s", C.GoString(C.rm_mie_error_kind_name(r.code)), int32(r.code), reason)
	}
	return mie.NewComplex(T(r.re), T(r.im)), int(r.count), err
}

// operation binds a C entry point to each public argument shape.
type operation[T mie.Float] int

func (op operation[T]) count(x T) (int, error) {
	_, n, e := call(int(op), x, mie.Complex[T]{}, T(0), nil, nil)
	return n, e
}

func (op operation[T]) coefficients(x T, m mie.Complex[T], a, b []mie.Complex[T]) (int, error) {
	_, n, e := call(int(op), x, m, T(0), a, b)
	return n, e
}

func (op operation[T]) size(radius, wavelength, nMedium T) (T, error) {
	z, _, e := call(int(op), radius, mie.ComplexReal(wavelength), nMedium, nil, nil)
	return z.Re, e
}

func (op operation[T]) relative(m mie.Complex[T], nMedium T) (mie.Complex[T], error) {
	z, _, e := call(int(op), nMedium, m, T(0), nil, nil)
	return z, e
}

func (op operation[T]) cross(q, radius T) (T, error) {
	z, _, e := call(int(op), q, mie.Complex[T]{}, radius, nil, nil)
	return z.Re, e
}

func (op operation[T]) rayleigh(x T, m mie.Complex[T]) (T, error) {
	return op.series(x, m, nil)
}

func (op operation[T]) series(x T, m mie.Complex[T], work []mie.Complex[T]) (T, error) {
	return op.angular(x, m, T(0), work)
}

func (op operation[T]) angular(x T, m mie.Complex[T], mu T, work []mie.Complex[T]) (T, error) {
	z, e := op.amplitude(x, m, mu, work)
	return z.Re, e
}

func (op operation[T]) amplitude(x T, m mie.Complex[T], mu T, work []mie.Complex[T]) (mie.Complex[T], error) {
	z, _, e := call(int(op), x, m, mu, work, nil)
	return z, e
}

var (
	// Terms and TermsF32 call Rust with float64 and float32 values.
	Terms, TermsF32 = operation[float64](0).count, operation[float32](0).count
	// WorkLen and WorkLenF32 call Rust with float64 and float32 values.
	WorkLen, WorkLenF32 = operation[float64](1).count, operation[float32](1).count
	// Coefficients and CoefficientsF32 call Rust with float64 and float32 values.
	Coefficients, CoefficientsF32 = operation[float64](2).coefficients, operation[float32](2).coefficients
	// SizeParameter and SizeParameterF32 call Rust with float64 and float32 values.
	SizeParameter, SizeParameterF32 = operation[float64](3).size, operation[float32](3).size
	// RelativeIndex and RelativeIndexF32 call Rust with float64 and float32 values.
	RelativeIndex, RelativeIndexF32 = operation[float64](4).relative, operation[float32](4).relative
	// CrossSection and CrossSectionF32 call Rust with float64 and float32 values.
	CrossSection, CrossSectionF32 = operation[float64](5).cross, operation[float32](5).cross
	// RayleighQSca and RayleighQScaF32 call Rust with float64 and float32 values.
	RayleighQSca, RayleighQScaF32 = operation[float64](6).rayleigh, operation[float32](6).rayleigh
	// RayleighQAbs and RayleighQAbsF32 call Rust with float64 and float32 values.
	RayleighQAbs, RayleighQAbsF32 = operation[float64](7).rayleigh, operation[float32](7).rayleigh
	// RayleighQExt and RayleighQExtF32 call Rust with float64 and float32 values.
	RayleighQExt, RayleighQExtF32 = operation[float64](8).rayleigh, operation[float32](8).rayleigh
	// QExt and QExtF32 call Rust with float64 and float32 values.
	QExt, QExtF32 = operation[float64](9).series, operation[float32](9).series
	// QSca and QScaF32 call Rust with float64 and float32 values.
	QSca, QScaF32 = operation[float64](10).series, operation[float32](10).series
	// QAbs and QAbsF32 call Rust with float64 and float32 values.
	QAbs, QAbsF32 = operation[float64](11).series, operation[float32](11).series
	// Asymmetry and AsymmetryF32 call Rust with float64 and float32 values.
	Asymmetry, AsymmetryF32 = operation[float64](12).series, operation[float32](12).series
	// QPr and QPrF32 call Rust with float64 and float32 values.
	QPr, QPrF32 = operation[float64](13).series, operation[float32](13).series
	// QBack and QBackF32 call Rust with float64 and float32 values.
	QBack, QBackF32 = operation[float64](14).series, operation[float32](14).series
	// AmplitudeS1 and AmplitudeS1F32 call Rust with float64 and float32 values.
	AmplitudeS1, AmplitudeS1F32 = operation[float64](15).amplitude, operation[float32](15).amplitude
	// AmplitudeS2 and AmplitudeS2F32 call Rust with float64 and float32 values.
	AmplitudeS2, AmplitudeS2F32 = operation[float64](16).amplitude, operation[float32](16).amplitude
	// MuellerS11 and MuellerS11F32 call Rust with float64 and float32 values.
	MuellerS11, MuellerS11F32 = operation[float64](17).angular, operation[float32](17).angular
	// MuellerS12 and MuellerS12F32 call Rust with float64 and float32 values.
	MuellerS12, MuellerS12F32 = operation[float64](18).angular, operation[float32](18).angular
	// MuellerS33 and MuellerS33F32 call Rust with float64 and float32 values.
	MuellerS33, MuellerS33F32 = operation[float64](19).angular, operation[float32](19).angular
	// MuellerS34 and MuellerS34F32 call Rust with float64 and float32 values.
	MuellerS34, MuellerS34F32 = operation[float64](20).angular, operation[float32](20).angular
	// PhaseFunction and PhaseFunctionF32 call Rust with float64 and float32 values.
	PhaseFunction, PhaseFunctionF32 = operation[float64](21).angular, operation[float32](21).angular
	// LinearPolarization and LinearPolarizationF32 call Rust with float64 and float32 values.
	LinearPolarization, LinearPolarizationF32 = operation[float64](22).angular, operation[float32](22).angular
)
