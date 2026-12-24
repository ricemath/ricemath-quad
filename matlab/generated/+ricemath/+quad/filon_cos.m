function [result, err] = filon_cos(varargin)
% FILON_COS Call the C library filon_cos function.
% Usage: result = ricemath.quad.filon_cos(arg1, arg2, arg3, arg4, arg5);
% Inputs: real double values or vectors, options structs, function handles.
% Outputs: C result, with C struct field names and input shape.
% Errors: ricemath:quad:<C kind name>; [result, err] returns err instead.
% Copyright (c) 2026 Kevin J. Rice
    if nargout > 1
        [result, err] = ricemath_quad_call('filon_cos', varargin{:});
    else
        result = ricemath_quad_call('filon_cos', varargin{:});
    end
end
