function [result, err] = tetrahedron_gauss(varargin)
% TETRAHEDRON_GAUSS Call the C library tetrahedron_gauss function.
% Usage: result = ricemath.quad.tetrahedron_gauss(arg1, arg2, arg3);
% Inputs: real double values or vectors, options structs, function handles.
% Outputs: C result, with C struct field names and input shape.
% Errors: ricemath:quad:<C kind name>; [result, err] returns err instead.
% Copyright (c) 2026 Kevin J. Rice
    if nargout > 1
        [result, err] = ricemath_quad_call('tetrahedron_gauss', varargin{:});
    else
        result = ricemath_quad_call('tetrahedron_gauss', varargin{:});
    end
end
