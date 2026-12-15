function result = simpson(varargin)
% SIMPSON Call the C library simpson function.
% Usage: result = ricemath.quad.simpson(arg1, arg2);
% Inputs: real double values or vectors, options structs, function handles.
% Outputs: C result, with C struct field names and input shape.
% Errors: ricemath:quad:<C kind name> with C error detail text.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_quad_call('simpson', varargin{:});
end
