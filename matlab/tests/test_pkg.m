function test_pkg()
    % TEST_PKG Build, install and load an isolated Octave package.
    % Usage: test_pkg(); inputs: none; output: none; errors: assertion failure.
    % Copyright (c) 2026 Kevin J. Rice
    root = tempname();
    mkdir(root);
    saved_path = path();
    [prefix, archprefix] = pkg('prefix');
    local_list = pkg('local_list');
    global_list = pkg('global_list');
    cleanup = onCleanup(@() restore_package(root, saved_path, prefix, archprefix, ...
                                            local_list, global_list));
    addpath(fullfile(pwd(), 'matlab/pkg'));
    mex_file = which('ricemath_quad_mex');
    archive = build_pkg(fullfile(root, 'build'), mex_file);
    assert(exist(archive, 'file') == 2);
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
    pkg('uninstall', '-local', 'ricemath-quad');
end

function restore_package(root, saved_path, prefix, archprefix, local_list, global_list)
    % RESTORE_PACKAGE Restore package settings and remove temporary artifacts on any exit.
    try
        pkg('uninstall', '-local', 'ricemath-quad');
    catch
        % Installation may not have reached completion.
    end
    pkg('prefix', prefix, archprefix);
    pkg('local_list', local_list);
    pkg('global_list', global_list);
    path(saved_path);
    rmdir(root, 's');
end

%!test
%! % Given a built MEX, when installed in a temporary prefix, then the package executes.
%! test_pkg();
