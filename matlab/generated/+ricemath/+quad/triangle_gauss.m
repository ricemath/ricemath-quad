function [result, err] = triangle_gauss(varargin)
% TRIANGLE_GAUSS Call the C library triangle_gauss function.
% Usage: result = ricemath.quad.triangle_gauss(arg1, arg2, arg3);
% Inputs: real double values or vectors, options structs, function handles.
% Outputs: C result, with C struct field names and input shape.
% Errors: ricemath:quad:<C kind name>; [result, err] returns err instead.
% Copyright (c) 2026 Kevin J. Rice
    if nargout > 1
        [result, err] = ricemath_quad_call('triangle_gauss', varargin{:});
    else
        result = ricemath_quad_call('triangle_gauss', varargin{:});
    end
end
