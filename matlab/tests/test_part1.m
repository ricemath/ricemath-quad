function test_part1()
    % TEST_PART1 Exercise the generated scalar C bindings.
    % Usage: test_part1(); inputs: none; outputs: none; errors: assertion failure.
    % Copyright (c) 2026 Kevin J. Rice
end

%!test
%! assert(ricemath.quad.gauss_legendre_order(0), 1);
%! assert(ricemath.quad.pair_points(2), 21);
%! o = ricemath.quad.options_default();
%! assert(o.max_evaluations, uint32(100000));
%! % Expected bits from one Rust run of GAUSS_LEGENDRE_ORDERS, Pair, and Options.
%! assert(dec2hex(typecast(ricemath.quad.gauss_legendre_order(0), 'uint64')), '3FF0000000000000');
%! assert(dec2hex(typecast(ricemath.quad.pair_points(2), 'uint64')), '4035000000000000');
%! assert(dec2hex(typecast(o.epsabs, 'uint64')), '3E4FFF5C939522DB');
%! o = ricemath.quad.options_default_f32();
%! assert(isa(o.epsabs, 'single'));
%! assert(typecast(o.epsabs, 'uint32'), uint32(968155422));

%!test
%! a = reshape(0:5, 2, 3);
%! assert(ricemath.quad.gauss_legendre_order(a), a + 1);
%! assert(isequal(size(ricemath.quad.pair_points(zeros(0, 3))), [0, 3]));
%! assert(isa(ricemath.quad.pair_points(single(2)), 'single'));
%! for value = {NaN, Inf, -1, 0.5, 2^32, 1i, 'bad'}
%!     fail_call = @() ricemath.quad.pair_points(value{1});
%!     try
%!         fail_call(); error('test:missing', 'expected invalid input');
%!     catch err
%!         assert(err.identifier, 'ricemath:quad:invalid_input');
%!     end
%! end

%!test
%! text = fileread('Cargo.toml');
%! version = regexp(text, 'version = "([^"]+)"', 'tokens', 'once');
%! assert(ricemath.quad.version(), version{1});
%! [status, names] = system('python3 -I tools/matlab/gen_mex.py --list');
%! assert(status, 0);
%! names = strsplit(strtrim(names));
%! assert(sort(names), sort(ricemath_quad_mex('functions')));
%! for k = 1:numel(names)
%!     assert(exist(fullfile('matlab/generated/+ricemath/+quad', [names{k}, '.m']), 'file'), 2);
%! end
%! [status, names] = system('python3 -I tools/matlab/gen_mex.py --list-skipped');
%! assert(status, 0);
%! skipped = strsplit(strtrim(names));
%! expected = {'gauss_legendre', 'gauss_kronrod', 'qag', 'qags', 'qagi', ...
%!             'tanh_sinh', 'exp_sinh', 'sinh_sinh', 'romberg', 'adaptive_simpson', ...
%!             'trapezoid', 'trapezoid_x', 'simpson', 'epsilon_limit'};
%! assert(all(ismember(expected, skipped))); % Later exports are outside the baseline.
