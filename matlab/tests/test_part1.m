function test_part1()
    % TEST_PART1 Gateway regressions; expected bits come from one Rust fixture_results run.
    % Copyright (c) 2026 Kevin J. Rice
end

%!function [args, want, code] = rust_row(name, failing, precision)
%! persistent lines;
%! if isempty(lines)
%!   lines = strsplit(fileread(getenv('RICEMATH_TEOS10_RESULTS')), "\n");
%! end
%! for k = 1:numel(lines)
%!   f = strsplit(lines{k}, "\t");
%!   if strcmp(f{3}, name) && strcmp(f{2}, precision) && ...
%!       ((str2double(f{6}) ~= 0) == failing)
%!     args = cellfun(@hex2num, strsplit(f{5}, ','));
%!     want = upper(strtok(f{7}, ',')); code = str2double(f{6}); return
%!   end
%! end
%! error('no Rust row for %s', name);
%!endfunction
%!function expect_error(call, want)
%! try
%!   call(); id = '';
%! catch err
%!   id = err.identifier;
%! end
%! assert(id, want);
%!endfunction
%!test
%! for precision = {'f64', 'f32'}
%!   for name = {'sr_from_sp', 'rho_t', 'sigma0'}
%!     [args, want] = rust_row(name{1}, false, precision{1});
%!     if strcmp(precision{1}, 'f32')
%!       args = single(args);
%!     end
%!     argc = num2cell(args); got = ricemath.teos10.(name{1})(argc{:});
%!     assert(dec2hex(typecast(double(got), 'uint64'), 16), want);
%!   end
%! end
%!test
%! r = ricemath.teos10.rho_t(35, [1 2 3; 4 5 6], 0);
%! assert(size(r), [2 3]); assert(r(2, 3), ricemath.teos10.rho_t(35, 6, 0));
%! s = ricemath.teos10.rho_t(single(35), [1 2 3; 4 5 6], 0);
%! assert(class(s), 'single'); assert(size(s), [2 3]);
%! assert(size(ricemath.teos10.sr_from_sp(zeros(0, 3))), [0 3]);
%!test
%! [args, ~, code] = rust_row('rho_t', true, 'f64'); argc = num2cell(args);
%! assert(mod(code, 256), 1);
%! expect_error(@() ricemath.teos10.rho_t(argc{:}), 'ricemath:teos10:invalid_input');
%! for a = {sparse([35 0]), 35 + 1i, int32(35), '35'}
%!   expect_error(@() ricemath.teos10.sr_from_sp(a{1}), 'ricemath:teos10:invalid_input');
%! end
%! expect_error(@() ricemath.teos10.rho_t(ones(2, 3), ones(3, 2), 0), ...
%!              'ricemath:teos10:invalid_input');
%! expect_error(@() ricemath.teos10.gibbs(0.5, 0, 0, 35, 10, 0), ...
%!              'ricemath:teos10:invalid_input');
%!test
%! cases = {{'version', 1}, {'functions', 1}, {'sr_from_sp', [true true], 35}};
%! for k = 1:numel(cases)
%!   expect_error(@() ricemath_teos10_mex(cases{k}{:}), 'ricemath:teos10:usage');
%! end
%!test
%! root = fullfile(fileparts(which('ricemath_teos10_call')), '..', '..');
%! txt = fileread(fullfile(root, 'Cargo.toml'));
%! tok = regexp(txt, '^version\s*=\s*"([^"]+)"', 'tokens', 'once', 'lineanchors');
%! assert(ricemath.teos10.version(), tok{1});
%! script = fullfile(root, 'tools', 'matlab', 'gen_mex.py');
%! [status, listed] = system(['python3 -I "' script '" --list']); assert(status, 0);
%! names = ricemath.teos10.functions();
%! assert(sort(strsplit(strtrim(listed), "\n")'), sort(names));
%! for k = 1:numel(names)
%!   assert(exist(fullfile(root, 'matlab', 'generated', '+ricemath', '+teos10', ...
%!                         [names{k} '.m']), 'file'), 2);
%! end
