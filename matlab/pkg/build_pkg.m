function archive = build_pkg(out_dir, mex_file)
    % BUILD_PKG Stage a binary Octave package entirely under out_dir.
    % Copyright (c) 2026 Kevin J. Rice
    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    assert(isfile(mex_file), 'build_pkg: MEX file missing');
    description = fileread(fullfile(root, 'matlab', 'pkg', 'DESCRIPTION'));
    version = regexp(description, '^Version: ([^\n]+)', 'tokens', 'once', 'lineanchors');
    assert(~isempty(version), 'build_pkg: package version missing');
    if ~isfolder(out_dir)
        [ok, message] = mkdir(out_dir);
        assert(ok, message);
    end
    staging = tempname(out_dir);
    mkdir(staging);
    cleanup = onCleanup(@() rmdir(staging, 's'));
    name = ['ricemath-teos10-' version{1}];
    package = fullfile(staging, name);
    inst = fullfile(package, 'inst');
    mkdir(inst);
    copyfile(fullfile(root, 'matlab', 'src', '*'), inst);
    copyfile(fullfile(root, 'matlab', 'generated', '+ricemath'), fullfile(inst, '+ricemath'));
    copyfile(mex_file, fullfile(inst, ['ricemath_teos10_mex.' mexext()]));
    copyfile(fullfile(root, 'matlab', 'pkg', 'DESCRIPTION'), package);
    for license = {'LICENSE-MIT', 'LICENSE-APACHE'}
        copyfile(fullfile(root, license{1}), package);
    end
    copyfile(fullfile(root, 'LICENSE-MIT'), fullfile(package, 'COPYING'));
    generator = fullfile(root, 'tools', 'matlab', 'gen_mex.py');
    [status, listed] = system(['python3 -I "' generator '" --list']);
    assert(status == 0, 'build_pkg: function listing failed');
    names = strsplit(strtrim(listed), sprintf('\n'));
    index = sprintf('ricemath-teos10 >> TEOS-10 thermodynamics\nThermodynamics\n');
    for k = 1:numel(names)
        index = [index sprintf('  ricemath.teos10.%s\n', names{k})];
    end
    index = [index sprintf('  ricemath.teos10.functions\n  ricemath.teos10.version\n')];
    fid = fopen(fullfile(package, 'INDEX'), 'w');
    assert(fid >= 0, 'build_pkg: cannot write INDEX');
    close_index = onCleanup(@() fclose(fid));
    fprintf(fid, '%s', index);
    clear close_index;
    archive = fullfile(out_dir, [name '.tar.gz']);
    tar(archive, {name}, staging);
end
