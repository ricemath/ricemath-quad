function [result, err] = simpson_x(varargin)
% SIMPSON_X Call the C library simpson_x function.
% Usage: result = ricemath.quad.simpson_x(arg1, arg2);
% Inputs: real double values or vectors, options structs, function handles.
% Outputs: C result, with C struct field names and input shape.
% Errors: ricemath:quad:<C kind name>; [result, err] returns err instead.
% Copyright (c) 2026 Kevin J. Rice
    if nargout > 1
        [result, err] = ricemath_quad_call('simpson_x', varargin{:});
    else
        result = ricemath_quad_call('simpson_x', varargin{:});
    end
end
