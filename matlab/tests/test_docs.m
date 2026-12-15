function test_docs(document)
    % TEST_DOCS Check the example, output lines and public function inventory.
    % Usage: test_docs(document); input: optional document text; output: none.
    % Copyright (c) 2026 Kevin J. Rice
    if nargin == 0
        document = fileread('docs/matlab.md');
    end
    script = fileread('matlab/examples/example.m');
    block = regexp(document, '## Example\s+```matlab\n(.*?)```', 'tokens', 'once');
    assert(~isempty(block), 'example MATLAB block missing');
    assert(strcmp(block{1}, script), 'document MATLAB block differs from example.m');
    marker = '<!-- expected output of matlab/examples/example.m -->';
    block = regexp(document, [marker '\s+```text\n(.*?)```'], 'tokens', 'once');
    assert(~isempty(block), 'expected output block missing');
    actual = evalc(script);
    expected = strsplit(block{1}, '\n', 'CollapseDelimiters', false);
    actual = strsplit(actual, '\n', 'CollapseDelimiters', false);
    assert(numel(actual) == numel(expected), 'example output line count differs');
    for k = 1:numel(expected)
        assert(strcmp(actual{k}, expected{k}), ...
               sprintf('example output line %d: expected "%s", got "%s"', ...
                       k, expected{k}, actual{k}));
    end
    [status, names] = system('python3 -I tools/matlab/gen_mex.py --list');
    assert(status == 0, 'cannot list C wrappers');
    names = strsplit(strtrim(names));
    for k = 1:numel(names)
        assert(~isempty(strfind(document, ['ricemath.quad.' names{k} '('])), ...
               ['undocumented function: ' names{k}]);
    end
end

%!test
%! % Given the guide, when the example runs, then script, output and API inventory agree.
%! test_docs();

%!test
%! % Given a changed output line, when checked, then the error names that line.
%! document = fileread('docs/matlab.md');
%! marker = '<!-- expected output of matlab/examples/example.m -->';
%! position = strfind(document, marker);
%! document = [document(1:position - 1), ...
%!             strrep(document(position:end), 'Gauss-Legendre: ', 'Changed result: ')];
%! message = '';
%! try
%!     test_docs(document);
%! catch caught
%!     message = caught.message;
%! end
%! assert(~isempty(strfind(message, 'example output line 1:')));
