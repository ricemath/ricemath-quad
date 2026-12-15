function archive = build_pkg(out_dir, mex_file)
    % BUILD_PKG Stage a binary Octave package outside the repository.
    % Usage: archive = build_pkg(out_dir, mex_file); inputs: output folder and built MEX.
    % Output: absolute tar.gz path; errors: invalid paths, metadata or failed copy/archive.
    % Copyright (c) 2026 Kevin J. Rice
    assert(ischar(out_dir) && isrow(out_dir) && ~isempty(out_dir), ...
           'build_pkg requires a nonempty output path');
    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    repo = canonicalize_file_name(root);
    ancestor = make_absolute_filename(out_dir);
    suffix = '';
    while exist(ancestor, 'dir') ~= 7
        [parent, leaf] = fileparts(ancestor);
        suffix = fullfile(leaf, suffix);
        ancestor = parent;
    end
    out_dir = fullfile(canonicalize_file_name(ancestor), suffix);
    assert(~strcmp(out_dir, repo) && ...
           ~strncmp(out_dir, [repo filesep()], numel(repo) + 1), ...
           'build_pkg output must be outside the repository');
    [ok, message] = mkdir(out_dir);
    assert(ok, message);
    assert(exist(mex_file, 'file') == 3 || exist(mex_file, 'file') == 2, ...
           'build_pkg requires an existing MEX file');
    description = fileread(fullfile(root, 'matlab/pkg/DESCRIPTION'));
    version = regexp(description, 'Version: ([^\n]+)', 'tokens', 'once');
    cargo = fileread(fullfile(root, 'Cargo.toml'));
    crate_version = regexp(cargo, 'version = "([^"]+)"', 'tokens', 'once');
    assert(strcmp(version{1}, crate_version{1}), 'package version differs from Cargo.toml');
    staging = tempname(out_dir);
    mkdir(staging);
    cleanup = onCleanup(@() rmdir(staging, 's'));
    name = ['ricemath-quad-' version{1}];
    package = fullfile(staging, name);
    inst = fullfile(package, 'inst');
    mkdir(inst);
    copyfile(fullfile(root, 'matlab/src'), fullfile(package, 'src'));
    copyfile(fullfile(root, 'matlab/src/*.m'), inst);
    copyfile(fullfile(root, 'matlab/generated/+ricemath'), fullfile(inst, '+ricemath'));
    copyfile(mex_file, fullfile(inst, ['ricemath_quad_mex.' mexext()]));
    copyfile(fullfile(root, 'matlab/pkg/DESCRIPTION'), package);
    copyfile(fullfile(root, 'LICENSE-MIT'), package);
    copyfile(fullfile(root, 'LICENSE-APACHE'), package);
    copyfile(fullfile(root, 'LICENSE-MIT'), fullfile(package, 'COPYING'));
    generator = fullfile(root, 'tools/matlab/gen_mex.py');
    quote = @(s) ['''' strrep(s, '''', '''"''"''') ''''];
    [status, names] = system(['python3 -I ' quote(generator) ' --list']);
    assert(status == 0, 'cannot list C wrappers for INDEX');
    names = strsplit(strtrim(names));
    index = fopen(fullfile(package, 'INDEX'), 'w');
    assert(index >= 0, 'cannot write INDEX');
    close_index = onCleanup(@() fclose(index));
    fprintf(index, 'ricemath-quad >> RiceMath quadrature\nIntegration and utilities\n');
    for k = 1:numel(names)
        fprintf(index, ' ricemath.quad.%s\n', names{k});
    end
    clear close_index;
    archive = fullfile(out_dir, [name '.tar.gz']);
    tar(archive, {name}, staging);
end
