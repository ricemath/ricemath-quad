function [result, err] = options_default_f32(varargin)
% OPTIONS_DEFAULT_F32 Call the C library options_default_f32 function.
% Usage: result = ricemath.quad.options_default_f32();
% Inputs: real double values or vectors, options structs, function handles.
% Outputs: C result, with C struct field names and input shape.
% Errors: ricemath:quad:<C kind name>; [result, err] returns err instead.
% Copyright (c) 2026 Kevin J. Rice
    if nargout > 1
        [result, err] = ricemath_quad_call('options_default_f32', varargin{:});
    else
        result = ricemath_quad_call('options_default_f32', varargin{:});
    end
end
