/* Registration and ABI checks against the C library, without an Excel process. */
#include <stddef.h>
#include <windows.h> // IWYU pragma: keep
#include <minwindef.h>
#include <winnt.h>
#include <errhandlingapi.h>
#include <stringapiset.h>
#include <winnls.h>
#include <libloaderapi.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include <math.h>
#include "xll_abi.h"
#include "ricemath_teos10.h" // IWYU pragma: keep
#define UDF(fn, id, shape, help) {"xll_" #fn, "TEOS10." #id, TYPE_##shape, help, 0},
static struct { const char *proc; const char *name; const char *type; const char *help; int seen; } rows[] = {
#include "udf_list.h"
};
#undef UDF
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
#include "replay.c" // NOLINT(bugprone-suspicious-include): Replay shares the harness gate translation unit.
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
#define TEST_SA_P(fn) TEST_VALUES(fn, 1, 0.1, 1000)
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
#define TEST_SP(fn) TEST_VALUES(fn, 1, 35)
#define TEST_SR(fn) TEST_SP(fn)
#define TEST_SP_SA(fn) TEST_VALUES(fn, 1, 35, 0.1)
#define TEST_SA_SP(fn) TEST_SP_SA(fn)
#define TEST_TP(fn) TEST_VALUES(fn, 1, -2.5, 1000)
#define TEST_SA_PT(fn) TEST_VALUES(fn, 1, 35, 10)
#define TEST_SA_CT(fn) TEST_VALUES(fn, 1, 35, -2.5)
#define TEST_SA_ENT(fn) TEST_VALUES(fn, 1, 35, 100)
#define TEST_SA_CTP(fn) TEST_STATE(fn)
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
        "ct
KIT NOTE, NOT FILE CONTENT: this output was shortened by the kit; the file on disk is whole; show a part with sed -n A,Bp FILE (kit removed 6530 bytes)
