function test_pkg(folder, mex_file)
    % TEST_PKG Install and exercise a package without checkout paths.
    % Copyright (c) 2026 Kevin J. Rice
    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    if nargin == 0
        folder = tempname();
        mkdir(folder);
        cleanup = onCleanup(@() rmdir(folder, 's'));
        mex_file = which('ricemath_teos10_mex');
        quote = @(s) strrep(s, char(39), [char(39) char(39)]);
        code = sprintf('addpath(''%s''); test_pkg(''%s'', ''%s'');', ...
                       quote(fileparts(mfilename('fullpath'))), quote(folder), quote(mex_file));
        shell_code = [char(39) strrep(code, char(39), ...
                                     [char(39) '"' char(39) '"' char(39)]) char(39)];
        [status, output] = system(['octave --no-gui --norc --quiet --eval ' shell_code]);
        assert(status == 0, output);
        return
    end
    addpath(fullfile(root, 'matlab', 'src'), fullfile(root, 'matlab', 'generated'), ...
            fileparts(mex_file));
    addpath(fullfile(root, 'matlab', 'pkg'));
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

%!test
%! % Given a built archive, when locally installed and loaded, then it works alone.
%! test_pkg();
