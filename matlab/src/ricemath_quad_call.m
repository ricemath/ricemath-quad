function result = ricemath_quad_call(name, varargin)
    % RICEMATH_QUAD_CALL Dispatch a namespace wrapper to the C gateway.
    % Usage: result = ricemath_quad_call(name, ...); inputs: name and C arguments.
    % Output: C result; errors: ricemath:quad:<kind name> with C detail text.
    % Copyright (c) 2026 Kevin J. Rice
    result = ricemath_quad_mex(name, varargin{:});
end
