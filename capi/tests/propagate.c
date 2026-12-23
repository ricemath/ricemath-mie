/* C99 test of the _propagate exports and the shared measured types. */
#include <math.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include "ricemath_mie_uncertain.h"
#include "ricemath_mie.h"

static int failures = 0;
static void check(int ok, int line) {
    if (!ok) {
        printf("FAIL line %d\n", line);
        failures++;
    }
}
#define CHECK(c) check((c) ? 1 : 0, __LINE__)

static int same_bits(double a, double b) {
    uint64_t x = 0;
    uint64_t y = 0;
    memcpy(&x, &a, sizeof x);
    memcpy(&y, &b, sizeof y);
    return x == y;
}

static void test_layouts(void) {
    CHECK(sizeof(rm_measured) == 16 && offsetof(rm_measured, std_dev) == 8);
    CHECK(sizeof(rm_measured_out) == 24 && offsetof(rm_measured_out, note) == 16);
    CHECK(sizeof(rm_measured_f32) == 8 && offsetof(rm_measured_f32, std_dev) == 4);
    CHECK(sizeof(rm_measured_out_f32) == 12 && offsetof(rm_measured_out_f32, note) == 8);
}

static void test_variance(void) {
    const double v[3] = {0.5, 0.55, 1.33};
    const double s[3] = {0.01, 0.02, 0.03};
    double val = 0;
    double sd = 0;
    double grad[3] = {0, 0, 0};
    double plain = 0;
    double var = 0;
    int32_t note = -1;
    rm_mie_error_detail det;
    int32_t st = rm_mie_size_parameter_propagate(v, s, NULL, &val, &sd, &note, grad, &det);
    CHECK(st == 0 && note == 0);
    CHECK(rm_mie_size_parameter(0.5, 0.55, 1.33, &plain, NULL) == 0);
    CHECK(same_bits(plain, val));
    for (int i = 0; i < 3; i++) {
        var += grad[i] * grad[i] * s[i] * s[i];
    }
    CHECK(fabs(sd - sqrt(var)) <= 1e-12 * sd);

    const double id[9] = {1, 0, 0, 0, 1, 0, 0, 0, 1};
    double val2 = 0;
    double sd2 = 0;
    int32_t note2 = -1;
    CHECK(rm_mie_size_parameter_propagate(v, s, id, &val2, &sd2, &note2, NULL, &det) == 0);
    CHECK(same_bits(sd, sd2));

    const double rc[9] = {1, 0.5, 0, 0.5, 1, 0, 0, 0, 1};
    CHECK(rm_mie_size_parameter_propagate(v, s, rc, &val2, &sd2, &note2, grad, &det) == 0);
    double var2 = var + 2 * 0.5 * grad[0] * grad[1] * s[0] * s[1];
    CHECK(fabs(sd2 - sqrt(var2)) <= 1e-12 * sd2);

    const double z[3] = {0, 0, 0};
    CHECK(rm_mie_size_parameter_propagate(v, z, NULL, &val2, &sd2, &note2, grad, &det) == 0);
    CHECK(sd2 == 0 && grad[0] != 0);
}

static void test_near_limit(void) {
    double mu = 0.99;
    double mus = 0.01;
    double pv = 0;
    double ps = 0;
    double pg = 0;
    int32_t pn = 0;
    rm_mie_error_detail det;
    CHECK(rm_mie_rayleigh_phase_propagate(&mu, &mus, NULL, &pv, &ps, &pn, &pg, &det) == 0);
    CHECK(pn == RM_MIE_NOTE_NEAR_LIMIT + 256 * 1);
    CHECK(strncmp(rm_mie_note_text(pn), "near_limit", 10) == 0);
}

static void test_invalid(void) {
    const double v[3] = {0.5, 0.55, 1.33};
    const double s[3] = {0.01, 0.02, 0.03};
    const double bad[3] = {0.01, -1.0, 0.03};
    double val = 7;
    double sd = 8;
    int32_t note = 9;
    double grad[3] = {10, 10, 10};
    rm_mie_error_detail det;
    int32_t st = rm_mie_size_parameter_propagate(v, bad, NULL, &val, &sd, &note, grad, &det);
    CHECK(st == RM_MIE_BAD_STD_DEV + 256 * 2);
    CHECK(strcmp(det.field, "std_dev") == 0);
    CHECK(val == 7 && sd == 8 && note == 9 && grad[0] == 10 && grad[2] == 10);
    const double nan3[3] = {0.01, NAN, 0.03};
    CHECK(rm_mie_size_parameter_propagate(v, nan3, NULL, &val, &sd, &note, grad, &det) == st);
    const double inf3[3] = {INFINITY, 0, 0};
    CHECK(rm_mie_size_parameter_propagate(v, inf3, NULL, &val, &sd, &note, grad, &det) == st);
    const double badv[3] = {-0.5, 0.55, 1.33};
    st = rm_mie_size_parameter_propagate(badv, s, NULL, &val, &sd, &note, grad, &det);
    CHECK((st & 255) == RM_MIE_INVALID_INPUT && val == 7 && note == 9);
    st = rm_mie_size_parameter_propagate(NULL, s, NULL, &val, &sd, &note, grad, &det);
    CHECK((st & 255) == RM_MIE_NULL_POINTER && st >> 8 == 1 && val == 7);
    st = rm_mie_size_parameter_propagate(v, s, NULL, &val, &sd, NULL, grad, NULL);
    CHECK((st & 255) == RM_MIE_NULL_POINTER && st >> 8 == 6 && val == 7);
    const double badc[9] = {1, 2, 0, 2, 1, 0, 0, 0, 1};
    st = rm_mie_size_parameter_propagate(v, s, badc, &val, &sd, &note, grad, &det);
    CHECK((st & 255) == RM_MIE_BAD_CORRELATION && val == 7);
}

static void test_two_outputs(void) {
    const double mv[3] = {1.5, 0.1, 1.0};
    const double ms[3] = {0, 0, 0};
    double ov[2];
    double os[2];
    double og[6];
    int32_t on[2];
    rm_mie_error_detail det;
    CHECK(rm_mie_relative_index_propagate(mv, ms, NULL, ov, os, on, og, &det) == 0);
    CHECK(fabs(ov[0] - 1.5) < 1e-12 && fabs(og[0] - 1.0) < 1e-12);
}

int main(void) {
    test_layouts();
    test_variance();
    test_near_limit();
    test_invalid();
    test_two_outputs();
    if (failures != 0) {
        return 1;
    }
    puts("propagate ok");
    return 0;
}
