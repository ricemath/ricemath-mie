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

func realCall[T mie.Float](op int, x T, m mie.Complex[T], mu T, work []mie.Complex[T]) (T, error) {
	z, _, err := call(op, x, m, mu, work, nil)
	return z.Re, err
}
func countResult[T mie.Float](op int, x T, m mie.Complex[T], a, b []mie.Complex[T]) (int, error) {
	_, n, err := call(op, x, m, T(0), a, b)
	return n, err
}
func complexCall[T mie.Float](op int, x T, m mie.Complex[T], mu T, work []mie.Complex[T]) (mie.Complex[T], error) {
	z, _, err := call(op, x, m, mu, work, nil)
	return z, err
}

// Terms calls Rust terms; TermsF32 uses float32.
func Terms(x float64) (int, error)    { return countResult(0, x, mie.Complex[float64]{}, nil, nil) }
func TermsF32(x float32) (int, error) { return countResult(0, x, mie.Complex[float32]{}, nil, nil) }

// WorkLen calls Rust work_len; WorkLenF32 uses float32.
func WorkLen(x float64) (int, error)    { return countResult(1, x, mie.Complex[float64]{}, nil, nil) }
func WorkLenF32(x float32) (int, error) { return countResult(1, x, mie.Complex[float32]{}, nil, nil) }

// Coefficients calls Rust coefficients; CoefficientsF32 uses float32.
func Coefficients(x float64, m mie.Complex[float64], a []mie.Complex[float64], b []mie.Complex[float64]) (int, error) {
	return countResult(2, x, m, a, b)
}
func CoefficientsF32(x float32, m mie.Complex[float32], a []mie.Complex[float32], b []mie.Complex[float32]) (int, error) {
	return countResult(2, x, m, a, b)
}

// SizeParameter calls Rust size_parameter; SizeParameterF32 uses float32.
func SizeParameter(radius float64, wavelength float64, nMedium float64) (float64, error) {
	return realCall(3, radius, mie.ComplexReal(wavelength), nMedium, nil)
}
func SizeParameterF32(radius float32, wavelength float32, nMedium float32) (float32, error) {
	return realCall(3, radius, mie.ComplexReal(wavelength), nMedium, nil)
}

// RelativeIndex calls Rust relative_index; RelativeIndexF32 uses float32.
func RelativeIndex(m mie.Complex[float64], nMedium float64) (mie.Complex[float64], error) {
	return complexCall(4, nMedium, m, float64(0), nil)
}
func RelativeIndexF32(m mie.Complex[float32], nMedium float32) (mie.Complex[float32], error) {
	return complexCall(4, nMedium, m, float32(0), nil)
}

// CrossSection calls Rust cross_section; CrossSectionF32 uses float32.
func CrossSection(q float64, radius float64) (float64, error) {
	return realCall(5, q, mie.Complex[float64]{}, radius, nil)
}
func CrossSectionF32(q float32, radius float32) (float32, error) {
	return realCall(5, q, mie.Complex[float32]{}, radius, nil)
}

// RayleighQSca calls Rust rayleigh_q_sca; RayleighQScaF32 uses float32.
func RayleighQSca(x float64, m mie.Complex[float64]) (float64, error) {
	return realCall(6, x, m, float64(0), nil)
}
func RayleighQScaF32(x float32, m mie.Complex[float32]) (float32, error) {
	return realCall(6, x, m, float32(0), nil)
}

// RayleighQAbs calls Rust rayleigh_q_abs; RayleighQAbsF32 uses float32.
func RayleighQAbs(x float64, m mie.Complex[float64]) (float64, error) {
	return realCall(7, x, m, float64(0), nil)
}
func RayleighQAbsF32(x float32, m mie.Complex[float32]) (float32, error) {
	return realCall(7, x, m, float32(0), nil)
}

// RayleighQExt calls Rust rayleigh_q_ext; RayleighQExtF32 uses float32.
func RayleighQExt(x float64, m mie.Complex[float64]) (float64, error) {
	return realCall(8, x, m, float64(0), nil)
}
func RayleighQExtF32(x float32, m mie.Complex[float32]) (float32, error) {
	return realCall(8, x, m, float32(0), nil)
}

// QExt calls Rust q_ext; QExtF32 uses float32.
func QExt(x float64, m mie.Complex[float64], work []mie.Complex[float64]) (float64, error) {
	return realCall(9, x, m, float64(0), work)
}
func QExtF32(x float32, m mie.Complex[float32], work []mie.Complex[float32]) (float32, error) {
	return realCall(9, x, m, float32(0), work)
}

// QSca calls Rust q_sca; QScaF32 uses float32.
func QSca(x float64, m mie.Complex[float64], work []mie.Complex[float64]) (float64, error) {
	return realCall(10, x, m, float64(0), work)
}
func QScaF32(x float32, m mie.Complex[float32], work []mie.Complex[float32]) (float32, error) {
	return realCall(10, x, m, float32(0), work)
}

