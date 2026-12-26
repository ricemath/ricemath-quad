function [result, err] = trapezoid_xy_u(varargin)
% TRAPEZOID_XY_U Call the C library trapezoid_xy_u function.
% Usage: result = ricemath.quad.trapezoid_xy_u(arg1, arg2, arg3, arg4);
% Inputs: real double values or vectors, options structs, function handles.
% Outputs: C result, with C struct field names and input shape.
% Errors: ricemath:quad:<C kind name>; [result, err] returns err instead.
% Copyright (c) 2026 Kevin J. Rice
    if nargout > 1
        [result, err] = ricemath_quad_call('trapezoid_xy_u', varargin{:});
    else
        result = ricemath_quad_call('trapezoid_xy_u', varargin{:});
    end
end
