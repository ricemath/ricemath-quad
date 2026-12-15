function result = ricemath_quad_guard(action, f, x)
    % RICEMATH_QUAD_GUARD Guard a user function so no error crosses the C library.
    % Usage: h = ricemath_quad_guard('wrap', f); e = ricemath_quad_guard('take');
    % Inputs: action name, user function handle f, real scalar x (dimensionless).
    % Outputs: guarded handle, stored MException or empty; the guard returns NaN on error.
    % Copyright (c) 2026 Kevin J. Rice
    persistent stored;
    switch action
        case 'wrap'
            result = @(x) ricemath_quad_guard('call', f, x);
        case 'call'
            result = NaN;
            try
                value = f(x);
                if ~(isnumeric(value) && isreal(value) && isscalar(value))
                    error('ricemath:quad:callback', ...
                          'callback must return one real numeric scalar');
                end
                result = double(value);
            catch err
                if isempty(stored)
                    stored = err;
                end
            end
        otherwise
            result = stored;
            stored = [];
    end
end
