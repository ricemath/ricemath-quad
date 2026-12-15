function [result, err] = error_kind(varargin)
% ERROR_KIND Call the C library error_kind function.
% Usage: result = ricemath.quad.error_kind(value);
% Inputs: real double values or vectors, options structs, function handles.
% Outputs: C result, with C struct field names and input shape.
% Errors: ricemath:quad:<C kind name>; [result, err] returns err instead.
% Copyright (c) 2026 Kevin J. Rice
    if nargout > 1
        [result, err] = ricemath_quad_call('error_kind', varargin{:});
    else
        result = ricemath_quad_call('error_kind', varargin{:});
    end
end
