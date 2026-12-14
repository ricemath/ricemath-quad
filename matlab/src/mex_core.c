/* Copyright (c) 2026 Kevin J. Rice */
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

static void invalid(const char *reason)
{
    mexErrMsgIdAndTxt("ricemath:quad:invalid_input", "%s", reason);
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

static mxArray *evaluate(const Entry *entry, const mxArray *input)
{
    const bool narrow = mxIsSingle(input);
    const mwSize count = mxGetNumberOfElements(input);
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
        const float *singles = mxGetData(input);
        const double value = narrow ? (double)singles[k] : mxGetPr(input)[k];
        mxArray *item;
        if (!isfinite(value) || floor(value) != value ||
            value < (entry->signed_input ? -2147483648.0 : 0.0) ||
            value > (entry->signed_input ? 2147483647.0 : 4294967295.0)) {
            mxDestroyArray(out);
            invalid("expected an integer in the C argument range");
        }
        item = entry->call(value, narrow);
        if (text) {
            if (count == 1) {
                mxDestroyArray(out);
                return item;
            }
            mxSetCell(out, k, item);
        } else {
            if (narrow) {
                float *data = mxGetData(out);
                const float *source = mxGetData(item);
                data[k] = *source;
            } else {
                mxGetPr(out)[k] = mxGetScalar(item);
            }
            mxDestroyArray(item);
        }
    }
    return out;
}

void mexFunction(int nlhs, mxArray *plhs[], int nrhs, const mxArray *prhs[])
{
    char command[96];
    mxArray *out;
    if (nrhs < 1 || nlhs > 1 || !mxIsChar(prhs[0]) ||
        mxGetString(prhs[0], command, sizeof(command)) != 0) {
        invalid("expected a command and at most one output");
    }
    if (strcmp(command, "functions") == 0 && nrhs == 1) {
        const size_t count = sizeof(entries) / sizeof(entries[0]);
        out = mxCreateCellMatrix(1, count);
        for (size_t k = 0; k < count; ++k) {
            mxSetCell(out, k, mxCreateString(entries[k].name));
        }
    } else {
        const Entry *entry = lookup(prhs[0]);
        if (nrhs != entry->arity + 1) {
            invalid("incorrect number of arguments");
        }
        out = entry->arity == 0 ? entry->call(0, false) : evaluate(entry, prhs[1]);
    }
    if (nlhs == 0) {
        mxDestroyArray(out);
    } else {
        plhs[0] = out;
    }
}
