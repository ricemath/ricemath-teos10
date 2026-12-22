/* Exercise every C export in both precisions, including errors and exact properties. */
#include "ricemath_teos10.h"
#include <float.h>
#include <math.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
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
#define STATE(T, name) CALL(name, (T)35.16504, (T)10, (T)1000)
/* Exact relations to the existing Gibbs exports avoid copied fixture values. */
#define ICE_CHECK(T, name, expected) \
    CALL(name, (T)-10, (T)1000); CHECK(out == (expected)); \
    out = (T)123; \
    CHECK(F(name)((T)NAN, (T)1000, &out, NULL) == 257); \
    CHECK(out == (T)123)
#define ICE(T, F, suffix) \
static void ice_##suffix(void) \
{ \
    T out = (T)0; \
    CALL(gibbs_ice, 0u, 0u, (T)-10, (T)1000); T g = out; \
    CALL(gibbs_ice, 1u, 0u, (T)-10, (T)1000); T gt = out; \
    CALL(gibbs_ice, 0u, 1u, (T)-10, (T)1000); T gp = out; \
    CALL(gibbs_ice, 2u, 0u, (T)-10, (T)1000); T gtt = out; \
    CALL(gibbs_ice, 1u, 1u, (T)-10, (T)1000); T gtp = out; \
    CALL(gibbs_ice, 0u, 2u, (T)-10, (T)1000); T gpp = out; \
    T kelvin = (T)273.15 + (T)-10; \
    T h = g - kelvin * gt; \
    ICE_CHECK(T, entropy_ice, -gt); \
    ICE_CHECK(T, enthalpy_ice, h); \
    ICE_CHECK(T, internal_energy_ice, h - ((T)101325 + (T)10000 * (T)1000) * gp); \
    ICE_CHECK(T, cp_ice, -kelvin * gtt); \
    ICE_CHECK(T, specvol_ice, gp); \
    ICE_CHECK(T, alpha_wrt_t_ice, gtp / gp); \
    ICE_CHECK(T, kappa_t_ice, -gpp / gp); \
    ICE_CHECK(T, kappa_ice, (gtp * gtp - gtt * gpp) / (gp * gtt)); \
    ICE_CHECK(T, sound_speed_ice, gp * (T)sqrt((double)(gtt / (gtp * gtp - gtt * gpp)))); \
    ICE_CHECK(T, adiabatic_lapse_rate_ice, -gtp / gtt); \
    ICE_CHECK(T, pressure_coefficient_ice, -gtp / gpp); \
    ICE_CHECK(T, helmholtz_energy_ice, g - ((T)101325 + (T)10000 * (T)1000) * gp); \
    ICE_CHECK(T, chem_potential_water_ice, g); \
    CALL(pt_from_t_ice, (T)-10, (T)1000, (T)1000); CHECK(out == (T)-10); \
    out = (T)123; \
    CHECK(F(pt_from_t_ice)((T)-10, (T)1000, (T)-1, &out, NULL) == 769); \
    CHECK(out == (T)123); \
    CALL(t_from_pt0_ice, (T)-10, (T)0); CHECK(out == (T)-10); \
    out = (T)123; \
    CHECK(F(t_from_pt0_ice)((T)NAN, (T)0, &out, NULL) == 1); \
    CHECK(out == (T)123); \
    CALL(pt0_from_t_ice, (T)-10, (T)0); CHECK(out == (T)-10); \
    out = (T)123; \
    CHECK(F(pt0_from_t_ice)((T)NAN, (T)0, &out, NULL) == 257); \
    CHECK(out == (T)123); \
}
#define PART4(T, F, suffix) \
static void part4_##suffix(void) \
{ \
    T out = (T)0; T derivatives[3] = {(T)0}; T n2[1] = {(T)0}; T mid[1] = {(T)0}; \
    const T ct[] = {(T)10, (T)8}; const T p[] = {(T)0, (T)1000}; \
    CALL(sigma1, (T)35, (T)10); \
    CALL(sigma2, (T)35, (T)10); \
    CALL(sigma3, (T)35, (T)10); \
    CALL(sigma4, (T)35, (T)10); \
    CALL(enthalpy, (T)35, (T)10, (T)1000); \
    CALL(internal_energy, (T)35, (T)10, (T)1000); \
    CALL(kappa, (T)35, (T)10, (T)1000); \
    CALL(alpha_on_beta, (T)35, (T)10, (T)1000); \
    CALL(specvol_anom_standard, (T)35, (T)10, (T)1000); \
    CALL(dynamic_enthalpy, (T)35, (T)10, (T)1000); \
    CALL(sa_from_rho, (T)1030, (T)10, (T)1000); \
    CALL(ct_maxdensity, (T)1, (T)1000); \
    CALL(t_freezing_dsa, (T)35, (T)1000); \
    CALL(t_freezing_dp, (T)35, (T)1000); \
    CALL(latentheat_melting, (T)35, (T)1000); \
    CALL(sa_freezing_from_t, (T)-3, (T)1000); \
    CALL(melting_ice_sa_ct_ratio, (T)35, (T)10, (T)1000, (T)-10); \
    CALL(melting_ice_equilibrium_sa_ct_ratio, (T)35, (T)1000); \
    CHECK(F(melting_ice_into_seawater)((T)35, (T)10, (T)1000, (T)0.01, (T)-10, derivatives, NULL) == 0); \
    CHECK(F(ct_freezing_first_derivatives)((T)35, (T)1000, derivatives, NULL) == 0); \
    CALL(sa_freezing_from_ct, (T)-3, (T)1000); \
    CALL(pressure_freezing_ct, (T)35, (T)-3); \
    CALL(pot_enthalpy_ice_freezing, (T)35, (T)1000); \
    CALL(turner_angle, (T)35, (T)15, (T)0, (T)34.97, (T)14.8, (T)10); \
    CALL(stability_ratio, (T)35, (T)15, (T)0, (T)34.97, (T)14.8, (T)10); \
    const T turner_sa[] = {(T)35, (T)34.97}; \
    CHECK(F(turner_profile)(turner_sa, ct, p, 2, derivatives, n2, mid, NULL) == 0); \
    CALL(grav, (T)45, (T)-1000); \
}
#define BOTH(T, F, suffix, tolerance) \
static void smoke_##suffix(void) \
{ \
    ice_##suffix(); \
    T out = (T)123; \
    typedef T value_type; \
    int32_t (*gibbs)(uint32_t, uint32_t, uint32_t, value_type, value_type, value_type, value_type *, rm_teos10_error_detail *) = F(gibbs); \
    const T sa[] = {(T)35, (T)35}; \
    const T ct[] = {(T)10, (T)10}; \
    const T p[] = {(T)0, (T)1000}; \
    T n2[] = {(T)123}; \
    T mid[] = {(T)123}; \
    STATE(T, pt0_from_t); STATE(T, rho_t); STATE(T, specvol_t); \
    STATE(T, alpha_wrt_t); STATE(T, beta_const_t); STATE(T, kappa_t); \
    STATE(T, kappa_const_t); STATE(T, sound_speed_t); STATE(T, ct_from_t); \
    STATE(T, t_from_ct); STATE(T, rho); STATE(T, specvol); \
    STATE(T, alpha); STATE(T, beta); STATE(T, sound_speed); \
    STATE(T, entropy_t); STATE(T, enthalpy_t); STATE(T, internal_energy_t); \
    STATE(T, cp_t); STATE(T, chem_potential_water_t); STATE(T, chem_potential_relative_t); \
    STATE(T, dilution_coefficient_t); \
    CALL(sr_from_sp, (T)0); CHECK(out == (T)0); \
    CALL(sp_from_sr, (T)35.16504); \
    CALL(sa_from_sp, (T)35, (T)0); \
    CALL(sp_from_sa, (T)35.16504, (T)0.001); \
    CALL(pt_from_t, (T)35.16504, (T)10, (T)1000, (T)1000); \
    CHECK(fabs((double)out - 10.0) <= (tolerance) * 10.0); \
    CHECK(gibbs(0u, 0u, 0u, (T)35.16504, (T)10, (T)1000, &out, NULL) == 0); \
    CHECK(isfinite(out)); \
    CALL(pot_enthalpy_from_pt, (T)35.16504, (T)10); \
    CALL(ct_from_pt, (T)35.16504, (T)10); \
    CALL(pt_from_ct, (T)35.16504, (T)10); \
    CALL(entropy_from_pt, (T)35, (T)10); \
    CALL(pt_from_entropy, (T)35, (T)100); \
    CALL(entropy_from_ct, (T)35, (T)10); \
    CALL(ct_from_entropy, (T)35, (T)100); \
    CALL(ct_from_enthalpy, (T)35, (T)50000, (T)1000); \
    T derivatives[3] = {(T)123, (T)123, (T)123}; \
    CHECK(F(ct_first_derivatives)((T)35, (T)10, derivatives, NULL) == 0); \
    CHECK(isfinite(derivatives[0])); \
    CHECK(isfinite(derivatives[1])); \
    CHECK(F(ct_first_derivatives)((T)35, (T)10, NULL, NULL) == 772); \
    CHECK(F(ct_first_derivatives_wrt_t)((T)35, (T)10, (T)1000, derivatives, NULL) == 0); \
    CHECK(isfinite(derivatives[0])); \
    CHECK(isfinite(derivatives[1])); \
    CHECK(isfinite(derivatives[2])); \
    CHECK(F(ct_first_derivatives_wrt_t)((T)35, (T)10, (T)1000, NULL, NULL) == 1028); \
    CHECK(F(pt_first_derivatives)((T)35, (T)10, derivatives, NULL) == 0); \
    CHECK(isfinite(derivatives[0])); \
    CHECK(isfinite(derivatives[1])); \
    CHECK(F(pt_first_derivatives)((T)35, (T)10, NULL, NULL) == 772); \
    derivatives[0] = derivatives[1] = derivatives[2] = (T)123; \
    CHECK(F(ct_first_derivatives)((T)-1, (T)10, derivatives, NULL) == 257); \
    CHECK(derivatives[0] == (T)123 && derivatives[1] == (T)123 && derivatives[2] == (T)123); \
    CALL(sigma0, (T)35.16504, (T)10); \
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
ICE(double, F, f64)
BOTH(double, F, f64, 1e-12)
PART4(double, F, f64)
#undef F
#define F(name) rm_teos10_##name##_f32
ICE(float, F, f32)
BOTH(float, F, f32, 1e-5)
PART4(float, F, f32)
#undef F
static void error_details(void)
{
    rm_teos10_error_detail detail;
    const unsigned char zero[208] = {0};
    unsigned char bytes[208];
    double out = 0;
    CHECK(sizeof(rm_teos10_error_detail) == 208);
    CHECK(offsetof(rm_teos10_error_detail, code) == 0);
    CHECK(offsetof(rm_teos10_error_detail, set) == 4);
    CHECK(offsetof(rm_teos10_error_detail, expected) == 8);
    CHECK(offsetof(rm_teos10_error_detail, found) == 16);
    CHECK(offsetof(rm_teos10_error_detail, index) == 24);
    CHECK(offsetof(rm_teos10_error_detail, expected_value) == 32);
    CHECK(offsetof(rm_teos10_error_detail, found_value) == 40);
    CHECK(offsetof(rm_teos10_error_detail, field) == 48);
    CHECK(offsetof(rm_teos10_error_detail, reason) == 80);
    CHECK(rm_teos10_rho_t(-1, 10, 1000, &out, &detail) == 257);
    CHECK(detail.code == 257 && detail.set == 0);
    CHECK(strcmp(detail.field, "sa") == 0 && detail.reason[0] != '\0');
    CHECK(rm_teos10_gibbs(2u, 1u, 0u, 35, 10, 1000, &out, &detail) == 1);
    CHECK(detail.code == 1 && strcmp(detail.field, "order") == 0);
    CHECK(rm_teos10_rho_t(35, 10, 1000, &out, &detail) == 0);
    memcpy(bytes, &detail, sizeof(detail));
    CHECK(memcmp(bytes, zero, sizeof(bytes)) == 0);
}
static int32_t freezing_air_call(const char *name, const double *args, int single,
                                 double *out, rm_teos10_error_detail *detail)
{
    if (single) {
        float result = 123;
        int32_t (*function)(float, float, float, float *, rm_teos10_error_detail *) =
            strcmp(name, "t_freezing_air") == 0 ? rm_teos10_t_freezing_air_f32 : rm_teos10_ct_freezing_air_f32;
        int32_t code = function((float)args[0], (float)args[1], (float)args[2], &result, detail);
        *out = result;
        return code;
    }
    int32_t (*function)(double, double, double, double *, rm_teos10_error_detail *) =
        strcmp(name, "t_freezing_air") == 0 ? rm_teos10_t_freezing_air : rm_teos10_ct_freezing_air;
    return function(args[0], args[1], args[2], out, detail);
}

static void freezing_air_row(char *line, int single)
{
    char *fields[8];
    double args[3];
    double out = 123;
    rm_teos10_error_detail detail;
    for (size_t i = 0; i < 8; ++i) {
        fields[i] = strtok(i == 0 ? line : NULL, "\t\n");
        CHECK(fields[i] != NULL);
        if (fields[i] == NULL) { return; }
    }
    for (size_t i = 0; i < 3; ++i) { args[i] = strtod(fields[i + 1], NULL); }
    int32_t code = freezing_air_call(fields[0], args, single, &out, &detail);
    CHECK(code == detail.code);
    if (strcmp(fields[4], "-") == 0) {
        double epsilon = single ? (double)FLT_EPSILON : DBL_EPSILON;
        CHECK(code == 0);
        CHECK(fabs(out - strtod(fields[5], NULL)) <= strtod(fields[7], NULL)
              * epsilon * strtod(fields[6], NULL));
        CHECK(detail.field[0] == '\0');
        return;
    }
    const char *field = strchr(fields[4], ':');
    CHECK(field != NULL);
    if (field == NULL) { return; }
    ++field;
    int position = 3;
    if (strcmp(field, "sa") == 0) { position = 1; }
    if (strcmp(field, "p") == 0) { position = 2; }
    CHECK(code == 1 + 256 * position);
    CHECK(strcmp(detail.field, field) == 0);
    CHECK(out == 123);
}

/* Given independent reference rows, both ABI twins preserve values and error fields. */
static void freezing_air_file(const char *path, int single)
{
    unsigned rows = 0;
    FILE *file = fopen(path, "r");
    char line[2048];
    CHECK(file != NULL);
    if (file == NULL) { return; }
    while (fgets(line, sizeof(line), file) != NULL) {
        if (line[0] == '#' || strncmp(line, "function", 8) == 0) { continue; }
        freezing_air_row(line, single);
        ++rows;
    }
    CHECK(fclose(file) == 0);
    CHECK(rows == 110);
}

static void freezing_air_replay(void)
{
    freezing_air_file("tests/data/freezing_air.tsv", 0);
    freezing_air_file("tests/data/freezing_air_f32.tsv", 1);
    CHECK(rm_teos10_t_freezing_air(35, 0, 1, NULL, NULL) == 1028);
    CHECK(rm_teos10_ct_freezing_air_f32(35, 0, 1, NULL, NULL) == 1028);
}
int main(void)
{
    const char *const names[] = {"ok", "invalid_input", "no_value", "no_convergence",
                               "null_pointer", "panic", "unknown_error"};
    freezing_air_replay();
    error_details();
    part4_f64();
    part4_f32();
    smoke_f64();
    smoke_f32();
    CHECK(rm_teos10_error_kind(257) == 1);
    CHECK(strcmp(rm_teos10_error_kind_name(257), "invalid_input") == 0);
    CHECK(257 / 256 - 1 == 0);
    for (int32_t i = 0; i <= 6; ++i) {
        CHECK(strcmp(rm_teos10_error_kind_name(i), names[(size_t)i]) == 0);
    }
    CHECK(RM_TEOS10_NO_CONVERGENCE == 3);
    CHECK(rm_teos10_error_kind(RM_TEOS10_NO_CONVERGENCE) == 3);
    CHECK(rm_teos10_error_kind(RM_TEOS10_NO_CONVERGENCE + 256 * 2) == 3);
    CHECK(strcmp(rm_teos10_error_kind_name(RM_TEOS10_NO_CONVERGENCE + 256 * 2), "no_convergence") == 0);
    CHECK(strcmp(rm_teos10_error_kind_name(99), "unknown") == 0);
    CHECK(rm_teos10_version()[0] != '\0');
    printf("%u checks\n", checks);
    return failed;
}
