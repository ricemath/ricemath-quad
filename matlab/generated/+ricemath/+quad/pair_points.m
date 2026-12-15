function result = pair_points(varargin)
% PAIR_POINTS Call the C library pair_points function.
% Usage: result = ricemath.quad.pair_points(value);
% Inputs: real double values or vectors, options structs, function handles.
% Outputs: C result, with C struct field names and input shape.
% Errors: ricemath:quad:<C kind name> with C error detail text.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_quad_call('pair_points', varargin{:});
end
