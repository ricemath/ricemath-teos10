/* Own declarations for the Excel C API, 64-bit Windows only. No SDK header. */
#ifndef RICEMATH_XLL_ABI_H
#define RICEMATH_XLL_ABI_H
#include <stddef.h>
#include <stdint.h>
#include <string.h>
#ifndef _WIN64
#error This XLL requires 64-bit Windows
#endif
typedef uint16_t XCHAR;
typedef struct XLOPER12 XLOPER12;
struct XLOPER12 {
    union {
        double num;
        XCHAR *str;
        int32_t err;
        int32_t w;
        struct { XLOPER12 *lparray; int32_t rows; int32_t columns; } array;
        unsigned char padding[24];
    } val;
    uint32_t xltype;
};
/* The largest union arm (single reference) occupies 24 bytes on Win64.
 * xltype follows at 24; alignment 8 rounds 24 + 4 up to 32 bytes. */
_Static_assert(sizeof(void *) == 8 && sizeof(XCHAR) == 2, "Win64 ABI");
_Static_assert(offsetof(XLOPER12, xltype) == 24, "XLOPER12 tag offset");
_Static_assert(sizeof(XLOPER12) == 32, "XLOPER12 size");
enum { xltypeNum = 1, xltypeStr = 2, xltypeBool = 4, xltypeRef = 8,
       xltypeErr = 16, xltypeMulti = 64, xltypeMissing = 128,
       xltypeNil = 256, xltypeSRef = 1024, xltypeInt = 2048,
       xlbitXLFree = 4096, xlbitDLLFree = 16384,
       xlerrValue = 15, xlerrNum = 36, xlretSuccess = 0,
       xlSpecial = 0x4000, xlFree = xlSpecial, xlCoerce = xlSpecial | 2,
       xlGetName = xlSpecial | 9, xlfRegister = 149 };
#define TYPE_STATE "QBBB$"
#define TYPE_GIBBS "QBBBBBB$"
/* MdCallBack12 orders count/arguments before result, unlike Excel12v. */
typedef int (__stdcall *ExcelCallback)(int, int, XLOPER12 **, XLOPER12 *);
static inline void xll_text(XLOPER12 *value, XCHAR buffer[256], const char *text) {
    size_t length = strlen(text);
    if (length > 255) { length = 255; }
    for (size_t i = 0; i < length; ++i) { buffer[i + 1] = (XCHAR)(unsigned char)text[i]; }
    buffer[0] = (XCHAR)length; value->xltype = xltypeStr; value->val.str = buffer;
}
#endif
