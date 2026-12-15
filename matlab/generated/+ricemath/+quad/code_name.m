function [result, err] = code_name(varargin)
% CODE_NAME Call the C library code_name function.
% Usage: result = ricemath.quad.code_name(value);
% Inputs: real double values or vectors, options structs, function handles.
% Outputs: C result, with C struct field names and input shape.
% Errors: ricemath:quad:<C kind name>; [result, err] returns err instead.
% Copyright (c) 2026 Kevin J. Rice
    if nargout > 1
        [result, err] = ricemath_quad_call('code_name', varargin{:});
    else
        result = ricemath_quad_call('code_name', varargin{:});
    end
end
