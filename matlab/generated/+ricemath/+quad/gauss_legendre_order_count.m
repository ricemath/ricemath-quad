function [result, err] = gauss_legendre_order_count(varargin)
% GAUSS_LEGENDRE_ORDER_COUNT Call the C library gauss_legendre_order_count function.
% Usage: result = ricemath.quad.gauss_legendre_order_count();
% Inputs: real double values or vectors, options structs, function handles.
% Outputs: C result, with C struct field names and input shape.
% Errors: ricemath:quad:<C kind name>; [result, err] returns err instead.
% Copyright (c) 2026 Kevin J. Rice
    if nargout > 1
        [result, err] = ricemath_quad_call('gauss_legendre_order_count', varargin{:});
    else
        result = ricemath_quad_call('gauss_legendre_order_count', varargin{:});
    end
end
