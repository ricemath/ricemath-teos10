/* MEX gateway of ricemath.teos10: one translation unit over the C library.
 * Call: ricemath_teos10_mex(name, is_single, arg1, ...), or the commands 'version', 'functions'.
 * Copyright (c) 2026 Kevin J. Rice
 */
#include "mex.h"

#include <stdio.h>
#include <string.h>

#include "ricemath_teos10_mex_table.h"

enum { RM_MAX_IN = 8, RM_NAME_LEN = 64, RM_MSG_LEN = 256 };

static const rm_entry *find_entry(const char *name) {
    for (size_t k = 0; k < RM_TABLE_LEN; k++) {
        if (strcmp(rm_table[k].name, name) == 0) {
            return &rm_table[k];
        }
    }
    return NULL;
}

static void fail_status(int32_t code, const rm_teos10_error_detail *detail, size_t element) {
    char id[RM_NAME_LEN];
    char msg[RM_MSG_LEN];
    (void)snprintf(id, sizeof id, "ricemath:teos10:%s", rm_teos10_error_kind_name(code));
    (void)snprintf(msg, sizeof msg, "%s: %s (element %lu)", detail->field, detail->reason,
                   (unsigned long)element);
    mexErrMsgIdAndTxt(id, "%s", msg);
}

static int is_real_float(const mxArray *a) {
    return (mxIsDouble(a) || mxIsSingle(a)) && !mxIsComplex(a) && !mxIsSparse(a);
}

static int same_dims(const mxArray *a, const mxArray *b) {
    const mwSize nd = mxGetNumberOfDimensions(a);
    if (nd != mxGetNumberOfDimensions(b)) {
        return 0;
    }
    return memcmp(mxGetDimensions(a), mxGetDimensions(b), (size_t)nd * sizeof(mwSize)) == 0;
}

/* Return the argument that gives the output shape: the first non-scalar, else the first. */
static const mxArray *shape_of(const mxArray *args[], size_t n_in) {
    const mxArray *shape = args[0];
    for (size_t i = 0; i < n_in; i++) {
        if (!is_real_float(args[i])) {
            mexErrMsgIdAndTxt("ricemath:teos10:invalid_input", "argument %lu is not real",
                              (unsigned long)(i + 1U));
        }
        if (mxGetNumberOfElements(args[i]) != 1) {
            if (mxGetNumberOfElements(shape) != 1 && !same_dims(shape, args[i])) {
                mexErrMsgIdAndTxt("ricemath:teos10:invalid_input", "argument sizes differ");
            }
            shape = args[i];
        }
    }
    return shape;
}

static double element(const mxArray *a, size_t index) {
    const size_t k = mxGetNumberOfElements(a) == 1 ? 0 : index;
    if (mxIsSingle(a)) {
        const float *data = (const float *)mxGetData(a);
        return (double)data[k];
    }
    const double *data = (const double *)mxGetData(a);
    return data[k];
}

static void store(mxArray *out, size_t index, double value) {
    if (mxIsSingle(out)) {
        float *data = (float *)mxGetData(out);
        data[index] = (float)value;
    } else {
        double *data = (double *)mxGetData(out);
        data[index] = value;
    }
}

static void check_integers(const rm_entry *e, const double *in) {
    for (unsigned i = 0; i < e->n_in; i++) {
        if (((e->uint_mask >> i) & 1U) != 0U && !(in[i] >= 0.0 && in[i] < 4294967296.0 &&
                                                   in[i] == (double)(unsigned long)in[i])) {
            mexErrMsgIdAndTxt("ricemath:teos10:invalid_input",
                              "argument %u is not an integer in 0..2^32-1", i + 1U);
        }
    }
}

static void run_function(const rm_entry *e, int nlhs, mxArray *plhs[], int nrhs,
                         const mxArray *prhs[]) {
    const size_t n_in = e->n_in;
    if (n_in == 0U || n_in > RM_MAX_IN || (size_t)nrhs != n_in + 2U ||
        (unsigned)nlhs > e->n_out) {
        mexErrMsgIdAndTxt("ricemath:teos10:usage", "%s takes %lu inputs and gives %u outputs",
                          e->name, (unsigned long)n_in, e->n_out);
    }
    if (!mxIsLogicalScalar(prhs[1])) {
        mexErrMsgIdAndTxt("ricemath:teos10:usage", "precision must be a logical scalar");
    }
    const mxArray *args[RM_MAX_IN] = {prhs[2]};
    for (size_t i = 0; i < n_in; i++) {
        args[i] = prhs[i + 2U];
    }
    const mxArray *shape = shape_of(args, n_in);
    const int single = mxIsLogicalScalarTrue(prhs[1]);
    const size_t used = nlhs > 1 ? (size_t)nlhs : 1U;
    for (size_t k = 0; k < used; k++) {
        plhs[k] = mxCreateNumericArray(mxGetNumberOfDimensions(shape), mxGetDimensions(shape),
                                       single ? mxSINGLE_CLASS : mxDOUBLE_CLASS, mxREAL);
    }
    const rm_thunk call = single ? e->f32 : e->f64;
    const size_t count = mxGetNumberOfElements(shape);
    for (size_t j = 0; j < count; j++) {
        double in[RM_MAX_IN] = {0.0};
        double out[RM_MAX_IN];
        rm_teos10_error_detail detail;
        (void)memset(&detail, 0, sizeof detail);
        for (size_t i = 0; i < n_in; i++) {
            in[i] = element(args[i], j);
        }
        check_integers(e, in);
        const int32_t code = call(in, out, &detail);
        if (code != 0) {
            fail_status(code, &detail, j + 1U);
        }
        for (size_t k = 0; k < used; k++) {
            store(plhs[k], j, out[k]);
        }
    }
}

static void list_functions(mxArray *plhs[]) {
    plhs[0] = mxCreateCellMatrix(RM_TABLE_LEN, 1);
    for (size_t k = 0; k < RM_TABLE_LEN; k++) {
        mxSetCell(plhs[0], (mwIndex)k, mxCreateString(rm_table[k].name));
    }
}

void mexFunction(int nlhs, mxArray *plhs[], int nrhs, const mxArray *prhs[]) {
    if (nrhs < 1 || !mxIsChar(prhs[0])) {
        mexErrMsgIdAndTxt("ricemath:teos10:usage", "the first argument is the function name");
    }
    char name[RM_NAME_LEN];
    if (mxGetString(prhs[0], name, sizeof name) != 0 || nlhs > 1) {
        mexErrMsgIdAndTxt("ricemath:teos10:usage", "invalid name or output count");
    }
    if ((strcmp(name, "version") == 0 || strcmp(name, "functions") == 0) && nrhs != 1) {
        mexErrMsgIdAndTxt("ricemath:teos10:usage", "commands take no arguments");
    }
    if (strcmp(name, "version") == 0) {
        plhs[0] = mxCreateString(rm_teos10_version());
    } else if (strcmp(name, "functions") == 0) {
        list_functions(plhs);
    } else {
        const rm_entry *e = find_entry(name);
        if (e != NULL) {
            run_function(e, nlhs, plhs, nrhs, prhs);
        } else {
            mexErrMsgIdAndTxt("ricemath:teos10:unknown_function", "unknown function %s", name);
        }
    }
}
