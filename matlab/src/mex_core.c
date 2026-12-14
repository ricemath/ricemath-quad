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
    mxArray *(*compute)(const mxArray **args, int32_t *code, rm_quad_error_detail *detail);
} Entry;
static void invalid(const char *reason)
{
    mexErrMsgIdAndTxt("ricemath:quad:invalid_input", "%s", reason);
    abort();
}
static void check_code(int32_t code)
{
    if (code != 0) {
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

static double scalar(const mxArray *input, bool integer)
{
    const double value = mxGetScalar(input);
    if (!mxIsNumeric(input) || mxIsComplex(input) || mxIsSparse(input) ||
        mxGetNumberOfElements(input) != 1 ||
        (integer && (!isfinite(value) || floor(value) != value || value < 0 || value > 4294967295.0))) {
        invalid("expected a real scalar in the C argument range");
    }
    return value;
}
static const mxArray *option_field(const mxArray *input, const char *field)
{
    const mxArray *value = mxIsStruct(input) && mxGetNumberOfElements(input) == 1 ?
        mxGetField(input, 0, field) : NULL;
    if (value == NULL) {
        invalid("expected an options struct with all C fields");
    }
    return value;
}
static void vector(const mxArray *input, bool narrow)
{
    if (mxIsComplex(input) || mxIsSparse(input) ||
        (narrow ? !mxIsSingle(input) : !mxIsDouble(input)) ||
        mxGetNumberOfDimensions(input) != 2 ||
        (mxGetNumberOfElements(input) != 0 && mxGetM(input) != 1 && mxGetN(input) != 1)) {
        invalid("expected a real full vector of the named precision");
    }
}
typedef struct { mxArray *handle; bool failed; } Callback;
static double callback_f64(double x, void *ctx)
{
    Callback *callback = ctx;
    mxArray *args[] = {callback->handle, mxCreateDoubleScalar(x)};
    mxArray *out = NULL;
    const int failed = mexCallMATLAB(1, &out, 2, args, "feval");
    callback->failed = callback->failed || failed != 0 || out == NULL;
    const double value = callback->failed ? (double)NAN : mxGetScalar(out);
    mxDestroyArray(args[1]);
    if (out != NULL) {
        mxDestroyArray(out);
    }
    return value;
}
static float callback_f32(float x, void *ctx)
{
    Callback *callback = ctx;
    mxArray *args[] = {callback->handle, number_array((double)x, true)};
    mxArray *out = NULL;
    const int failed = mexCallMATLAB(1, &out, 2, args, "feval");
    callback->failed = callback->failed || failed != 0 || out == NULL;
    const float value = callback->failed ? (float)NAN : (float)mxGetScalar(out);
    mxDestroyArray(args[1]);
    if (out != NULL) {
        mxDestroyArray(out);
    }
    return value;
}
static mxArray *error_array(int32_t code, const rm_quad_error_detail *detail)
{
    const char *fields[] = {"code", "set", "expected", "found", "index",
                            "expected_value", "found_value", "field", "reason"};
    const uint64_t counts[] = {detail->expected, detail->found, detail->index};
    mxArray *out = mxCreateStructMatrix(1, 1, 9, fields);
    mxSetField(out, 0, "code", mxCreateDoubleScalar((double)code));
    mxSetField(out, 0, "set", mxCreateDoubleScalar((double)detail->set));
    for (size_t k = 0; k < 3; ++k) {
        mxArray *count = mxCreateNumericMatrix(1, 1, mxUINT64_CLASS, mxREAL);
        uint64_t *data = mxGetData(count);
        *data = counts[k];
        mxSetField(out, 0, fields[k + 2], count);
    }
    mxSetField(out, 0, "expected_value", mxCreateDoubleScalar(detail->expected_value));
    mxSetField(out, 0, "found_value", mxCreateDoubleScalar(detail->found_value));
    mxSetField(out, 0, "field", mxCreateString(detail->field));
    mxSetField(out, 0, "reason", mxCreateString(detail->reason));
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

void mexFunction(int nlhs, mxArray *plhs[], int nrhs, const mxArray *prhs[])
{
    char command[96];
    mxArray *out;
    int32_t code = 0;
    rm_quad_error_detail detail = {0};
    if (nrhs < 1 || nlhs > 2 || !mxIsChar(prhs[0]) ||
        mxGetString(prhs[0], command, sizeof(command)) != 0) {
        invalid("expected a command and at most two outputs");
    }
    if (strcmp(command, "functions") == 0 && nrhs == 1) {
        const size_t count = sizeof(entries) / sizeof(entries[0]);
        out = mxCreateCellMatrix(1, (mwSize)count);
        for (size_t k = 0; k < count; ++k) {
            mxSetCell(out, (mwIndex)k, mxCreateString(entries[k].name));
        }
    } else {
        const Entry *entry = lookup(prhs[0]);
        if (nrhs != entry->arity + 1) {
            invalid("incorrect number of arguments");
        }
        if (entry->compute != NULL) {
            out = entry->compute(prhs + 1, &code, &detail);
        } else {
            out = entry->arity == 0 ? entry->call(0, false) : evaluate(entry, prhs[1]);
        }
    }
    if (nlhs == 2) {
        plhs[1] = error_array(code, &detail);
    } else {
        check_code(code);
    }
    if (nlhs == 0) {
        mxDestroyArray(out);
    } else {
        plhs[0] = out;
    }
}
