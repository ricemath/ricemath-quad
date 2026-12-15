function result = sinh_sinh(varargin)
% SINH_SINH Call the C library sinh_sinh function.
% Usage: result = ricemath.quad.sinh_sinh(arg1, arg2);
% Inputs: real double values or vectors, options structs, function handles.
% Outputs: C result, with C struct field names and input shape.
% Errors: ricemath:quad:<C kind name> with C error detail text.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_quad_call('sinh_sinh', varargin{:});
end
