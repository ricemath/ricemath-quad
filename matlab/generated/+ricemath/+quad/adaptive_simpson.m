function [result, err] = adaptive_simpson(varargin)
% ADAPTIVE_SIMPSON Call the C library adaptive_simpson function.
% Usage: result = ricemath.quad.adaptive_simpson(arg1, arg2, arg3, arg4);
% Inputs: real double values or vectors, options structs, function handles.
% Outputs: C result, with C struct field names and input shape.
% Errors: ricemath:quad:<C kind name>; [result, err] returns err instead.
% Copyright (c) 2026 Kevin J. Rice
    if nargout > 1
        [result, err] = ricemath_quad_call('adaptive_simpson', varargin{:});
    else
        result = ricemath_quad_call('adaptive_simpson', varargin{:});
    end
end
