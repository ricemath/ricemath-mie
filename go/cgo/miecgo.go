//go:build cgo

package miecgo

/*
#cgo CFLAGS: -I${SRCDIR}/../../capi/include
#cgo LDFLAGS: ${SRCDIR}/../../target/release/libricemath_mie_capi.a -ldl -lpthread -lm
#include "ricemath_mie.h"
*/
import "C"

import (
	"fmt"
	"strings"
	"unsafe"

	mie "github.com/ricemath/ricemath-mie-rust/go"
)

// status translates a call-local record; positions includes the C slice lengths.
func status(code C.int32_t, detail *C.rm_mie_error_detail, positions string) error {
	if code == C.RM_MIE_OK {
		return nil
	}
	reason := C.GoString(&detail.reason[0])
	switch code & 255 {
	case C.RM_MIE_INVALID_INPUT:
		name := C.GoString(&detail.field[0])
		names := strings.Fields(positions)
		at := int(code>>8) - 1
		if at >= 0 && at < len(names) {
			name = names[at]
		}
		return &mie.InvalidInputError{Name: name, Reason: reason}
	case C.RM_MIE_NO_VALUE:
		return &mie.NoValueError{Reason: reason}
	default:
		return fmt.Errorf("mie cgo: %s (status %d): %s", C.GoString(C.rm_mie_error_kind_name(code)), int32(code), reason)
	}
}

// ptr64 borrows pointer-free complex storage for a synchronous C call.
// Even empty slices need a non-null, aligned pointer under the C ABI.
func ptr64(v []mie.Complex[float64]) *C.rm_mie_complex {
	if len(v) == 0 {
		return &C.rm_mie_complex{}
	}
	return (*C.rm_mie_complex)(unsafe.Pointer(&v[0]))
}

// ptr32 uses the matching two-float C layout without retaining the Go pointer.
func ptr32(v []mie.Complex[float32]) *C.rm_mie_complex_f32 {
	if len(v) == 0 {
		return &C.rm_mie_complex_f32{}
	}
	return (*C.rm_mie_complex_f32)(unsafe.Pointer(&v[0]))
}

// Terms calls Rust terms with float64 values.
func Terms(x float64) (int, error) {
	var out C.size_t
	var detail C.rm_mie_error_detail
	code := C.rm_mie_terms(C.double(x), &out, &detail)
	return int(out), status(code, &detail, "x")
}

// TermsF32 calls Rust terms with float32 values.
func TermsF32(x float32) (int, error) {
	var out C.size_t
	var detail C.rm_mie_error_detail
	code := C.rm_mie_terms_f32(C.float(x), &out, &detail)
	return int(out), status(code, &detail, "x")
}

// WorkLen calls Rust work_len with float64 values.
func WorkLen(x float64) (int, error) {
	var out C.size_t
	var detail C.rm_mie_error_detail
	code := C.rm_mie_work_len(C.double(x), &out, &detail)
	return int(out), status(code, &detail, "x")
}

// WorkLenF32 calls Rust work_len with float32 values.
func WorkLenF32(x float32) (int, error) {
	var out C.size_t
	var detail C.rm_mie_error_detail
	code := C.rm_mie_work_len_f32(C.float(x), &out, &detail)
	return int(out), status(code, &detail, "x")
}

// Coefficients calls Rust coefficients with float64 values.
func Coefficients(x float64, m mie.Complex[float64], a []mie.Complex[float64], b []mie.Complex[float64]) (int, error) {
	var out C.size_t
	var detail C.rm_mie_error_detail
	code := C.rm_mie_coefficients(C.double(x), C.rm_mie_complex{re: C.double(m.Re), im: C.double(m.Im)}, ptr64(a), C.size_t(len(a)), ptr64(b), C.size_t(len(b)), &out, &detail)
	return int(out), status(code, &detail, "x m a a b b")
}

// CoefficientsF32 calls Rust coefficients with float32 values.
func CoefficientsF32(x float32, m mie.Complex[float32], a []mie.Complex[float32], b []mie.Complex[float32]) (int, error) {
	var out C.size_t
	var detail C.rm_mie_error_detail
	code := C.rm_mie_coefficients_f32(C.float(x), C.rm_mie_complex_f32{re: C.float(m.Re), im: C.float(m.Im)}, ptr32(a), C.size_t(len(a)), ptr32(b), C.size_t(len(b)), &out, &detail)
	return int(out), status(code, &detail, "x m a a b b")
}

