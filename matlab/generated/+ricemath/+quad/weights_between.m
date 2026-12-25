function [result, err] = weights_between(varargin)
% WEIGHTS_BETWEEN Call the C library weights_between function.
% Usage: result = ricemath.quad.weights_between(arg1, arg2, arg3);
% Inputs: real double values or vectors, options structs, function handles.
% Outputs: C result, with C struct field names and input shape.
% Errors: ricemath:quad:<C kind name>; [result, err] returns err instead.
% Copyright (c) 2026 Kevin J. Rice
    if nargout > 1
        [result, err] = ricemath_quad_call('weights_between', varargin{:});
    else
        result = ricemath_quad_call('weights_between', varargin{:});
    end
end
