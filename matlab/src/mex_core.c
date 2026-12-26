/* Copyright (c) 2026 Kevin J. Rice */
#include <stdlib.h>
#include <stdio.h>
#include <stdbool.h>
#include <stdint.h>
#include <string.h>
#include <math.h>
#include "mex.h"
#include "ricemath_quad.h"

typedef struct {
    const char *name;
    int arity;
    bool signed_input;
    mxArray *(*call)(double value, bool narrow);
} Entry;
static bool soft_errors = false;
static mxArray *soft_error = NULL;
static mxArray *empty_array(void)
{
    return mxCreateDoubleMatrix(0, 0, mxREAL);
}
static mxArray *u64_array(uint64_t value)
{
    mxArray *out = mxCreateNumericMatrix(1, 1, mxUINT64_CLASS, mxREAL);
    uint64_t *data = mxGetData(out);
    *data = value;
    return out;
}
static mxArray *set_u64(uint32_t set, uint32_t bit, uint64_t value)
{
    return (set & bit) != 0U ? u64_array(value) : empty_array();
}
static mxArray *set_real(uint32_t set, uint32_t bit, double value)
{
    return (set & bit) != 0U ? mxCreateDoubleScalar(value) : empty_array();
}
static void keep_error(int32_t code, const rm_quad_error_detail *d)
{
    const char *fields[] = {"status", "kind_name", "message", "expected", "found", "index",
                            "expected_value", "found_value", "field", "reason"};
    char message[256];
    rm_quad_error_detail none;
    (void)memset(&none, 0, sizeof(none));
    if (d == NULL) {
        d = &none;
    }
    soft_error = mxCreateStructMatrix(1, 1, 10, fields);
    (void)snprintf(message, sizeof(message), "C status %d: %s", (int)code,
                   rm_quad_error_kind_name(code));
    mxSetField(soft_error, 0, "status", mxCreateDoubleScalar((double)code));
    mxSetField(soft_error, 0, "kind_name", mxCreateString(rm_quad_error_kind_name(code)));
    mxSetField(soft_error, 0, "message", mxCreateString(message));
    mxSetField(soft_error, 0, "expected", set_u64(d->set, RM_QUAD_DETAIL_EXPECTED, d->expected));
    mxSetField(soft_error, 0, "found", set_u64(d->set, RM_QUAD_DETAIL_FOUND, d->found));
    mxSetField(soft_error, 0, "index", set_u64(d->set, RM_QUAD_DETAIL_INDEX, d->index));
    mxSetField(soft_error, 0, "expected_value",
               set_real(d->set, RM_QUAD_DETAIL_EXPECTED_VALUE, d->expected_value));
    mxSetField(soft_error, 0, "found_value",
               set_real(d->set, RM_QUAD_DETAIL_FOUND_VALUE, d->found_value));
    mxSetField(soft_error, 0, "field", mxCreateString(d->field));
    mxSetField(soft_error, 0, "reason", mxCreateString(d->reason));
}
static void invalid(const char *reason)
{
    mexErrMsgIdAndTxt("ricemath:quad:invalid_input", "%s", reason);
    abort();
}
static void check_code(int32_t code)
{
    if (code != 0 && soft_errors) {
        keep_error(code, NULL);
    } else if (code != 0) {
        char identifier[96];
        (void)snprintf(identifier, sizeof(identifier), "ricemath:quad:%s",
                      rm_quad_error_kind_name(code));
        mexErrMsgIdAndTxt(identifier, "C status %d: %s", (int)code,
                          rm_quad_error_kind_name(code));
    }
}
static mxArray *number_array(double value, bool narrow)
{
    mxArray *out = mxCreateNumericMatrix(1, 1, narrow ? mxSINGLE_CLASS : mxDOUBLE_CLASS, mxREAL);
    if (narrow) {
        float *data = mxGetData(out);
        *data = (float)value;
    } else {
        *mxGetPr(out) = value;
    }
    return out;
}
static mxArray *options_array(double epsabs, double epsrel, uint32_t budget, bool narrow)
{
    const char *fields[] = {"epsabs", "epsrel", "max_evaluations"};
    mxArray *out = mxCreateStructMatrix(1, 1, 3, fields);
    mxArray *count = mxCreateNumericMatrix(1, 1, mxUINT32_CLASS, mxREAL);
    uint32_t *data = mxGetData(count);
    *data = budget;
    mxSetField(out, 0, "epsabs", number_array(epsabs, narrow));
    mxSetField(out, 0, "epsrel", number_array(epsrel, narrow));
    mxSetField(out, 0, "max_evaluations", count);
    return out;
}

