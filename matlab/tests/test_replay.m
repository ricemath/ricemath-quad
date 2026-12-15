function test_replay()
    % TEST_REPLAY Replay the fixture result lines through the public wrappers.
    % Usage: test_replay(); inputs: none; outputs: none; errors: assertion failure.
    % Copyright (c) 2026 Kevin J. Rice
end

%!function bits = hexbits(x)
%!  bytes = typecast(x, 'uint8');
%!  bits = lower(reshape(dec2hex(bytes(end:-1:1), 2)', 1, []));
%!endfunction

%!function x = fromhex(text)
%!  x = typecast(uint8(hex2dec(reshape(text, 2, [])'))(end:-1:1)', 'double');
%!endfunction

%!function x = hexlist(text)
%!  if strcmp(text, '-')
%!    x = [];
%!    return
%!  end
%!  parts = strsplit(text, ',');
%!  x = zeros(1, numel(parts));
%!  for k = 1:numel(parts)
%!    x(k) = fromhex(parts{k});
%!  end
%!endfunction

%!function text = detailbits(value)
%!  % A missing detail field is the text "-", never a hex number.
%!  if isempty(value)
%!    text = '-';
%!  else
%!    text = hexbits(value);
%!  end
%!endfunction

%!function [got, ok] = actual(name, args)
%!  % Call one sample function; ok is false when the row needs a catalog callback.
%!  ok = true;
%!  got = {};
%!  parts = strsplit(args, '|');
%!  switch name
%!    case 'trapezoid'
%!      [r, err] = ricemath.quad.trapezoid(hexlist(parts{1}), fromhex(parts{2}));
%!    case 'simpson'
%!      [r, err] = ricemath.quad.simpson(hexlist(parts{1}), fromhex(parts{2}));
%!    case 'trapezoid_x'
%!      [r, err] = ricemath.quad.trapezoid_x(hexlist(parts{1})', hexlist(parts{2}));
%!    otherwise
%!      ok = false;
%!      return
%!  end
%!  if isempty(err)
%!    got = {'0', hexbits(r), '', '', '-', '-', '-', '-', '-'};
%!  else
%!    got = {sprintf('%d', err.status), '-', err.field, err.reason, ...
%!           detailbits(err.expected_value), detailbits(err.found_value), ...
%!           num2str(err.expected), num2str(err.found), num2str(err.index)};
%!  end
%!endfunction

%!test
%! % Given RICEMATH_QUAD_RESULTS unset, the replay fails with a message naming it.
%! saved = getenv('RICEMATH_QUAD_RESULTS');
%! unwind_protect
%!   setenv('RICEMATH_QUAD_RESULTS');
%!   try
%!     file = getenv('RICEMATH_QUAD_RESULTS');
%!     if isempty(file)
%!       error('RICEMATH_QUAD_RESULTS must name fixture_results.tsv');
%!     end
%!     message = '';
%!   catch caught
%!     message = caught.message;
%!   end
%! unwind_protect_cleanup
%!   setenv('RICEMATH_QUAD_RESULTS', saved);
%! end_unwind_protect
%! assert(~isempty(strfind(message, 'RICEMATH_QUAD_RESULTS')));

%!test
%! % Given the fixture results file, every replayable R line agrees with the Rust core.
%! file = getenv('RICEMATH_QUAD_RESULTS');
%! if isempty(file)
%!   error('RICEMATH_QUAD_RESULTS must name fixture_results.tsv');
%! end
%! lines = strsplit(fileread(file), "\n");
%! count = 0;
%! replayed = 0;
%! skipped = 0;
%! ended = -1;
%! differences = {};
%! for k = 1:numel(lines)
%!   fields = strsplit(lines{k}, "\t", 'CollapseDelimiters', false);
%!   if strcmp(fields{1}, 'END')
%!     ended = str2double(fields{2});
%!   elseif strcmp(fields{1}, 'R')
%!     count = count + 1;
%!     if ~strcmp(fields{2}, 'f64')
%!       skipped = skipped + 1;
%!       continue
%!     end
%!     [got, ok] = actual(fields{3}, fields{4});
%!     if ~ok
%!       skipped = skipped + 1;
%!       continue
%!     end
%!     replayed = replayed + 1;
%!     want = fields([5, 6, 7, 8, 9, 10, 11, 12, 13]);
%!     if ~isequal(got, want) && numel(differences) < 10
%!       differences{end + 1} = sprintf('line %d (%s)', k, fields{3});
%!     end
%!   end
%! end
%! printf('R lines %d, replayed %d, not replayed %d, END %d\n', count, replayed, skipped, ended);
%! printf('%s\n', differences{:});
%! assert(count, ended);
%! assert(isempty(differences));
%! assert(replayed > 0);
