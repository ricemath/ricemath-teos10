/* C99 check of the _propagate exports: header, linking, correlation, atomic errors. */
#include <math.h>
#include <stdio.h>
#include "ricemath_teos10_uncertain.h"

static int fails;
#define CHECK(c) do { if (!(c)) { printf("fail line %d: %s\n", __LINE__, #c); fails++; } } while (0)

int main(void) {
    const double v[3] = {35.0, 10.0, 1000.0}, u[3] = {0.02, 0.3, 5.0};
    const double r[9] = {1, 0.5, 0, 0.5, 1, 0, 0, 0, 1};
    const double bad[3] = {0.0, -1.0, 0.0};
    double val = -77, sd = -77, grad[3] = {0, 0, 0}, sd_free;
    float vf[3] = {35.0f, 10.0f, 1000.0f}, uf[3] = {0.0f, 0.0f, 0.0f}, valf, sdf, gf[3];
    int32_t note = -77;
    rm_teos10_error_detail d;
    CHECK(rm_teos10_rho_t_propagate(v, u, NULL, &val, &sd, &note, grad, &d) == 0);
    CHECK(note == 0 && sd > 0 && isfinite(grad[0]));
    sd_free = sd;
    CHECK(rm_teos10_rho_t_propagate(v, u, r, &val, &sd, &note, NULL, NULL) == 0);
    CHECK(sd != sd_free);
    val = sd = -77;
    CHECK(rm_teos10_rho_t_propagate(v, bad, NULL, &val, &sd, &note, grad, &d) == 7 + 2 * 256);
    CHECK(val == -77 && sd == -77);
    CHECK(rm_teos10_rho_t_propagate(NULL, u, NULL, &val, &sd, &note, grad, &d) == 4 + 256);
    CHECK(rm_teos10_rho_t_propagate_f32(vf, uf, NULL, &valf, &sdf, &note, gf, &d) == 0);
    CHECK(sdf == 0.0f);
    printf(fails ? "FAIL\n" : "ok\n");
    return fails != 0;
}
