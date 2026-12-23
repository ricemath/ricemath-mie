/* Optional uncertainty API of ricemath-mie. Includes the unchanged plain header.
 * Each measured type has its own guard; another library header may define the same type.
 * Note: 0 nothing to report; else kind + 256 * (input position + 1); kind 1 near_limit,
 * kind 2 unavailable (value and std_dev are NaN); kind alone has no named input.
 * A call with a note returns status 0. New error kinds: 6 bad_std_dev, 7 bad_correlation,
 * 8 unavailable. Argument positions: values 0, std_devs 1, correlation 2, out_value 3,
 * out_std_dev 4, out_note 5, out_grad 6, detail 7. Outputs are written only on status 0.
 * correlation: row-major n x n doubles, or NULL for independent inputs. out_grad: row-major,
 * one row per output and one column per input, or NULL. */
#ifndef RICEMATH_MIE_UNCERTAIN_H
#define RICEMATH_MIE_UNCERTAIN_H
#include "ricemath_mie.h"
#ifdef __cplusplus
extern "C" {
#endif
#ifndef RM_MEASURED_DEFINED
#define RM_MEASURED_DEFINED
typedef struct { double value, std_dev; } rm_measured;
#endif
#ifndef RM_MEASURED_OUT_DEFINED
#define RM_MEASURED_OUT_DEFINED
typedef struct { double value, std_dev; int32_t note; } rm_measured_out;
#endif
#ifndef RM_MEASURED_F32_DEFINED
#define RM_MEASURED_F32_DEFINED
typedef struct { float value, std_dev; } rm_measured_f32;
#endif
#ifndef RM_MEASURED_OUT_F32_DEFINED
#define RM_MEASURED_OUT_F32_DEFINED
typedef struct { float value, std_dev; int32_t note; } rm_measured_out_f32;
#endif
#define RM_MIE_BAD_STD_DEV 6 /* A standard deviation is negative, infinite or NaN. */
#define RM_MIE_BAD_CORRELATION 7 /* The correlation matrix is not valid. */
#define RM_MIE_UNAVAILABLE 8 /* Every output is unavailable. */
#define RM_MIE_NOTE_NEAR_LIMIT 1 /* Note kind: an input is near a limit or a seam. */
#define RM_MIE_NOTE_UNAVAILABLE 2 /* Note kind: the output is unavailable. */
/* The text of a note, as a static C string. */
const char *rm_mie_note_text(int32_t note);
/* anomalous_diffraction_q_ext: 3 inputs, 1 output. */
int32_t rm_mie_anomalous_diffraction_q_ext_propagate(const double *values, const double *std_devs, const double *correlation, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_mie_error_detail *detail);
/* anomalous_diffraction_q_abs: 3 inputs, 1 output. */
int32_t rm_mie_anomalous_diffraction_q_abs_propagate(const double *values, const double *std_devs, const double *correlation, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_mie_error_detail *detail);
/* rayleigh_phase: 1 inputs, 1 output. */
int32_t rm_mie_rayleigh_phase_propagate(const double *values, const double *std_devs, const double *correlation, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_mie_error_detail *detail);
/* henyey_greenstein_phase: 2 inputs, 1 output. */
int32_t rm_mie_henyey_greenstein_phase_propagate(const double *values, const double *std_devs, const double *correlation, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_mie_error_detail *detail);
/* henyey_greenstein_sample: 2 inputs, 1 output. */
int32_t rm_mie_henyey_greenstein_sample_propagate(const double *values, const double *std_devs, const double *correlation, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_mie_error_detail *detail);
/* rayleigh_phase_sample: 1 inputs, 1 output. */
int32_t rm_mie_rayleigh_phase_sample_propagate(const double *values, const double *std_devs, const double *correlation, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_mie_error_detail *detail);
/* size_parameter: 3 inputs, 1 output. */
int32_t rm_mie_size_parameter_propagate(const double *values, const double *std_devs, const double *correlation, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_mie_error_detail *detail);
/* relative_index: 3 inputs, 2 outputs. */
int32_t rm_mie_relative_index_propagate(const double *values, const double *std_devs, const double *correlation, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_mie_error_detail *detail);
/* cross_section: 2 inputs, 1 output. */
int32_t rm_mie_cross_section_propagate(const double *values, const double *std_devs, const double *correlation, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_mie_error_detail *detail);
/* radius_from_size_parameter: 3 inputs, 1 output. */
int32_t rm_mie_radius_from_size_parameter_propagate(const double *values, const double *std_devs, const double *correlation, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_mie_error_detail *detail);
/* wavelength_from_size_parameter: 3 inputs, 1 output. */
int32_t rm_mie_wavelength_from_size_parameter_propagate(const double *values, const double *std_devs, const double *correlation, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_mie_error_detail *detail);
/* efficiency_from_cross_section: 2 inputs, 1 output. */
int32_t rm_mie_efficiency_from_cross_section_propagate(const double *values, const double *std_devs, const double *correlation, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_mie_error_detail *detail);
/* mass_extinction_coefficient: 3 inputs, 1 output. */
int32_t rm_mie_mass_extinction_coefficient_propagate(const double *values, const double *std_devs, const double *correlation, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_mie_error_detail *detail);
/* rayleigh_q_sca: 3 inputs, 1 output. */
int32_t rm_mie_rayleigh_q_sca_propagate(const double *values, const double *std_devs, const double *correlation, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_mie_error_detail *detail);
/* rayleigh_q_abs: 3 inputs, 1 output. */
int32_t rm_mie_rayleigh_q_abs_propagate(const double *values, const double *std_devs, const double *correlation, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_mie_error_detail *detail);
/* rayleigh_q_ext: 3 inputs, 1 output. */
int32_t rm_mie_rayleigh_q_ext_propagate(const double *values, const double *std_devs, const double *correlation, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_mie_error_detail *detail);
/* rayleigh_q_back: 3 inputs, 1 output. */
int32_t rm_mie_rayleigh_q_back_propagate(const double *values, const double *std_devs, const double *correlation, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_mie_error_detail *detail);
/* rayleigh_q_ext_second_order: 3 inputs, 1 output. */
int32_t rm_mie_rayleigh_q_ext_second_order_propagate(const double *values, const double *std_devs, const double *correlation, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_mie_error_detail *detail);
/* Measured calls: rm_mie_<name>_u (double) and rm_mie_<name>_f32_u (float).
 * Frozen layouts (C99, no padding beyond the natural alignment): rm_measured {value, std_dev};
 * rm_measured_out {value, std_dev, int32 note}; a complex input is {re, im} of rm_measured and
 * a complex result {re, im} of rm_measured_out; f32 forms use float for value and std_dev.
 * Parameter order is the plain order, with the error detail last; each real input is an
 * rm_measured, each complex input an rm_measured_complex. Inputs are independent.
 * ALWAYS inspect note, even after status 0: a warning keeps a valid result and status 0.
 * note = kind + 256 * p, p the one-based position of the real input in call order (a complex
 * input counts twice: real part, then imaginary part); rm_mie_note_text(note) gives the text.
 * Bad std_dev: status 6 (field "std_dev"). Outputs are written only on status 0. */
#ifndef RM_MEASURED_COMPLEX_DEFINED
#define RM_MEASURED_COMPLEX_DEFINED
typedef struct { rm_measured re, im; } rm_measured_complex;
typedef struct { rm_measured_out re, im; } rm_measured_complex_out;
#endif
#ifndef RM_MEASURED_COMPLEX_F32_DEFINED
#define RM_MEASURED_COMPLEX_F32_DEFINED
typedef struct { rm_measured_f32 re, im; } rm_measured_complex_f32;
typedef struct { rm_measured_out_f32 re, im; } rm_measured_complex_out_f32;
#endif
int32_t rm_mie_anomalous_diffraction_q_ext_u(rm_measured x, rm_measured_complex m, rm_measured_out *out, rm_mie_error_detail *detail);
int32_t rm_mie_anomalous_diffraction_q_ext_f32_u(rm_measured_f32 x, rm_measured_complex_f32 m, rm_measured_out_f32 *out, rm_mie_error_detail *detail);
int32_t rm_mie_anomalous_diffraction_q_abs_u(rm_measured x, rm_measured_complex m, rm_measured_out *out, rm_mie_error_detail *detail);
int32_t rm_mie_anomalous_diffraction_q_abs_f32_u(rm_measured_f32 x, rm_measured_complex_f32 m, rm_measured_out_f32 *out, rm_mie_error_detail *detail);
int32_t rm_mie_henyey_greenstein_phase_u(rm_measured g, rm_measured mu, rm_measured_out *out, rm_mie_error_detail *detail);
int32_t rm_mie_henyey_greenstein_phase_f32_u(rm_measured_f32 g, rm_measured_f32 mu, rm_measured_out_f32 *out, rm_mie_error_detail *detail);
int32_t rm_mie_henyey_greenstein_sample_u(rm_measured g, rm_measured u, rm_measured_out *out, rm_mie_error_detail *detail);
int32_t rm_mie_henyey_greenstein_sample_f32_u(rm_measured_f32 g, rm_measured_f32 u, rm_measured_out_f32 *out, rm_mie_error_detail *detail);
int32_t rm_mie_rayleigh_phase_u(rm_measured mu, rm_measured_out *out, rm_mie_error_detail *detail);
int32_t rm_mie_rayleigh_phase_f32_u(rm_measured_f32 mu, rm_measured_out_f32 *out, rm_mie_error_detail *detail);
int32_t rm_mie_rayleigh_phase_sample_u(rm_measured u, rm_measured_out *out, rm_mie_error_detail *detail);
int32_t rm_mie_rayleigh_phase_sample_f32_u(rm_measured_f32 u, rm_measured_out_f32 *out, rm_mie_error_detail *detail);
int32_t rm_mie_size_parameter_u(rm_measured radius, rm_measured wavelength, rm_measured n_medium, rm_measured_out *out, rm_mie_error_detail *detail);
int32_t rm_mie_size_parameter_f32_u(rm_measured_f32 radius, rm_measured_f32 wavelength, rm_measured_f32 n_medium, rm_measured_out_f32 *out, rm_mie_error_detail *detail);
int32_t rm_mie_relative_index_u(rm_measured_complex m, rm_measured n_medium, rm_measured_complex_out *out, rm_mie_error_detail *detail);
int32_t rm_mie_relative_index_f32_u(rm_measured_complex_f32 m, rm_measured_f32 n_medium, rm_measured_complex_out_f32 *out, rm_mie_error_detail *detail);
int32_t rm_mie_cross_section_u(rm_measured q, rm_measured radius, rm_measured_out *out, rm_mie_error_detail *detail);
int32_t rm_mie_cross_section_f32_u(rm_measured_f32 q, rm_measured_f32 radius, rm_measured_out_f32 *out, rm_mie_error_detail *detail);
int32_t rm_mie_radius_from_size_parameter_u(rm_measured x, rm_measured wavelength, rm_measured n_medium, rm_measured_out *out, rm_mie_error_detail *detail);
int32_t rm_mie_radius_from_size_parameter_f32_u(rm_measured_f32 x, rm_measured_f32 wavelength, rm_measured_f32 n_medium, rm_measured_out_f32 *out, rm_mie_error_detail *detail);
int32_t rm_mie_wavelength_from_size_parameter_u(rm_measured x, rm_measured radius, rm_measured n_medium, rm_measured_out *out, rm_mie_error_detail *detail);
int32_t rm_mie_wavelength_from_size_parameter_f32_u(rm_measured_f32 x, rm_measured_f32 radius, rm_measured_f32 n_medium, rm_measured_out_f32 *out, rm_mie_error_detail *detail);
int32_t rm_mie_efficiency_from_cross_section_u(rm_measured c, rm_measured radius, rm_measured_out *out, rm_mie_error_detail *detail);
int32_t rm_mie_efficiency_from_cross_section_f32_u(rm_measured_f32 c, rm_measured_f32 radius, rm_measured_out_f32 *out, rm_mie_error_detail *detail);
int32_t rm_mie_mass_extinction_coefficient_u(rm_measured q_ext, rm_measured radius, rm_measured density, rm_measured_out *out, rm_mie_error_detail *detail);
int32_t rm_mie_mass_extinction_coefficient_f32_u(rm_measured_f32 q_ext, rm_measured_f32 radius, rm_measured_f32 density, rm_measured_out_f32 *out, rm_mie_error_detail *detail);
int32_t rm_mie_rayleigh_q_sca_u(rm_measured x, rm_measured_complex m, rm_measured_out *out, rm_mie_error_detail *detail);
int32_t rm_mie_rayleigh_q_sca_f32_u(rm_measured_f32 x, rm_measured_complex_f32 m, rm_measured_out_f32 *out, rm_mie_error_detail *detail);
int32_t rm_mie_rayleigh_q_abs_u(rm_measured x, rm_measured_complex m, rm_measured_out *out, rm_mie_error_detail *detail);
int32_t rm_mie_rayleigh_q_abs_f32_u(rm_measured_f32 x, rm_measured_complex_f32 m, rm_measured_out_f32 *out, rm_mie_error_detail *detail);
int32_t rm_mie_rayleigh_q_ext_u(rm_measured x, rm_measured_complex m, rm_measured_out *out, rm_mie_error_detail *detail);
int32_t rm_mie_rayleigh_q_ext_f32_u(rm_measured_f32 x, rm_measured_complex_f32 m, rm_measured_out_f32 *out, rm_mie_error_detail *detail);
int32_t rm_mie_rayleigh_q_back_u(rm_measured x, rm_measured_complex m, rm_measured_out *out, rm_mie_error_detail *detail);
int32_t rm_mie_rayleigh_q_back_f32_u(rm_measured_f32 x, rm_measured_complex_f32 m, rm_measured_out_f32 *out, rm_mie_error_detail *detail);
int32_t rm_mie_rayleigh_q_ext_second_order_u(rm_measured x, rm_measured_complex m, rm_measured_out *out, rm_mie_error_detail *detail);
int32_t rm_mie_rayleigh_q_ext_second_order_f32_u(rm_measured_f32 x, rm_measured_complex_f32 m, rm_measured_out_f32 *out, rm_mie_error_detail *detail);
#ifdef __cplusplus
}
#endif
#endif
