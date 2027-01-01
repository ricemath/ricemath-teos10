/* Excel entry points and stateless calls through the C library. */
#include <windows.h> // IWYU pragma: keep
#include <minwindef.h>
#include <libloaderapi.h>
#include <corecrt.h> // IWYU pragma: keep
#include <stddef.h>
#include <stdint.h>
#include <string.h>
#include <stdlib.h>
#include <math.h>
#include "xll_abi.h"
#include "ricemath_teos10.h" // IWYU pragma: keep
#include "ricemath_teos10_bulk.h"
#include "udf_decl_u.h"
static ExcelCallback callback;
static _Thread_local XLOPER12 result;
static XLOPER12 *answer(int32_t code, double number) {
    const int32_t kind = rm_teos10_error_kind(code);
    result.xltype = code == 0 ? xltypeNum : xltypeErr;
    if (code == 0) { result.val.num = number; }
    else { result.val.err = kind == RM_TEOS10_INVALID_INPUT || kind == RM_TEOS10_NO_VALUE ? xlerrNum : xlerrValue; }
    return &result;
}
/* Metadata returns use the same thread-local result as numerical calls. */
__declspec(dllexport) XLOPER12 *WINAPI xll_version(void);
XLOPER12 *WINAPI xll_version(void) {
    static _Thread_local XCHAR text[256];
    xll_text(&result, text, rm_teos10_version()); return &result;
}
__declspec(dllexport) XLOPER12 *WINAPI xll_bulk_stats_size(void);
XLOPER12 *WINAPI xll_bulk_stats_size(void) {
    return answer(0, (double)rm_teos10_bulk_stats_size());
}
__declspec(dllexport) XLOPER12 *WINAPI xll_bulk_function_id(const XLOPER12 *name);
XLOPER12 *WINAPI xll_bulk_function_id(const XLOPER12 *name) {
    if (name == NULL || name->xltype != xltypeStr || name->val.str == NULL) {
        return answer(RM_TEOS10_INVALID_INPUT, 0);
    }
    const size_t length = name->val.str[0]; char text[256];
    if (length > 255) { return answer(RM_TEOS10_INVALID_INPUT, 0); }
    for (size_t i = 0; i < length; ++i) {
        const XCHAR character = name->val.str[i + 1];
        if (character == 0 || character > 127) { return answer(RM_TEOS10_INVALID_INPUT, 0); }
        text[i] = (char)character;
    }
    text[length] = '\0';
    return answer(0, (double)rm_teos10_bulk_function_id(text));
}
static int valid_function_id(double function) {
    return function >= 0 && function <= (double)UINT32_MAX && (double)(uint32_t)function == function;
}
__declspec(dllexport) XLOPER12 *WINAPI xll_bulk_input_count(double function);
XLOPER12 *WINAPI xll_bulk_input_count(double function) {
    if (!valid_function_id(function)) { return answer(RM_TEOS10_INVALID_INPUT, 0); }
    return answer(0, (double)rm_teos10_bulk_input_count((uint32_t)function));
}
__declspec(dllexport) XLOPER12 *WINAPI xll_bulk_output_count(double function);
XLOPER12 *WINAPI xll_bulk_output_count(double function) {
    if (!valid_function_id(function)) { return answer(RM_TEOS10_INVALID_INPUT, 0); }
    return answer(0, (double)rm_teos10_bulk_output_count((uint32_t)function));
}
#define DEFINE_STATE(fn) \
    __declspec(dllexport) XLOPER12 *WINAPI xll_##fn(double sa, double t, double p); \
    XLOPER12 *WINAPI xll_##fn(double sa, double t, double p) { \
        double number = 0; const int32_t code = rm_teos10_##fn(sa, t, p, &number, NULL); return answer(code, number); }
#define DEFINE_GIBBS(fn) \
    __declspec(dllexport) XLOPER12 *WINAPI xll_##fn(double ns, double nt, double np, double sa, double t, double p); \
    XLOPER12 *WINAPI xll_##fn(double ns, double nt, double np, double sa, double t, double p) { \
        if (!(ns >= 0 && ns <= 2 && nt >= 0 && nt <= 2 && np >= 0 && np <= 2) || \
            (double)(uint32_t)ns != ns || (double)(uint32_t)nt != nt || (double)(uint32_t)np != np) { return answer(RM_TEOS10_INVALID_INPUT, 0); } \
        double number = 0; const int32_t code = rm_teos10_##fn((uint32_t)ns, (uint32_t)nt, (uint32_t)np, sa, t, p, &number, NULL); \
        return answer(code, number); }