typedef struct {
    const char *name;
    int arity;
    mxArray *(*call)(const mxArray *const *a);
} Wide;
typedef struct {
    mxArray *handle;
} Callback;
typedef struct {
    const double *data;
    size_t length;
} Slice;

static double input_value(const mxArray *input, mwIndex k, bool signed_input)
{
    const float *singles = mxGetData(input);
    const double value = mxIsSingle(input) ? (double)singles[k] : mxGetPr(input)[k];
    const double low = signed_input ? -2147483648.0 : 0.0;
    const double high = signed_input ? 2147483647.0 : 4294967295.0;
    if (!isfinite(value) || floor(value) != value || value < low || value > high) {
        invalid("expected an integer in the C argument range");
    }
    return value;
}
static void check_detail(int32_t code, rm_quad_error_detail *detail)
{
    detail->field[sizeof(detail->field) - 1U] = '\0';
    detail->reason[sizeof(detail->reason) - 1U] = '\0';
    if (code != 0 && soft_errors) {
        keep_error(code, detail);
    } else if (code != 0) {
        char identifier[96];
        (void)snprintf(identifier, sizeof(identifier), "ricemath:quad:%s",
                      rm_quad_error_kind_name(code));
        mexErrMsgIdAndTxt(identifier, "C status %d: %s: %s", (int)code,
                          rm_quad_error_kind_name(code), detail->reason);
    }
}
/* The guarded handle never errors, so no error crosses the C library. */
static double trampoline(double x, void *ctx)
{
    Callback *cb = ctx;
    mxArray *in[2];
    mxArray *out = NULL;
    double value = NAN;
    in[0] = cb->handle;
    in[1] = mxCreateDoubleScalar(x);
    if (mexCallMATLAB(1, &out, 2, in, "feval") == 0 && out != NULL) {
        if (mxIsDouble(out) && !mxIsComplex(out) && mxGetNumberOfElements(out) == 1) {
            value = mxGetScalar(out);
        }
        mxDestroyArray(out);
    }
    mxDestroyArray(in[1]);
    return value;
}
/* Point callback: the handle gets a column vector of n values; an error gives NaN. */
static double trampoline_n(const double *x, size_t n, void *ctx)
{
    Callback *cb = ctx;
    mxArray *in[2];
    mxArray *out = NULL;
    double value = NAN;
    in[0] = cb->handle;
    in[1] = mxCreateDoubleMatrix((mwSize)n, 1, mxREAL);
    (void)memcpy(mxGetPr(in[1]), x, n * sizeof(double));
    if (mexCallMATLAB(1, &out, 2, in, "feval") == 0 && out != NULL) {
        if (mxIsDouble(out) && !mxIsComplex(out) && mxGetNumberOfElements(out) == 1) {
            value = mxGetScalar(out);
        }
        mxDestroyArray(out);
    }
    mxDestroyArray(in[1]);
    return value;
}
static mxArray *callback_arg(const mxArray *input)
{
    if (!mxIsClass(input, "function_handle")) {
        invalid("expected a function handle");
    }
    return mxDuplicateArray(input);
}
static void release_callback(Callback *cb)
{
    if (cb->handle != NULL) {
        mxDestroyArray(cb->handle);
        cb->handle = NULL;
    }
}
static double real_arg(const mxArray *input)
{
    if (!mxIsDouble(input) || mxIsComplex(input) || mxIsSparse(input) ||
        mxGetNumberOfElements(input) != 1) {
        invalid("expected a real double scalar");
    }
    return mxGetScalar(input);
}
static uint32_t u32_arg(const mxArray *input)
{
    (void)real_arg(input);
    return (uint32_t)input_value(input, 0, false);
}
static Slice slice_arg(const mxArray *input)
{
    static const double empty[1] = {0.0};
    Slice out;
    if (!mxIsDouble(input) || mxIsComplex(input) || mxIsSparse(input)) {
        invalid("expected a real double vector");
    }
    out.length = mxGetNumberOfElements(input);
    out.data = out.length == 0 ? empty : mxGetPr(input);
    return out;
}
static void same_length(Slice first, Slice other)
{
    if (first.length != other.length) {
        mexErrMsgIdAndTxt("ricemath:quad:invalid_input", "%s", "vectors differ in length");
    }
}
static void square_length(Slice first, Slice other)
{
    if (first.length == 0 ? other.length != 0 : (other.length % first.length != 0 ||
                                                other.length / first.length != first.length)) {
        mexErrMsgIdAndTxt("ricemath:quad:invalid_input", "%s", "covariance must hold n*n values");
    }
}
static size_t size_arg(const mxArray *input)
{
    return (size_t)u32_arg(input);
}
static mxArray *vector_array(size_t length)
{
    return mxCreateNumericMatrix((mwSize)length, 1, mxDOUBLE_CLASS, mxREAL);
}
static double field_value(const mxArray *input, const char *field)
{
    const mxArray *item = mxGetField(input, 0, field);
    if (item == NULL || !mxIsNumeric(item) || mxIsComplex(item) || mxGetNumberOfElements(item) != 1) {
        invalid("options field must be a real scalar");
    }
    return mxGetScalar(item);
}
static rm_quad_options options_arg(const mxArray *input)
{
    rm_quad_options out;
    if (!mxIsStruct(input) || mxGetNumberOfElements(input) != 1) {
        invalid("expected an options struct");
    }
    out.epsabs = field_value(input, "epsabs");
    out.epsrel = field_value(input, "epsrel");
    out.max_evaluations = (uint32_t)field_value(input, "max_evaluations");
    return out;
}
static mxArray *u32_array(uint32_t value)
{
    mxArray *out = mxCreateNumericMatrix(1, 1, mxUINT32_CLASS, mxREAL);
    uint32_t *data = mxGetData(out);
    *data = value;
    return out;
}
static mxArray *out_rm_quad_integral(const rm_quad_integral *r)
{
    const char *fields[] = {"value", "abserr", "evaluations", "steps", "status"};
    mxArray *out = mxCreateStructMatrix(1, 1, 5, fields);
    mxSetField(out, 0, "value", number_array(r->value, false));
    mxSetField(out, 0, "abserr", number_array(r->abserr, false));
    mxSetField(out, 0, "evaluations", u32_array(r->evaluations));
    mxSetField(out, 0, "steps", u32_array(r->steps));
    mxSetField(out, 0, "status", number_array((double)r->status, false));
    return out;
}
static mxArray *out_rm_quad_rule(const rm_quad_rule *r)
{
    const char *fields[] = {"result", "abserr", "resabs", "resasc", "evaluations"};
    mxArray *out = mxCreateStructMatrix(1, 1, 5, fields);
    mxSetField(out, 0, "result", number_array(r->result, false));
    mxSetField(out, 0, "abserr", number_array(r->abserr, false));
    mxSetField(out, 0, "resabs", number_array(r->resabs, false));
    mxSetField(out, 0, "resasc", number_array(r->resasc, false));
    mxSetField(out, 0, "evaluations", u32_array(r->evaluations));
    return out;
}
static mxArray *out_rm_quad_uncertain(const rm_quad_uncertain *r)
{
    const char *fields[] = {"value", "uncertainty"};
    mxArray *out = mxCreateStructMatrix(1, 1, 2, fields);
    mxSetField(out, 0, "value", number_array(r->value, false));
    mxSetField(out, 0, "uncertainty", number_array(r->uncertainty, false));
    return out;
}
static mxArray *out_rm_quad_extrapolation(const rm_quad_extrapolation *r)
{
    const char *fields[] = {"value", "abserr"};
    mxArray *out = mxCreateStructMatrix(1, 1, 2, fields);
    mxSetField(out, 0, "value", number_array(r->value, false));
    mxSetField(out, 0, "abserr", number_array(r->abserr, false));
    return out;
}

