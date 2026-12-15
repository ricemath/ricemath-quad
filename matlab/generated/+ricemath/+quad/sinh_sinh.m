function [result, err] = sinh_sinh(varargin)
% SINH_SINH Call the C library sinh_sinh function.
% Usage: result = ricemath.quad.sinh_sinh(arg1, arg2);
% Inputs: real double values or vectors, options structs, function handles.
% Outputs: C result, with C struct field names and input shape.
% Errors: ricemath:quad:<C kind name>; [result, err] returns err instead.
% Copyright (c) 2026 Kevin J. Rice
    if nargout > 1
        [result, err] = ricemath_quad_call('sinh_sinh', varargin{:});
    else
        result = ricemath_quad_call('sinh_sinh', varargin{:});
    end
end
