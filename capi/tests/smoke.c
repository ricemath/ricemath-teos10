/* Exercise every C export in both precisions, including errors and exact properties. */
#include "ricemath_teos10.h"
#include <math.h>
#include <stdio.h>
#include <string.h>
#include <stddef.h>
#include <stdint.h>

static unsigned checks = 0;
static int failed = 0;
static void check(int pass, const char *name)
{
    ++checks;
    if (!pass) { printf("FAIL: %s\n", name); failed = 1; }
}
#define CHECK(expr) check((expr), #expr)
#define CALL(name, ...) (out = 123, \
    CHECK(F(name)(__VA_ARGS__, &out, NULL) == 0), CHECK(isfinite(out)))
#define BOTH(T, F, suffix, tolerance) \
static void smoke_##suffix(void) \
{ \
    T out = (T)123; \
    typedef T value_type; \
    int32_t (*gibbs)(uint32_t, uint32_t, uint32_t, value_type, value_type, value_type, value_type *, rm_teos10_error_detail *) = F(gibbs); \
    const T sa[] = {(T)35, (T)35}; \
    const T ct[] = {(T)10, (T)10}; \
    const T p[] = {(T)0, (T)1000}; \
    T n2[] = {(T)123}; \
    T mid[] = {(T)123}; \
    CALL(sr_from_sp, (T)0); CHECK(out == (T)0); \
    CALL(sp_from_sr, (T)35.16504); \
    CALL(sa_from_sp, (T)35, (T)0); \
    CALL(sp_from_sa, (T)35.16504, (T)0.001); \
    CALL(pt_from_t, (T)35.16504, (T)10, (T)1000, (T)1000); \
    CHECK(fabs((double)out - 10.0) <= (tolerance) * 10.0); \
    CALL(pt0_from_t, (T)35.16504, (T)10, (T)1000); \
    CALL(rho_t, (T)35.16504, (T)10, (T)1000); \
    CALL(specvol_t, (T)35.16504, (T)10, (T)1000); \
    CALL(alpha_wrt_t, (T)35.16504, (T)10, (T)1000); \
    CALL(beta_const_t, (T)35.16504, (T)10, (T)1000); \
    CALL(kappa_t, (T)35.16504, (T)10, (T)1000); \
    CALL(kappa_const_t, (T)35.16504, (T)10, (T)1000); \
    CALL(sound_speed_t, (T)35.16504, (T)10, (T)1000); \
    CHECK(gibbs(0u, 0u, 0u, (T)35.16504, (T)10, (T)1000, &out, NULL) == 0); \
    CHECK(isfinite(out)); \
    CALL(pot_enthalpy_from_pt, (T)35.16504, (T)10); \
    CALL(ct_from_pt, (T)35.16504, (T)10); \
    CALL(pt_from_ct, (T)35.16504, (T)10); \
    CALL(ct_from_t, (T)35.16504, (T)10, (T)1000); \
    CALL(t_from_ct, (T)35.16504, (T)10, (T)1000); \
    CALL(rho, (T)35.16504, (T)10, (T)1000); \
    CALL(specvol, (T)35.16504, (T)10, (T)1000); \
    CALL(alpha, (T)35.16504, (T)10, (T)1000); \
    CALL(beta, (T)35.16504, (T)10, (T)1000); \
    CALL(sound_speed, (T)35.16504, (T)10, (T)1000); \
    CALL(sigma0, (T)35.16504, (T)10); \
    CALL(entropy_t, (T)35.16504, (T)10, (T)1000); \
    CALL(enthalpy_t, (T)35.16504, (T)10, (T)1000); \
    CALL(internal_energy_t, (T)35.16504, (T)10, (T)1000); \
    CALL(cp_t, (T)35.16504, (T)10, (T)1000); \
    CALL(chem_potential_water_t, (T)35.16504, (T)10, (T)1000); \
    CALL(chem_potential_relative_t, (T)35.16504, (T)10, (T)1000); \
    CALL(dilution_coefficient_t, (T)35.16504, (T)10, (T)1000); \
    CALL(t_freezing, (T)35.16504, (T)1000); \
    CALL(ct_freezing, (T)35.16504, (T)1000); \
    CALL(rho_ice, (T)-5, (T)1000); \
    CALL(gibbs_ice, 0u, 0u, (T)-5, (T)1000); \
    CALL(n_squared, (T)35, (T)10, (T)0, (T)35, (T)10, (T)1000, (T)9.81); \
    CHECK(out == (T)0); \
    CHECK(F(n_squared_profile)(sa, ct, p, 2, (T)9.81, n2, mid, NULL) == 0); \
    CHECK(n2[0] == (T)0 && mid[0] == (T)500); \
    out = (T)123; \
    CHECK(F(rho_t)((T)-1, (T)10, (T)1000, &out, NULL) == 257); \
    CHECK(out == (T)123); \
    CHECK(F(gibbs)(2u, 1u, 0u, (T)35, (T)10, (T)1000, &out, NULL) == 1); \
    CHECK(F(sa_from_sp)((T)0, (T)-0.01, &out, NULL) == 2); \
    CHECK(F(rho_t)((T)35, (T)10, (T)1000, NULL, NULL) == 1028); \
    CHECK(F(n_squared_profile)(sa, ct, p, 1, (T)9.81, n2, mid, NULL) == 257); \
}
#define F(name) rm_teos10_##name
BOTH(double, F, f64, 1e-12)
#undef F
#define F(name) rm_teos10_##name##_f32
BOTH(float, F, f32, 1e-5)
#undef F

int main(void)
{
    const char *const names[] = {"ok", "invalid_input", "no_value", "no_convergence",
                               "null_pointer", "panic", "unknown_error"};
    smoke_f64();
    smoke_f32();
    CHECK(rm_teos10_error_kind(257) == 1);
    CHECK(strcmp(rm_teos10_error_kind_name(257), "invalid_input") == 0);
    CHECK(257 / 256 - 1 == 0);
    for (int32_t i = 0; i <= 6; ++i) {
        CHECK(strcmp(rm_teos10_error_kind_name(i), names[(size_t)i]) == 0);
    }
    CHECK(strcmp(rm_teos10_error_kind_name(99), "unknown") == 0);
    CHECK(rm_teos10_version()[0] != '\0');
    printf("%u checks\n", checks);
    return failed;
}
