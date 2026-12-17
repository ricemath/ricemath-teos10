/* .Call glue between R and the C library of capi/ (header ricemath_teos10.h). */
#include <R.h>
#include <Rinternals.h>
#include <R_ext/Rdynload.h>
#include <math.h>
#include <stdint.h>
#include <string.h>

#include "ricemath_teos10.h"

typedef void (*GenericFn)(void);
typedef rm_teos10_error_detail Detail;

typedef struct {
    const char *name;
    int nin;
    int nint;
    int nout;
    GenericFn f64;
    GenericFn f32;
} Entry;

static const Entry TABLE[] = {
#include "table.inc"
};

#define NTABLE ((int)(sizeof TABLE / sizeof TABLE[0]))
#define MAXOUT 8

/* A count of derivative orders: a whole number from 0 up; anything else becomes a value that the library rejects. */
static uint32_t order_of(double x) {
    if (x >= 0.0 && x < 1.0e6) {
        return (uint32_t)x;
    }
    return 1000000u;
}

#define CALL_PLAIN(T, F, A, OUT, D, STATUS)                                                       \
    switch (nin) {                                                                                \
    case 1: STATUS = ((int32_t (*)(T, T *, Detail *))(F))(A[0], OUT, D); break;                   \
    case 2: STATUS = ((int32_t (*)(T, T, T *, Detail *))(F))(A[0], A[1], OUT, D); break;          \
    case 3: STATUS = ((int32_t (*)(T, T, T, T *, Detail *))(F))(A[0], A[1], A[2], OUT, D); break; \
    case 4:                                                                                       \
        STATUS = ((int32_t (*)(T, T, T, T, T *, Detail *))(F))(A[0], A[1], A[2], A[3], OUT, D);   \
        break;                                                                                    \
    case 5:                                                                                       \
        STATUS = ((int32_t (*)(T, T, T, T, T, T *, Detail *))(F))(A[0], A[1], A[2], A[3], A[4],   \
                                                                  OUT, D);                        \
        break;                                                                                    \
    case 6:                                                                                       \
        STATUS = ((int32_t (*)(T, T, T, T, T, T, T *, Detail *))(F))(A[0], A[1], A[2], A[3],      \
                                                                     A[4], A[5], OUT, D);         \
        break;                                                                                    \
    case 7:                                                                                       \
        STATUS = ((int32_t (*)(T, T, T, T, T, T, T, T *, Detail *))(F))(A[0], A[1], A[2], A[3],   \
                                                                        A[4], A[5], A[6], OUT, D);\
        break;                                                                                    \
    default: STATUS = RM_TEOS10_UNKNOWN_ERROR; break;                                             \
    }

#define CALL_ORDERS(T, F, A, O, OUT, D, STATUS)                                                   \
    if (nint == 3) {                                                                              \
        STATUS = ((int32_t (*)(uint32_t, uint32_t, uint32_t, T, T, T, T *, Detail *))(F))(        \
            O[0], O[1], O[2], A[3], A[4], A[5], OUT, D);                                          \
    } else {                                                                                      \
        STATUS = ((int32_t (*)(uint32_t, uint32_t, T, T, T *, Detail *))(F))(O[0], O[1], A[2],    \
                                                                              A[3], OUT, D);      \
    }

static SEXP make_result(int32_t status, const Detail *d, SEXP values) {
    SEXP res = PROTECT(allocVector(VECSXP, 5));
    SEXP names = PROTECT(allocVector(STRSXP, 5));
    const char *labels[5] = {"status", "values", "field", "kind", "reason"};
    for (int i = 0; i < 5; i++) {
        SET_STRING_ELT(names, i, mkChar(labels[i]));
    }
    setAttrib(res, R_NamesSymbol, names);
    SET_VECTOR_ELT(res, 0, ScalarInteger((int)status));
    SET_VECTOR_ELT(res, 1, values);
    SET_VECTOR_ELT(res, 2, mkString(status != 0 ? d->field : ""));
    SET_VECTOR_ELT(res, 3, mkString(status != 0 ? rm_teos10_error_kind_name(status) : ""));
    SET_VECTOR_ELT(res, 4, mkString(status != 0 ? d->reason : ""));
    UNPROTECT(2);
    return res;
}

SEXP teos10_call(SEXP name, SEXP single, SEXP args) {
    if (TYPEOF(name) != STRSXP || LENGTH(name) != 1 || TYPEOF(args) != REALSXP) {
        error("bad call arguments");
    }
    const char *want = CHAR(STRING_ELT(name, 0));
    const Entry *e = NULL;
    for (int i = 0; i < NTABLE; i++) {
        if (strcmp(TABLE[i].name, want) == 0) {
            e = &TABLE[i];
            break;
        }
    }
    if (e == NULL) {
        error("no function %s", want);
    }
    if (LENGTH(args) != e->nin) {
        error("%s takes %d numbers", want, e->nin);
    }
    int nin = e->nin;
    int nint = e->nint;
    int use32 = asLogical(single) == 1;
    double a64[8];
    float a32[8];
    uint32_t orders[3] = {0, 0, 0};
    for (int i = 0; i < nin; i++) {
        a64[i] = REAL(args)[i];
        a32[i] = (float)a64[i];
        if (i < nint) {
            orders[i] = order_of(a64[i]);
        }
    }
    double out64[MAXOUT] = {0};
    float out32[MAXOUT] = {0};
    Detail d;
    memset(&d, 0, sizeof d);
    int32_t status = RM_TEOS10_UNKNOWN_ERROR;
    if (nint > 0) {
        if (use32) {
            CALL_ORDERS(float, e->f32, a32, orders, out32, &d, status)
        } else {
            CALL_ORDERS(double, e->f64, a64, orders, out64, &d, status)
        }
    } else if (use32) {
        CALL_PLAIN(float, e->f32, a32, out32, &d, status)
    } else {
        CALL_PLAIN(double, e->f64, a64, out64, &d, status)
    }
    SEXP values = PROTECT(allocVector(REALSXP, status == 0 ? e->nout : 0));
    if (status == 0) {
        for (int i = 0; i < e->nout; i++) {
            REAL(values)[i] = use32 ? (double)out32[i] : out64[i];
        }
    }
    SEXP res = make_result(status, &d, values);
    UNPROTECT(1);
    return res;
}

