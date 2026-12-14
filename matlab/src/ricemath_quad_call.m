function [result, err] = ricemath_quad_call(name, varargin)
    % RICEMATH_QUAD_CALL Dispatch a namespace wrapper to the C gateway.
    % Usage: [result, err] = ricemath_quad_call(name, ...); inputs: C arguments.
    % Outputs: C result and full error detail; one output throws C errors.
    % Copyright (c) 2026 Kevin J. Rice
    check = [];
    if ~isempty(varargin) && isa(varargin{1}, 'function_handle')
        [varargin{1}, check] = ricemath_quad_guard(varargin{1});
    end
    [result, err] = ricemath_quad_mex(name, varargin{:});
    if ~isempty(check)
        check();
    end
    if nargout < 2 && err.code ~= 0
        error(['ricemath:quad:', ricemath.quad.error_kind_name(err.code)], ...
              'C status %d: %s', err.code, err.reason);
    end
end
