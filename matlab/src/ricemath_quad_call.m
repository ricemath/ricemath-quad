function result = ricemath_quad_call(name, varargin)
    % RICEMATH_QUAD_CALL Dispatch a namespace wrapper to the C gateway.
    % Usage: result = ricemath_quad_call(name, ...); inputs: name and C arguments.
    % Output: C result; errors: ricemath:quad:<kind name> with C detail text.
    % A user function error is rethrown unchanged after the MEX call.
    % Copyright (c) 2026 Kevin J. Rice
    ricemath_quad_guard('take');
    for k = 1:numel(varargin)
        if isa(varargin{k}, 'function_handle')
            varargin{k} = ricemath_quad_guard('wrap', varargin{k});
        end
    end
    try
        result = ricemath_quad_mex(name, varargin{:});
    catch err
        stored = ricemath_quad_guard('take');
        if ~isempty(stored)
            rethrow(stored);
        end
        rethrow(err);
    end
    stored = ricemath_quad_guard('take');
    if ~isempty(stored)
        rethrow(stored);
    end
end
