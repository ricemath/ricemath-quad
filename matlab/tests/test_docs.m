function test_docs(document)
    % TEST_DOCS Check user page structure, public calls and printed results.
    % Usage: test_docs(document); input: optional document text; output: none.
    % Copyright (c) 2026 Kevin J. Rice
    if nargin == 0
        document = fileread('docs/matlab.md');
    end
    check_structure(document);
    [status, names] = system('python3 -I tools/matlab/gen_mex.py --list');
    assert(status == 0, 'cannot list C wrappers');
    names = strsplit(strtrim(names));
    for k = 1:numel(names)
        name = names{k};
        heading = ['### `' name '`'];
        pattern = [regexptranslate('escape', heading) '\n(.*?)(?=\n##|\z)'];
        section = regexp(document, pattern, 'tokens', 'once');
        assert(~isempty(section), ['missing function section: ' name]);
        check_function(section{1}, name);
        assert(~isempty(strfind(document, ['[`' name '`](#' name ')'])), ...
               ['missing index link: ' name]);
    end
    quick = regexp(document, '## Quick start\n(.*?)\n## Functions', 'tokens', 'once');
    check_examples(quick{1}, 'quick start', 2);
    errors = regexp(document, '## Errors\n(.*?)\n## Number types', 'tokens', 'once');
    check_examples(errors{1}, 'two-output error form', 1);
end

function check_structure(document)
    % Check the user workflow and reject internal project text.
    assert(~isempty(regexp(document, '^# [^\n]+\n\n\*\*Languages:\*\*', 'once')), ...
           'title and Languages bar missing');
    headings = regexp(document, '(?m)^## ([^\n]+)', 'tokens');
    headings = cellfun(@(item) item{1}, headings, 'UniformOutput', false);
    assert(isequal(headings, {'Install', 'Quick start', 'Functions', 'Errors', ...
                              'Number types', 'Accuracy', 'Release notes', 'Help', ...
                              'Technical notes'}), 'user section order differs');
    reference = fileread('docs/pages/functions.md');
    overview = regexp(reference, '## In plain words\n\n(.*?)\n\n', 'tokens', 'once');
    before_install = regexp(document, '^(.*?)\n## Install', 'tokens', 'once');
    assert(~isempty(strfind(before_install{1}, overview{1})), 'plain overview missing');
    link = ['[MATLAB and Octave](https://github.com/ricemath/' ...
            'ricemath-quad/blob/main/docs/matlab.md)'];
    assert(~isempty(strfind(document, link)), ...
           'MATLAB language link missing');
    banned = {'## Status', '## Why this route', '## Lint and tests', 'PLAN.md', ...
              'dev-0', 'mutants', 'fixture', 'route O', 'route X', 'names no overlap'};
    for k = 1:numel(banned)
        assert(isempty(strfind(lower(document), lower(banned{k}))), ...
               ['banned text: ' banned{k}]);
    end
    footer = regexp(reference, '---\n\*\*\[justanyone.com\].*', 'match', 'once');
    assert(length(document) >= length(footer) && ...
           strcmp(strtrim(document(end - length(footer) + 1:end)), strtrim(footer)), ...
           'user footer missing');
end

function check_function(section, name)
    % Check all required fields, table columns, a call and its example.
    fields = {'In plain words', 'Call', 'Inputs', 'Result', 'Errors', 'Example', 'Method'};
    for k = 1:numel(fields)
        assert(~isempty(strfind(section, ['**' fields{k} ':**'])), ...
               [name ': missing ' fields{k}]);
    end
    assert(~isempty(strfind(section, '| Name | Type | Unit | Meaning | Limits |')), ...
           [name ': input table missing']);
    assert(~isempty(strfind(section, ['ricemath.quad.' name '('])), ...
           [name ': package call missing']);
    check_examples(section, name, 1);
end

function check_examples(section, name, count)
    % Execute each documented example and compare every printed byte.
    blocks = regexp(section, '```matlab\n(.*?)```\s+```text\n(.*?)```', 'tokens');
    assert(numel(blocks) == count, [name ': checked example missing']);
    for k = 1:numel(blocks)
        actual = evalc(blocks{k}{1});
        assert(strcmp(actual, blocks{k}{2}), [name ': example output differs']);
    end
end

%!test
%! % Given the guide, when checked, then every public section and example is complete.
%! test_docs();

%!test
%! % Given a damaged page, when checked, then missing fields and wrong output fail.
%! document = fileread('docs/matlab.md');
%! changes = {'### `qag`', '**In plain words:**', '**Call:**', '**Inputs:**', ...
%!            '**Result:**', '**Errors:**', '**Example:**', '**Method:**', ...
%!            '| Name | Type | Unit | Meaning | Limits |', '[`qag`](#qag)', ...
%!            '<!-- user-page -->', 'Water: 36.00 L', '## Accuracy', ...
%!            'Error: invalid_input; no result: 1'};
%! for k = 1:numel(changes)
%!     damaged = strrep(document, changes{k}, 'BROKEN');
%!     caught_error = false;
%!     try
%!         test_docs(damaged);
%!     catch
%!         caught_error = true;
%!     end
%!     assert(caught_error, ['accepted damaged page: ' changes{k}]);
%! end

%!test
%! % Given internal text, when checked, then it fails even after technical notes.
%! document = fileread('docs/matlab.md');
%! caught_error = false;
%! try
%!     test_docs(strrep(document, '## Technical notes', sprintf('## Technical notes\nfixture')));
%! catch
%!     caught_error = true;
%! end
%! assert(caught_error);
