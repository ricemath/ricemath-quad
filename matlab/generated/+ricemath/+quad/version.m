function result = version(varargin)
% VERSION Call the C library version function.
% Usage: result = ricemath.quad.version();
% Inputs: real numeric values (dimensionless); scalar or arrays.
% Outputs: C result, with C struct field names and input shape.
% Errors: ricemath:quad:<C kind name> with C error detail text.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_quad_call('version', varargin{:});
end
