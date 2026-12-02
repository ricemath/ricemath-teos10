/* Build and run as described in docs/c-api.md. */
#include "ricemath_teos10.h"
#include <inttypes.h>
#include <stdio.h>
int main(void)
{
    double sa = 0;
    double ct = 0;
    double out = 0;
    float out_f32 = 0;
    rm_teos10_error_detail detail;
    int32_t code;
    if (rm_teos10_sa_from_sp(35, 0, &sa, NULL) != 0) { return 1; }
    printf("sa_from_sp: %.15g\n", sa);
    if (rm_teos10_rho_t(sa, 10, 1000, &out, NULL) != 0) { return 1; }
    printf("rho_t: %.15g\n", out);
    if (rm_teos10_ct_from_t(sa, 10, 1000, &ct, NULL) != 0) { return 1; }
    printf("ct_from_t: %.15g\n", ct);
    if (rm_teos10_rho(sa, ct, 1000, &out, NULL) != 0) { return 1; }
    printf("rho: %.15g\n", out);
    if (rm_teos10_t_freezing(sa, 1000, &out, NULL) != 0) { return 1; }
    printf("t_freezing: %.15g\n", out);
    if (rm_teos10_n_squared(sa, 10, 0, sa, 5, 1000, 9.81, &out, NULL) != 0) { return 1; }
    printf("n_squared: %.15g\n", out);
    if (rm_teos10_rho_t_f32((float)sa, 10.0f, 1000.0f, &out_f32, NULL) != 0) { return 1; }
    printf("rho_t_f32: %.7g\n", (double)out_f32);
    code = rm_teos10_rho_t(-1, 10, 1000, &out, &detail);
    printf("error: code=%" PRId32 " kind=%" PRId32 " name=%s position=%" PRId32 " field=%s\n",
           code, rm_teos10_error_kind(code), rm_teos10_error_kind_name(code),
           code / 256 - 1, detail.field);
    return 0;
}
