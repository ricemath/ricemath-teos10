/* .Call glue between R and the C library of capi/ (header ricemath_teos10.h). */
#include <R.h>
#include <Rinternals.h>
#include <R_ext/Rdynload.h>
#include <math.h>
#include <stdint.h>
#include <string.h>

#include "ricemath_teos10_uncertain.h"
#include "ricemath_teos10_bulk.h"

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
#define MAXIN 8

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

typedef struct {
    const char *name;
    int nreal;
    int norder;
    int nout;
    GenericFn f64;
    GenericFn f32;
} PropEntry;

static const PropEntry PROP[] = {
#include "propagate.inc"
};

#define NPROP ((int)(sizeof PROP / sizeof PROP[0]))

#define PROP_CALL(T, F, O, V, S, C, OV, OS, ON, OG, D, STATUS)                                    \
    switch (norder) {                                                                             \
    case 0:                                                                                       \
        STATUS = ((int32_t (*)(const T *, const T *, const T *, T *, T *, int32_t *, T *,         \
                               Detail *))(F))(V, S, C, OV, OS, ON, OG, D);                        \
        break;                                                                                    \
    case 2:                                                                                       \
        STATUS = ((int32_t (*)(uint32_t, uint32_t, const T *, const T *, const T *, T *, T *,     \
                               int32_t *, T *, Detail *))(F))(O[0], O[1], V, S, C, OV, OS, ON,    \
                                                              OG, D);                             \
        break;                                                                                    \
    case 3:                                                                                       \
        STATUS = ((int32_t (*)(uint32_t, uint32_t, uint32_t, const T *, const T *, const T *,     \
                               T *, T *, int32_t *, T *, Detail *))(F))(O[0], O[1], O[2], V, S,   \
                                                                        C, OV, OS, ON, OG, D);    \
        break;                                                                                    \
    default: STATUS = RM_TEOS10_UNKNOWN_ERROR; break;                                             \
    }

/* The _propagate call: values and sds are the real inputs, corr is NULL or an n*n matrix, orders
 * are the derivative orders. Result values: list(value, std_dev, note, grad) (grad is output-major). */
