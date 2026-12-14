function varargout = adaptive_simpson_f32(varargin)
% ADAPTIVE_SIMPSON_F32 Call the C ABI; omit pointer lengths and output arguments.
% Usage: [result, err] = ricemath.quad.adaptive_simpson_f32(...);
% Inputs follow C argument order; vectors must match the named precision.
% Output: C result struct or scalar; err contains full C code and detail.
% One output throws C errors; callback errors always rethrow unchanged.
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:nargout}] = ricemath_quad_call('adaptive_simpson_f32', varargin{:});
end
