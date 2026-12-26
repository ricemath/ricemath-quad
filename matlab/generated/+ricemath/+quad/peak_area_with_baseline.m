function [result, err] = peak_area_with_baseline(varargin)
% PEAK_AREA_WITH_BASELINE Call the C library peak_area_with_baseline function.
% Usage: result = ricemath.quad.peak_area_with_baseline(arg1, arg2, arg3, arg4, arg5, arg6);
% Inputs: real double values or vectors, options structs, function handles.
% Outputs: C result, with C struct field names and input shape.
% Errors: ricemath:quad:<C kind name>; [result, err] returns err instead.
% Copyright (c) 2026 Kevin J. Rice
    if nargout > 1
        [result, err] = ricemath_quad_call('peak_area_with_baseline', varargin{:});
    else
        result = ricemath_quad_call('peak_area_with_baseline', varargin{:});
    end
end
