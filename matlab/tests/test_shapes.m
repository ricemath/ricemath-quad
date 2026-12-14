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
