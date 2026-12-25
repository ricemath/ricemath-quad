function [result, err] = cauchy_pv_infinite(varargin)
% CAUCHY_PV_INFINITE Call the C library cauchy_pv_infinite function.
% Usage: result = ricemath.quad.cauchy_pv_infinite(arg1, arg2, arg3, arg4);
% Inputs: real double values or vectors, options structs, function handles.
% Outputs: C result, with C struct field names and input shape.
% Errors: ricemath:quad:<C kind name>; [result, err] returns err instead.
% Copyright (c) 2026 Kevin J. Rice
    if nargout > 1
        [result, err] = ricemath_quad_call('cauchy_pv_infinite', varargin{:});
    else
        result = ricemath_quad_call('cauchy_pv_infinite', varargin{:});
    end
end
