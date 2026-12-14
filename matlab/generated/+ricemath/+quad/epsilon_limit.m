function varargout = epsilon_limit(varargin)
% EPSILON_LIMIT Call the C ABI; omit pointer lengths and output arguments.
% Usage: [result, err] = ricemath.quad.epsilon_limit(...);
% Inputs follow C argument order; vectors must match the named precision.
% Output: C result struct or scalar; err contains full C code and detail.
% One output throws C errors; callback errors always rethrow unchanged.
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:nargout}] = ricemath_quad_call('epsilon_limit', varargin{:});
end
