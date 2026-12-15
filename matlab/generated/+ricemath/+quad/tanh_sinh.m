function result = tanh_sinh(varargin)
% TANH_SINH Call the C library tanh_sinh function.
% Usage: result = ricemath.quad.tanh_sinh(arg1, arg2, arg3, arg4);
% Inputs: real double values or vectors, options structs, function handles.
% Outputs: C result, with C struct field names and input shape.
% Errors: ricemath:quad:<C kind name> with C error detail text.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_quad_call('tanh_sinh', varargin{:});
end