SEXP teos10_propagate(SEXP name, SEXP single, SEXP values, SEXP sds, SEXP corr, SEXP orders) {
    if (TYPEOF(name) != STRSXP || LENGTH(name) != 1 || TYPEOF(values) != REALSXP ||
        TYPEOF(sds) != REALSXP || TYPEOF(orders) != REALSXP) {
        error("bad call arguments");
    }
    const char *want = CHAR(STRING_ELT(name, 0));
    const PropEntry *e = NULL;
    for (int i = 0; i < NPROP; i++) {
        if (strcmp(PROP[i].name, want) == 0) {
            e = &PROP[i];
            break;
        }
    }
    if (e == NULL) {
        error("no function %s", want);
    }
    int n = e->nreal;
    int norder = e->norder;
    if (LENGTH(values) != n || LENGTH(sds) != n || LENGTH(orders) != norder) {
        error("%s takes %d numbers and %d orders", want, n, norder);
    }
    int has_corr = TYPEOF(corr) == REALSXP && LENGTH(corr) == n * n;
    int use32 = asLogical(single) == 1;
    int nout = e->nout;
    uint32_t o[3] = {0, 0, 0};
    for (int i = 0; i < norder; i++) {
        o[i] = order_of(REAL(orders)[i]);
    }
    double v64[8], s64[8], c64[64], ov64[MAXOUT] = {0}, os64[MAXOUT] = {0}, g64[MAXOUT * 8] = {0};
    float v32[8], s32[8], c32[64], ov32[MAXOUT] = {0}, os32[MAXOUT] = {0}, g32[MAXOUT * 8] = {0};
    int32_t note[MAXOUT] = {0};
    for (int i = 0; i < n; i++) {
        v64[i] = REAL(values)[i];
        s64[i] = REAL(sds)[i];
        v32[i] = (float)v64[i];
        s32[i] = (float)s64[i];
    }
    for (int i = 0; has_corr && i < n * n; i++) {
        c64[i] = REAL(corr)[i];
        c32[i] = (float)c64[i];
    }
    Detail d;
    memset(&d, 0, sizeof d);
    int32_t status = RM_TEOS10_UNKNOWN_ERROR;
    if (use32) {
        PROP_CALL(float, e->f32, o, v32, s32, (has_corr ? c32 : NULL), ov32, os32, note, g32, &d,
                  status)
    } else {
        PROP_CALL(double, e->f64, o, v64, s64, (has_corr ? c64 : NULL), ov64, os64, note, g64, &d,
                  status)
    }
    SEXP out = PROTECT(allocVector(VECSXP, 4));
    SEXP names = PROTECT(allocVector(STRSXP, 4));
    const char *labels[4] = {"value", "std_dev", "note", "grad"};
    for (int i = 0; i < 4; i++) {
        SET_STRING_ELT(names, i, mkChar(labels[i]));
    }
    setAttrib(out, R_NamesSymbol, names);
    if (status == 0) {
        SEXP ov = PROTECT(allocVector(REALSXP, nout));
        SEXP os = PROTECT(allocVector(REALSXP, nout));
        SEXP on = PROTECT(allocVector(INTSXP, nout));
        SEXP og = PROTECT(allocVector(REALSXP, nout * n));
        for (int k = 0; k < nout; k++) {
            REAL(ov)[k] = use32 ? (double)ov32[k] : ov64[k];
            REAL(os)[k] = use32 ? (double)os32[k] : os64[k];
            INTEGER(on)[k] = (int)note[k];
        }
        for (int k = 0; k < nout * n; k++) {
            REAL(og)[k] = use32 ? (double)g32[k] : g64[k];
        }
        SET_VECTOR_ELT(out, 0, ov);
        SET_VECTOR_ELT(out, 1, os);
        SET_VECTOR_ELT(out, 2, on);
        SET_VECTOR_ELT(out, 3, og);
        UNPROTECT(4);
    }
    SEXP res = make_result(status, &d, out);
    UNPROTECT(2);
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

/* Statistics of a bulk call. The R side holds them as a named list (see R/bulk.R); the C library
   adds the rows and merges two parts. Counts are R doubles (exact up to 2^53). */
static SEXP list_get(SEXP x, const char *name) {
    SEXP names = getAttrib(x, R_NamesSymbol);
    if (TYPEOF(x) != VECSXP || TYPEOF(names) != STRSXP) {
        error("statistics: a named list is needed");
    }
    for (R_xlen_t i = 0; i < xlength(x); i++) {
        if (strcmp(CHAR(STRING_ELT(names, i)), name) == 0) {
            return VECTOR_ELT(x, i);
        }
    }
    return R_NilValue;
}

static double list_num(SEXP x, const char *name) {
    SEXP v = list_get(x, name);
    if (xlength(v) != 1) {
        error("statistics: field %s is not one number", name);
    }
    const double d = asReal(v);
    return ISNAN(d) ? 0.0 : d;
}

static uint64_t list_u64(SEXP x, const char *name) {
    const double d = list_num(x, name);
    if (d < 0.0 || d > 9007199254740992.0) {
        error("statistics: field %s is out of range", name);
    }
    return (uint64_t)d;
}

static void summary_from_r(SEXP x, rm_teos10_summary *out) {
    out->count = list_u64(x, "count");
    out->failed = list_u64(x, "failed");
    out->mean = list_num(x, "mean");
    out->m2 = list_num(x, "m2");
    out->min_row = list_u64(x, "min_row");
    out->min_value = list_num(x, "min_value");
    out->max_row = list_u64(x, "max_row");
    out->max_value = list_num(x, "max_value");
}

static SEXP summary_to_r(const rm_teos10_summary *c) {
    static const char *const names[] = {"count",     "failed",    "mean",      "m2",       "min_row",
                                        "min_value", "max_row",   "max_value", "variance"};
    const R_xlen_t n = 9;
    SEXP res = PROTECT(allocVector(VECSXP, n));
    SEXP nm = PROTECT(allocVector(STRSXP, n));
    const int has = c->count > 0U;
    const double v[9] = {(double)c->count,
                         (double)c->failed,
                         has ? c->mean : NA_REAL,
                         c->m2,
                         has ? (double)c->min_row : NA_REAL,
                         has ? c->min_value : NA_REAL,
                         has ? (double)c->max_row : NA_REAL,
                         has ? c->max_value : NA_REAL,
                         c->count > 1U ? c->m2 / ((double)c->count - 1.0) : NA_REAL};
    for (R_xlen_t i = 0; i < n; i++) {
        SET_VECTOR_ELT(res, i, ScalarReal(v[i]));
        SET_STRING_ELT(nm, i, mkChar(names[i]));
    }
    setAttrib(res, R_NamesSymbol, nm);
    UNPROTECT(2);
    return res;
}

static SEXP named_list(const char *const *names, R_xlen_t n) {
    SEXP res = PROTECT(allocVector(VECSXP, n));
    SEXP nm = PROTECT(allocVector(STRSXP, n));
    for (R_xlen_t i = 0; i < n; i++) {
        SET_STRING_ELT(nm, i, mkChar(names[i]));
    }
    setAttrib(res, R_NamesSymbol, nm);
    UNPROTECT(2);
    return res;
}

static void stats_from_r(SEXP x, rm_teos10_bulk_stats *s) {
    memset(s, 0, sizeof *s);
    s->size = rm_teos10_bulk_stats_size();
    s->first_row = list_u64(x, "first_row");
    summary_from_r(list_get(x, "summary"), &s->summary);
    SEXP lim = list_get(x, "limits");
    const R_xlen_t nl = xlength(list_get(lim, "limit"));
    if (nl > 0) {
        rm_teos10_limit *l = (rm_teos10_limit *)R_alloc((size_t)nl, sizeof *l);
        SEXP lv = PROTECT(coerceVector(list_get(lim, "limit"), REALSXP));
        SEXP bv = PROTECT(coerceVector(list_get(lim, "below"), REALSXP));
        SEXP av = PROTECT(coerceVector(list_get(lim, "at_or_above"), REALSXP));
        if (xlength(bv) != nl || xlength(av) != nl) {
            error("statistics: the limit fields differ in length");
        }
        for (R_xlen_t i = 0; i < nl; i++) {
            l[i].limit = REAL(lv)[i];
            l[i].below = (uint64_t)REAL(bv)[i];
            l[i].at_or_above = (uint64_t)REAL(av)[i];
        }
        UNPROTECT(3);
        s->limits = l;
        s->n_limits = (size_t)nl;
    }
    SEXP h = list_get(x, "histogram");
    if (h != R_NilValue) {
        SEXP cv = PROTECT(coerceVector(list_get(h, "counts"), REALSXP));
        const R_xlen_t bins = xlength(cv);
        uint64_t *c = (uint64_t *)R_alloc((size_t)(bins > 0 ? bins : 1), sizeof *c);
        for (R_xlen_t i = 0; i < bins; i++) {
            c[i] = (uint64_t)REAL(cv)[i];
        }
        UNPROTECT(1);
        s->hist_low = list_num(h, "low");
        s->hist_high = list_num(h, "high");
        s->hist_counts = c;
        s->hist_bins = (size_t)bins;
        s->hist_below = list_u64(h, "below");
        s->hist_above = list_u64(h, "above");
    }
    SEXP ids = list_get(x, "group_ids");
    SEXP groups = list_get(x, "groups");
    if (groups != R_NilValue) {
        const R_xlen_t ng = xlength(groups);
        rm_teos10_summary *g = (rm_teos10_summary *)R_alloc((size_t)(ng > 0 ? ng : 1), sizeof *g);
        for (R_xlen_t i = 0; i < ng; i++) {
            summary_from_r(VECTOR_ELT(groups, i), &g[i]);
        }
        s->groups = g;
        s->n_groups = (size_t)ng;
    }
    if (ids != R_NilValue) {
        SEXP iv = PROTECT(coerceVector(ids, INTSXP));
        const R_xlen_t ni = xlength(iv);
        uint32_t *u = (uint32_t *)R_alloc((size_t)(ni > 0 ? ni : 1), sizeof *u);
        for (R_xlen_t i = 0; i < ni; i++) {
            if (INTEGER(iv)[i] == NA_INTEGER || INTEGER(iv)[i] < 0) {
                error("statistics: a group number is not 0 or more");
            }
            u[i] = (uint32_t)INTEGER(iv)[i];
        }
        UNPROTECT(1);
        s->group_ids = u;
        s->n_group_ids = (size_t)ni;
    }
}

/* The statistics structure as an R list; the group numbers are those of `like`. */
static SEXP stats_to_r(const rm_teos10_bulk_stats *s, SEXP like) {
    static const char *const names[] = {"first_row", "summary",   "limits",
                                        "histogram", "group_ids", "groups"};
    SEXP res = PROTECT(named_list(names, 6));
    SET_VECTOR_ELT(res, 0, ScalarReal((double)s->first_row));
    SET_VECTOR_ELT(res, 1, summary_to_r(&s->summary));
    static const char *const lnames[] = {"limit", "below", "at_or_above"};
    SEXP lim = PROTECT(named_list(lnames, 3));
    for (R_xlen_t k = 0; k < 3; k++) {
        SET_VECTOR_ELT(lim, k, allocVector(REALSXP, (R_xlen_t)s->n_limits));
    }
    for (size_t i = 0; i < s->n_limits; i++) {
        REAL(VECTOR_ELT(lim, 0))[i] = s->limits[i].limit;
        REAL(VECTOR_ELT(lim, 1))[i] = (double)s->limits[i].below;
        REAL(VECTOR_ELT(lim, 2))[i] = (double)s->limits[i].at_or_above;
    }
    SET_VECTOR_ELT(res, 2, lim);
    UNPROTECT(1);
    if (s->hist_counts != NULL) {
        static const char *const hnames[] = {"low", "high", "counts", "below", "above"};
        SEXP h = PROTECT(named_list(hnames, 5));
        SET_VECTOR_ELT(h, 0, ScalarReal(s->hist_low));
        SET_VECTOR_ELT(h, 1, ScalarReal(s->hist_high));
        SEXP counts = allocVector(REALSXP, (R_xlen_t)s->hist_bins);
        SET_VECTOR_ELT(h, 2, counts);
        for (size_t i = 0; i < s->hist_bins; i++) {
            REAL(counts)[i] = (double)s->hist_counts[i];
        }
        SET_VECTOR_ELT(h, 3, ScalarReal((double)s->hist_below));
        SET_VECTOR_ELT(h, 4, ScalarReal((double)s->hist_above));
        SET_VECTOR_ELT(res, 3, h);
        UNPROTECT(1);
    }
    SET_VECTOR_ELT(res, 4, list_get(like, "group_ids"));
    if (s->groups != NULL) {
        SEXP g = PROTECT(allocVector(VECSXP, (R_xlen_t)s->n_groups));
        for (size_t i = 0; i < s->n_groups; i++) {
            SET_VECTOR_ELT(g, (R_xlen_t)i, summary_to_r(&s->groups[i]));
        }
        SET_VECTOR_ELT(res, 5, g);
        UNPROTECT(1);
    }
    UNPROTECT(1);
    return res;
}

static void stats_error(int32_t code) {
    if (code == 10) {
        error("the statistics structure has an unknown size");
    }
    if (code == 11) {
        error("the statistics parts do not match (limits, histogram or number of groups)");
    }
    if (code == 12) {
        error("bad histogram (edges, bins) or a group number out of range");
    }
    error("bulk call failed with code %d", (int)code);
}

/* Bulk call: one C call for a whole column. `cols` is a list of numeric vectors; a vector of
   length 1 is used for every row. `stats` is NULL or the statistics list that this call
   continues. The result is list(values, status), with the new statistics as a third element
   when `stats` is given; a failed row is NA. */
SEXP teos10_bulk(SEXP name, SEXP cols, SEXP stats) {
    if (!isString(name) || length(name) != 1 || TYPEOF(cols) != VECSXP) {
        error("bulk call: a function name and a list of columns are needed");
    }
    const int64_t id = rm_teos10_bulk_function_id(CHAR(STRING_ELT(name, 0)));
    if (id < 0) {
        error("unknown bulk function: %s", CHAR(STRING_ELT(name, 0)));
    }
    const size_t nin = (size_t)length(cols);
    if ((size_t)rm_teos10_bulk_input_count((uint32_t)id) != nin || nin > MAXIN) {
        error("wrong number of input columns");
    }
    R_xlen_t rows = 1;
    for (size_t k = 0; k < nin; k++) {
        const R_xlen_t len = xlength(VECTOR_ELT(cols, (R_xlen_t)k));
        if (len != 1) {
            if (rows != 1 && len != rows) {
                error("columns have different lengths");
            }
            rows = len;
        }
    }
    for (size_t k = 0; k < nin; k++) {
        if (xlength(VECTOR_ELT(cols, (R_xlen_t)k)) == 0) {
            rows = 0;
        }
    }
    const double *in[MAXIN] = {NULL};
    for (size_t k = 0; k < nin; k++) {
        SEXP col = PROTECT(coerceVector(VECTOR_ELT(cols, (R_xlen_t)k), REALSXP));
        if (xlength(col) == rows) {
            in[k] = REAL(col);
        } else {
            double *wide = (double *)R_alloc((size_t)rows, sizeof(double));
            for (R_xlen_t i = 0; i < rows; i++) {
                wide[i] = REAL(col)[0];
            }
            in[k] = wide;
        }
        UNPROTECT(1);
    }
    rm_teos10_bulk_stats acc;
    const int with_stats = stats != R_NilValue;
    if (with_stats) {
        stats_from_r(stats, &acc);
    }
    SEXP values = PROTECT(allocVector(REALSXP, rows));
    SEXP status = PROTECT(allocVector(INTSXP, rows));
    double *out[1] = {REAL(values)};
    const int32_t code = rm_teos10_bulk_call_stats((uint32_t)id, (size_t)rows, in, nin, out, 1,
                                                   (int32_t *)INTEGER(status),
                                                   with_stats ? &acc : NULL);
    if (code != 0) {
        stats_error(code);
    }
    for (R_xlen_t i = 0; i < rows; i++) {
        if (INTEGER(status)[i] != 0) {
            REAL(values)[i] = NA_REAL;
        }
    }
    SEXP res = PROTECT(allocVector(VECSXP, with_stats ? 3 : 2));
    SET_VECTOR_ELT(res, 0, values);
    SET_VECTOR_ELT(res, 1, status);
    if (with_stats) {
        SET_VECTOR_ELT(res, 2, stats_to_r(&acc, stats));
    }
    UNPROTECT(3);
    return res;
}

/* Bulk metadata and standalone summary helpers. */
SEXP teos10_bulk_output_count(SEXP name) {
    const int64_t id = rm_teos10_bulk_function_id(CHAR(STRING_ELT(name, 0)));
    return ScalarInteger(id < 0 ? -1 : rm_teos10_bulk_output_count((uint32_t)id));
}

SEXP teos10_bulk_summary_merge(SEXP a, SEXP b) {
    rm_teos10_summary x;
    rm_teos10_summary y;
    summary_from_r(a, &x);
    summary_from_r(b, &y);
    const int32_t code = rm_teos10_bulk_summary_merge(&x, &y);
    if (code != 0) {
        stats_error(code);
    }
    return summary_to_r(&x);
}

/* Merge of two statistics lists in the C library: the result is `a` plus `b`. */
SEXP teos10_stats_merge(SEXP a, SEXP b) {
    rm_teos10_bulk_stats x;
    rm_teos10_bulk_stats y;
    stats_from_r(a, &x);
    stats_from_r(b, &y);
    const int32_t code = rm_teos10_bulk_stats_merge(&x, &y);
    if (code != 0) {
        stats_error(code);
    }
    return stats_to_r(&x, a);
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
    {"teos10_propagate", (DL_FUNC)&teos10_propagate, 6},
    {"teos10_bulk", (DL_FUNC)&teos10_bulk, 3},
    {"teos10_stats_merge", (DL_FUNC)&teos10_stats_merge, 2},
    {"teos10_bulk_output_count", (DL_FUNC)&teos10_bulk_output_count, 1},
    {"teos10_bulk_summary_merge", (DL_FUNC)&teos10_bulk_summary_merge, 2},
    {"teos10_version", (DL_FUNC)&teos10_version, 0},
    {"teos10_kind_name", (DL_FUNC)&teos10_kind_name, 1},
    {NULL, NULL, 0},
};

void R_init_ricemathteos10(DllInfo *info) {
    R_registerRoutines(info, NULL, CALLS, NULL, NULL);
    R_useDynamicSymbols(info, FALSE);
}
