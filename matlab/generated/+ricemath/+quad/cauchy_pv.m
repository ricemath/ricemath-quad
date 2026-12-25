function [result, err] = cauchy_pv(varargin)
% CAUCHY_PV Call the C library cauchy_pv function.
% Usage: result = ricemath.quad.cauchy_pv(arg1, arg2, arg3, arg4, arg5, arg6);
% Inputs: real double values or vectors, options structs, function handles.
% Outputs: C result, with C struct field names and input shape.
% Errors: ricemath:quad:<C kind name>; [result, err] returns err instead.
% Copyright (c) 2026 Kevin J. Rice
    if nargout > 1
        [result, err] = ricemath_quad_call('cauchy_pv', varargin{:});
    else
        result = ricemath_quad_call('cauchy_pv', varargin{:});
    end
end
