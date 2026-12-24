/* C99 test of the measured _u and _f32_u exports, including four concurrent callers. */
#include <math.h>
#include <pthread.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include "ricemath_mie_uncertain.h"

static int failures = 0;
#define CHECK(c) do { if (!(c)) { printf("FAIL line %d\n", __LINE__); failures++; } } while (0)

static int same_bits(double a, double b) {
    uint64_t x = 0;
    uint64_t y = 0;
    memcpy(&x, &a, sizeof x);
    memcpy(&y, &b, sizeof y);
    return x == y;
}

static int same_bits_f(float a, float b) {
    uint32_t x = 0;
    uint32_t y = 0;
    memcpy(&x, &a, sizeof x);
    memcpy(&y, &b, sizeof y);
    return x == y;
}

static void bits_f64(void) {
    rm_measured r = {0.5, 1e-3};
    rm_measured w = {0.55, 1e-3};
    rm_measured n = {1.33, 1e-3};
    rm_measured_out o = {7.0, 8.0, 9};
    double plain = 0.0;
    CHECK(rm_mie_size_parameter(0.5, 0.55, 1.33, &plain, NULL) == 0);
    CHECK(rm_mie_size_parameter_u(r, w, n, &o, NULL) == 0);
    CHECK(same_bits(o.value, plain) && o.note == 0 && o.std_dev > 0.0);
}

static void bits_f32(void) {
    rm_measured_f32 r3 = {0.5f, 1e-3f};
    rm_measured_f32 w3 = {0.55f, 1e-3f};
    rm_measured_f32 n3 = {1.33f, 1e-3f};
    rm_measured_out_f32 o3 = {0.0f, 0.0f, -1};
    float plain3 = 0.0f;
    CHECK(rm_mie_size_parameter_f32(0.5f, 0.55f, 1.33f, &plain3, NULL) == 0);
    CHECK(rm_mie_size_parameter_f32_u(r3, w3, n3, &o3, NULL) == 0);
    CHECK(same_bits_f(o3.value, plain3) && o3.note == 0);
}

static void bits_complex(void) {
    /* A complex input and a complex result; the error detail is last. */
    rm_measured_complex m = {{1.5, 0.0}, {0.1, 0.0}};
    rm_measured n = {1.33, 0.0};
    rm_measured_complex_out c;
    rm_mie_error_detail d;
    rm_mie_complex pm = {1.5, 0.1};
    rm_mie_complex pc;
    CHECK(rm_mie_relative_index(pm, 1.33, &pc, &d) == 0);
    CHECK(rm_mie_relative_index_u(m, n, &c, &d) == 0);
    CHECK(same_bits(c.re.value, pc.re) && same_bits(c.im.value, pc.im));
    CHECK(c.re.std_dev >= 0.0);
}

static void warning_note(void) {
    rm_measured r = {0.5, 0.3};
    rm_measured w = {0.55, 0.0};
    rm_measured n = {1.33, 0.0};
    rm_measured_out o = {7.0, 8.0, 9};
    rm_mie_error_detail d;
    /* A warning keeps status 0 and a valid value: always read the note. */
    CHECK(rm_mie_size_parameter_u(r, w, n, &o, &d) == 0);
    CHECK(o.note == RM_MIE_NOTE_NEAR_LIMIT + 256);
    CHECK(strcmp(rm_mie_note_text(o.note), "near_limit: input 1") == 0);
}

static void error_unchanged(void) {
    rm_measured r = {0.5, -1.0};
    rm_measured w = {0.55, 0.0};
    rm_measured n = {1.33, 0.0};
    rm_measured_out o = {7.0, 8.0, 9};
    rm_mie_error_detail d;
    CHECK((rm_mie_size_parameter_u(r, w, n, &o, &d) & 255) == RM_MIE_BAD_STD_DEV);
    CHECK(strcmp(d.field, "std_dev") == 0);
    CHECK(o.value == 7.0 && o.std_dev == 8.0 && o.note == 9);
    r.std_dev = 0.0;
    CHECK((rm_mie_size_parameter_u(r, w, n, NULL, &d) & 255) == 3);
}

static void *worker(void *arg) {
    int which = *(int *)arg;
    int i;
    for (i = 0; i < 500; i++) {
        rm_measured_out o = {0.0, 0.0, -1};
        rm_measured r = {0.5, which == 1 ? 0.3 : 1e-3};
        rm_measured w = {0.55, 1e-3};
        rm_measured n = {1.33, 1e-3};
        int32_t st;
        if (which == 2) {
            r.std_dev = -1.0;
        }
        st = rm_mie_size_parameter_u(r, w, n, &o, NULL);
        if (which == 2 ? (st & 255) != RM_MIE_BAD_STD_DEV
                       : st != 0 || (which == 1) != (o.note != 0)) {
            printf("FAIL thread %d\n", which);
            failures++;
            break;
        }
    }
    return NULL;
}

int main(void) {
    pthread_t t[4];
    int ids[4] = {0, 1, 2, 3};
    int i;
    bits_f64();
    bits_f32();
    bits_complex();
    warning_note();
    error_unchanged();
    for (i = 0; i < 4; i++) {
        pthread_create(&t[i], NULL, worker, &ids[i]);
    }
    for (i = 0; i < 4; i++) {
        pthread_join(t[i], NULL);
    }
    if (failures == 0) {
        puts("measured: ok");
    }
    return failures == 0 ? 0 : 1;
}