// SizeParameter calls Rust size_parameter with float64 values.
func SizeParameter(radius float64, wavelength float64, nMedium float64) (float64, error) {
	var out C.double
	var detail C.rm_mie_error_detail
	code := C.rm_mie_size_parameter(C.double(radius), C.double(wavelength), C.double(nMedium), &out, &detail)
	return float64(out), status(code, &detail, "radius wavelength n_medium")
}

// SizeParameterF32 calls Rust size_parameter with float32 values.
func SizeParameterF32(radius float32, wavelength float32, nMedium float32) (float32, error) {
	var out C.float
	var detail C.rm_mie_error_detail
	code := C.rm_mie_size_parameter_f32(C.float(radius), C.float(wavelength), C.float(nMedium), &out, &detail)
	return float32(out), status(code, &detail, "radius wavelength n_medium")
}

// RelativeIndex calls Rust relative_index with float64 values.
func RelativeIndex(m mie.Complex[float64], nMedium float64) (mie.Complex[float64], error) {
	var out C.rm_mie_complex
	var detail C.rm_mie_error_detail
	code := C.rm_mie_relative_index(C.rm_mie_complex{re: C.double(m.Re), im: C.double(m.Im)}, C.double(nMedium), &out, &detail)
	return mie.NewComplex(float64(out.re), float64(out.im)), status(code, &detail, "m n_medium")
}

// RelativeIndexF32 calls Rust relative_index with float32 values.
func RelativeIndexF32(m mie.Complex[float32], nMedium float32) (mie.Complex[float32], error) {
	var out C.rm_mie_complex_f32
	var detail C.rm_mie_error_detail
	code := C.rm_mie_relative_index_f32(C.rm_mie_complex_f32{re: C.float(m.Re), im: C.float(m.Im)}, C.float(nMedium), &out, &detail)
	return mie.NewComplex(float32(out.re), float32(out.im)), status(code, &detail, "m n_medium")
}

// CrossSection calls Rust cross_section with float64 values.
func CrossSection(q float64, radius float64) (float64, error) {
	var out C.double
	var detail C.rm_mie_error_detail
	code := C.rm_mie_cross_section(C.double(q), C.double(radius), &out, &detail)
	return float64(out), status(code, &detail, "q radius")
}

// CrossSectionF32 calls Rust cross_section with float32 values.
func CrossSectionF32(q float32, radius float32) (float32, error) {
	var out C.float
	var detail C.rm_mie_error_detail
	code := C.rm_mie_cross_section_f32(C.float(q), C.float(radius), &out, &detail)
	return float32(out), status(code, &detail, "q radius")
}

// RayleighQSca calls Rust rayleigh_q_sca with float64 values.
func RayleighQSca(x float64, m mie.Complex[float64]) (float64, error) {
	var out C.double
	var detail C.rm_mie_error_detail
	code := C.rm_mie_rayleigh_q_sca(C.double(x), C.rm_mie_complex{re: C.double(m.Re), im: C.double(m.Im)}, &out, &detail)
	return float64(out), status(code, &detail, "x m")
}

// RayleighQScaF32 calls Rust rayleigh_q_sca with float32 values.
func RayleighQScaF32(x float32, m mie.Complex[float32]) (float32, error) {
	var out C.float
	var detail C.rm_mie_error_detail
	code := C.rm_mie_rayleigh_q_sca_f32(C.float(x), C.rm_mie_complex_f32{re: C.float(m.Re), im: C.float(m.Im)}, &out, &detail)
	return float32(out), status(code, &detail, "x m")
}

// RayleighQAbs calls Rust rayleigh_q_abs with float64 values.
func RayleighQAbs(x float64, m mie.Complex[float64]) (float64, error) {
	var out C.double
	var detail C.rm_mie_error_detail
	code := C.rm_mie_rayleigh_q_abs(C.double(x), C.rm_mie_complex{re: C.double(m.Re), im: C.double(m.Im)}, &out, &detail)
	return float64(out), status(code, &detail, "x m")
}

