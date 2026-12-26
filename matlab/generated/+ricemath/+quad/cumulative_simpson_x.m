function [result, err] = cumulative_simpson_x(varargin)
% CUMULATIVE_SIMPSON_X Call the C library cumulative_simpson_x function.
% Usage: result = ricemath.quad.cumulative_simpson_x(arg1, arg2);
% Inputs: real double values or vectors, options structs, function handles.
% Outputs: C result, with C struct field names and input shape.
% Errors: ricemath:quad:<C kind name>; [result, err] returns err instead.
% Copyright (c) 2026 Kevin J. Rice
    if nargout > 1
        [result, err] = ricemath_quad_call('cumulative_simpson_x', varargin{:});
    else
        result = ricemath_quad_call('cumulative_simpson_x', varargin{:});
    end
end
