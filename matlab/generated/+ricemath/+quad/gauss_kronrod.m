function result = gauss_kronrod(varargin)
% GAUSS_KRONROD Call the C library gauss_kronrod function.
% Usage: result = ricemath.quad.gauss_kronrod(arg1, arg2, arg3, arg4);
% Inputs: real double values or vectors, options structs, function handles.
% Outputs: C result, with C struct field names and input shape.
% Errors: ricemath:quad:<C kind name> with C error detail text.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_quad_call('gauss_kronrod', varargin{:});
end
