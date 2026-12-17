function [result, err] = pair_points(varargin)
% PAIR_POINTS Call the C library pair_points function.
% Usage: result = ricemath.quad.pair_points(value);
% Inputs: real double values or vectors, options structs, function handles.
% Outputs: C result, with C struct field names and input shape.
% Errors: ricemath:quad:<C kind name>; [result, err] returns err instead.
% Copyright (c) 2026 Kevin J. Rice
    if nargout > 1
        [result, err] = ricemath_quad_call('pair_points', varargin{:});
    else
        result = ricemath_quad_call('pair_points', varargin{:});
    end
end
