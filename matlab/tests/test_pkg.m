function test_pkg()
    % TEST_PKG Install and exercise a package without checkout paths.
    % Copyright (c) 2026 Kevin J. Rice
    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    old_path = path();
    [old_prefix, old_arch] = pkg('prefix');
    old_list = pkg('local_list');
    folder = tempname();
    mkdir(folder);
    cleanup = onCleanup(@() restore_package(folder, old_path, old_prefix, old_arch, old_list));
    addpath(fullfile(root, 'matlab', 'pkg'));
    mex_file = which('ricemath_teos10_mex');
    expected = ricemath.teos10.rho_t(35, 10, 1000);
    archive = build_pkg(fullfile(folder, 'build'), mex_file);
    assert(isfile(archive));
    pkg('prefix', fullfile(folder, 'prefix'), fullfile(folder, 'arch'));
    pkg('local_list', fullfile(folder, 'packages'));
    pkg('install', '-local', archive);
    rmpath(fullfile(root, 'matlab', 'src'), fullfile(root, 'matlab', 'generated'), ...
            fileparts(mex_file));
    clear ricemath_teos10_mex ricemath_teos10_call;
    pkg('load', 'ricemath-teos10');
    assert(strncmp(which('ricemath_teos10_mex'), folder, numel(folder)));
    assert(strncmp(which('ricemath.teos10.rho_t'), folder, numel(folder)));
    assert(ricemath.teos10.rho_t(35, 10, 1000), expected);
    assert(isa(ricemath.teos10.rho_t(single(35), 10, 1000), 'single'));
    pkg('unload', 'ricemath-teos10');
    pkg('uninstall', '-local', 'ricemath-teos10');
    assert(isempty(pkg('list', 'ricemath-teos10')));
end

function restore_package(folder, old_path, old_prefix, old_arch, old_list)
    % RESTORE_PACKAGE Restore session settings even after a failed assertion.
    clear ricemath_teos10_mex ricemath_teos10_call;
    path(old_path);
    pkg('prefix', old_prefix, old_arch);
    pkg('local_list', old_list);
    if isfolder(folder)
        rmdir(folder, 's');
    end
end

%!test
%! % Given a built archive, when locally installed and loaded, then it works alone.
%! test_pkg();
