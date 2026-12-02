/* Water droplet: lengths are in micrometres. */
#include "ricemath_mie.h"
#include <stdio.h>
#include <stdlib.h>
static void check(int32_t code) {
    if (code != RM_MIE_OK) { exit(EXIT_FAILURE); }
}
static rm_mie_complex work[4096];
static rm_mie_complex_f32 work_f32[4096];
int main(void) {
    const double radius = 0.5;
    const double wavelength = 0.55;
    const double n_medium = 1.0;
    const rm_mie_complex m_particle = {1.33, 0.0};
    rm_mie_complex m = {0.0, 0.0};
    rm_mie_complex s1 = {0.0, 0.0};
    rm_mie_complex_f32 m_f32;
    rm_mie_error_detail detail;
    double x = 0.0;
    double out = 0.0;
    double ext = 0.0;
    float out_f32 = 0.0F;
    size_t n = 0;
    size_t n_f32 = 0;
    int32_t code;
    check(rm_mie_size_parameter(radius, wavelength, n_medium, &x, NULL));
    printf("size_parameter = %.15g\n", x);
    check(rm_mie_relative_index(m_particle, n_medium, &m, NULL));
    printf("relative_index = %.15g %.15g\n", m.re, m.im);
    check(rm_mie_work_len(x, &n, NULL));
    printf("work_len = %zu\n", n);
    if (n > sizeof(work) / sizeof(work[0])) { return 1; }
    check(rm_mie_q_ext(x, m, work, n, &ext, NULL));
    printf("q_ext = %.15g\n", ext);
    check(rm_mie_q_sca(x, m, work, n, &out, NULL));
    printf("q_sca = %.15g\n", out);
    check(rm_mie_q_abs(x, m, work, n, &out, NULL));
    printf("q_abs = %.15g\n", out);
    check(rm_mie_asymmetry(x, m, work, n, &out, NULL));
    printf("asymmetry = %.15g\n", out);
    check(rm_mie_cross_section(ext, radius, &out, NULL));
    printf("cross_section = %.15g\n", out);
    for (int mu = -1; mu <= 1; ++mu) {
        check(rm_mie_phase_function(x, m, (double)mu, work, n, &out, NULL));
        printf("phase_function(%d) = %.15g\n", mu, out);
    }
    check(rm_mie_amplitude_s1(x, m, 1.0, work, n, &s1, NULL));
    printf("amplitude_s1(1) = %.15g %.15g\n", s1.re, s1.im);
    m_f32.re = (float)m.re; m_f32.im = (float)m.im;
    check(rm_mie_work_len_f32((float)x, &n_f32, NULL));
    if (n_f32 > sizeof(work_f32) / sizeof(work_f32[0])) { return 1; }
    check(rm_mie_q_ext_f32((float)x, m_f32, work_f32, n_f32, &out_f32, NULL));
    printf("q_ext_f32 = %.6g\n", (double)out_f32);
    code = rm_mie_q_ext(2e4, m, work, n, &out, &detail);
    printf("q_ext(2e4) = %d %d %s %s\n", (int)code,
           (int)rm_mie_error_kind(code), rm_mie_error_kind_name(code), detail.field);
    return 0;
}
