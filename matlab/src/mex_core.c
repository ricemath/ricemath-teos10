/* TEOS-10 MEX gateway. Copyright (c) 2026 Kevin J. Rice */
#include "mex.h"
#include <stdio.h>
#include <string.h>
#include "ricemath_teos10_mex_table.h"
#include "ricemath_teos10_bulk.h"
enum { RM_MAX_IN = 8, RM_MAX_OUT = 3, RM_NAME_LEN = 64 };
static const rm_entry *find_entry(const char *name) {
    for (size_t k = 0; k < RM_TABLE_LEN; k++) {
        if (strcmp(rm_table[k].name, name) == 0) {
            return &rm_table[k];
        }
    }
    return NULL;
}
/* Return full C detail; the MATLAB helper owns the public error forms. */
static mxArray *status_detail(int32_t code, const rm_teos10_error_detail *d) {
    const char *fields[] = {"status", "kind_name", "field", "reason"};
    mxArray *result = mxCreateStructMatrix(1, 1, 4, fields);
    mxSetField(result, 0, "status", mxCreateDoubleScalar((double)code));
    mxSetField(result, 0, "kind_name", mxCreateString(rm_teos10_error_kind_name(code)));
    mxSetField(result, 0, "field", mxCreateString(d->field));
    mxSetField(result, 0, "reason", mxCreateString(d->reason));
    const char *names[] = {"expected", "found", "index", "expected_value", "found_value"};
    const uint64_t counts[] = {d->expected, d->found, d->index};
    for (unsigned i = 0; i < 5U; i++) {
        if ((d->set & (1U << i)) != 0U) {
            mxArray *value;
            if (i < 3U) {
                value = mxCreateNumericMatrix(1, 1, mxUINT64_CLASS, mxREAL);
                *(uint64_t *)mxGetData(value) = counts[i];
            } else {
                value = mxCreateDoubleScalar(i == 3U ? d->expected_value : d->found_value);
            }
            const int field = mxAddField(result, names[i]);
            mxSetFieldByNumber(result, 0, field, value);
        }
    }
    return result;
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
        if (!(mxIsDouble(args[i]) || mxIsSingle(args[i])) ||
            mxIsComplex(args[i]) || mxIsSparse(args[i])) {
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
/* The number of array results, never more than the local buffers hold. */
static unsigned output_count(const rm_entry *e) {
    return e->n_out < (unsigned)RM_MAX_OUT ? e->n_out : (unsigned)RM_MAX_OUT;
}
/* Return the requested arrays, always the first, and free the others. */
static void give_outputs(unsigned n_out, int nlhs, mxArray *plhs[], mxArray *results[]) {
    for (unsigned i = 0; i < n_out; i++) {
        if (i == 0U || i < (unsigned)nlhs) {
            plhs[i] = results[i];
        } else {
            mxDestroyArray(results[i]);
        }
    }
}
/* Replace every array output with an empty one and return the C error detail. */
static void fail_outputs(const rm_entry *e, int nlhs, mxArray *plhs[], mxArray *out[],
                         int32_t code, const rm_teos10_error_detail *detail) {
    for (unsigned i = 0; i < output_count(e); i++) {
        mxDestroyArray(out[i]);
        out[i] = mxCreateDoubleMatrix(0, 0, mxREAL);
    }
    give_outputs(output_count(e), nlhs, plhs, out);
    if ((unsigned)nlhs > e->n_out) {
        mxDestroyArray(plhs[e->n_out]);
        plhs[e->n_out] = status_detail(code, detail);
    }
}
/* Uncertain path: a scalar struct with value and std_dev stands for a measured number. */
static int is_plain_number(const mxArray *a) {
    return (mxIsDouble(a) || mxIsSingle(a)) && !mxIsComplex(a) && !mxIsSparse(a);
}
static int any_struct(const mxArray *args[], size_t n_in) {
    for (size_t i = 0; i < n_in; i++) {
        if (!is_plain_number(args[i]) && mxIsStruct(args[i])) {
            return 1;
        }
    }
    return 0;
}
static double scalar_field(const mxArray *s, const char *field, unsigned position) {
    const mxArray *f = mxGetField(s, 0, field);
    if (f == NULL || !is_plain_number(f) || mxGetNumberOfElements(f) != 1U) {
        mexErrMsgIdAndTxt("ricemath:teos10:invalid_input",
                          "argument %u: field %s must be a real scalar", position, field);
    }
    return element(f, 0);
}
static void read_uncertain_args(const rm_entry *e, const mxArray *args[], double *in, double *sd) {
    for (unsigned i = 0; i < e->n_in; i++) {
        const unsigned position = i + 1U;
        const int order = ((e->uint_mask >> i) & 1U) != 0U;
        if (mxIsStruct(args[i])) {
            if (order || mxGetNumberOfElements(args[i]) != 1U) {
                mexErrMsgIdAndTxt("ricemath:teos10:invalid_input",
                                  "argument %u: only a scalar struct is allowed for a real input; "
                                  "an array of structs is not supported", position);
            }
            in[i] = scalar_field(args[i], "value", position);
            sd[i] = scalar_field(args[i], "std_dev", position);
        } else if (is_plain_number(args[i]) && mxGetNumberOfElements(args[i]) == 1U) {
            in[i] = element(args[i], 0);
            sd[i] = 0.0;
        } else {
            mexErrMsgIdAndTxt("ricemath:teos10:invalid_input",
                              "argument %u must be a real scalar or a scalar struct "
                              "with value and std_dev when another input is a struct", position);
        }
    }
    check_integers(e, in);
}
static void raise_status(int32_t code, const rm_teos10_error_detail *d) {
    char id[96];
    const char *kind = rm_teos10_error_kind_name(code);
    (void)snprintf(id, sizeof id, "ricemath:teos10:%.60s", kind);
    if (strcmp(kind, "invalid_input") == 0) {
        mexErrMsgIdAndTxt(id, "invalid input %s: %s", d->field, d->reason);
    }
    mexErrMsgIdAndTxt(id, "%s: %s", kind, d->reason);
}
/* Name number k of a comma-separated list into buffer. */
static void output_name(const char *list, unsigned k, char *buffer, size_t size) {
    while (k > 0U && *list != '\0') {
        if (*list == ',') {
            k--;
        }
        list++;
    }
    size_t n = 0;
    while (list[n] != '\0' && list[n] != ',' && n + 1U < size) {
        buffer[n] = list[n];
        n++;
    }
    buffer[n] = '\0';
}
static const rm_pentry *find_pentry(const char *name) {
    for (size_t k = 0; k < RM_PTABLE_LEN; k++) {
        if (strcmp(rm_ptable[k].name, name) == 0) {
            return &rm_ptable[k];
        }
    }
    return NULL;
}
static mxArray *uncertain_result(unsigned n_real, double value, double std_dev, const double *grad,
                                 mxArray *unavailable) {
    const char *fields[] = {"value", "std_dev", "gradient", "unavailable"};
    mxArray *result = mxCreateStructMatrix(1, 1, 4, fields);
    mxArray *g = mxCreateDoubleMatrix(1, (mwSize)n_real, mxREAL);
    memcpy(mxGetPr(g), grad, (size_t)n_real * sizeof(double));
    mxSetField(result, 0, "value", mxCreateDoubleScalar(value));
    mxSetField(result, 0, "std_dev", mxCreateDoubleScalar(std_dev));
    mxSetField(result, 0, "gradient", g);
    mxSetField(result, 0, "unavailable", unavailable);
    return result;
}
/* Warn with the library identifier; an input limit names the input by its plain name. */
static void warn_near(const rm_pentry *pe, int32_t note) {
    const unsigned position = (unsigned)(note >> 8);
    if (position == 0U || position > pe->n_real) {
        mexWarnMsgIdAndTxt("ricemath:teos10:near_limit", "near_limit: a corner is near");
        return;
    }
    char name[RM_NAME_LEN];
    output_name(pe->inputs, position - 1U, name, sizeof name);
    mexWarnMsgIdAndTxt("ricemath:teos10:near_limit",
                       "near_limit: input %s is within 2 standard deviations of its limit", name);
}
static void run_uncertain(const rm_entry *e, const mxArray *args[], int nlhs, mxArray *plhs[]) {
    const rm_pentry *pe = find_pentry(e->name);
    if (pe == NULL) {
        mexErrMsgIdAndTxt("ricemath:teos10:invalid_input", "%s takes no uncertain input", e->name);
        return;
    }
    double in[RM_MAX_IN] = {0.0};
    double sd[RM_MAX_IN] = {0.0};
    double ov[RM_MAX_OUT] = {0.0};
    double os[RM_MAX_OUT] = {0.0};
    double grad[RM_MAX_OUT * RM_MAX_IN] = {0.0};
    int32_t note[RM_MAX_OUT] = {0};
    rm_teos10_error_detail detail = {0};
    read_uncertain_args(e, args, in, sd);
    const int32_t code = pe->call(in, sd, ov, os, note, grad, &detail);
    if (code != 0) {
        raise_status(code, &detail);
    }
    const unsigned n_out = output_count(e);
    unsigned gone = 0;
    mxArray *results[RM_MAX_OUT] = {NULL};
    for (unsigned i = 0; i < n_out; i++) {
        mxArray *unavailable = mxCreateStructMatrix(1, 1, 0, NULL);
        if ((note[i] & 255) == RM_TEOS10_NOTE_UNAVAILABLE) {
            char name[RM_NAME_LEN];
            output_name(pe->outputs, i, name, sizeof name);
            mxAddField(unavailable, name);
            mxSetField(unavailable, 0, name, mxCreateString(rm_teos10_note_text(note[i])));
            gone++;
        } else if ((note[i] & 255) == RM_TEOS10_NOTE_NEAR_LIMIT) {
            warn_near(pe, note[i]);
        }
        results[i] = uncertain_result(pe->n_real, ov[i], os[i], &grad[(size_t)i * (size_t)pe->n_real], unavailable);
    }
    if (gone == n_out) {
        for (unsigned i = 0; i < n_out; i++) {
            mxDestroyArray(results[i]);
        }
        mexErrMsgIdAndTxt("ricemath:teos10:unavailable",
                          "unavailable: no output has a valid uncertainty (jump)");
    }
    give_outputs(n_out, nlhs, plhs, results);
    if ((unsigned)nlhs > e->n_out) {
        plhs[e->n_out] = mxCreateDoubleMatrix(0, 0, mxREAL);
    }
}
static void run_function(const rm_entry *e, int nlhs, mxArray *plhs[], int nrhs,
                         const mxArray *prhs[]) {
    const size_t n_in = e->n_in;
    const unsigned n_out = output_count(e);
    if (n_in == 0U || n_in > RM_MAX_IN || (size_t)nrhs != n_in + 2U || e->n_out > RM_MAX_OUT ||
        (unsigned)nlhs > e->n_out + 1U) {
        mexErrMsgIdAndTxt("ricemath:teos10:usage", "%s takes %lu inputs and gives results and error",
                          e->name, (unsigned long)n_in);
    }
    if (!mxIsLogicalScalar(prhs[1])) {
        mexErrMsgIdAndTxt("ricemath:teos10:usage", "precision must be a logical scalar");
    }
    const mxArray *args[RM_MAX_IN] = {prhs[2]};
    for (size_t i = 0; i < n_in; i++) {
        args[i] = prhs[i + 2U];
    }
    if (any_struct(args, n_in)) {
        run_uncertain(e, args, nlhs, plhs);
        return;
    }
    const mxArray *shape = shape_of(args, n_in);
    const int single = mxIsLogicalScalarTrue(prhs[1]);
    mxArray *results[RM_MAX_OUT] = {NULL};
    for (unsigned i = 0; i < n_out; i++) {
        results[i] = mxCreateNumericArray(mxGetNumberOfDimensions(shape), mxGetDimensions(shape),
                                          single ? mxSINGLE_CLASS : mxDOUBLE_CLASS, mxREAL);
    }
    const rm_thunk call = single ? e->f32 : e->f64;
    if ((unsigned)nlhs > e->n_out) { plhs[e->n_out] = mxCreateDoubleMatrix(0, 0, mxREAL); }
    const size_t count = mxGetNumberOfElements(shape);
    for (size_t j = 0; j < count; j++) {
        double in[RM_MAX_IN] = {0.0};
        double out[RM_MAX_OUT] = {0.0};
        rm_teos10_error_detail detail = {0};
        for (size_t i = 0; i < n_in; i++) {
            in[i] = element(args[i], j);
        }
        check_integers(e, in);
        const int32_t code = call(in, out, &detail);
        if (code != 0) {
            fail_outputs(e, nlhs, plhs, results, code, &detail);
            return;
        }
        for (unsigned i = 0; i < n_out; i++) {
            store(results[i], j, out[i]);
        }
    }
    give_outputs(n_out, nlhs, plhs, results);
}
static const rm_profile_entry *find_profile(const char *name) {
    for (size_t k = 0; k < RM_PROFILE_LEN; k++) {
        if (strcmp(rm_profiles[k].name, name) == 0) {
            return &rm_profiles[k];
        }
    }
    return NULL;
}
static size_t profile_length(const rm_profile_entry *e, const mxArray *args[]) {
    const size_t n = mxGetNumberOfElements(args[0]);
    for (unsigned i = 0; i < e->n_in; i++) {
        const mxArray *a = args[i];
        if (!(mxIsDouble(a) || mxIsSingle(a)) || mxIsComplex(a) || mxIsSparse(a) ||
            mxGetNumberOfDimensions(a) != 2 ||
            (i < 3U && (n < 2U || mxGetNumberOfElements(a) != n ||
                         (mxGetM(a) != 1U && mxGetN(a) != 1U))) ||
            (i == 3U && mxGetNumberOfElements(a) != 1U)) {
            mexErrMsgIdAndTxt("ricemath:teos10:invalid_input",
                              "profiles require equal real vectors of length >= 2 and a scalar fourth input");
        }
    }
    return n;
}
static void run_profile(const rm_profile_entry *e, int nlhs, mxArray *plhs[], int nrhs,
                        const mxArray *prhs[]) {
    if ((unsigned)nrhs != e->n_in + 2U || (unsigned)nlhs > e->n_out + 1U ||
        !mxIsLogicalScalar(prhs[1])) {
        mexErrMsgIdAndTxt("ricemath:teos10:usage", "invalid profile argument or output count");
    }
    const mxArray **args = prhs + 2;
    const size_t n = profile_length(e, args);
    const int single = mxIsLogicalScalarTrue(prhs[1]);
    const mxClassID kind = single ? mxSINGLE_CLASS : mxDOUBLE_CLASS;
    mxArray *inputs[3] = {NULL};
    mxArray *outputs[3] = {NULL};
    const void *in[3] = {NULL};
    void *out[3] = {NULL};
    for (unsigned i = 0; i < 3U; i++) {
        inputs[i] = mxCreateNumericMatrix((mwSize)n, 1, kind, mxREAL);
        for (size_t j = 0; j < n; j++) {
            store(inputs[i], j, element(args[i], j));
        }
        in[i] = mxGetData(inputs[i]);
    }
    for (unsigned i = 0; i < e->n_out; i++) {
        outputs[i] = mxCreateNumericMatrix((mwSize)(n - e->trim), 1, kind, mxREAL);
        out[i] = mxGetData(outputs[i]);
    }
    const double extra = e->n_in == 4U ? element(args[3], 0) : 0.0;
    rm_teos10_error_detail detail = {0};
    const rm_profile_thunk call = single ? e->f32 : e->f64;
    const int32_t code = call(in, n, extra, out, &detail);
    for (unsigned i = 0; i < 3U; i++) {
        mxDestroyArray(inputs[i]);
    }
    for (unsigned i = 0; i < e->n_out; i++) {
        if (i >= (unsigned)nlhs && i != 0U) {
            mxDestroyArray(outputs[i]);
            continue;
        }
        plhs[i] = outputs[i];
        if (code != 0) {
            mxDestroyArray(plhs[i]);
            plhs[i] = mxCreateDoubleMatrix(0, 0, mxREAL);
        }
    }
    if ((unsigned)nlhs > e->n_out) {
        plhs[e->n_out] = code == 0 ? mxCreateDoubleMatrix(0, 0, mxREAL) :
                                   status_detail(code, &detail);
    }
}
static void list_functions(mxArray *plhs[]) {
    plhs[0] = mxCreateCellMatrix(RM_TABLE_LEN + RM_PROFILE_LEN, 1);
    for (size_t k = 0; k < RM_TABLE_LEN; k++) {
        mxSetCell(plhs[0], (mwIndex)k, mxCreateString(rm_table[k].name));
    }
    for (size_t k = 0; k < RM_PROFILE_LEN; k++) {
        mxSetCell(plhs[0], (mwIndex)(RM_TABLE_LEN + k), mxCreateString(rm_profiles[k].name));
    }
}
/* Bulk call: [values, status] = mex('bulk', name, in1, ..., inN). One C call for the whole
   column; an input with one element is used for every row. A bad row is NaN with its code. */
static double *column_of(const mxArray *a, size_t rows, size_t arg) {
    if (!mxIsDouble(a) || mxIsComplex(a) || mxIsSparse(a)) {
        mexErrMsgIdAndTxt("ricemath:teos10:invalid_input", "argument %lu is not real double",
                          (unsigned long)arg);
    }
    const size_t n = mxGetNumberOfElements(a);
    if (n != rows && n != 1U) {
        mexErrMsgIdAndTxt("ricemath:teos10:invalid_input", "argument sizes differ");
    }
    double *wide = (double *)mxMalloc(rows * sizeof(double));
    const double *src = mxGetPr(a);
    for (size_t i = 0; i < rows; i++) {
        wide[i] = n == 1U ? src[0] : src[i];
    }
    return wide;
}
static void run_bulk(mxArray *plhs[], int nrhs, const mxArray *prhs[]) {
    char name[RM_NAME_LEN];
    if (mxGetString(prhs[1], name, sizeof name) != 0) {
        mexErrMsgIdAndTxt("ricemath:teos10:usage", "invalid function name");
    }
    const int64_t id = rm_teos10_bulk_function_id(name);
    const size_t n_in = (size_t)(nrhs - 2);
    if (id < 0 || (size_t)rm_teos10_bulk_input_count((uint32_t)id) != n_in || n_in > RM_MAX_IN) {
        mexErrMsgIdAndTxt("ricemath:teos10:unknown_function", "no bulk call %s with %lu inputs",
                          name, (unsigned long)n_in);
    }
    const mxArray *shape = prhs[2];
    for (size_t k = 0; k < n_in; k++) {
        if (mxGetNumberOfElements(prhs[2 + k]) != 1U) {
            shape = prhs[2 + k];
        }
    }
    const size_t rows = mxGetNumberOfElements(shape);
    double *in[RM_MAX_IN] = {NULL};
    const double *cin[RM_MAX_IN] = {NULL};
    for (size_t k = 0; k < n_in; k++) {
        in[k] = column_of(prhs[2 + k], rows, k + 1U);
        cin[k] = in[k];
    }
    plhs[0] = mxCreateNumericArray(mxGetNumberOfDimensions(shape), mxGetDimensions(shape),
                                   mxDOUBLE_CLASS, mxREAL);
    plhs[1] = mxCreateNumericArray(mxGetNumberOfDimensions(shape), mxGetDimensions(shape),
                                   mxINT32_CLASS, mxREAL);
    double *out[1] = {mxGetPr(plhs[0])};
    const int32_t code = rm_teos10_bulk_call((uint32_t)id, rows, cin, n_in, out, 1U,
                                             (int32_t *)mxGetData(plhs[1]));
    for (size_t k = 0; k < n_in; k++) {
        mxFree(in[k]);
    }
    if (code != 0) {
        mexErrMsgIdAndTxt("ricemath:teos10:bulk", "bulk call failed with code %d", (int)code);
    }
}
void mexFunction(int nlhs, mxArray *plhs[], int nrhs, const mxArray *prhs[]) {
    if (nrhs < 1 || !mxIsChar(prhs[0])) {
        mexErrMsgIdAndTxt("ricemath:teos10:usage", "the first argument is the function name");
    }
    char name[RM_NAME_LEN];
    if (mxGetString(prhs[0], name, sizeof name) != 0) {
        mexErrMsgIdAndTxt("ricemath:teos10:usage", "invalid name or output count");
    }
    if ((strcmp(name, "version") == 0 || strcmp(name, "functions") == 0) && (nrhs != 1 || nlhs > 1)) {
        mexErrMsgIdAndTxt("ricemath:teos10:usage", "commands take no arguments");
    }
    if (strcmp(name, "bulk") == 0 && nrhs >= 3 && mxIsChar(prhs[1])) {
        run_bulk(plhs, nrhs, prhs);
    } else if (strcmp(name, "version") == 0) {
        plhs[0] = mxCreateString(rm_teos10_version());
    } else if (strcmp(name, "functions") == 0) {
        list_functions(plhs);
    } else {
        const rm_entry *e = find_entry(name);
        const rm_profile_entry *profile = find_profile(name);
        if (profile != NULL) {
            run_profile(profile, nlhs, plhs, nrhs, prhs);
        } else if (e != NULL) {
            run_function(e, nlhs, plhs, nrhs, prhs);
        } else {
            mexErrMsgIdAndTxt("ricemath:teos10:unknown_function", "unknown function %s", name);
        }
    }
}