// RayleighQAbsF32 calls Rust rayleigh_q_abs with float32 values.
func RayleighQAbsF32(x float32, m mie.Complex[float32]) (float32, error) {
	var out C.float
	var detail C.rm_mie_error_detail
	code := C.rm_mie_rayleigh_q_abs_f32(C.float(x), C.rm_mie_complex_f32{re: C.float(m.Re), im: C.float(m.Im)}, &out, &detail)
	return float32(out), status(code, &detail, "x m")
}

// RayleighQExt calls Rust rayleigh_q_ext with float64 values.
func RayleighQExt(x float64, m mie.Complex[float64]) (float64, error) {
	var out C.double
	var detail C.rm_mie_error_detail
	code := C.rm_mie_rayleigh_q_ext(C.double(x), C.rm_mie_complex{re: C.double(m.Re), im: C.double(m.Im)}, &out, &detail)
	return float64(out), status(code, &detail, "x m")
}

// RayleighQExtF32 calls Rust rayleigh_q_ext with float32 values.
func RayleighQExtF32(x float32, m mie.Complex[float32]) (float32, error) {
	var out C.float
	var detail C.rm_mie_error_detail
	code := C.rm_mie_rayleigh_q_ext_f32(C.float(x), C.rm_mie_complex_f32{re: C.float(m.Re), im: C.float(m.Im)}, &out, &detail)
	return float32(out), status(code, &detail, "x m")
}

// QExt calls Rust q_ext with float64 values.
func QExt(x float64, m mie.Complex[float64], work []mie.Complex[float64]) (float64, error) {
	var out C.double
	var detail C.rm_mie_error_detail
	code := C.rm_mie_q_ext(C.double(x), C.rm_mie_complex{re: C.double(m.Re), im: C.double(m.Im)}, ptr64(work), C.size_t(len(work)), &out, &detail)
	return float64(out), status(code, &detail, "x m work work")
}

// QExtF32 calls Rust q_ext with float32 values.
func QExtF32(x float32, m mie.Complex[float32], work []mie.Complex[float32]) (float32, error) {
	var out C.float
	var detail C.rm_mie_error_detail
	code := C.rm_mie_q_ext_f32(C.float(x), C.rm_mie_complex_f32{re: C.float(m.Re), im: C.float(m.Im)}, ptr32(work), C.size_t(len(work)), &out, &detail)
	return float32(out), status(code, &detail, "x m work work")
}

// QSca calls Rust q_sca with float64 values.
func QSca(x float64, m mie.Complex[float64], work []mie.Complex[float64]) (float64, error) {
	var out C.double
	var detail C.rm_mie_error_detail
	code := C.rm_mie_q_sca(C.double(x), C.rm_mie_complex{re: C.double(m.Re), im: C.double(m.Im)}, ptr64(work), C.size_t(len(work)), &out, &detail)
	return float64(out), status(code, &detail, "x m work work")
}

// QScaF32 calls Rust q_sca with float32 values.
func QScaF32(x float32, m mie.Complex[float32], work []mie.Complex[float32]) (float32, error) {
	var out C.float
	var detail C.rm_mie_error_detail
	code := C.rm_mie_q_sca_f32(C.float(x), C.rm_mie_complex_f32{re: C.float(m.Re), im: C.float(m.Im)}, ptr32(work), C.size_t(len(work)), &out, &detail)
	return float32(out), status(code, &detail, "x m work work")
}

// QAbs calls Rust q_abs with float64 values.
func QAbs(x float64, m mie.Complex[float64], work []mie.Complex[float64]) (float64, error) {
	var out C.double
	var detail C.rm_mie_error_detail
	code := C.rm_mie_q_abs(C.double(x), C.rm_mie_complex{re: C.double(m.Re), im: C.double(m.Im)}, ptr64(work), C.size_t(len(work)), &out, &detail)
	return float64(out), status(code, &detail, "x m work work")
}

// QAbsF32 calls Rust q_abs with float32 values.
func QAbsF32(x float32, m mie.Complex[float32], work []mie.Complex[float32]) (float32, error) {
	var out C.float
	var detail C.rm_mie_error_detail
	code := C.rm_mie_q_abs_f32(C.float(x), C.rm_mie_complex_f32{re: C.float(m.Re), im: C.float(m.Im)}, ptr32(work), C.size_t(len(work)), &out, &detail)
	return float32(out), status(code, &detail, "x m work work")
}

