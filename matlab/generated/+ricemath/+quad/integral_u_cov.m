function [result, err] = integral_u_cov(varargin)
% INTEGRAL_U_COV Call the C library integral_u_cov function.
% Usage: result = ricemath.quad.integral_u_cov(arg1, arg2, arg3);
% Inputs: real double values or vectors, options structs, function handles.
% Outputs: C result, with C struct field names and input shape.
% Errors: ricemath:quad:<C kind name>; [result, err] returns err instead.
% Copyright (c) 2026 Kevin J. Rice
    if nargout > 1
        [result, err] = ricemath_quad_call('integral_u_cov', varargin{:});
    else
        result = ricemath_quad_call('integral_u_cov', varargin{:});
    end
end
