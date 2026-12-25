function test_principal_value()
    % TEST_PRINCIPAL_VALUE Replay the principal value rows and check invalid input.
    % Usage: test_principal_value(); inputs: none; outputs: none; errors: assertion failure.
    % Copyright (c) 2026 Kevin J. Rice
end

%!function f = family(kind, n)
%!  switch kind
%!    case 'const'
%!      f = @(x) 1;
%!    case 'pow'
%!      f = @(x) x ^ n;
%!    case 'exp'
%!      f = @(x) exp(x);
%!    otherwise
%!      f = @(x) 1 / (1 + x ^ 2);
%!  end
%!endfunction

%!test
%! % Given the reference rows, each call is within 4 times the tolerance of the Rust test.
%! lines = strsplit(fileread('tests/fixtures/principal_value.tsv'), "\n");
%! valid = 0;
%! invalid = 0;
%! for k = 1:numel(lines)
%!   line = lines{k};
%!   if isempty(line) || line(1) == '#' || strncmp(line, 'routine', 7)
%!     continue
%!   end
%!   p = strsplit(line, "\t");
%!   v = cellfun(@(t) str2double(t), p([3 4 5 6 7 8 9]));
%!   f = family(p{2}, v(1));
%!   o = struct('epsabs', v(6), 'epsrel', v(7), 'max_evaluations', 200000);
%!   if strcmp(p{10}, 'invalid')
%!     try
%!       if strcmp(p{1}, 'cpv')
%!         ricemath.quad.cauchy_pv(f, v(2), v(3), v(4), 200, o);
%!       else
%!         ricemath.quad.cauchy_pv_infinite(f, v(4), 200, o);
%!       end
%!       error('test:accepted', 'invalid row accepted: %s', line);
%!     catch caught
%!       assert(strncmp(caught.identifier, 'ricemath:quad:', 14), line);
%!     end
%!     invalid = invalid + 1;
%!     continue
%!   end
%!   if strcmp(p{1}, 'cpv')
%!     r = ricemath.quad.cauchy_pv(f, v(2), v(3), v(4), 200, o);
%!   else
%!     r = ricemath.quad.cauchy_pv_infinite(f, v(4), 200, o);
%!   end
%!   want = v(5);
%!   tol = 4 * max(v(6), v(7) * abs(want)) + 1e-12 * max(1, abs(want));
%!   assert(abs(r.value - want) <= tol, line);
%!   valid = valid + 1;
%! end
%! assert(valid >= 30 && invalid == 5);

%!test
%! % Given a callback that raises an error, the error keeps its identifier
%! % and does not cross the C call.
%! o = ricemath.quad.options_default();
%! f = @(x) error('test:boom', 'boom');
%! try
%!   ricemath.quad.cauchy_pv(f, 0, 1, 0.5, 200, o);
%!   assert(false);
%! catch caught
%!   assert(strcmp(caught.identifier, 'test:boom'));
%! end