// Asymmetry calls Rust asymmetry with float64 values.
func Asymmetry(x float64, m mie.Complex[float64], work []mie.Complex[float64]) (float64, error) {
	var out C.double
	var detail C.rm_mie_error_detail
	code := C.rm_mie_asymmetry(C.double(x), C.rm_mie_complex{re: C.double(m.Re), im: C.double(m.Im)}, ptr64(work), C.size_t(len(work)), &out, &detail)
	return float64(out), status(code, &detail, "x m work work")
}

// AsymmetryF32 calls Rust asymmetry with float32 values.
func AsymmetryF32(x float32, m mie.Complex[float32], work []mie.Complex[float32]) (float32, error) {
	var out C.float
	var detail C.rm_mie_error_detail
	code := C.rm_mie_asymmetry_f32(C.float(x), C.rm_mie_complex_f32{re: C.float(m.Re), im: C.float(m.Im)}, ptr32(work), C.size_t(len(work)), &out, &detail)
	return float32(out), status(code, &detail, "x m work work")
}

// QPr calls Rust q_pr with float64 values.
func QPr(x float64, m mie.Complex[float64], work []mie.Complex[float64]) (float64, error) {
	var out C.double
	var detail C.rm_mie_error_detail
	code := C.rm_mie_q_pr(C.double(x), C.rm_mie_complex{re: C.double(m.Re), im: C.double(m.Im)}, ptr64(work), C.size_t(len(work)), &out, &detail)
	return float64(out), status(code, &detail, "x m work work")
}

// QPrF32 calls Rust q_pr with float32 values.
func QPrF32(x float32, m mie.Complex[float32], work []mie.Complex[float32]) (float32, error) {
	var out C.float
	var detail C.rm_mie_error_detail
	code := C.rm_mie_q_pr_f32(C.float(x), C.rm_mie_complex_f32{re: C.float(m.Re), im: C.float(m.Im)}, ptr32(work), C.size_t(len(work)), &out, &detail)
	return float32(out), status(code, &detail, "x m work work")
}

// QBack calls Rust q_back with float64 values.
func QBack(x float64, m mie.Complex[float64], work []mie.Complex[float64]) (float64, error) {
	var out C.double
	var detail C.rm_mie_error_detail
	code := C.rm_mie_q_back(C.double(x), C.rm_mie_complex{re: C.double(m.Re), im: C.double(m.Im)}, ptr64(work), C.size_t(len(work)), &out, &detail)
	return float64(out), status(code, &detail, "x m work work")
}

// QBackF32 calls Rust q_back with float32 values.
func QBackF32(x float32, m mie.Complex[float32], work []mie.Complex[float32]) (float32, error) {
	var out C.float
	var detail C.rm_mie_error_detail
	code := C.rm_mie_q_back_f32(C.float(x), C.rm_mie_complex_f32{re: C.float(m.Re), im: C.float(m.Im)}, ptr32(work), C.size_t(len(work)), &out, &detail)
	return float32(out), status(code, &detail, "x m work work")
}

// AmplitudeS1 calls Rust amplitude_s1 with float64 values.
func AmplitudeS1(x float64, m mie.Complex[float64], mu float64, work []mie.Complex[float64]) (mie.Complex[float64], error) {
	var out C.rm_mie_complex
	var detail C.rm_mie_error_detail
	code := C.rm_mie_amplitude_s1(C.double(x), C.rm_mie_complex{re: C.double(m.Re), im: C.double(m.Im)}, C.double(mu), ptr64(work), C.size_t(len(work)), &out, &detail)
	return mie.NewComplex(float64(out.re), float64(out.im)), status(code, &detail, "x m mu work work")
}

