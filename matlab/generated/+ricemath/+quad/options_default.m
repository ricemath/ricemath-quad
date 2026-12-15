function result = options_default(varargin)
% OPTIONS_DEFAULT Call the C library options_default function.
% Usage: result = ricemath.quad.options_default();
% Inputs: real double values or vectors, options structs, function handles.
% Outputs: C result, with C struct field names and input shape.
% Errors: ricemath:quad:<C kind name> with C error detail text.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_quad_call('options_default', varargin{:});
end