#define DEFINE_SP(fn) \
    __declspec(dllexport) XLOPER12 *WINAPI xll_##fn(double sp); \
    XLOPER12 *WINAPI xll_##fn(double sp) { \
        double number = 0; const int32_t code = rm_teos10_##fn(sp, &number, NULL); return answer(code, number); }
#define DEFINE_PAIR(fn) \
    __declspec(dllexport) XLOPER12 *WINAPI xll_##fn(double a, double b); \
    XLOPER12 *WINAPI xll_##fn(double a, double b) { \
        double number = 0; const int32_t code = rm_teos10_##fn(a, b, &number, NULL); return answer(code, number); }
#define DEFINE_PREF(fn) \
    __declspec(dllexport) XLOPER12 *WINAPI xll_##fn(double sa, double t, double p, double p_ref); \
    XLOPER12 *WINAPI xll_##fn(double sa, double t, double p, double p_ref) { \
        double number = 0; const int32_t code = rm_teos10_##fn(sa, t, p, p_ref, &number, NULL); return answer(code, number); }
#define DEFINE_SR(fn) DEFINE_SP(fn)
#define DEFINE_TP(fn) DEFINE_PAIR(fn)
#define DEFINE_SP_SA(fn) DEFINE_PAIR(fn)
#define DEFINE_SA_SP(fn) DEFINE_PAIR(fn)
#define DEFINE_SA_PT(fn) DEFINE_PAIR(fn)
#define DEFINE_SA_ENT(fn) DEFINE_PAIR(fn)
#define DEFINE_SA_CT(fn) DEFINE_PAIR(fn)
#define DEFINE_SA_CTP(fn) DEFINE_STATE(fn)
#define DEFINE_TPP(fn) DEFINE_STATE(fn)
#define DEFINE_SA_HP(fn) DEFINE_STATE(fn)
#define DEFINE_ICE(fn) \
    __declspec(dllexport) XLOPER12 *WINAPI xll_##fn(double nt, double np, double t, double p); \
    XLOPER12 *WINAPI xll_##fn(double nt, double np, double t, double p) { \
        if (!(nt >= 0 && nt <= 2 && np >= 0 && np <= 2) || \
            (double)(uint32_t)nt != nt || (double)(uint32_t)np != np) { return answer(RM_TEOS10_INVALID_INPUT, 0); } \
        double number = 0; const int32_t code = rm_teos10_##fn((uint32_t)nt, (uint32_t)np, t, p, &number, NULL); \
        return answer(code, number); }
static XLOPER12 *array_answer(int32_t code, const double *numbers, int32_t count) {
    static _Thread_local XLOPER12 cells[3];
    if (code != 0) { return answer(code, 0); }
    for (int32_t i = 0; i < count; ++i) { cells[i].xltype = xltypeNum; cells[i].val.num = numbers[i]; }
    result.xltype = xltypeMulti; result.val.array.lparray = cells;
    result.val.array.rows = 1; result.val.array.columns = count; return &result;
}
#define DEFINE_DERIV_PT(fn) \
    __declspec(dllexport) XLOPER12 *WINAPI xll_##fn(double sa, double pt); \
    XLOPER12 *WINAPI xll_##fn(double sa, double pt) { \
        double numbers[2] = {0}; const int32_t code = rm_teos10_##fn(sa, pt, numbers, NULL); return array_answer(code, numbers, 2); }
#define DEFINE_DERIV_CT(fn) DEFINE_DERIV_PT(fn)
#define DEFINE_DERIV3(fn) \
    __declspec(dllexport) XLOPER12 *WINAPI xll_##fn(double sa, double t, double p); \
    XLOPER12 *WINAPI xll_##fn(double sa, double t, double p) { \
        double numbers[3] = {0}; const int32_t code = rm_teos10_##fn(sa, t, p, numbers, NULL); return array_answer(code, numbers, 3); }