// AmplitudeS1F32 calls Rust amplitude_s1 with float32 values.
func AmplitudeS1F32(x float32, m mie.Complex[float32], mu float32, work []mie.Complex[float32]) (mie.Complex[float32], error) {
	var out C.rm_mie_complex_f32
	var detail C.rm_mie_error_detail
	code := C.rm_mie_amplitude_s1_f32(C.float(x), C.rm_mie_complex_f32{re: C.float(m.Re), im: C.float(m.Im)}, C.float(mu), ptr32(work), C.size_t(len(work)), &out, &detail)
	return mie.NewComplex(float32(out.re), float32(out.im)), status(code, &detail, "x m mu work work")
}

// AmplitudeS2 calls Rust amplitude_s2 with float64 values.
func AmplitudeS2(x float64, m mie.Complex[float64], mu float64, work []mie.Complex[float64]) (mie.Complex[float64], error) {
	var out C.rm_mie_complex
	var detail C.rm_mie_error_detail
	code := C.rm_mie_amplitude_s2(C.double(x), C.rm_mie_complex{re: C.double(m.Re), im: C.double(m.Im)}, C.double(mu), ptr64(work), C.size_t(len(work)), &out, &detail)
	return mie.NewComplex(float64(out.re), float64(out.im)), status(code, &detail, "x m mu work work")
}

// AmplitudeS2F32 calls Rust amplitude_s2 with float32 values.
func AmplitudeS2F32(x float32, m mie.Complex[float32], mu float32, work []mie.Complex[float32]) (mie.Complex[float32], error) {
	var out C.rm_mie_complex_f32
	var detail C.rm_mie_error_detail
	code := C.rm_mie_amplitude_s2_f32(C.float(x), C.rm_mie_complex_f32{re: C.float(m.Re), im: C.float(m.Im)}, C.float(mu), ptr32(work), C.size_t(len(work)), &out, &detail)
	return mie.NewComplex(float32(out.re), float32(out.im)), status(code, &detail, "x m mu work work")
}

// MuellerS11 calls Rust mueller_s11 with float64 values.
func MuellerS11(x float64, m mie.Complex[float64], mu float64, work []mie.Complex[float64]) (float64, error) {
	var out C.double
	var detail C.rm_mie_error_detail
	code := C.rm_mie_mueller_s11(C.double(x), C.rm_mie_complex{re: C.double(m.Re), im: C.double(m.Im)}, C.double(mu), ptr64(work), C.size_t(len(work)), &out, &detail)
	return float64(out), status(code, &detail, "x m mu work work")
}

// MuellerS11F32 calls Rust mueller_s11 with float32 values.
func MuellerS11F32(x float32, m mie.Complex[float32], mu float32, work []mie.Complex[float32]) (float32, error) {
	var out C.float
	var detail C.rm_mie_error_detail
	code := C.rm_mie_mueller_s11_f32(C.float(x), C.rm_mie_complex_f32{re: C.float(m.Re), im: C.float(m.Im)}, C.float(mu), ptr32(work), C.size_t(len(work)), &out, &detail)
	return float32(out), status(code, &detail, "x m mu work work")
}

// MuellerS12 calls Rust mueller_s12 with float64 values.
func MuellerS12(x float64, m mie.Complex[float64], mu float64, work []mie.Complex[float64]) (float64, error) {
	var out C.double
	var detail C.rm_mie_error_detail
	code := C.rm_mie_mueller_s12(C.double(x), C.rm_mie_complex{re: C.double(m.Re), im: C.double(m.Im)}, C.double(mu), ptr64(work), C.size_t(len(work)), &out, &detail)
	return float64(out), status(code, &detail, "x m mu work work")
}

// MuellerS12F32 calls Rust mueller_s12 with float32 values.
func MuellerS12F32(x float32, m mie.Complex[float32], mu float32, work []mie.Complex[float32]) (float32, error) {
	var out C.float
	var detail C.rm_mie_error_detail
	code := C.rm_mie_mueller_s12_f32(C.float(x), C.rm_mie_complex_f32{re: C.float(m.Re), im: C.float(m.Im)}, C.float(mu), ptr32(work), C.size_t(len(work)), &out, &detail)
	return float32(out), status(code, &detail, "x m mu work work")
}

// MuellerS33 calls Rust mueller_s33 with float64 values.
func MuellerS33(x float64, m mie.Complex[float64], mu float64, work []mie.Complex[float64]) (float64, error) {
	var out C.double
	var detail C.rm_mie_error_detail
	code := C.rm_mie_mueller_s33(C.double(x), C.rm_mie_complex{re: C.double(m.Re), im: C.double(m.Im)}, C.double(mu), ptr64(work), C.size_t(len(work)), &out, &detail)
	return float64(out), status(code, &detail, "x m mu work work")
}

