function [result, err] = exp_sinh(varargin)
% EXP_SINH Call the C library exp_sinh function.
% Usage: result = ricemath.quad.exp_sinh(arg1, arg2, arg3, arg4);
% Inputs: real double values or vectors, options structs, function handles.
% Outputs: C result, with C struct field names and input shape.
% Errors: ricemath:quad:<C kind name>; [result, err] returns err instead.
% Copyright (c) 2026 Kevin J. Rice
    if nargout > 1
        [result, err] = ricemath_quad_call('exp_sinh', varargin{:});
    else
        result = ricemath_quad_call('exp_sinh', varargin{:});
    end
end