// QAbs calls Rust q_abs; QAbsF32 uses float32.
func QAbs(x float64, m mie.Complex[float64], work []mie.Complex[float64]) (float64, error) {
	return realCall(11, x, m, float64(0), work)
}
func QAbsF32(x float32, m mie.Complex[float32], work []mie.Complex[float32]) (float32, error) {
	return realCall(11, x, m, float32(0), work)
}

// Asymmetry calls Rust asymmetry; AsymmetryF32 uses float32.
func Asymmetry(x float64, m mie.Complex[float64], work []mie.Complex[float64]) (float64, error) {
	return realCall(12, x, m, float64(0), work)
}
func AsymmetryF32(x float32, m mie.Complex[float32], work []mie.Complex[float32]) (float32, error) {
	return realCall(12, x, m, float32(0), work)
}

// QPr calls Rust q_pr; QPrF32 uses float32.
func QPr(x float64, m mie.Complex[float64], work []mie.Complex[float64]) (float64, error) {
	return realCall(13, x, m, float64(0), work)
}
func QPrF32(x float32, m mie.Complex[float32], work []mie.Complex[float32]) (float32, error) {
	return realCall(13, x, m, float32(0), work)
}

// QBack calls Rust q_back; QBackF32 uses float32.
func QBack(x float64, m mie.Complex[float64], work []mie.Complex[float64]) (float64, error) {
	return realCall(14, x, m, float64(0), work)
}
func QBackF32(x float32, m mie.Complex[float32], work []mie.Complex[float32]) (float32, error) {
	return realCall(14, x, m, float32(0), work)
}

// AmplitudeS1 calls Rust amplitude_s1; AmplitudeS1F32 uses float32.
func AmplitudeS1(x float64, m mie.Complex[float64], mu float64, work []mie.Complex[float64]) (mie.Complex[float64], error) {
	return complexCall(15, x, m, mu, work)
}
func AmplitudeS1F32(x float32, m mie.Complex[float32], mu float32, work []mie.Complex[float32]) (mie.Complex[float32], error) {
	return complexCall(15, x, m, mu, work)
}

// AmplitudeS2 calls Rust amplitude_s2; AmplitudeS2F32 uses float32.
func AmplitudeS2(x float64, m mie.Complex[float64], mu float64, work []mie.Complex[float64]) (mie.Complex[float64], error) {
	return complexCall(16, x, m, mu, work)
}
func AmplitudeS2F32(x float32, m mie.Complex[float32], mu float32, work []mie.Complex[float32]) (mie.Complex[float32], error) {
	return complexCall(16, x, m, mu, work)
}

// MuellerS11 calls Rust mueller_s11; MuellerS11F32 uses float32.
func MuellerS11(x float64, m mie.Complex[float64], mu float64, work []mie.Complex[float64]) (float64, error) {
	return realCall(17, x, m, mu, work)
}
func MuellerS11F32(x float32, m mie.Complex[float32], mu float32, work []mie.Complex[float32]) (float32, error) {
	return realCall(17, x, m, mu, work)
}

// MuellerS12 calls Rust mueller_s12; MuellerS12F32 uses float32.
func MuellerS12(x float64, m mie.Complex[float64], mu float64, work []mie.Complex[float64]) (float64, error) {
	return realCall(18, x, m, mu, work)
}
func MuellerS12F32(x float32, m mie.Complex[float32], mu float32, work []mie.Complex[float32]) (float32, error) {
	return realCall(18, x, m, mu, work)
}

// MuellerS33 calls Rust mueller_s33; MuellerS33F32 uses float32.
func MuellerS33(x float64, m mie.Complex[float64], mu float64, work []mie.Complex[float64]) (float64, error) {
	return realCall(19, x, m, mu, work)
}
func MuellerS33F32(x float32, m mie.Complex[float32], mu float32, work []mie.Complex[float32]) (float32, error) {
	return realCall(19, x, m, mu, work)
}

// MuellerS34 calls Rust mueller_s34; MuellerS34F32 uses float32.
func MuellerS34(x float64, m mie.Complex[float64], mu float64, work []mie.Complex[float64]) (float64, error) {
	return realCall(20, x, m, mu, work)
}
func MuellerS34F32(x float32, m mie.Complex[float32], mu float32, work []mie.Complex[float32]) (float32, error) {
	return realCall(20, x, m, mu, work)
}

// PhaseFunction calls Rust phase_function; PhaseFunctionF32 uses float32.
func PhaseFunction(x float64, m mie.Complex[float64], mu float64, work []mie.Complex[float64]) (float64, error) {
	return realCall(21, x, m, mu, work)
}
func PhaseFunctionF32(x float32, m mie.Complex[float32], mu float32, work []mie.Complex[float32]) (float32, error) {
	return realCall(21, x, m, mu, work)
}

// LinearPolarization calls Rust linear_polarization; LinearPolarizationF32 uses float32.
func LinearPolarization(x float64, m mie.Complex[float64], mu float64, work []mie.Complex[float64]) (float64, error) {
	return realCall(22, x, m, mu, work)
}
func LinearPolarizationF32(x float32, m mie.Complex[float32], mu float32, work []mie.Complex[float32]) (float32, error) {
	return realCall(22, x, m, mu, work)
}
