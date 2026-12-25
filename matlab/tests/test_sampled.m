function test_sampled()
    % TEST_SAMPLED Check the sampled-data functions and the C header coverage.
    % Usage: test_sampled(); inputs: none; outputs: none; errors: assertion failure.
    % Copyright (c) 2026 Kevin J. Rice
end

%!function missing = uncovered(folder)
%!  % Names in the C header that have no wrapper in folder. The f32 forms are the
%!  % same wrappers: a single-class input selects the f32 C function.
%!  text = fileread('capi/include/ricemath_quad.h');
%!  found = regexp(text, 'rm_quad_(\w+)\(', 'tokens');
%!  missing = {};
%!  for k = 1:numel(found)
%!    name = found{k}{1};
%!    if numel(name) > 4 && strcmp(name(end - 3:end), '_f32')
%!      continue
%!    end
%!    if ~exist(fullfile(folder, [name '.m']), 'file') && ~any(strcmp(missing, name))
%!      missing{end + 1} = name;
%!    end
%!  end
%!endfunction

%!test
%! % Given the C header, when the package folder is read, then every function has a wrapper.
%! assert(isempty(uncovered('matlab/generated/+ricemath/+quad')), strjoin(uncovered('matlab/generated/+ricemath/+quad'), ' '));

%!test
%! % Given a folder without cumulative_simpson_x, when checked, then the test names it.
%! copy = tempname();
%! mkdir(copy);
%! copyfile('matlab/generated/+ricemath/+quad/*.m', copy);
%! delete(fullfile(copy, 'cumulative_simpson_x.m'));
%! names = uncovered(copy);
%! delete(fullfile(copy, '*.m'));
%! rmdir(copy);
%! assert(names, {'cumulative_simpson_x'});

%!test
%! % Given uneven samples, when the weights are used, then they give the plain integrals.
%! x = [0, 1, 3, 4, 6]; y = [1, 2, 4, 3, 5];
%! w = ricemath.quad.weights_trapezoid_x(x);
%! assert(sum(w(:)' .* y), ricemath.quad.trapezoid_x(x, y), 1e-12);
%! c = ricemath.quad.cumulative_trapezoid_x(x, y);
%! assert(c(1), 0);
%! assert(c(end), ricemath.quad.trapezoid_x(x, y), 1e-12);
%! ws = ricemath.quad.weights_simpson_x(x);
%! assert(sum(ws(:)' .* y), ricemath.quad.simpson_x(x, y), 1e-12);
%! cs = ricemath.quad.cumulative_simpson_x(x, y);
%! assert(cs(1), 0);
%! x4 = x(1:4); y4 = y(1:4);
%! cs4 = ricemath.quad.cumulative_simpson_x(x4, y4);
%! assert(cs4(end), ricemath.quad.simpson_x(x4, y4), 1e-12);
%! wb = ricemath.quad.weights_between(x, x(1), x(end));
%! assert(wb(:), w(:), 1e-12);
%! even = ricemath.quad.cumulative_trapezoid(y, 0.5);
%! assert(even(end), ricemath.quad.trapezoid(y, 0.5), 1e-12);

%!test
%! % Given uncertain y values, when the forms run, then the value is the plain integral.
%! x = [0, 1, 3, 4, 6]; y = [1, 2, 4, 3, 5]; u = [0.1, 0.2, 0.1, 0.3, 0.1];
%! t = ricemath.quad.trapezoid_x_u(x, y, u);
%! assert(t.value, ricemath.quad.trapezoid_x(x, y), 1e-12);
%! w = ricemath.quad.weights_trapezoid_x(x);
%! assert(t.uncertainty, sqrt(sum((w(:)' .* u) .^ 2)), 1e-12);
%! s = ricemath.quad.simpson_x_u(x, y, u);
%! assert(s.value, ricemath.quad.simpson_x(x, y), 1e-12);
%! ws = ricemath.quad.weights_simpson_x(x);
%! assert(s.uncertainty, sqrt(sum((ws(:)' .* u) .^ 2)), 1e-12);
%! d = ricemath.quad.integral_u_cov(w, y, diag(u .^ 2));
%! assert(d.value, t.value, 1e-12);
%! assert(d.uncertainty, t.uncertainty, 1e-12);
%! c = ricemath.quad.integral_u_with_common(w, y, u, 0);
%! assert(c.uncertainty, t.uncertainty, 1e-12);
%! c = ricemath.quad.integral_u_with_common(w, y, zeros(1, 5), 0.5);
%! assert(c.uncertainty, 0.5 * abs(sum(w)), 1e-12);
%! z = ricemath.quad.trapezoid_xy_u(x, zeros(1, 5), y, u);
%! assert(z.value, t.value, 1e-12);
%! assert(z.uncertainty, t.uncertainty, 1e-12);

%!test
%! % Given a flat baseline of 1, when the peak area is found (end index excluded), then it is removed.
%! x = 0:9; y = [1, 1, 1, 4, 6, 4, 1, 1, 1, 1];
%! r = ricemath.quad.peak_area_with_baseline(x, y, 0.1 * ones(1, 10), 3, 6, 3);
%! assert(r.value, ricemath.quad.trapezoid_x(x(4:6), y(4:6)) - 2, 1e-12);
%! assert(r.uncertainty > 0);

%!test
%! % Given an invalid input, when a new function is called, then it throws or returns the error.
%! [r, err] = ricemath.quad.weights_trapezoid_x([0, 0, 1]);
%! assert(isempty(r)); assert(err.status ~= 0);
%! [~, err] = ricemath.quad.cumulative_trapezoid_x([0, 1], [1, NaN]);
%! assert(err.status ~= 0);
%! [~, err] = ricemath.quad.cumulative_trapezoid([], 1);
%! assert(err.status ~= 0);
%! [~, err] = ricemath.quad.weights_simpson_x([1, 0, 2]);
%! assert(err.status ~= 0);
%! [~, err] = ricemath.quad.cumulative_simpson_x([0, 1, 2], [1, 2, Inf]);
%! assert(err.status ~= 0);
%! [~, err] = ricemath.quad.weights_between([0, 1, 2], NaN, 1);
%! assert(err.status ~= 0);
%! [~, err] = ricemath.quad.simpson_x([0, 1, 1], [1, 2, 3]);
%! assert(err.status ~= 0);
%! [~, err] = ricemath.quad.trapezoid_x_u([0, 1], [1, 2], [-1, 1]);
%! assert(err.status ~= 0);
%! [~, err] = ricemath.quad.simpson_x_u([0, 1, 2], [1, 2, 3], [NaN, 1, 1]);
%! assert(err.status ~= 0);
%! [~, err] = ricemath.quad.integral_u_with_common([1, 1], [1, 2], [1, 1], -1);
%! assert(err.status ~= 0);
%! [~, err] = ricemath.quad.trapezoid_xy_u([0, 1], [0, 0], [1, 2], [NaN, 0]);
%! assert(err.status ~= 0);
%! [~, err] = ricemath.quad.peak_area_with_baseline(0:4, ones(1, 5), ones(1, 5), 3, 1, 1);
%! assert(err.status ~= 0);
%! try
%!   ricemath.quad.integral_u_cov([1, 2, 1], [1, 2, 3], eye(2));
%!   thrown = '';
%! catch caught
%!   thrown = caught.identifier;
%! end
%! assert(thrown, 'ricemath:quad:invalid_input');
%! try
%!   ricemath.quad.weights_trapezoid_x([0, 1], 3);
%!   thrown = '';
%! catch caught
%!   thrown = caught.message;
%! end
%! assert(~isempty(thrown));
