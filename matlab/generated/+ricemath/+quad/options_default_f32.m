function result = options_default_f32(varargin)
% OPTIONS_DEFAULT_F32 Call the C library options_default_f32 function.
% Usage: result = ricemath.quad.options_default_f32();
% Inputs: real double values or vectors, options structs, function handles.
% Outputs: C result, with C struct field names and input shape.
% Errors: ricemath:quad:<C kind name> with C error detail text.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_quad_call('options_default_f32', varargin{:});
end