#define DEFINE_SA_P(fn) DEFINE_PAIR(fn)
#define DEFINE_SA_P_AIR(fn) DEFINE_STATE(fn)
#define DEFINE_RHO_CTP(fn) DEFINE_STATE(fn)
#define DEFINE_CT_P(fn) DEFINE_PAIR(fn)
#define DEFINE_SA_TIH(fn) DEFINE_PREF(fn)
#define DEFINE_LAT_Z(fn) DEFINE_PAIR(fn)
#define DEFINE_FREEZE_DERIV(fn) DEFINE_DERIV_PT(fn)
#define DEFINE_MELT(fn) \
    __declspec(dllexport) XLOPER12 *WINAPI xll_##fn(double sa, double ct, double p, double w, double t); \
    XLOPER12 *WINAPI xll_##fn(double sa, double ct, double p, double w, double t) { \
        double numbers[2] = {0}; const int32_t code = rm_teos10_##fn(sa, ct, p, w, t, numbers, NULL); return array_answer(code, numbers, 2); }
#define DEFINE_BOTTLES(fn) \
    __declspec(dllexport) XLOPER12 *WINAPI xll_##fn(double a, double b, double c, double d, double e, double f); \
    XLOPER12 *WINAPI xll_##fn(double a, double b, double c, double d, double e, double f) { \
        double number = 0; const int32_t code = rm_teos10_##fn(a, b, c, d, e, f, &number, NULL); return answer(code, number); }
#define DEFINE_N2(fn) \
    __declspec(dllexport) XLOPER12 *WINAPI xll_##fn(double a, double b, double c, double d, double e, double f, double g); \
    XLOPER12 *WINAPI xll_##fn(double a, double b, double c, double d, double e, double f, double g) { \
        double number = 0; const int32_t code = rm_teos10_##fn(a, b, c, d, e, f, g, &number, NULL); return answer(code, number); }
/* Coerced cells are copied row by row, then released through Excel. */
static int slice(XLOPER12 *input, double **numbers, size_t *count) {
    XLOPER12 coerced = {0}; XLOPER12 type = {0};
    type.xltype = xltypeInt; type.val.w = xltypeMulti;
    XLOPER12 *args[] = {input, &type};
    if (input == NULL || callback == NULL || callback(xlCoerce, 2, args, &coerced) != xlretSuccess) { return 0; }
    int valid = 0;
    if ((coerced.xltype & ~(uint32_t)xlbitXLFree) == xltypeMulti && coerced.val.array.rows > 0 &&
        coerced.val.array.columns > 0 && coerced.val.array.lparray != NULL) {
        *count = (size_t)coerced.val.array.rows * (size_t)coerced.val.array.columns;
        if (*count <= SIZE_MAX / sizeof(double)) { *numbers = malloc(*count * sizeof(double)); }
        if (*numbers != NULL) {
            valid = 1;
            for (size_t i = 0; i < *count; ++i) {
                const XLOPER12 *cell = &coerced.val.array.lparray[i];
                if (cell->xltype != xltypeNum) { valid = 0; break; }
                (*numbers)[i] = cell->val.num;
            }
        }
    }
    XLOPER12 *release[] = {&coerced};
    if (callback(xlFree, 1, release, NULL) != xlretSuccess) { valid = 0; }
    return valid;
}
static XLOPER12 *profile_answer(int32_t code, const double *numbers, size_t n, int32_t columns) {
    static _Thread_local XLOPER12 *cells;
    if (code != 0) { return answer(code, 0); }
    const size_t count = n * (size_t)columns;
    XLOPER12 *grown = realloc(cells, count * sizeof *cells);
    if (grown == NULL) { return answer(RM_TEOS10_PANIC, 0); }
    cells = grown;
    for (size_t i = 0; i < n; ++i) {
        for (size_t j = 0; j < (size_t)columns; ++j) {
            cells[i * (size_t)columns + j].xltype = xltypeNum;
            cells[i * (size_t)columns + j].val.num = numbers[j * n + i];
        }
    }
    result.xltype = xltypeMulti; result.val.array.lparray = cells;
    result.val.array.rows = (int32_t)n; result.val.array.columns = columns; return &result;
}
enum profile_kind { PROFILE_N2, PROFILE_TURNER, PROFILE_DYN_HEIGHT, PROFILE_MONTGOMERY };
/* out has room for 3 * n numbers; extra is the gravity or the reference pressure. */
static int32_t profile_call(enum profile_kind kind, const double *a, const double *b, const double *c,
                            size_t n, double extra, double *out) {
    switch (kind) {
    case PROFILE_N2: return rm_teos10_n_squared_profile(a, b, c, n, extra, out, out + n - 1, NULL);
    case PROFILE_TURNER: return rm_teos10_turner_profile(a, b, c, n, out, out + n - 1, out + 2 * (n - 1), NULL);
    case PROFILE_DYN_HEIGHT: return rm_teos10_geo_strf_dyn_height_trapz(a, b, c, n, extra, out, NULL);
    default: return rm_teos10_geo_strf_montgomery_trapz(a, b, c, n, extra, out, NULL);
    }
}
static XLOPER12 *profile(XLOPER12 *sa, XLOPER12 *ct, XLOPER12 *p, double extra, enum profile_kind kind) {
    double *a = NULL; double *b = NULL; double *c = NULL; double *out = NULL;
    size_t n = 0; size_t nb = 0; size_t nc = 0;
    const int stream = kind == PROFILE_DYN_HEIGHT || kind == PROFILE_MONTGOMERY;
    XLOPER12 *value;
    int32_t code = RM_TEOS10_PANIC;
    if (!slice(sa, &a, &n) || !slice(ct, &b, &nb) || !slice(p, &c, &nc)) { goto finish; }
    code = RM_TEOS10_INVALID_INPUT;
    if (n != nb || n != nc || n < 2 || n > INT32_MAX || n > SIZE_MAX / (3 * sizeof(XLOPER12))) { goto finish; }
    out = malloc(3 * n * sizeof(double));
    code = RM_TEOS10_PANIC;
    if (out == NULL) { goto finish; }
    code = profile_call(kind, a, b, c, n, extra, out);
finish:
    if (stream) { value = profile_answer(code, out, n, 1); }
    else { value = profile_answer(code, out, n > 0 ? n - 1 : 0, kind == PROFILE_TURNER ? 3 : 2); }
    free(a); free(b); free(c); free(out); return value;
}
#define DEFINE_N2_PROFILE(fn) \
    __declspec(dllexport) XLOPER12 *WINAPI xll_##fn(XLOPER12 *sa, XLOPER12 *ct, XLOPER12 *p, double grav); \
    XLOPER12 *WINAPI xll_##fn(XLOPER12 *sa, XLOPER12 *ct, XLOPER12 *p, double grav) { return profile(sa, ct, p, grav, PROFILE_N2); }
