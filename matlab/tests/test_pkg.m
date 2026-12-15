function test_pkg(root, mex_file)
    % TEST_PKG Build, install and load an isolated Octave package.
    % Usage: test_pkg(); inputs: none; output: none; errors: assertion failure.
    % Copyright (c) 2026 Kevin J. Rice
    if nargin == 0
        root = tempname();
        mkdir(root);
        cleanup = onCleanup(@() rmdir(root, 's'));
        quote = @(s) ['''' strrep(s, '''', '''"''"''') ''''];
        escape = @(s) strrep(s, char(39), [char(39), char(39)]);
        code = sprintf('addpath(''%s''); test_pkg(''%s'', ''%s'');', ...
                       escape(fullfile(pwd(), 'matlab/tests')), escape(root), ...
                       escape(which('ricemath_quad_mex')));
        command = ['XDG_CONFIG_HOME=' quote(root) ...
                   ' octave --no-gui --no-window-system --norc --quiet --eval ' quote(code)];
        [status, output] = system(command);
        assert(status == 0, output);
        return
    end
    addpath(fullfile(pwd(), 'matlab/pkg'), fullfile(pwd(), 'matlab/src'), ...
            fullfile(pwd(), 'matlab/generated'), fileparts(mex_file));
    pkg('prefix', fullfile(root, 'installed'), fullfile(root, 'arch'));
    pkg('local_list', fullfile(root, 'local_packages'));
    pkg('global_list', fullfile(root, 'global_packages'));
    cleanup = onCleanup(@uninstall_package);
    archive = build_pkg(fullfile(root, 'build'), mex_file);
    assert(exist(archive, 'file') == 2);
    unpacked = fullfile(root, 'unpacked');
    untar(archive, unpacked);
    package = dir(fullfile(unpacked, 'ricemath-quad-*'));
    package = fullfile(unpacked, package(1).name);
    assert(strcmp(fileread(fullfile(package, 'LICENSE-MIT')), fileread('LICENSE-MIT')));
    assert(strcmp(fileread(fullfile(package, 'LICENSE-APACHE')), fileread('LICENSE-APACHE')));
    assert(strcmp(fileread(fullfile(package, 'COPYING')), fileread('LICENSE-MIT')));
    description = fileread(fullfile(package, 'DESCRIPTION'));
    copyright = regexp(fileread('LICENSE-MIT'), 'Copyright[^\n]+', 'match', 'once');
    assert(~isempty(strfind(description, ['Author: ' copyright])));
    assert(~isempty(strfind(description, ['Maintainer: ' copyright])));
    assert(~isempty(strfind(description, 'Depends: octave (>= 8.0.0)')));
    index = fileread(fullfile(package, 'INDEX'));
    for name = ricemath_quad_mex('functions')
        assert(~isempty(strfind(index, [' ricemath.quad.' name{1}])));
    end
    pkg('install', '-local', archive);
    rmpath(fullfile(pwd(), 'matlab/src'), fullfile(pwd(), 'matlab/generated'), ...
           fileparts(mex_file));
    pkg('load', 'ricemath-quad');
    assert(strncmp(which('ricemath_quad_call'), root, numel(root)));
    assert(strncmp(which('ricemath_quad_mex'), root, numel(root)));
    assert(strncmp(which('ricemath.quad.trapezoid'), root, numel(root)));
    assert(ricemath.quad.trapezoid([1, 2, 3], 0.5), 2);
end

function uninstall_package()
    % UNINSTALL_PACKAGE Remove the child process's isolated package on any exit.
    installed = pkg('list');
    for k = 1:numel(installed)
        if strcmp(installed{k}.name, 'ricemath-quad')
            pkg('uninstall', '-local', 'ricemath-quad');
        end
    end
end

%!test
%! % Given a built MEX, when installed in a temporary prefix, then the package executes.
%! test_pkg();

%!test
%! % Given an output inside the checkout, when building, then rejection precedes any write.
%! saved_path = path();
%! cleanup = onCleanup(@() path(saved_path));
%! addpath(fullfile(pwd(), 'matlab/pkg'));
%! destination = fullfile(pwd(), 'matlab/pkg/forbidden-staging');
%! assert(exist(destination, 'dir') == 0);
%! message = '';
%! try
%!     build_pkg(destination, which('ricemath_quad_mex'));
%! catch caught
%!     message = caught.message;
%! end
%! assert(~isempty(strfind(message, 'outside the repository')));
%! assert(exist(destination, 'dir') == 0);

%!test
%! % Given an empty output path, when building, then it fails before staging.
%! saved_path = path();
%! cleanup = onCleanup(@() path(saved_path));
%! addpath(fullfile(pwd(), 'matlab/pkg'));
%! message = '';
%! try
%!     build_pkg('', which('ricemath_quad_mex'));
%! catch caught
%!     message = caught.message;
%! end
%! assert(~isempty(strfind(message, 'nonempty output path')));
