/* C99 ABI checks and properties, shared by the f64 and f32 interfaces. */
#include "ricemath_mie.h"
#include <math.h>
#include <stdio.h>
#include <string.h>
static unsigned checks; static int failed;
static void check(int pass, const char *name) {
    ++checks;
    if (!pass) { printf("FAIL: %s\n", name); failed = 1; }
}
#define CHECK(expr) check((expr), #expr)
#define SUITE(S, T, C, EPS) \
static void properties##S(void) { \
    static C work[4096]; static C a[4096]; static C b[4096]; \
    const C m = {(T)1.5, (T)0.01}; const C real = {(T)1.33, (T)0}; const C one = {(T)1, (T)0}; \
    const C coeff = {(T)1.5, (T)0}; \
    T out = (T)9; T ext = (T)0; T sca = (T)0; C z = {(T)0, (T)0}; \
    size_t n = 0; size_t terms = 0; size_t count = 0; \
    CHECK(sizeof(C) == 2 * sizeof(T)); CHECK(offsetof(C, re) == 0 && offsetof(C, im) == sizeof(T)); \
    CHECK(rm_mie_work_len##S((T)2, &n, NULL) == 0 && n == 30); CHECK(rm_mie_terms##S((T)2, &terms, NULL) == 0 && terms == 15); \
    CHECK(rm_mie_rayleigh_q_sca##S((T)0.01, one, &out, NULL) == 0 && out == (T)0); \
    CHECK(rm_mie_size_parameter##S((T)1, (T)(2 * acos(-1.0)), (T)1, &out, NULL) == 0 && fabs((double)out - 1) <= (EPS)); \
    CHECK(rm_mie_cross_section##S((T)2, (T)1, &out, NULL) == 0 && \
          fabs((double)out / (2 * acos(-1.0)) - 1) <= (EPS)); \
    CHECK(rm_mie_q_abs##S((T)2, real, work, n, &out, NULL) == 0); \
    CHECK(fabs((double)out) <= 10 * (EPS)); \
    CHECK(rm_mie_q_ext##S((T)2, real, work, n, &ext, NULL) == 0); CHECK(rm_mie_q_sca##S((T)2, real, work, n, &sca, NULL) == 0); \
    CHECK(fabs((double)ext / (double)sca - 1) <= 10 * (EPS)); \
    CHECK(rm_mie_terms##S((T)0.5, &terms, NULL) == 0); \
    CHECK(rm_mie_coefficients##S((T)0.5, coeff, a, 4096, b, 4096, &count, NULL) == 0 && count == terms); \
    CHECK(fabs((double)a[0].re - ((double)a[0].re * (double)a[0].re + \
          (double)a[0].im * (double)a[0].im)) <= (EPS) * 0.01); \
    CHECK(rm_mie_relative_index##S(m, (T)1, &z, NULL) == 0 && isfinite(z.re) && isfinite(z.im)); \
    CHECK(rm_mie_rayleigh_q_abs##S((T)2, m, &out, NULL) == 0 && isfinite(out)); \
    CHECK(rm_mie_rayleigh_q_ext##S((T)2, m, &out, NULL) == 0 && isfinite(out)); \
    CHECK(rm_mie_henyey_greenstein_phase##S((T)0, (T)0.5, &out, NULL) == 0 && fabs((double)out - 1 / (4 * acos(-1.0))) <= (EPS)); \
    CHECK(rm_mie_henyey_greenstein_sample##S((T)0, (T)0.5, &out, NULL) == 0 && fabs((double)out) <= (EPS)); \
    CHECK(rm_mie_rayleigh_phase##S((T)0, &out, NULL) == 0 && isfinite(out) && out > 0); \
    CHECK(rm_mie_rayleigh_phase_sample##S((T)0.5, &out, NULL) == 0 && fabs((double)out) <= 10 * (EPS)); \
    CHECK(rm_mie_radius_from_size_parameter##S((T)1, (T)(2 * acos(-1.0)), (T)1, &out, NULL) == 0 && fabs((double)out - 1) <= (EPS)); \
    CHECK(rm_mie_wavelength_from_size_parameter##S((T)1, (T)1, (T)1, &out, NULL) == 0 && fabs((double)out / (2 * acos(-1.0)) - 1) <= (EPS)); \
    CHECK(rm_mie_efficiency_from_cross_section##S((T)(2 * acos(-1.0)), (T)1, &out, NULL) == 0 && fabs((double)out - 2) <= 10 * (EPS)); \
    CHECK(rm_mie_mass_extinction_coefficient##S((T)2, (T)1, (T)1, &out, NULL) == 0 && isfinite(out) && out > 0); \
    CHECK(rm_mie_rayleigh_q_back##S((T)0.5, m, &out, NULL) == 0 && isfinite(out)); \
    CHECK(rm_mie_rayleigh_q_ext_second_order##S((T)0.5, m, &out, NULL) == 0 && isfinite(out)); \
} \
static void suite##S(void) { \
    static C work[4096]; const C m = {(T)1.5, (T)0.01}; const C bad = {(T)-1, (T)0}; \
    size_t n = 30; T out = (T)9; C z = {(T)0, (T)0}; \
    SCALARS(S, T) \
    ANGULAR(S, T) \
    CHECK(rm_mie_amplitude_s1##S((T)2, m, (T)0.5, work, n, &z, NULL) == 0 && isfinite(z.re) && isfinite(z.im)); \
    CHECK(rm_mie_amplitude_s2##S((T)2, m, (T)0.5, work, n, &z, NULL) == 0 && isfinite(z.re) && isfinite(z.im)); \
    out = (T)9; \
    CHECK(rm_mie_q_ext##S((T)0, m, work, n, &out, NULL) == 257 && out == (T)9); \
    CHECK(rm_mie_q_ext##S((T)2, bad, work, n, &out, NULL) == 513 && out == (T)9); \
    CHECK(rm_mie_q_ext##S((T)2, m, work, n - 1, &out, NULL) == 769 && out == (T)9); \
    CHECK(rm_mie_amplitude_s1##S((T)2, m, (T)0.5, work, n - 1, &z, NULL) == 1025); \
    CHECK(rm_mie_amplitude_s1##S((T)2, m, (T)2, work, n, &z, NULL) == 769); \
    CHECK(rm_mie_q_ext##S((T)2, m, work, n, NULL, NULL) == 1283); \
}
#define VALUE(F, S, T) CHECK(F##S((T)2, m, work, n, &out, NULL) == 0 && isfinite(out));
#define SCALARS(S, T) VALUE(rm_mie_q_ext, S, T) VALUE(rm_mie_q_sca, S, T) VALUE(rm_mie_q_abs, S, T) \
    VALUE(rm_mie_asymmetry, S, T) VALUE(rm_mie_q_pr, S, T) VALUE(rm_mie_q_back, S, T)
#define ANGLE(F, S, T) CHECK(F##S((T)2, m, (T)0.5, work, n, &out, NULL) == 0 && isfinite(out));
#define ANGULAR(S, T) ANGLE(rm_mie_mueller_s11, S, T) ANGLE(rm_mie_mueller_s12, S, T) \
    ANGLE(rm_mie_mueller_s33, S, T) ANGLE(rm_mie_mueller_s34, S, T) \
    ANGLE(rm_mie_phase_function, S, T) ANGLE(rm_mie_linear_polarization, S, T)
SUITE(, double, rm_mie_complex, 1e-15)
SUITE(_f32, float, rm_mie_complex_f32, 1e-6)
#define EXTRA(S, T, C) \
static void extra##S(void) { \
    static C work[4096]; static C a[4096]; static C b[4096]; \
    const C m = {(T)1.5, (T)0.01}; const T xs[2] = {(T)1, (T)2}; const T ws[2] = {(T)1, (T)1}; \
    T out = (T)9; C z = {(T)0, (T)0}; size_t n = 0; \
    CHECK(rm_mie_work_len##S((T)2, &n, NULL) == 0); \
    CHECK(rm_mie_internal_coefficients##S((T)2, m, a, n, b, n, &n, NULL) == 0 && n > 0); \
    CHECK(rm_mie_work_len##S((T)2, &n, NULL) == 0); \
    CHECK(rm_mie_forward_amplitude##S((T)2, m, work, n, &z, NULL) == 0 && isfinite((double)z.re)); \
    CHECK(rm_mie_back_amplitude##S((T)2, m, work, n, &z, NULL) == 0 && isfinite((double)z.re)); \
    CHECK(rm_mie_q_ext_optical_theorem##S((T)2, m, work, n, &out, NULL) == 0 && isfinite((double)out)); \
    CHECK(rm_mie_lidar_ratio##S((T)2, m, work, n, &out, NULL) == 0 && isfinite((double)out)); \
    CHECK(rm_mie_single_scattering_albedo##S((T)2, m, work, n, &out, NULL) == 0 && isfinite((double)out)); \
    CHECK(rm_mie_anomalous_diffraction_q_ext##S((T)2, m, &out, NULL) == 0 && isfinite((double)out)); \
    CHECK(rm_mie_anomalous_diffraction_q_abs##S((T)2, m, &out, NULL) == 0 && isfinite((double)out)); \
    CHECK(rm_mie_mean_q_ext##S(xs, 2, ws, 2, m, work, n, &out, NULL) == 0 && isfinite((double)out)); \
    CHECK(rm_mie_mean_q_sca##S(xs, 2, ws, 2, m, work, n, &out, NULL) == 0 && isfinite((double)out)); \
    CHECK(rm_mie_mean_q_abs##S(xs, 2, ws, 2, m, work, n, &out, NULL) == 0 && isfinite((double)out)); \
    CHECK(rm_mie_mean_q_ext##S(NULL, 2, ws, 2, m, work, n, &out, NULL) == 259); \
    CHECK(rm_mie_mean_q_ext##S(xs, 2, ws, 2, m, work, n, NULL, NULL) == 2051); \
}
EXTRA(, double, rm_mie_complex)
EXTRA(_f32, float, rm_mie_complex_f32)
static void details(void) {
    static rm_mie_complex work[4096];
    const rm_mie_complex m = {1.5, 0.01};
    rm_mie_error_detail d = {0}; rm_mie_error_detail zero = {0}; double out = 9;
    CHECK(sizeof(d) == 208);
#define OFFSET(F, N) CHECK(offsetof(rm_mie_error_detail, F) == (N))
    OFFSET(code, 0); OFFSET(set, 4); OFFSET(expected, 8); OFFSET(found, 16);
    OFFSET(index, 24); OFFSET(expected_value, 32); OFFSET(found_value, 40);
    OFFSET(field, 48); OFFSET(reason, 80);
    CHECK(rm_mie_q_ext(0, m, work, 30, &out, &d) == 257);
    CHECK(d.code == 257 && d.set == 0 && strcmp(d.field, "x") == 0);
    CHECK(strcmp(d.reason, "must be finite and between 2^-20 and 1e4") == 0);
    CHECK(rm_mie_q_ext(2, m, work, 30, NULL, &d) == 1283);
    CHECK(d.code == 1283 && strcmp(d.reason, "the pointer is null") == 0);
    CHECK(rm_mie_q_ext(2, m, work, 30, &out, &d) == 0); CHECK(memcmp((const unsigned char *)&d, (const unsigned char *)&zero, sizeof(d)) == 0);
}
int main(void) {
    static const char *const names[] = {"ok", "invalid_input", "no_value", "null_pointer",
                                       "panic", "unknown_error"};
    properties(); properties_f32(); suite(); suite_f32(); extra(); extra_f32(); details();
    for (int32_t k = 0; k < 6; ++k) { CHECK(strcmp(rm_mie_error_kind_name(k), names[k]) == 0); }
    CHECK(rm_mie_error_kind(1283) == 3); CHECK(strcmp(rm_mie_error_kind_name(99), "unknown") == 0);
    CHECK(strlen(rm_mie_version()) > 0);
    printf("%u checks\n", checks);
    return failed;
}
