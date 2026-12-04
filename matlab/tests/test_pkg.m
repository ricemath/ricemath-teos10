function test_pkg(folder, mex_file)
    % TEST_PKG Install and exercise a package without checkout paths.
    % Copyright (c) 2026 Kevin J. Rice
    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    if nargin == 0
        folder = tempname();
        mkdir(folder);
        cleanup = onCleanup(@() rmdir(folder, 's'));
        mex_file = which('ricemath_teos10_mex');
        [status, output] = run_child(folder, mex_file);
        assert(status == 0, output);
        [status, output] = run_child(folder, fullfile(folder, 'missing.mex'));
        assert(status ~= 0, ['child failure was accepted: ' output]);
        return
    end
    addpath(fullfile(root, 'matlab', 'src'), fullfile(root, 'matlab', 'generated'), ...
            fileparts(mex_file));
    addpath(fullfile(root, 'matlab', 'pkg'));
    expected = ricemath.teos10.rho_t(35, 10, 1000);
    archive = build_pkg(fullfile(folder, 'build'), mex_file);
    assert(isfile(archive));
    assert(numel(dir(fullfile(folder, 'build'))) == 3, 'staging folder was left behind');
    unpacked = fullfile(folder, 'unpacked');
    untar(archive, unpacked);
    contents = dir(unpacked);
    package = fullfile(unpacked, contents(3).name);
    description = fileread(fullfile(package, 'DESCRIPTION'));
    cargo = fileread(fullfile(root, 'Cargo.toml'));
    version = regexp(cargo, '\nversion = "([^"]+)"', 'tokens', 'once');
    assert(~isempty(strfind(description, ['Version: ' version{1}])));
    copyright = regexp(fileread(fullfile(root, 'LICENSE-MIT')), ...
                       'Copyright[^\n]+', 'match', 'once');
    assert(~isempty(strfind(description, ['Author: ' copyright])));
    assert(~isempty(strfind(description, ['Maintainer: ' copyright])));
    for license = {'LICENSE-MIT', 'LICENSE-APACHE'}
        assert(fileread(fullfile(package, license{1})), fileread(fullfile(root, license{1})));
    end
    assert(fileread(fullfile(package, 'COPYING')), fileread(fullfile(root, 'LICENSE-MIT')));
    index = fileread(fullfile(package, 'INDEX'));
    names = ricemath.teos10.functions();
    names = [names(:); {'functions'; 'version'}];
    for k = 1:numel(names)
        assert(~isempty(strfind(index, ['  ricemath.teos10.' names{k} sprintf('\n')])));
        assert(isfile(fullfile(package, 'inst', '+ricemath', '+teos10', [names{k} '.m'])));
    end
    assert(isfile(fullfile(package, 'inst', 'ricemath_teos10_call.m')));
    assert(isfile(fullfile(package, 'inst', ['ricemath_teos10_mex.' mexext()])));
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

function [status, output] = run_child(folder, mex_file)
    % RUN_CHILD Propagate both successful and failing package checks to the parent.
    quote = @(s) strrep(s, char(39), [char(39) char(39)]);
    code = sprintf(['try; addpath(''%s''); test_pkg(''%s'', ''%s''); ' ...
                    'catch err; disp(err.message); exit(1); end; exit(0);'], ...
                   quote(fileparts(mfilename('fullpath'))), quote(folder), quote(mex_file));
    shell_code = [char(39) strrep(code, char(39), ...
                                  [char(39) '"' char(39) '"' char(39)]) char(39)];
    [status, output] = system(['octave --no-gui --norc --quiet --eval ' shell_code]);
end

%!test
%! % Given a built archive, when locally installed and loaded, then it works alone.
%! test_pkg();

%!test
%! % Given a missing gateway, when building, then no output folder is created.
%! folder = tempname();
%! root = fileparts(fileparts(fileparts(which('test_pkg'))));
%! old_path = path();
%! cleanup = onCleanup(@() path(old_path));
%! addpath(fullfile(root, 'matlab', 'pkg'));
%! fail('build_pkg(folder, fullfile(folder, ''missing.mex''))', 'MEX file missing');
%! assert(~isfolder(folder));
