function test_errors()
    % TEST_ERRORS Exercise the one-output and two-output error forms.
    % Usage: test_errors(); inputs: none; outputs: none; errors: assertion failure.
    % Copyright (c) 2026 Kevin J. Rice
end

%!function [id, msg] = thrown(f)
%!  id = '';
%!  msg = '';
%!  try
%!    f();
%!  catch caught
%!    id = caught.identifier;
%!    msg = caught.message;
%!  end
%!endfunction

%!test
%! % Given a non-finite integrand value, the two-output form returns the detail and never throws.
%! f = @(x) NaN(size(x));
%! [r, err] = ricemath.quad.gauss_legendre(f, 0, 1, 5);
%! assert(isempty(r));
%! assert(isstruct(err));
%! assert(err.status ~= 0);
%! assert(ischar(err.kind_name) && ~isempty(err.kind_name));
%! assert(ischar(err.message) && ~isempty(err.message));
%! assert(isfield(err, 'found_value'));
%! assert(isfield(err, 'expected_value'));
%! assert(isfield(err, 'field'));

%!test
%! % Given the same input, the one-output form throws ricemath:quad:<kind name>.
%! f = @(x) NaN(size(x));
%! [~, err] = ricemath.quad.gauss_legendre(f, 0, 1, 5);
%! id = thrown(@() ricemath.quad.gauss_legendre(f, 0, 1, 5));
%! assert(id, ['ricemath:quad:' err.kind_name]);

%!test
%! % Given an invalid order, the two-output form returns an err with status and reason.
%! [r, err] = ricemath.quad.gauss_legendre(@(x) x, 0, 1, 0);
%! assert(isempty(r));
%! assert(err.status ~= 0);
%! assert(ischar(err.reason));
%! id = thrown(@() ricemath.quad.gauss_legendre(@(x) x, 0, 1, 0));
%! assert(id, ['ricemath:quad:' err.kind_name]);

%!test
%! % Given a successful call, err is empty and the result is the same as the one-output form.
%! [r, err] = ricemath.quad.gauss_legendre(@(x) x .^ 2, 0, 1, 5);
%! assert(isempty(err));
%! assert(r, ricemath.quad.gauss_legendre(@(x) x .^ 2, 0, 1, 5));
%! [t, err] = ricemath.quad.trapezoid([1, 2, 4], 0.5);
%! assert(isempty(err));
%! assert(t, ricemath.quad.trapezoid([1, 2, 4], 0.5));

%!test
%! % Given mismatched slice lengths, an input error is not a C status and still throws.
%! id = thrown(@() ricemath.quad.trapezoid_x([0, 1], [1, 2, 3]));
%! assert(id, 'ricemath:quad:invalid_input');