#define DEFINE_TURNER_PROFILE(fn) \
    __declspec(dllexport) XLOPER12 *WINAPI xll_##fn(XLOPER12 *sa, XLOPER12 *ct, XLOPER12 *p); \
    XLOPER12 *WINAPI xll_##fn(XLOPER12 *sa, XLOPER12 *ct, XLOPER12 *p) { return profile(sa, ct, p, 0, PROFILE_TURNER); }
#define DEFINE_LAT(fn) DEFINE_SP(fn)
#define DEFINE_GEO_VEL(fn) DEFINE_PREF(fn)
#define DEFINE_FRAZIL_R(fn) DEFINE_DERIV3(fn)
#define DEFINE_FRAZIL_H(fn) DEFINE_DERIV3(fn)
#define DEFINE_FRAZIL_HPOT(fn) DEFINE_DERIV3(fn)
#define DEFINE_STREAM(fn, kind) \
    __declspec(dllexport) XLOPER12 *WINAPI xll_##fn(XLOPER12 *sa, XLOPER12 *ct, XLOPER12 *p, double p_ref); \
    XLOPER12 *WINAPI xll_##fn(XLOPER12 *sa, XLOPER12 *ct, XLOPER12 *p, double p_ref) { return profile(sa, ct, p, p_ref, kind); }
