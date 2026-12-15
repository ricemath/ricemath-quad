function result = error_kind(varargin)
% ERROR_KIND Call the C library error_kind function.
% Usage: result = ricemath.quad.error_kind(value);
% Inputs: real double values or vectors, options structs, function handles.
% Outputs: C result, with C struct field names and input shape.
% Errors: ricemath:quad:<C kind name> with C error detail text.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_quad_call('error_kind', varargin{:});
end
