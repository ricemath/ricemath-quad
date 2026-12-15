function [result, err] = gauss_legendre(varargin)
% GAUSS_LEGENDRE Call the C library gauss_legendre function.
% Usage: result = ricemath.quad.gauss_legendre(arg1, arg2, arg3, arg4);
% Inputs: real double values or vectors, options structs, function handles.
% Outputs: C result, with C struct field names and input shape.
% Errors: ricemath:quad:<C kind name>; [result, err] returns err instead.
% Copyright (c) 2026 Kevin J. Rice
    if nargout > 1
        [result, err] = ricemath_quad_call('gauss_legendre', varargin{:});
    else
        result = ricemath_quad_call('gauss_legendre', varargin{:});
    end
end
