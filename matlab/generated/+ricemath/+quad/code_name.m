function result = code_name(varargin)
% CODE_NAME Call the C library code_name function.
% Usage: result = ricemath.quad.code_name(value);
% Inputs: real double values or vectors, options structs, function handles.
% Outputs: C result, with C struct field names and input shape.
% Errors: ricemath:quad:<C kind name> with C error detail text.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_quad_call('code_name', varargin{:});
end
