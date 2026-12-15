function result = epsilon_limit(varargin)
% EPSILON_LIMIT Call the C library epsilon_limit function.
% Usage: result = ricemath.quad.epsilon_limit(value);
% Inputs: real double values or vectors, options structs, function handles.
% Outputs: C result, with C struct field names and input shape.
% Errors: ricemath:quad:<C kind name> with C error detail text.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_quad_call('epsilon_limit', varargin{:});
end
