function result = qags(varargin)
% QAGS Call the C library qags function.
% Usage: result = ricemath.quad.qags(arg1, arg2, arg3, arg4, arg5);
% Inputs: real double values or vectors, options structs, function handles.
% Outputs: C result, with C struct field names and input shape.
% Errors: ricemath:quad:<C kind name> with C error detail text.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_quad_call('qags', varargin{:});
end
