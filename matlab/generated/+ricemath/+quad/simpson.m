function [result, err] = simpson(varargin)
% SIMPSON Call the C library simpson function.
% Usage: result = ricemath.quad.simpson(arg1, arg2);
% Inputs: real double values or vectors, options structs, function handles.
% Outputs: C result, with C struct field names and input shape.
% Errors: ricemath:quad:<C kind name>; [result, err] returns err instead.
% Copyright (c) 2026 Kevin J. Rice
    if nargout > 1
        [result, err] = ricemath_quad_call('simpson', varargin{:});
    else
        result = ricemath_quad_call('simpson', varargin{:});
    end
end
