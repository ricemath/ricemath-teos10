/* C99 check of the _propagate exports: header, linking, correlation, atomic errors. */
#include <math.h>
#include <stdio.h>
#include "ricemath_teos10_uncertain.h"

static int fails;

static void check(int ok, int line) {
    if (!ok) {
        printf("fail line %d\n", line);
        fails++;
    }
}

static void plain_and_linked(void) {
    const double v[3] = {35.0, 10.0, 1000.0};
    const double u[3] = {0.02, 0.3, 5.0};
    const double r[9] = {1, 0.5, 0, 0.5, 1, 0, 0, 0, 1};
    double val = -77;
    double sd = -77;
    double grad[3] = {0, 0, 0};
    int32_t note = -77;
    rm_teos10_error_detail d;
    check(rm_teos10_rho_t_propagate(v, u, NULL, &val, &sd, &note, grad, &d) == 0, __LINE__);
    check(note == 0 && sd > 0 && isfinite(grad[0]), __LINE__);
    double sd_free = sd;
    check(rm_teos10_rho_t_propagate(v, u, r, &val, &sd, &note, NULL, NULL) == 0, __LINE__);
    check(sd != sd_free, __LINE__);
}

static void atomic_errors(void) {
    const double v[3] = {35.0, 10.0, 1000.0};
    const double u[3] = {0.02, 0.3, 5.0};
    const double bad[3] = {0.0, -1.0, 0.0};
    double val = -77;
    double sd = -77;
    double grad[3] = {0, 0, 0};
    int32_t note = -77;
    rm_teos10_error_detail d;
    check(rm_teos10_rho_t_propagate(v, bad, NULL, &val, &sd, &note, grad, &d) == 7 + 2 * 256,
          __LINE__);
    check(val == -77 && sd == -77, __LINE__);
    check(rm_teos10_rho_t_propagate(NULL, u, NULL, &val, &sd, &note, grad, &d) == 4 + 256,
          __LINE__);
}

static void single_precision(void) {
    const float v[3] = {35.0f, 10.0f, 1000.0f};
    const float u[3] = {0.0f, 0.0f, 0.0f};
    float val;
    float sd;
    float grad[3];
    int32_t note;
    rm_teos10_error_detail d;
    check(rm_teos10_rho_t_propagate_f32(v, u, NULL, &val, &sd, &note, grad, &d) == 0, __LINE__);
    check(sd == 0.0f, __LINE__);
}

int main(void) {
    plain_and_linked();
    atomic_errors();
    single_precision();
    printf(fails ? "FAIL\n" : "ok\n");
    return fails != 0;
}
