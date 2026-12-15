% Example calls through the C library gateway.
% Copyright (c) 2026 Kevin J. Rice
options = ricemath.quad.options_default();
value = ricemath.quad.gauss_legendre(@(x) x .^ 2, 0, 1, 5);
fprintf('Gauss-Legendre: %.12g\n', value);
result = ricemath.quad.qags(@(x) sqrt(x), 0, 1, 50, options);
fprintf('QAGS: %.12g (status %.12g)\n', result.value, result.status);
result = ricemath.quad.exp_sinh(@(x) exp(-x), 0, Inf, options);
fprintf('Exp-sinh: %.12g\n', result.value);
value = ricemath.quad.simpson([0, 1, 4, 9, 16], 1);
fprintf('Simpson: %.12g\n', value);
result = ricemath.quad.epsilon_limit([1, 1.5, 1.75, 1.875, 1.9375]);
fprintf('Epsilon limit: %.12g\n', result.value);
[value, err] = ricemath.quad.gauss_legendre(@(x) x, 0, 1, 0);
fprintf('Invalid order: %s (status %.12g, empty result %.12g)\n', ...
        err.kind_name, err.status, isempty(value));