#define DEFINE_DYN_HEIGHT(fn) DEFINE_STREAM(fn, PROFILE_DYN_HEIGHT)
#define DEFINE_MONTGOMERY(fn) DEFINE_STREAM(fn, PROFILE_MONTGOMERY)
#define UDF(fn, id, shape, help) DEFINE_##shape(fn)
#include "udf_list.h"
#undef UDF
/* Uncertain (_U) forms: a value and a standard deviation for each input; the answer has the rows value, std_dev, note. */
#define UNPACK(...) __VA_ARGS__
static int valid_order(double order) { return order >= 0 && order <= 2 && (double)(uint32_t)order == order; }
static XLOPER12 *uncertain_answer(int32_t code, const rm_measured_out *outputs, int32_t count) {
    static _Thread_local XLOPER12 cells[9];
    const int32_t kind = rm_teos10_error_kind(code);
    if (kind == RM_TEOS10_INVALID_STD_DEV || kind == RM_TEOS10_STD_DEV_UNAVAILABLE) { return answer(RM_TEOS10_INVALID_INPUT, 0); }
    if (code != 0) { return answer(code, 0); }
    for (int32_t i = 0; i < count; ++i) {
        const double numbers[3] = {outputs[i].value, outputs[i].std_dev, (double)outputs[i].note};
        for (int32_t j = 0; j < 3; ++j) {
            XLOPER12 *cell = &cells[i * 3 + j];
            if (isnan(numbers[j])) { cell->xltype = xltypeErr; cell->val.err = xlerrNum; }
            else { cell->xltype = xltypeNum; cell->val.num = numbers[j]; }
        }
    }
    result.xltype = xltypeMulti; result.val.array.lparray = cells;
    result.val.array.rows = count; result.val.array.columns = 3; return &result;
}
#define UDFU(fn, id, nout, nint, type, args, params, call, check, sample, help) \
    __declspec(dllexport) XLOPER12 *WINAPI xll_##fn##_U(UNPACK params); \
    XLOPER12 *WINAPI xll_##fn##_U(UNPACK params) { \
        if (!(check)) { return answer(RM_TEOS10_INVALID_INPUT, 0); } \
        rm_measured_out outputs[nout] = {{0, 0, 0}}; \
        const int32_t code = rm_teos10_##fn##_u(UNPACK call, outputs, NULL); \
        return uncertain_answer(code, outputs, nout); }
#include "udf_list_u.h"
#undef UDFU
#define ARGS_STATE "sa,t,p"
#define ARGS_GIBBS "ns,nt,np,sa,t,p"
#define UDF(fn, id, shape, help) {"xll_" #fn, TYPE_##shape, "TEOS10." #id, ARGS_##shape, help},
static const struct { const char *proc; const char *type; const char *name; const char *args; const char *help; } rows[] = {
#include "udf_list.h"
#define META(fn, id, type, args, help) {"xll_" #fn, type, "TEOS10." #id, args, help},
#include "metadata_list.h"
#undef META
#define UDFU(fn, id, nout, nint, type, args, params, call, check, sample, help) {"xll_" #fn "_U", type, "TEOS10." #id, args, help},
#include "udf_list_u.h"
};
#undef UDF
#undef UDFU
static int excel12v(int fn, XLOPER12 *output, int count, XLOPER12 **args) {
    return callback(fn, count, args, output);
}
__declspec(dllexport) int WINAPI xlAutoOpen(void);
int WINAPI xlAutoOpen(void) {
    FARPROC symbol = GetProcAddress(GetModuleHandleW(NULL), "MdCallBack12");
    memcpy((void *)&callback, (const void *)&symbol, sizeof callback);
    if (callback == NULL) { return 0; }
    XLOPER12 module = {0};
    if (excel12v(xlGetName, &module, 0, NULL) != xlretSuccess) { return 0; }
    int success = 1;
    for (size_t i = 0; i < sizeof rows / sizeof rows[0]; ++i) {
        const char *texts[] = {rows[i].proc, rows[i].type, rows[i].name, rows[i].args,
                              "1", "ricemath teos10", "", "", rows[i].help};
        XCHAR buffers[9][256]; XLOPER12 values[9]; XLOPER12 *args[10];
        args[0] = &module;
        for (size_t j = 0; j < 9; ++j) {
            if (j == 4) { values[j].xltype = xltypeNum; values[j].val.num = 1; }
            else { xll_text(&values[j], buffers[j], texts[j]); }
            args[j + 1] = &values[j];
        }
        XLOPER12 registered = {0};
        if (excel12v(xlfRegister, &registered, 10, args) != xlretSuccess || registered.xltype != xltypeNum) { success = 0; }
    }
    XLOPER12 *free_args[] = {&module};
    if (excel12v(xlFree, NULL, 1, free_args) != xlretSuccess) { success = 0; }
    return success;
}
__declspec(dllexport) int WINAPI xlAutoClose(void);
int WINAPI xlAutoClose(void) { return 1; }
__declspec(dllexport) XLOPER12 *WINAPI xlAddInManagerInfo12(const XLOPER12 *action);
XLOPER12 *WINAPI xlAddInManagerInfo12(const XLOPER12 *action) {
    static _Thread_local XCHAR text[256];
    if (action != NULL && ((action->xltype == xltypeNum && action->val.num == 1) ||
                          (action->xltype == xltypeInt && action->val.w == 1))) {
        xll_text(&result, text, "ricemath teos10"); return &result;
    }
    result.xltype = xltypeErr; result.val.err = xlerrValue; return &result;
}
