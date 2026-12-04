/* Excel entry points and stateless calls through the C library. */
#include <windows.h> // IWYU pragma: keep
#include <minwindef.h>
#include <libloaderapi.h>
#include <stddef.h>
#include <stdint.h>
#include <math.h> // NOLINT(misc-include-cleaner): floor is used in macro-generated UDFs.
#include <string.h>
#include "xll_abi.h"
#include "ricemath_teos10.h" // IWYU pragma: keep
static ExcelCallback callback;
static _Thread_local XLOPER12 result;
static XLOPER12 *answer(int32_t code, double number) {
    const int32_t kind = rm_teos10_error_kind(code);
    result.xltype = code == 0 ? xltypeNum : xltypeErr;
    if (code == 0) { result.val.num = number; }
    else { result.val.err = kind == RM_TEOS10_INVALID_INPUT || kind == RM_TEOS10_NO_VALUE ? xlerrNum : xlerrValue; }
    return &result;
}
#define DEFINE_STATE(fn) \
    __declspec(dllexport) XLOPER12 *WINAPI xll_##fn(double sa, double t, double p); \
    XLOPER12 *WINAPI xll_##fn(double sa, double t, double p) { \
        double number = 0; const int32_t code = rm_teos10_##fn(sa, t, p, &number, NULL); return answer(code, number); }
#define DEFINE_GIBBS(fn) \
    __declspec(dllexport) XLOPER12 *WINAPI xll_##fn(double ns, double nt, double np, double sa, double t, double p); \
    XLOPER12 *WINAPI xll_##fn(double ns, double nt, double np, double sa, double t, double p) { \
        if (!(ns >= 0 && ns <= 2 && nt >= 0 && nt <= 2 && np >= 0 && np <= 2) || \
            floor(ns) != ns || floor(nt) != nt || floor(np) != np) { return answer(RM_TEOS10_INVALID_INPUT, 0); } \
        double number = 0; const int32_t code = rm_teos10_##fn((uint32_t)ns, (uint32_t)nt, (uint32_t)np, sa, t, p, &number, NULL); \
        return answer(code, number); }
#define UDF(fn, id, shape, help) DEFINE_##shape(fn)
#include "udf_list.h"
#undef UDF
#define ARGS_STATE "sa,t,p"
#define ARGS_GIBBS "ns,nt,np,sa,t,p"
#define UDF(fn, id, shape, help) {"xll_" #fn, TYPE_##shape, "TEOS10." #id, ARGS_##shape, help},
static const struct { const char *proc; const char *type; const char *name; const char *args; const char *help; } rows[] = {
#include "udf_list.h"
};
#undef UDF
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