#include "ricemath_quad_mex_table.h"
static const Entry *lookup(const mxArray *input)
{
    char name[96];
    if (!mxIsChar(input) || mxGetString(input, name, sizeof(name)) != 0) {
        invalid("expected a function name");
    }
    for (size_t k = 0; k < sizeof(entries) / sizeof(entries[0]); ++k) {
        if (strcmp(entries[k].name, name) == 0) {
            return &entries[k];
        }
    }
    invalid("unknown function");
    return NULL;
}
static void store_number(const mxArray *out, mwIndex k, const mxArray *item, bool narrow)
{
    if (narrow) {
        float *data = mxGetData(out);
        const float *source = mxGetData(item);
        data[k] = *source;
    } else {
        mxGetPr(out)[k] = mxGetScalar(item);
    }
}
static mxArray *evaluate(const Entry *entry, const mxArray *input)
{
    const bool narrow = mxIsSingle(input);
    const mwSize count = (mwSize)mxGetNumberOfElements(input);
    const mwSize dimensions = mxGetNumberOfDimensions(input);
    const mwSize *shape = mxGetDimensions(input);
    const bool text = strstr(entry->name, "name") != NULL;
    mxArray *out;
    if (mxIsComplex(input) || mxIsSparse(input) || (!narrow && !mxIsDouble(input))) {
        invalid("expected a real full single or double array");
    }
    out = text ? mxCreateCellArray(dimensions, shape) :
        mxCreateNumericArray(dimensions, shape, narrow ? mxSINGLE_CLASS : mxDOUBLE_CLASS, mxREAL);
    for (mwIndex k = 0; k < count; ++k) {
        mxArray *item = entry->call(input_value(input, k, entry->signed_input), narrow);
        if (text) {
            if (count == 1) {
                mxDestroyArray(out);
                return item;
            }
            mxSetCell(out, k, item);
        } else {
            store_number(out, k, item, narrow);
            mxDestroyArray(item);
        }
    }
    return out;
}

