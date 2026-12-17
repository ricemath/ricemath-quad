function [result, err] = epsilon_limit(varargin)
% EPSILON_LIMIT Call the C library epsilon_limit function.
% Usage: result = ricemath.quad.epsilon_limit(value);
% Inputs: real double values or vectors, options structs, function handles.
% Outputs: C result, with C struct field names and input shape.
% Errors: ricemath:quad:<C kind name>; [result, err] returns err instead.
% Copyright (c) 2026 Kevin J. Rice
    if nargout > 1
        [result, err] = ricemath_quad_call('epsilon_limit', varargin{:});
    else
        result = ricemath_quad_call('epsilon_limit', varargin{:});
    end
end
