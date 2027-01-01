/* Registration and ABI checks against the C library, without an Excel process. */
#include <windows.h> // IWYU pragma: keep
#include <minwindef.h>
#include <winnt.h>
#include <errhandlingapi.h>
#include <stringapiset.h>
#include <winnls.h>
#include <libloaderapi.h>
#include <corecrt.h> // IWYU pragma: keep
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <math.h>
#include "xll_abi.h"
#include "ricemath_teos10.h" // IWYU pragma: keep
#include "udf_decl_u.h"
#define UDF(fn, id, shape, help) {"xll_" #fn, "TEOS10." #id, TYPE_##shape, help, 0},
static struct { const char *proc; const char *name; const char *type; const char *help; int seen; } rows[] = {
#include "udf_list.h"
#define META(fn, id, type, args, help) {"xll_" #fn, "TEOS10." #id, type, help, 0},
#include "metadata_list.h"
#undef META
#define UDFU(fn, id, nout, nint, type, args, params, call, check, sample, help) {"xll_" #fn "_U", "TEOS10." #id, type, help, 0},
#include "udf_list_u.h"
};
#undef UDF
#undef UDFU
_Static_assert(xlFree == 0x4000 && xlGetName == 0x4009 && xlCoerce == 0x4002, "special callback numbers");
static int failures;
static int frees;
static int reject_callback;
static void check(int condition, const char *message) {
    if (!condition) { fprintf(stderr, "FAIL: %s\n", message); ++failures; }
}
static int equal_text(const XLOPER12 *value, const char *text) {
    if (value == NULL || value->xltype != xltypeStr || value->val.str == NULL) { return 0; }
    const size_t length = strlen(text);
    if ((size_t)value->val.str[0] != length) { return 0; }
    for (size_t i = 0; i < length; ++i) {
        if (value->val.str[i + 1] != (XCHAR)(unsigned char)text[i]) { return 0; }
    }
    return 1;
}
__declspec(dllexport) int WINAPI MdCallBack12(int fn, int count, XLOPER12 **args, XLOPER12 *result);
int WINAPI MdCallBack12(int fn, int count, XLOPER12 **args, XLOPER12 *result) {
    static XCHAR name[] = {8, 't', 'e', 's', 't', '.', 'x', 'l', 'l'};
    if (fn == reject_callback) { return 1; }
    if (fn == xlGetName && count == 0) { result->xltype = xltypeStr; result->val.str = name; return xlretSuccess; }
    if (fn == xlFree) {
        check(count == 1 && args != NULL, "xlFree arguments");
        if (count == 1 && args != NULL) { check(equal_text(args[0], "test.xll") || (args[0]->xltype & ~(uint32_t)xlbitXLFree) == xltypeMulti, "freed Excel value"); }
        ++frees; return xlretSuccess;
    }
    if (fn == xlCoerce && count == 2 && args != NULL && args[0] != NULL && result != NULL) { *result = *args[0]; return xlretSuccess; }
    if (fn != xlfRegister || count != 10 || args == NULL || result == NULL) { ++failures; return 1; }
    check(equal_text(args[0], "test.xll"), "registration module name");
    check(args[5] != NULL && args[5]->xltype == xltypeNum && args[5]->val.num == 1, "worksheet function registration");
    int found = 0;
    for (size_t i = 0; i < sizeof rows / sizeof rows[0]; ++i) {
        if (!equal_text(args[1], rows[i].proc)) { continue; }
        found = 1; ++rows[i].seen;
        check(equal_text(args[2], rows[i].type), "type text");
        check(equal_text(args[3], rows[i].name), "Excel name");
        check(equal_text(args[6], "ricemath teos10"), "category");
        check(equal_text(args[9], rows[i].help), "help text");
    }
    check(found, "known registration");
    result->xltype = xltypeNum; result->val.num = 1; return xlretSuccess;
}
static void value_check(const XLOPER12 *value, double expected) {
    uint64_t actual_bits = 0; uint64_t expected_bits = 0;
    memcpy(&expected_bits, &expected, sizeof expected_bits);
    if (value != NULL && value->xltype == xltypeNum) { memcpy(&actual_bits, &value->val.num, sizeof actual_bits); }
    check(value != NULL && value->xltype == xltypeNum && actual_bits == expected_bits, "C result bits");
}
static void error_check(const XLOPER12 *value) {
    check(value != NULL && value->xltype == xltypeErr && value->val.err == xlerrNum, "invalid input gives NUM");
}
#define TEST_STATE(fn) do { \
    typedef XLOPER12 * (WINAPI *Function)(double, double, double); \
    Function call = NULL; FARPROC symbol = GetProcAddress(module, "xll_" #fn); \
    memcpy((void *)&call, (const void *)&symbol, sizeof call); check(call != NULL, #fn " export"); \
    if (call != NULL) { double expected = 0; \
        check(rm_teos10_##fn(35, 10, 1000, &expected, NULL) == 0, "C success"); \
        value_check(call(35, 10, 1000), expected); error_check(call(-1, 10, 1000)); \
        error_check(call(NAN, 10, 1000)); error_check(call(35, INFINITY, 1000)); error_check(call(35, 10, -1)); } \
} while (0)
#define TEST_GIBBS(fn) do { \
    typedef XLOPER12 * (WINAPI *Function)(double, double, double, double, double, double); \
    Function call = NULL; FARPROC symbol = GetProcAddress(module, "xll_" #fn); \
    memcpy((void *)&call, (const void *)&symbol, sizeof call); check(call != NULL, #fn " export"); \
    if (call != NULL) { double expected = 0; \
        check(rm_teos10_##fn(0, 0, 0, 35, 10, 1000, &expected, NULL) == 0, "C success"); \
        value_check(call(0, 0, 0, 35, 10, 1000), expected); error_check(call(0, 0, 0, -1, 10, 1000)); \
        const double bad[] = {-1, 0.5, 3, NAN, INFINITY, 4294967296.0}; \
        for (size_t j = 0; j < sizeof bad / sizeof bad[0]; ++j) { \
            error_check(call(bad[j], 0, 0, 35, 10, 1000)); \
            error_check(call(0, bad[j], 0, 35, 10, 1000)); \
            error_check(call(0, 0, bad[j], 35, 10, 1000)); } \
        error_check(call(1, 1, 1, 35, 10, 1000)); } \
} while (0)
#define XLL_BASE_REPLAY
#include "replay.h"
#undef XLL_BASE_REPLAY
#define TEST_VALUES(fn, count, ...) do { \
    double expected[3] = {0}; const double args[] = {__VA_ARGS__}; \
    check(rm_teos10_##fn(__VA_ARGS__, expected, NULL) == 0, #fn " C success"); \
    check(replay_matches(invoke_more(GetProcAddress(module, "xll_" #fn), args, \
          (int)(sizeof args / sizeof args[0])), 0, expected, count), #fn " C result bits"); \
} while (0)
static XLOPER12 *invoke_more(FARPROC symbol, const double *args, int n) {
    if (symbol == NULL) { return NULL; }
    if (n == 5) {
        typedef XLOPER12 *(WINAPI *Call)(double, double, double, double, double);
        Call call = NULL; memcpy((void *)&call, (const void *)&symbol, sizeof call);
        return call(args[0], args[1], args[2], args[3], args[4]);
    }
    if (n == 7) {
        typedef XLOPER12 *(WINAPI *Call)(double, double, double, double, double, double, double);
        Call call = NULL; memcpy((void *)&call, (const void *)&symbol, sizeof call);
        return call(args[0], args[1], args[2], args[3], args[4], args[5], args[6]);
    }
    return replay_invoke(symbol, args, n);
}
static void test_air_invalid(HMODULE module, const char *name) {
    const double low[] = {35, 1000, -0.5}; const double high[] = {35, 1000, 1.5};
    error_check(invoke_more(GetProcAddress(module, name), low, 3));
    error_check(invoke_more(GetProcAddress(module, name), high, 3));
}
/* Compare both air functions with the oracle file at the Rust test tolerance: k * eps * scale. */
static void test_air_reference(HMODULE module) {
    FILE *file = fopen("tests/data/freezing_air.tsv", "r"); char line[512]; int matched_rows = 0;
    check(file != NULL, "freezing_air reference file"); if (file == NULL) { return; }
    while (fgets(line, (int)sizeof line, file) != NULL) {
        char *fields[8] = {0}; int count = 1; fields[0] = line;
        if (line[0] == '#') { continue; }
        for (char *c = line; *c != '\0' && count < 8; ++c) {
            if (*c == '\n' || *c == '\r') { *c = '\0'; break; }
            if (*c == '\t') { *c = '\0'; fields[count++] = c + 1; }
        }
        if (count != 8 || strcmp(fields[4], "-") != 0 || strcmp(fields[0], "function") == 0) { continue; }
        char proc[64]; (void)snprintf(proc, sizeof proc, "xll_%s", fields[0]);
        const double args[3] = {strtod(fields[1], NULL), strtod(fields[2], NULL), strtod(fields[3], NULL)};
        const XLOPER12 *value = invoke_more(GetProcAddress(module, proc), args, 3);
        const double want = strtod(fields[5], NULL); const double tol = strtod(fields[7], NULL) * 2.220446049250313e-16 * strtod(fields[6], NULL);
        check(value != NULL && value->xltype == xltypeNum && fabs(value->val.num - want) <= tol, proc);
        ++matched_rows;
    }
    (void)fclose(file); check(matched_rows > 0, "freezing_air reference matched_rows read");
}
#define TEST_SA_P(fn) TEST_VALUES(fn, 1, 0.1, 1000)
#define TEST_SA_P_AIR(fn) do { TEST_VALUES(fn, 1, 35, 1000, 0.5); test_air_invalid(module, "xll_" #fn); } while (0)
#define TEST_RHO_CTP(fn) TEST_VALUES(fn, 1, 1030, 10, 1000)
#define TEST_CT_P(fn) TEST_VALUES(fn, 1, -2.5, 1000)
#define TEST_SA_TIH(fn) TEST_VALUES(fn, 1, 35, 10, 1000, -10)
#define TEST_FREEZE_DERIV(fn) TEST_VALUES(fn, 2, 35, 1000)
#define TEST_MELT(fn) TEST_VALUES(fn, 2, 35, 10, 1000, 0.01, -10)
#define TEST_BOTTLES(fn) TEST_VALUES(fn, 1, 35, 10, 1000, 35.1, 9, 1100)
#define TEST_N2(fn) TEST_VALUES(fn, 1, 35, 10, 1000, 35.1, 9, 1100, 9.8)
#define TEST_LAT_Z(fn) TEST_VALUES(fn, 1, 45, -1000)
static void profile_check(const XLOPER12 *value, const double *expected, int columns) {
    check(value != NULL && value->xltype == xltypeMulti && value->val.array.rows == 3 &&
          value->val.array.columns == columns, "profile dimensions and ownership");
    if (value == NULL || value->xltype != xltypeMulti) { return; }
    for (int i = 0; i < 3; ++i) {
        for (int j = 0; j < columns; ++j) { value_check(&value->val.array.lparray[i * columns + j], expected[j * 3 + i]); }
    }
}
static void test_profile(HMODULE module, int turner) {
    typedef XLOPER12 *(WINAPI *N2)(XLOPER12 *, XLOPER12 *, XLOPER12 *, double);
    typedef XLOPER12 *(WINAPI *Turner)(XLOPER12 *, XLOPER12 *, XLOPER12 *);
    N2 n2 = NULL; Turner tu = NULL;
    FARPROC symbol = GetProcAddress(module, turner ? "xll_turner_profile" : "xll_n_squared_profile");
    memcpy((void *)&n2, (const void *)&symbol, sizeof n2); memcpy((void *)&tu, (const void *)&symbol, sizeof tu);
    check(symbol != NULL, "profile export"); if (symbol == NULL) { return; }
    double sa[] = {35, 35.1, 35.2, 35.3}; double ct[] = {10, 9, 8, 7}; double p[] = {1000, 1100, 1200, 1300};
    XLOPER12 cells[3][4] = {0}; XLOPER12 arrays[3] = {0}; const double *inputs[] = {sa, ct, p};
    for (size_t j = 0; j < 3; ++j) {
        arrays[j].xltype = xltypeMulti; arrays[j].val.array.lparray = cells[j];
        arrays[j].val.array.rows = 2; arrays[j].val.array.columns = 2;
        for (size_t i = 0; i < 4; ++i) { cells[j][i].xltype = xltypeNum; cells[j][i].val.num = inputs[j][i]; }
    }
    double expected[9] = {0};
    const int32_t code = turner ? rm_teos10_turner_profile(sa, ct, p, 4, expected, expected + 3, expected + 6, NULL) :
        rm_teos10_n_squared_profile(sa, ct, p, 4, 9.8, expected, expected + 3, NULL);
    check(code == 0, "C profile success");
#define PROFILE_CALL() (turner ? tu(&arrays[0], &arrays[1], &arrays[2]) : n2(&arrays[0], &arrays[1], &arrays[2], 9.8))
    profile_check(PROFILE_CALL(), expected, turner ? 3 : 2);
    arrays[1].val.array.rows = 1; error_check(PROFILE_CALL()); arrays[1].val.array.rows = 2;
    for (size_t i = 0; i < 3; ++i) { arrays[i].val.array.rows = 1; arrays[i].val.array.columns = 1; }
    error_check(PROFILE_CALL());
    for (size_t i = 0; i < 3; ++i) { arrays[i].val.array.rows = 2; arrays[i].val.array.columns = 2; }
    arrays[2].val.array.lparray[2].val.num = 500; error_check(PROFILE_CALL()); arrays[2].val.array.lparray[2].val.num = p[2];
    arrays[0].val.array.lparray[0].val.num = NAN; error_check(PROFILE_CALL()); arrays[0].val.array.lparray[0].val.num = sa[0];
    arrays[0].val.array.lparray[0].xltype = xltypeStr;
    const XLOPER12 *bad = PROFILE_CALL(); check(bad->xltype == xltypeErr && bad->val.err == xlerrValue, "nonnumeric slice");
    arrays[0].val.array.lparray[0].xltype = xltypeNum; reject_callback = xlCoerce;
    bad = PROFILE_CALL(); check(bad->xltype == xltypeErr && bad->val.err == xlerrValue, "coerce failure");
    reject_callback = xlFree;
    bad = PROFILE_CALL(); check(bad->xltype == xltypeErr && bad->val.err == xlerrValue, "coerced value release failure"); reject_callback = 0;
#undef PROFILE_CALL
}
#define TEST_N2_PROFILE(fn) test_profile(module, 0)
#define TEST_TURNER_PROFILE(fn) test_profile(module, 1)
static void test_stream(HMODULE module, int montgomery) {
    typedef XLOPER12 *(WINAPI *Call)(XLOPER12 *, XLOPER12 *, XLOPER12 *, double);
    FARPROC symbol = GetProcAddress(module, montgomery ? "xll_geo_strf_montgomery_trapz" : "xll_geo_strf_dyn_height_trapz");
    Call call = NULL; memcpy((void *)&call, (const void *)&symbol, sizeof call);
    check(symbol != NULL, "streamfunction export"); if (symbol == NULL) { return; }
    double sa[] = {35, 35.1, 35.2}; double ct[] = {10, 9, 8}; double p[] = {0, 100, 200};
    XLOPER12 cells[3][3] = {0}; XLOPER12 arrays[3] = {0}; const double *inputs[] = {sa, ct, p};
    for (size_t j = 0; j < 3; ++j) {
        arrays[j] = (XLOPER12){.xltype = xltypeMulti, .val.array = {.lparray = cells[j], .rows = 3, .columns = 1}};
        for (size_t i = 0; i < 3; ++i) { cells[j][i].xltype = xltypeNum; cells[j][i].val.num = inputs[j][i]; }
    }
    double expected[3] = {0};
    const int32_t code = montgomery ? rm_teos10_geo_strf_montgomery_trapz(sa, ct, p, 3, 100, expected, NULL) :
        rm_teos10_geo_strf_dyn_height_trapz(sa, ct, p, 3, 100, expected, NULL);
    check(code == 0, "C streamfunction success");
    profile_check(call(&arrays[0], &arrays[1], &arrays[2], 100), expected, 1);
    error_check(call(&arrays[0], &arrays[1], &arrays[2], 5000));
}
#define TEST_LAT(fn) TEST_VALUES(fn, 1, 45)
#define TEST_GEO_VEL(fn) TEST_VALUES(fn, 1, 1, 3, 100000, 45)
#define TEST_FRAZIL_R(fn) TEST_VALUES(fn, 3, 35, 10, 0.01)
#define TEST_FRAZIL_H(fn) TEST_VALUES(fn, 3, 34.65, -10842.58911218056, 10)
#define TEST_FRAZIL_HPOT(fn) TEST_VALUES(fn, 3, 34.65, -10939.97589712175, 10)
#define TEST_DYN_HEIGHT(fn) test_stream(module, 0)
#define TEST_MONTGOMERY(fn) test_stream(module, 1)
#define TEST_SP(fn) TEST_VALUES(fn, 1, 35)
#define TEST_SR(fn) TEST_SP(fn)
#define TEST_SP_SA(fn) TEST_VALUES(fn, 1, 35, 0.1)
#define TEST_SA_SP(fn) TEST_SP_SA(fn)
#define TEST_TP(fn) TEST_VALUES(fn, 1, -2.5, 1000)
#define TEST_SA_PT(fn) TEST_VALUES(fn, 1, 35, 10)
#define TEST_SA_CT(fn) TEST_VALUES(fn, 1, 35, -2.5)
#define TEST_SA_ENT(fn) TEST_VALUES(fn, 1, 35, 100)
#define TEST_SA_CTP(fn) TEST_STATE(fn)
#define TEST_TPP(fn) TEST_VALUES(fn, 1, -10, 1000, 0)
#define TEST_SA_HP(fn) TEST_VALUES(fn, 1, 35, 50000, 1000)
#define TEST_PREF(fn) TEST_VALUES(fn, 1, 35, 10, 1000, 0)
#define TEST_DERIV_PT(fn) TEST_VALUES(fn, 2, 35, 10)
#define TEST_DERIV_CT(fn) TEST_DERIV_PT(fn)
#define TEST_DERIV3(fn) TEST_VALUES(fn, 3, 35, 10, 1000)
#define TEST_ICE(fn) do { \
    TEST_VALUES(fn, 1, 0, 0, -10, 1000); \
    const double bad[] = {-1, 0.5, 3, NAN, INFINITY, 4294967296.0}; \
    for (size_t j = 0; j < sizeof bad / sizeof bad[0]; ++j) { \
        const double first[] = {bad[j], 0, -10, 1000}; const double second[] = {0, bad[j], -10, 1000}; \
        error_check(replay_invoke(GetProcAddress(module, "xll_" #fn), first, 4)); \
        error_check(replay_invoke(GetProcAddress(module, "xll_" #fn), second, 4)); } \
} while (0)
#define UDF(fn, id, shape, help) static void test_##fn(HMODULE module) { TEST_##shape(fn); }
#include "udf_list.h"
#undef UDF
static void test_udfs(HMODULE module) {
#define UDF(fn, id, shape, help) test_##fn(module);
#include "udf_list.h"
#undef UDF
}
/* Uncertain forms: compare with the C _u call (bits), then check a negative std_dev and a NaN value. */
#define UNPACK(...) __VA_ARGS__
typedef XLOPER12 *(WINAPI *WideCall)(double, double, double, double, double, double, double,
                                     double, double, double, double, double, double, double);
static XLOPER12 *call_wide(FARPROC symbol, const double *a) {
    WideCall call = NULL; memcpy((void *)&call, (const void *)&symbol, sizeof call);
    return call == NULL ? NULL : call(a[0], a[1], a[2], a[3], a[4], a[5], a[6], a[7], a[8], a[9], a[10], a[11], a[12], a[13]);
}
static void uncertain_check(const XLOPER12 *value, const rm_measured_out *want, int32_t code, int32_t nrows, const char *name) {
    if (code != 0) { error_check(value); return; }
    check(value != NULL && value->xltype == xltypeMulti && value->val.array.rows == nrows &&
          value->val.array.columns == 3, name);
    if (value == NULL || value->xltype != xltypeMulti) { return; }
    for (int32_t i = 0; i < nrows; ++i) {
        const double numbers[3] = {want[i].value, want[i].std_dev, (double)want[i].note};
        for (int32_t j = 0; j < 3; ++j) {
            const XLOPER12 *cell = &value->val.array.lparray[i * 3 + j];
            if (isnan(numbers[j])) { check(cell->xltype == xltypeErr, "NaN output is #NUM!"); }
            else { value_check(cell, numbers[j]); }
        }
    }
}
#define UDFU(fn, id, nout, nint, type, args, params, call, check_orders, sample, help) \
static int32_t c_##fn##_U(UNPACK params, rm_measured_out *want) { return rm_teos10_##fn##_u(UNPACK call, want, NULL); } \
static void test_##fn##_U(HMODULE module) { \
    double values[14] = {UNPACK sample}; double changed[14] = {0}; \
    rm_measured_out want[nout] = {{0, 0, 0}}; \
    const int32_t code = c_##fn##_U(UNPACK sample, want); \
    FARPROC symbol = GetProcAddress(module, "xll_" #fn "_U"); \
    check(symbol != NULL, #fn "_U export"); check(code == 0, #fn "_U C success"); \
    uncertain_check(call_wide(symbol, values), want, code, nout, #fn "_U result"); \
    memcpy(changed, values, sizeof changed); changed[(nint) + 1] = -1; \
    error_check(call_wide(symbol, changed)); \
    memcpy(changed, values, sizeof changed); changed[(nint)] = NAN; \
    error_check(call_wide(symbol, changed)); }
#include "udf_list_u.h"
#undef UDFU
static void test_uncertain(HMODULE module) {
#define UDFU(fn, id, nout, nint, type, args, params, call, check_orders, sample, help) test_##fn##_U(module);
#include "udf_list_u.h"
#undef UDFU
}
static void test_scope(HMODULE module) {
    static const char *const names[] = {
        "beta",
        "sound_speed",
        "sigma0",
        "sigma1",
        "sigma2",
        "sigma3",
        "sigma4",
        "enthalpy",
        "internal_energy",
        "kappa",
        "alpha_on_beta",
        "specvol_anom_standard",
        "dynamic_enthalpy",
        "sa_from_rho",
        "ct_maxdensity",
        "t_freezing",
        "ct_freezing",
        "t_freezing_dsa",
        "t_freezing_dp",
        "latentheat_melting",
        "sa_freezing_from_t",
        "melting_ice_sa_ct_ratio",
        "melting_ice_equilibrium_sa_ct_ratio",
        "melting_ice_into_seawater",
        "ct_freezing_first_derivatives",
        "sa_freezing_from_ct",
        "pressure_freezing_ct",
        "pot_enthalpy_ice_freezing",
        "n_squared",
        "n_squared_profile",
        "turner_angle",
        "stability_ratio",
        "turner_profile",
        "grav",
        "coriolis",
        "geostrophic_velocity",
        "frazil_ratios_adiabatic",
        "frazil_properties",
        "frazil_properties_potential",
        "geo_strf_dyn_height_trapz",
        "geo_strf_montgomery_trapz",
    };
    for (size_t i = 0; i < sizeof names / sizeof names[0]; ++i) {
        char proc[128]; char message[160]; int found = 0;
        (void)snprintf(proc, sizeof proc, "xll_%s", names[i]);
        for (size_t j = 0; j < sizeof rows / sizeof rows[0]; ++j) {
            if (strcmp(rows[j].proc, proc) == 0) { found = rows[j].seen == 1; }
        }
        (void)snprintf(message, sizeof message, "rm_teos10_%s UDF row and export", names[i]);
        check(found && GetProcAddress(module, proc) != NULL, message);
    }
}
/* Extend the fixed catalogue in replay.h without changing its shared reader. */
static void replay_added(HMODULE module, const char *path) {
    FILE *file = fopen(path, "r"); char line[512]; int matched = 0;
    check(file != NULL, "additional replay input"); if (file == NULL) { return; }
    while (fgets(line, (int)sizeof line, file) != NULL) {
        char *fields[8] = {0};
        if (split_tabs(line, fields) != 8 || strcmp(fields[0], "R") != 0 || strcmp(fields[1], "f64") != 0 ||
            replay_index(fields[2]) >= 0) { continue; }
        char proc[128]; (void)snprintf(proc, sizeof proc, "xll_%s", fields[2]);
        for (size_t i = 0; i < sizeof rows / sizeof rows[0]; ++i) {
            if (strcmp(rows[i].proc, proc) != 0) { continue; }
            double args[8] = {0}; double expected[4] = {0}; int32_t code = 0;
            const int nargs = parse_list(fields[4], args, 8); const int count = parse_list(fields[6], expected, 4);
            check(nargs == type_nargs(rows[i].type) && nargs > 0 && count >= 0 && parse_code(fields[5], &code) == 0,
                  "additional replay format");
            check(replay_matches(invoke_more(GetProcAddress(module, proc), args, nargs), code, expected, count), proc);
            ++matched;
        }
    }
    check(ferror(file) == 0, "additional replay read"); (void)fclose(file);
    printf("additional replay: %d f64 matched\n", matched);
}
static void test_replay_guards(void) {
    double values[2] = {0}; int32_t code = 0;
    check(parse_list("-", values, 2) == 0 && parse_list("xyz", values, 2) == -1, "none and malformed bits");
    check(parse_code("2147483648", &code) == -1, "reject status overflow");
    XLOPER12 value = {0}; value.xltype = xltypeNum; value.val.num = 1;
    check(!replay_matches(&value, 0, values, 1), "replay rejects changed bits");
    value.xltype = xltypeErr; value.val.err = xlerrValue;
    check(replay_matches(&value, RM_TEOS10_NO_CONVERGENCE, values, 0), "convergence maps to VALUE");
    check(!replay_matches(&value, RM_TEOS10_NO_VALUE, values, 0), "replay rejects wrong Excel error");
    value.val.err = xlerrNum;
    check(replay_matches(&value, RM_TEOS10_NO_VALUE, values, 0), "no value maps to NUM");
    value.xltype |= xlbitDLLFree;
    check(!replay_matches(&value, RM_TEOS10_NO_VALUE, values, 0), "replay rejects DLL ownership flag");
}
static void test_manager(HMODULE module) {
    typedef XLOPER12 * (WINAPI *Manager)(const XLOPER12 *);
    Manager info = NULL; FARPROC entry = GetProcAddress(module, "xlAddInManagerInfo12");
    memcpy((void *)&info, (const void *)&entry, sizeof info);
    check(info != NULL, "manager export");
    if (info == NULL) { return; }
    XLOPER12 action = {0}; action.xltype = xltypeInt; action.val.w = 1;
    check(equal_text(info(&action), "ricemath teos10"), "integer manager action");
    action.xltype = xltypeNum; action.val.num = 1;
    check(equal_text(info(&action), "ricemath teos10"), "numeric manager action");
    const XLOPER12 *value = info(NULL);
    check(value != NULL && value->xltype == xltypeErr && value->val.err == xlerrValue, "missing manager action");
}
static void test_open_failures(int (WINAPI *open)(void)) {
    if (open == NULL) { return; }
    const int rejected[] = {xlGetName, xlfRegister, xlFree};
    for (size_t i = 0; i < sizeof rejected / sizeof rejected[0]; ++i) {
        reject_callback = rejected[i]; check(open() == 0, "callback failure rejects open");
    }
    reject_callback = 0;
}
#include "docs.h"
#include "metadata.h"
int main(int argc, char **argv) {
    if (argc < 3) { return 2; }
    check(strcmp(TYPE_STATE, "QBBB$") == 0 && strcmp(TYPE_GIBBS, "QBBBBBB$") == 0, "thread-safe registration signatures");
    check(strcmp(TYPE_N2_PROFILE, "QQQQB$") == 0 && strcmp(TYPE_TURNER_PROFILE, "QQQQ$") == 0 &&
          strcmp(TYPE_N2, "QBBBBBBB$") == 0 && strcmp(TYPE_MELT, "QBBBBB$") == 0, "new thread-safe signatures");
    WCHAR path[32768];
    if (MultiByteToWideChar(CP_UTF8, 0, argv[1], -1, path, 32768) == 0) { return 2; }
    HMODULE module = LoadLibraryW(path);
    if (module == NULL) { fprintf(stderr, "LoadLibrary: %lu\n", GetLastError()); return 1; }
    typedef int (WINAPI *Lifecycle)(void);
    Lifecycle open = NULL; Lifecycle close = NULL;
    FARPROC entry = GetProcAddress(module, "xlAutoOpen"); memcpy((void *)&open, (const void *)&entry, sizeof open);
    entry = GetProcAddress(module, "xlAutoClose"); memcpy((void *)&close, (const void *)&entry, sizeof close);
    check(open != NULL && close != NULL, "lifecycle exports");
    if (open != NULL) { check(open() == 1, "xlAutoOpen"); }
    for (size_t i = 0; i < sizeof rows / sizeof rows[0]; ++i) { check(rows[i].seen == 1, "registered once"); }
    check(frees == 1, "module name freed once");
    check(sizeof rows / sizeof rows[0] == 184, "179 registered UDFs plus 5 metadata UDFs");
    check(xll_docs(module) == 0, "XLL document");
    test_metadata(module, argv[2]);
    test_scope(module);
    test_udfs(module);
    test_uncertain(module);
    test_replay_guards();
    test_air_reference(module);
    check(xll_replay(module, argv[2]) == 0, "fixture replay");
    replay_added(module, argv[2]);
    test_manager(module);
    test_open_failures(open);
    if (close != NULL) { check(close() == 1, "xlAutoClose"); }
    check(FreeLibrary(module) != 0, "unload");
    printf("XLL: %u registrations, value bits and invalid inputs; %d failures\n", (unsigned int)(sizeof rows / sizeof rows[0]), failures);
    return failures == 0 ? 0 : 1;
}
