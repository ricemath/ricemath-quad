function [result, err] = qags(varargin)
% QAGS Call the C library qags function.
% Usage: result = ricemath.quad.qags(arg1, arg2, arg3, arg4, arg5);
% Inputs: real double values or vectors, options structs, function handles.
% Outputs: C result, with C struct field names and input shape.
% Errors: ricemath:quad:<C kind name>; [result, err] returns err instead.
% Copyright (c) 2026 Kevin J. Rice
    if nargout > 1
        [result, err] = ricemath_quad_call('qags', varargin{:});
    else
        result = ricemath_quad_call('qags', varargin{:});
    end
end