/* kind 0: n_squared_profile (extra = grav), 1: dyn height, 2: Montgomery (extra = p_ref), 3: Turner. */
SEXP teos10_profile(SEXP kind, SEXP single, SEXP sa, SEXP ct, SEXP p, SEXP extra) {
    int k = asInteger(kind);
    int use32 = asLogical(single) == 1;
    if (TYPEOF(sa) != REALSXP || TYPEOF(ct) != REALSXP || TYPEOF(p) != REALSXP) {
        error("the profile inputs must be numeric vectors");
    }
    R_xlen_t n = XLENGTH(sa);
    if (XLENGTH(ct) != n || XLENGTH(p) != n) {
        error("sa, ct and p must have the same length");
    }
    double x = (k == 3) ? 0.0 : asReal(extra);
    size_t len = (size_t)(n > 0 ? n : 1);
    int nout = (k == 0) ? 2 : (k == 3 ? 3 : 1);
    double *s64 = (double *)R_alloc(len, sizeof(double));
    double *c64 = (double *)R_alloc(len, sizeof(double));
    double *p64 = (double *)R_alloc(len, sizeof(double));
    float *s32 = (float *)R_alloc(len, sizeof(float));
    float *c32 = (float *)R_alloc(len, sizeof(float));
    float *p32 = (float *)R_alloc(len, sizeof(float));
    double *o64 = (double *)R_alloc(len * 3, sizeof(double));
    float *o32 = (float *)R_alloc(len * 3, sizeof(float));
    memset(o64, 0, len * 3 * sizeof(double));
    memset(o32, 0, len * 3 * sizeof(float));
    for (R_xlen_t i = 0; i < n; i++) {
        s64[i] = REAL(sa)[i];
        c64[i] = REAL(ct)[i];
        p64[i] = REAL(p)[i];
        s32[i] = (float)s64[i];
        c32[i] = (float)c64[i];
        p32[i] = (float)p64[i];
    }
    Detail d;
    memset(&d, 0, sizeof d);
    int32_t status = RM_TEOS10_UNKNOWN_ERROR;
    size_t un = (size_t)n;
    if (use32) {
        float *a = o32, *b = o32 + len, *c = o32 + 2 * len;
        float x32 = (float)x;
        switch (k) {
        case 0: status = rm_teos10_n_squared_profile_f32(s32, c32, p32, un, x32, a, b, &d); break;
        case 1: status = rm_teos10_geo_strf_dyn_height_trapz_f32(s32, c32, p32, un, x32, a, &d); break;
        case 2: status = rm_teos10_geo_strf_montgomery_trapz_f32(s32, c32, p32, un, x32, a, &d); break;
        default: status = rm_teos10_turner_profile_f32(s32, c32, p32, un, a, b, c, &d); break;
        }
        for (size_t i = 0; i < len * 3; i++) {
            o64[i] = (double)o32[i];
        }
    } else {
        double *a = o64, *b = o64 + len, *c = o64 + 2 * len;
        switch (k) {
        case 0: status = rm_teos10_n_squared_profile(s64, c64, p64, un, x, a, b, &d); break;
        case 1: status = rm_teos10_geo_strf_dyn_height_trapz(s64, c64, p64, un, x, a, &d); break;
        case 2: status = rm_teos10_geo_strf_montgomery_trapz(s64, c64, p64, un, x, a, &d); break;
        default: status = rm_teos10_turner_profile(s64, c64, p64, un, a, b, c, &d); break;
        }
    }
    size_t count = (k == 1 || k == 2) ? un : (un > 0 ? un - 1 : 0);
    if (status != 0) {
        count = 0;
    }
    SEXP values = PROTECT(allocVector(VECSXP, nout));
    for (int j = 0; j < nout; j++) {
        SEXP v = PROTECT(allocVector(REALSXP, (R_xlen_t)count));
        for (size_t i = 0; i < count; i++) {
            REAL(v)[i] = o64[(size_t)j * len + i];
        }
        SET_VECTOR_ELT(values, j, v);
        UNPROTECT(1);
    }
    SEXP res = make_result(status, &d, values);
    UNPROTECT(1);
    return res;
}

SEXP teos10_version(void) {
    return mkString(rm_teos10_version());
}

SEXP teos10_kind_name(SEXP code) {
    return mkString(rm_teos10_error_kind_name(asInteger(code)));
}

static const R_CallMethodDef CALLS[] = {
    {"teos10_call", (DL_FUNC)&teos10_call, 3},
    {"teos10_profile", (DL_FUNC)&teos10_profile, 6},
    {"teos10_version", (DL_FUNC)&teos10_version, 0},
    {"teos10_kind_name", (DL_FUNC)&teos10_kind_name, 1},
    {NULL, NULL, 0},
};

void R_init_ricemathteos10(DllInfo *info) {
    R_registerRoutines(info, NULL, CALLS, NULL, NULL);
    R_useDynamicSymbols(info, FALSE);
}
