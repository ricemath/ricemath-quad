function [result, err] = ricemath_quad_call(name, varargin)
    % RICEMATH_QUAD_CALL Dispatch a namespace wrapper to the C gateway.
    % Usage: [result, err] = ricemath_quad_call(name, ...); inputs: name and C arguments.
    % Output: C result; with two outputs a C status gives [] and an err struct, else [].
    % Errors: ricemath:quad:<kind name> in the one-output form; user errors rethrown unchanged.
    % Copyright (c) 2026 Kevin J. Rice
    ricemath_quad_guard('take');
    for k = 1:numel(varargin)
        if isa(varargin{k}, 'function_handle')
            varargin{k} = ricemath_quad_guard('wrap', varargin{k});
        end
    end
    err = [];
    try
        if nargout > 1
            [result, err] = ricemath_quad_mex(name, varargin{:});
        else
            result = ricemath_quad_mex(name, varargin{:});
        end
    catch caught
        stored = ricemath_quad_guard('take');
        if ~isempty(stored)
            rethrow(stored);
        end
        rethrow(caught);
    end
    stored = ricemath_quad_guard('take');
    if ~isempty(stored)
        rethrow(stored);
    end
end
