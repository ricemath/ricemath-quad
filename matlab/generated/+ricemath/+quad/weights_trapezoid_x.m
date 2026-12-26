function [result, err] = weights_trapezoid_x(varargin)
% WEIGHTS_TRAPEZOID_X Call the C library weights_trapezoid_x function.
% Usage: result = ricemath.quad.weights_trapezoid_x(value);
% Inputs: real double values or vectors, options structs, function handles.
% Outputs: C result, with C struct field names and input shape.
% Errors: ricemath:quad:<C kind name>; [result, err] returns err instead.
% Copyright (c) 2026 Kevin J. Rice
    if nargout > 1
        [result, err] = ricemath_quad_call('weights_trapezoid_x', varargin{:});
    else
        result = ricemath_quad_call('weights_trapezoid_x', varargin{:});
    end
end
