function [result, err] = version(varargin)
% VERSION Call the C library version function.
% Usage: result = ricemath.quad.version();
% Inputs: real double values or vectors, options structs, function handles.
% Outputs: C result, with C struct field names and input shape.
% Errors: ricemath:quad:<C kind name>; [result, err] returns err instead.
% Copyright (c) 2026 Kevin J. Rice
    if nargout > 1
        [result, err] = ricemath_quad_call('version', varargin{:});
    else
        result = ricemath_quad_call('version', varargin{:});
    end
end