static const Wide *find_wide(const char *name)
{
    for (size_t k = 0; k < sizeof(wide_entries) / sizeof(wide_entries[0]); ++k) {
        if (strcmp(wide_entries[k].name, name) == 0) {
            return &wide_entries[k];
        }
    }
    return NULL;
}

static mxArray *list_functions(void)
{
    const size_t count = sizeof(entries) / sizeof(entries[0]);
    const size_t total = count + sizeof(wide_entries) / sizeof(wide_entries[0]);
    mxArray *out = mxCreateCellMatrix(1, (mwSize)total);
    for (size_t k = 0; k < total; ++k) {
        const char *label = k < count ? entries[k].name : wide_entries[k - count].name;
        mxSetCell(out, (mwIndex)k, mxCreateString(label));
    }
    return out;
}

static mxArray *run_command(const char *command, int nrhs, const mxArray *prhs[])
{
    const Wide *wide = find_wide(command);
    if (strcmp(command, "functions") == 0 && nrhs == 1) {
        return list_functions();
    }
    if (wide != NULL) {
        if (nrhs != wide->arity + 1) {
            invalid("incorrect number of arguments");
        }
        return wide->call(&prhs[1]);
    }
    const Entry *entry = lookup(prhs[0]);
    if (nrhs != entry->arity + 1) {
        invalid("incorrect number of arguments");
    }
    return entry->arity == 0 ? entry->call(0, false) : evaluate(entry, prhs[1]);
}

static void store_outputs(int nlhs, mxArray *plhs[], mxArray *out)
{
    if (nlhs == 0) {
        mxDestroyArray(out);
        return;
    }
    if (soft_error != NULL) {
        mxDestroyArray(out);
        plhs[0] = empty_array();
        plhs[1] = soft_error;
        return;
    }
    plhs[0] = out;
    if (nlhs == 2) {
        plhs[1] = empty_array();
    }
}

void mexFunction(int nlhs, mxArray *plhs[], int nrhs, const mxArray *prhs[])
{
    char command[96];
    soft_errors = nlhs == 2;
    soft_error = NULL;
    if (nrhs < 1 || nlhs > 2 || !mxIsChar(prhs[0]) ||
        mxGetString(prhs[0], command, sizeof(command)) != 0) {
        invalid("expected a command and at most one output");
    }
    store_outputs(nlhs, plhs, run_command(command, nrhs, prhs));
}
