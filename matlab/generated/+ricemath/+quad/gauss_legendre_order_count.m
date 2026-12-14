function result = gauss_legendre_order_count(varargin)
% GAUSS_LEGENDRE_ORDER_COUNT Call the C library gauss_legendre_order_count function.
% Usage: result = ricemath.quad.gauss_legendre_order_count();
% Inputs: real numeric values (dimensionless); scalar or arrays.
% Outputs: C result, with C struct field names and input shape.
% Errors: ricemath:quad:<C kind name> with C error detail text.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_quad_call('gauss_legendre_order_count', varargin{:});
end
