function [guarded, check] = ricemath_quad_guard(callback)
    % RICEMATH_QUAD_GUARD Retain callback errors until the C call has returned.
    % Usage: [guarded, check] = ricemath_quad_guard(callback).
    % Input: function handle; outputs: safe callback and deferred rethrow handle.
    % Copyright (c) 2026 Kevin J. Rice
    caught = [];
    guarded = @n_invoke;
    check = @n_rethrow_caught;

    function value = n_invoke(x)
        value = NaN;
        if ~isempty(caught)
            return
        end
        try
            value = callback(x);
            if ~isnumeric(value) || ~isreal(value) || ~isscalar(value)
                error('ricemath:quad:callback', 'callback must return a real numeric scalar');
            end
        catch err
            caught = err;
            value = NaN;
        end
    end

    function n_rethrow_caught()
        if ~isempty(caught)
            rethrow(caught);
        end
    end
end

