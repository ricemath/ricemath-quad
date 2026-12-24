function [result, err] = tetrahedron_sym2(varargin)
% TETRAHEDRON_SYM2 Call the C library tetrahedron_sym2 function.
% Usage: result = ricemath.quad.tetrahedron_sym2(arg1, arg2);
% Inputs: real double values or vectors, options structs, function handles.
% Outputs: C result, with C struct field names and input shape.
% Errors: ricemath:quad:<C kind name>; [result, err] returns err instead.
% Copyright (c) 2026 Kevin J. Rice
    if nargout > 1
        [result, err] = ricemath_quad_call('tetrahedron_sym2', varargin{:});
    else
        result = ricemath_quad_call('tetrahedron_sym2', varargin{:});
    end
end