// MuellerS33F32 calls Rust mueller_s33 with float32 values.
func MuellerS33F32(x float32, m mie.Complex[float32], mu float32, work []mie.Complex[float32]) (float32, error) {
	var out C.float
	var detail C.rm_mie_error_detail
	code := C.rm_mie_mueller_s33_f32(C.float(x), C.rm_mie_complex_f32{re: C.float(m.Re), im: C.float(m.Im)}, C.float(mu), ptr32(work), C.size_t(len(work)), &out, &detail)
	return float32(out), status(code, &detail, "x m mu work work")
}

// MuellerS34 calls Rust mueller_s34 with float64 values.
func MuellerS34(x float64, m mie.Complex[float64], mu float64, work []mie.Complex[float64]) (float64, error) {
	var out C.double
	var detail C.rm_mie_error_detail
	code := C.rm_mie_mueller_s34(C.double(x), C.rm_mie_complex{re: C.double(m.Re), im: C.double(m.Im)}, C.double(mu), ptr64(work), C.size_t(len(work)), &out, &detail)
	return float64(out), status(code, &detail, "x m mu work work")
}

// MuellerS34F32 calls Rust mueller_s34 with float32 values.
func MuellerS34F32(x float32, m mie.Complex[float32], mu float32, work []mie.Complex[float32]) (float32, error) {
	var out C.float
	var detail C.rm_mie_error_detail
	code := C.rm_mie_mueller_s34_f32(C.float(x), C.rm_mie_complex_f32{re: C.float(m.Re), im: C.float(m.Im)}, C.float(mu), ptr32(work), C.size_t(len(work)), &out, &detail)
	return float32(out), status(code, &detail, "x m mu work work")
}

// PhaseFunction calls Rust phase_function with float64 values.
func PhaseFunction(x float64, m mie.Complex[float64], mu float64, work []mie.Complex[float64]) (float64, error) {
	var out C.double
	var detail C.rm_mie_error_detail
	code := C.rm_mie_phase_function(C.double(x), C.rm_mie_complex{re: C.double(m.Re), im: C.double(m.Im)}, C.double(mu), ptr64(work), C.size_t(len(work)), &out, &detail)
	return float64(out), status(code, &detail, "x m mu work work")
}

// PhaseFunctionF32 calls Rust phase_function with float32 values.
func PhaseFunctionF32(x float32, m mie.Complex[float32], mu float32, work []mie.Complex[float32]) (float32, error) {
	var out C.float
	var detail C.rm_mie_error_detail
	code := C.rm_mie_phase_function_f32(C.float(x), C.rm_mie_complex_f32{re: C.float(m.Re), im: C.float(m.Im)}, C.float(mu), ptr32(work), C.size_t(len(work)), &out, &detail)
	return float32(out), status(code, &detail, "x m mu work work")
}

// LinearPolarization calls Rust linear_polarization with float64 values.
func LinearPolarization(x float64, m mie.Complex[float64], mu float64, work []mie.Complex[float64]) (float64, error) {
	var out C.double
	var detail C.rm_mie_error_detail
	code := C.rm_mie_linear_polarization(C.double(x), C.rm_mie_complex{re: C.double(m.Re), im: C.double(m.Im)}, C.double(mu), ptr64(work), C.size_t(len(work)), &out, &detail)
	return float64(out), status(code, &detail, "x m mu work work")
}

// LinearPolarizationF32 calls Rust linear_polarization with float32 values.
func LinearPolarizationF32(x float32, m mie.Complex[float32], mu float32, work []mie.Complex[float32]) (float32, error) {
	var out C.float
	var detail C.rm_mie_error_detail
	code := C.rm_mie_linear_polarization_f32(C.float(x), C.rm_mie_complex_f32{re: C.float(m.Re), im: C.float(m.Im)}, C.float(mu), ptr32(work), C.size_t(len(work)), &out, &detail)
	return float32(out), status(code, &detail, "x m mu work work")
}
