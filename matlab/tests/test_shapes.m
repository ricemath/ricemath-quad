function test_shapes()
    % TEST_SHAPES Exercise the slice, options and callback wrappers.
    % Usage: test_shapes(); inputs: none; outputs: none; errors: assertion failure.
    % Copyright (c) 2026 Kevin J. Rice
end

%!function bits = hexbits(x)
%!  bits = dec2hex(typecast(x, 'uint64'), 16);
%!endfunction

%!test
%! % Expected bits come from one run of the Rust functions on the same input.
%! y = [1, 2, 4, 8];
%! assert(hexbits(ricemath.quad.trapezoid(y, 0.5)), '4015000000000000');
%! assert(hexbits(ricemath.quad.trapezoid_x([0; 1; 3; 4], y)), '402B000000000000');
%! assert(hexbits(ricemath.quad.simpson([0, 1, 4, 9, 16], 1)), '4035555555555555');
%! assert(hexbits(ricemath.quad.gauss_legendre(@(x) x .^ 2, 0, 1, 5)), '3FD5555555555555');
%! r = ricemath.quad.gauss_kronrod(@(x) x .^ 2, 0, 1, 1);
%! assert(hexbits(r.result), '3FD5555555555555');
%! assert(hexbits(r.abserr), '3CF0AAAAAAAAAAAA');
%! assert(r.evaluations, uint32(15));
%! t = ricemath.quad.epsilon_limit([1, 1.5, 1.75, 1.875, 1.9375]);
%! assert(hexbits(t.value), '4000000000000000');
%! assert(hexbits(t.abserr), '3CE4000000000000');

%!test
%! % Expected bits come from one run of the Rust integrators with default options.
%! o = ricemath.quad.options_default();
%! cases = {
%!     ricemath.quad.adaptive_simpson(@(x) x .^ 2, 0, 1, o), ...
%!         '3FD5555555555555', '0000000000000000', 5
%!     ricemath.quad.exp_sinh(@(x) exp(-x), 0, Inf, o), '3FEFFFFFFFFFFFFE', '3DFBA82A00000000', 97
%!     ricemath.quad.qag(@(x) x .^ 2, 0, 1, 2, 50, o), '3FD5555555555556', '3CF0AAAAAAAAAAAB', 21
%!     ricemath.quad.qags(@(x) sqrt(x), 0, 1, 50, o), '3FE5555555555557', '3CCAAAAAAAAAAAAD', 231
%!     ricemath.quad.qagi(@(x) exp(-x .^ 2), 0, Inf, 50, o), ...
%!         '3FEC5BF891B4EF6A', '3E3E7FFB6DD6F8F8', 135
%!     ricemath.quad.qagp(@(x) abs(x - 0.3), 0, 1, 0.3, 50, o), ...
%!         '3FD28F5C28F5C28F', '3CED000000000000', 42
%!     ricemath.quad.romberg(@(x) x .^ 3, 0, 1, o), '3FD0000000000000', '0000000000000000', 33
%!     ricemath.quad.sinh_sinh(@(x) exp(-x .^ 2), o), '3FFC5BF891B4EF66', '3D7A050000000000', 91
%!     ricemath.quad.tanh_sinh(@(x) x, 0, 1, o), '3FE0000000000000', '3D14800000000000', 77};
%! for k = 1:size(cases, 1)
%!     assert(hexbits(cases{k, 1}.value), cases{k, 2});
%!     assert(hexbits(cases{k, 1}.abserr), cases{k, 3});
%!     assert(cases{k, 1}.evaluations, uint32(cases{k, 4}));
%! end

%!test
%! try
%!     ricemath.quad.trapezoid_x([0, 1], [1, 2, 3]);
%!     error('test:missing', 'expected a length error');
%! catch err
%!     assert(err.identifier, 'ricemath:quad:invalid_input');
%! end

%!test
%! try
%!     ricemath.quad.trapezoid([], 1);
%!     error('test:missing', 'expected a C error for an empty vector');
%! catch err
%!     assert(strncmp(err.identifier, 'ricemath:quad:', 14));
%! end

%!test
%! try
%!     ricemath.quad.gauss_legendre(@(x) error('mine:fail', 'user says no'), 0, 1, 5);
%!     error('test:missing', 'expected the user error');
%! catch err
%!     assert(err.identifier, 'mine:fail');
%! end
%! try
%!     ricemath.quad.gauss_legendre(@(x) [x, x], 0, 1, 5);
%!     error('test:missing', 'expected a callback error');
%! catch err
%!     assert(err.identifier, 'ricemath:quad:callback');
%! end
