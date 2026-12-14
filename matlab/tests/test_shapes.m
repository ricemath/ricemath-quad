function test_shapes()
    % TEST_SHAPES Exercise slice inputs, result structs and guarded callbacks.
    % Usage: test_shapes(); inputs: none; outputs: none; errors: assertion failure.
    % Copyright (c) 2026 Kevin J. Rice
end

% Shape and callback contracts for the generated C bindings.
% Copyright (c) 2026 Kevin J. Rice

%!test
%! % Given sampled vectors, when integrated, then C returns the Rust bits.
%! % Rust sampled::{trapezoid,trapezoid_x,simpson}([1,1,1], 1) gives 2.
%! assert(num2hex(ricemath.quad.trapezoid([1, 1, 1], 1)), num2hex(2));
%! assert(num2hex(ricemath.quad.trapezoid_x([0; 1; 2], [1, 1, 1])), num2hex(2));
%! assert(num2hex(ricemath.quad.simpson([1, 1, 1], 1)), num2hex(2));

%!test
%! % Given mismatched coordinate lengths, then the wrapper rejects the input.
%! try
%!     ricemath.quad.trapezoid_x([0, 1], [1, 2, 3]);
%!     error('test:missing', 'expected a length error');
%! catch err
%!     assert(err.identifier, 'ricemath:quad:invalid_input');
%! end

%!test
%! % Given a throwing callback, then its identifier survives the C call.
%! try
%!     ricemath.quad.gauss_legendre(@(x) error('test:callback', 'original'), 0, 1, 4);
%!     error('test:missing', 'expected a callback error');
%! catch err
%!     assert(err.identifier, 'test:callback');
%!     assert(err.message, 'original');
%! end

%!test
%! % Given valid inputs, every wrapper returns bits from one direct Rust run.
%! % Rust used x*x on [0,1], 1/(1+x*x) on infinite ranges, default Options,
%! % Pair::Gk21, Workspace<50>, and [0.25,0.5] for qagp; samples were [1,1,1].
%! names = {'gauss_legendre', 'gauss_kronrod', 'qag', 'qags', 'qagp', 'qagi', 'tanh_sinh', 'exp_sinh', 'sinh_sinh', 'romberg', 'adaptive_simpson', 'trapezoid', 'trapezoid_x', 'simpson'};
%! f64 = {'3FD5555555555556', '3FD5555555555556', '3FD5555555555556', '3FD5555555555556', '3FD5555555555556', '3FF921FB54442D18', '3FD5555555555558', '3FF921FB54442D1A', '400921FB54442D19', '3FD5555555555555', '3FD5555555555555', '4000000000000000', '4000000000000000', '4000000000000000'};
%! f32 = {'3EAAAAAA', '3EAAAAAB', '3EAAAAAB', '3EAAAAAB', '3EAAAAAB', '3FC90FDA', '3EAAAAAC', '3FC90FDB', '40490FDB', '3EAAAAAB', '3EAAAAAB', '40000000', '40000000', '40000000'};
%! for narrow = [false, true]
%!     suffix = ''; precision = 'double'; expected = f64;
%!     if narrow
%!         suffix = '_f32'; precision = 'single'; expected = f32;
%!     end
%!     opts = feval(['ricemath.quad.options_default', suffix]);
%!     for k = 1:numel(names)
%!         name = names{k};
%!         args = {@(x) x*x, 0, 1, opts};
%!         switch name
%!             case {'gauss_legendre', 'gauss_kronrod'}
%!                 args{4} = 2 + 2*strcmp(name, 'gauss_legendre');
%!             case 'qag'
%!                 args = {args{1}, 0, 1, 2, 50, opts};
%!             case 'qags'
%!                 args = {args{1}, 0, 1, 50, opts};
%!             case 'qagp'
%!                 args = {args{1}, 0, 1, cast([0.25; 0.5], precision), 50, opts};
%!             case {'qagi', 'exp_sinh', 'sinh_sinh'}
%!                 args = {@(x) 1/(1+x*x), 0, Inf, opts};
%!                 if strcmp(name, 'qagi')
%!                     args = {args{1}, 0, Inf, 50, opts};
%!                 elseif strcmp(name, 'sinh_sinh')
%!                     args = {args{1}, opts};
%!                 end
%!             case {'trapezoid', 'simpson'}
%!                 args = {ones(3, 1, precision), 1};
%!             case 'trapezoid_x'
%!                 args = {cast([0, 1, 2], precision), ones(3, 1, precision)};
%!         end
%!         result = feval(['ricemath.quad.', name, suffix], args{:});
%!         if isstruct(result)
%!             if isfield(result, 'value')
%!                 result = result.value;
%!             else
%!                 result = result.result;
%!             end
%!         end
%!         assert(isa(result, precision));
%!         assert(upper(num2hex(result)), expected{k});
%!     end
%! end

%!test
%! % Given invalid shapes/types and empty samples, then errors are identified.
%! calls = {@() ricemath.quad.trapezoid(ones(2), 1), ...
%!          @() ricemath.quad.trapezoid([], 1), ...
%!          @() ricemath.quad.trapezoid_f32([1, 2], 1), ...
%!          @() ricemath.quad.gauss_legendre(@(x) x, 0, 1, 2^32)};
%! for k = 1:numel(calls)
%!     try
%!         calls{k}(); error('test:missing', 'expected invalid input');
%!     catch err
%!         assert(err.identifier, 'ricemath:quad:invalid_input');
%!     end
%! end

%!test
%! % Given malformed callback results, then the guard reports a callback error.
%! for callback = {@(x) [x, x], @(x) 1i, @(x) 'bad'}
%!     try
%!         ricemath.quad.gauss_legendre(callback{1}, 0, 1, 4);
%!         error('test:missing', 'expected callback error');
%!     catch err
%!         assert(err.identifier, 'ricemath:quad:callback');
%!     end
%! end
%! % Nested integrations own independent callback state.
%! value = ricemath.quad.gauss_legendre(@(x) ricemath.quad.trapezoid([x, x], 1), 0, 1, 4);
%! assert(abs(value - 0.5) < eps);

%!test
%! % Given a C error, two outputs retain the full encoded code and detail.
%! opts = ricemath.quad.options_default();
%! [value, err] = ricemath.quad.qags(@(x) x, 0, 1, 1, opts);
%! assert(err.code, 1283); assert(err.field, 'limit');
%! assert(isa(err.expected, 'uint64')); assert(~isempty(err.reason));
%! [value, err] = ricemath.quad.qagp(@(x) x, 0, 1, [], 50, opts);
%! assert(err.code, 0); assert(value.value, 0.5);
%! [value, err] = ricemath.quad.trapezoid([], 1);
%! assert(err.code, 3); assert(~isempty(err.reason));
%! opts.max_evaluations = uint32(1);
%! [value, err] = ricemath.quad.qags(@(x) x*x, 0, 1, 50, opts);
%! assert(err.code, 0); assert(value.status, 6);
%! result = ricemath.quad.epsilon_limit([1, 1, 1]);
%! assert(result.value, 1);
