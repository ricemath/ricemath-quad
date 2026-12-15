function test_pkg()
    % TEST_PKG Build, install and load an isolated Octave package.
    % Usage: test_pkg(); inputs: none; output: none; errors: assertion failure.
    % Copyright (c) 2026 Kevin J. Rice
    root = tempname();
    mkdir(root);
    saved_path = path();
    entries = strsplit(saved_path, pathsep());
    path(strjoin(cellfun(@make_absolute_filename, entries, 'UniformOutput', false), pathsep()));
    [prefix, archprefix] = pkg('prefix');
    local_list = pkg('local_list');
    global_list = pkg('global_list');
    cleanup = onCleanup(@() restore_package(root, saved_path, prefix, archprefix, ...
                                            local_list, global_list));
    addpath(fullfile(pwd(), 'matlab/pkg'));
    mex_file = which('ricemath_quad_mex');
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
    pkg('prefix', fullfile(root, 'installed'), fullfile(root, 'arch'));
    pkg('local_list', fullfile(root, 'local_packages'));
    pkg('global_list', fullfile(root, 'global_packages'));
    pkg('install', '-local', archive);
    rmpath(fullfile(pwd(), 'matlab/src'), fullfile(pwd(), 'matlab/generated'), ...
           fileparts(mex_file));
    pkg('load', 'ricemath-quad');
    assert(strncmp(which('ricemath_quad_call'), root, numel(root)));
    assert(strncmp(which('ricemath_quad_mex'), root, numel(root)));
    assert(strncmp(which('ricemath.quad.trapezoid'), root, numel(root)));
    assert(ricemath.quad.trapezoid([1, 2, 3], 0.5), 2);
end

function restore_package(root, saved_path, prefix, archprefix, local_list, global_list)
    % RESTORE_PACKAGE Restore package settings and remove temporary artifacts on any exit.
    if strcmp(pkg('local_list'), fullfile(root, 'local_packages'))
        installed = pkg('list');
        for k = 1:numel(installed)
            if strcmp(installed{k}.name, 'ricemath-quad')
                pkg('uninstall', '-local', 'ricemath-quad');
            end
        end
    end
    if ~strcmp(pkg('prefix'), prefix)
        pkg('prefix', prefix, archprefix);
    end
    if ~strcmp(pkg('local_list'), local_list)
        pkg('local_list', local_list);
    end
    if ~strcmp(pkg('global_list'), global_list)
        pkg('global_list', global_list);
    end
    path(saved_path);
    rmdir(root, 's');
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
