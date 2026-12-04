function test_part1()
    % TEST_PART1 Tests of part 1: the MEX gateway and the generated wrappers (run by run_tests).
    %   The expected bits are rows of the Rust example fixture_results, written by the gate in
    %   RICEMATH_TEOS10_RESULTS (one Rust run); no value is typed in this file.
    %
    %   Copyright (c) 2026 Kevin J. Rice
end

%!function d = hex_double(h)
%!  b = uint8(hex2dec(reshape(h, 2, []).'));
%!  [~, ~, endian] = computer();
%!  if endian == 'L'
%!    b = flipud(b);
%!  end
%!  d = typecast(b(:).', 'double');
%!endfunction

%!function [args, want, code] = rust_row(name, failing, precision)
%!  if nargin < 3
%!    precision = 'f64';
%!  end
%!  lines = strsplit(fileread(getenv('RICEMATH_TEOS10_RESULTS')), "\n");
%!  prefix = ["R" "\t" precision "\t" name "\t"];
%!  args = []; want = ''; code = -1;
%!  for k = 1:numel(lines)
%!    f = strsplit(lines{k}, "\t");
%!    if strncmp(lines{k}, prefix, numel(prefix)) && ((str2double(f{6}) ~= 0) == failing)
%!      args = cellfun(@hex_double, strsplit(f{5}, ','));
%!      want = f{7};
%!      code = str2double(f{6});
%!      return
%!    end
%!  end
%!  error('no row for %s', name);
%!endfunction

%!function check_bits(name, precision)
%!  [args, want] = rust_row(name, false, precision);
%!  if strcmp(precision, 'f32')
%!    args = single(args);
%!  end
%!  argc = num2cell(args);
%!  got = ricemath.teos10.(name)(argc{:});
%!  assert(dec2hex(typecast(double(got), 'uint64'), 16), upper(strtok(want, ',')));
%!endfunction

%!test
%! for precision = {'f64', 'f32'}
%!   check_bits('sr_from_sp', precision{1});
%!   check_bits('rho_t', precision{1});
%!   check_bits('sigma0', precision{1});
%! end

%!test
%! sa = 35 * ones(2, 3);
%! t = [1 2 3; 4 5 6];
%! r = ricemath.teos10.rho_t(sa, t, 0);
%! assert(size(r), [2 3]);
%! assert(r(2, 3), ricemath.teos10.rho_t(35, 6, 0));
%! s = ricemath.teos10.rho_t(single(sa), single(t), single(0));
%! assert(class(s), 'single');
%! assert(size(s), [2 3]);

%!test
%! [args, ~, code] = rust_row('rho_t', true);
%! argc = num2cell(args);
%! try
%!   ricemath.teos10.rho_t(argc{:});
%!   id = '';
%! catch err
%!   id = err.identifier;
%! end
%! assert(mod(code, 256), 1);
%! assert(id, 'ricemath:teos10:invalid_input');

%!test
%! txt = fileread(fullfile(fileparts(which('ricemath_teos10_call')), '..', '..', 'Cargo.toml'));
%! tok = regexp(txt, '^version\s*=\s*"([^"]+)"', 'tokens', 'once', 'lineanchors');
%! assert(ricemath.teos10.version(), tok{1});

%!test
%! src = fileparts(which('ricemath_teos10_call'));
%! pkg = fullfile(src, '..', 'generated', '+ricemath', '+teos10');
%! names = ricemath.teos10.functions();
%! assert(numel(names) > 0);
%! for k = 1:numel(names)
%!   assert(exist(fullfile(pkg, [names{k} '.m']), 'file'), 2);
%! end

%!test
%! cases = {{'version', 1}, {'functions', 1}, {'sr_from_sp', [true true], 35}};
%! for k = 1:numel(cases)
%!   try
%!     ricemath_teos10_mex(cases{k}{:});
%!     id = '';
%!   catch err
%!     id = err.identifier;
%!   end
%!   assert(id, 'ricemath:teos10:usage');
%! end

%!test
%! for a = {sparse([35 0]), 35 + 1i, int32(35), '35'}
%!   try
%!     ricemath.teos10.sr_from_sp(a{1});
%!     id = '';
%!   catch err
%!     id = err.identifier;
%!   end
%!   assert(id, 'ricemath:teos10:invalid_input');
%! end
%! assert(size(ricemath.teos10.sr_from_sp(zeros(0, 3))), [0 3]);

%!test
%! root = fullfile(fileparts(which('ricemath_teos10_call')), '..', '..');
%! script = fullfile(root, 'tools', 'matlab', 'gen_mex.py');
%! [status, listed] = system(['python3 -I "' script '" --list']);
%! assert(status, 0);
%! assert(sort(strsplit(strtrim(listed), "\n")'), sort(ricemath.teos10.functions()));

%!test
%! calls = {@() ricemath.teos10.rho_t(ones(2, 3), ones(3, 2), 0), ...
%!          @() ricemath.teos10.gibbs(0.5, 0, 0, 35, 10, 0)};
%! for k = 1:numel(calls)
%!   try
%!     calls{k}();
%!     id = '';
%!   catch err
%!     id = err.identifier;
%!   end
%!   assert(id, 'ricemath:teos10:invalid_input');
%! end
