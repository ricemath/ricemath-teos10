function test_derivs_replay()
    % TEST_DERIVS_REPLAY Replay the reference rows of the five derivative and melting functions.
    % Copyright (c) 2026 Kevin J. Rice
end

%!function rows = read_rows(path)
%! fid = fopen(path, 'r'); assert(fid > 0, ['cannot open ' path]);
%! cleaner = onCleanup(@() fclose(fid));
%! lines = strsplit(fread(fid, '*char')', "\n");
%! rows = {}; header = false;
%! for i = 1:numel(lines)
%!   l = lines{i};
%!   if isempty(l) || l(1) == '#', continue; end
%!   if ~header, header = true; continue; end
%!   rows{end+1} = strsplit(l, "\t");
%! end
%!endfunction

%!function check_row(y, o, scale, k, epsv, x)
%! % Route O bound k*eps*scale; route X bound adds |x-o|; NaN x means no route X value.
%! bound = k * epsv * scale;
%! assert(abs(double(y) - o) <= bound, sprintf('O: y=%g o=%g bound=%g', double(y), o, bound));
%! if ~isnan(x)
%!   assert(abs(double(y) - x) <= bound + abs(x - o), sprintf('X: y=%g x=%g', double(y), x));
%! end
%!endfunction

%!function e = eps_of(T)
%! if strcmp(T, 'single'), e = double(eps('single')); else, e = eps; end
%!endfunction

%!test
%! % Given the CT and pt derivative rows in double and single,
%! % when replayed, then each output meets its bound.
%! root = fileparts(fileparts(fileparts(which('test_derivs_replay'))));
%! for name = {'ct_derivs.tsv', 'ct_derivs_f32.tsv'}
%!   T = 'double'; if ~isempty(strfind(name{1}, '_f32')), T = 'single'; end
%!   rows = read_rows(fullfile(root, 'tests', 'data', name{1}));
%!   counted = 0;
%!   for k = 1:numel(rows)
%!     f = rows{k};
%!     sa = cast(str2double(f{2}), T); a = cast(str2double(f{3}), T); p = cast(str2double(f{4}), T);
%!     comp = str2double(f{5}) + 1;
%!     switch f{1}
%!       case 'ct_first_derivatives'
%!         nout = 2;
%!         call = @(s, q, r) ricemath.teos10.ct_first_derivatives(s, q);
%!       case 'ct_first_derivatives_wrt_t'
%!         nout = 3;
%!         call = @(s, q, r) ricemath.teos10.ct_first_derivatives_wrt_t(s, q, r);
%!       case 'pt_first_derivatives'
%!         nout = 2;
%!         call = @(s, q, r) ricemath.teos10.pt_first_derivatives(s, q);
%!       otherwise, continue;
%!     end
%!     vals = cell(1, 3);
%!     if strncmp(f{6}, 'InvalidInput', 12)
%!       try
%!         [vals{1:nout}] = call(sa, a, p);
%!       catch err
%!         assert(strcmp(err.identifier, 'ricemath:teos10:invalid_input'));
%!         counted = counted + 1;
%!         continue;
%!       end
%!       error('expected an invalid input error');
%!     end
%!     [vals{1:nout}] = call(sa, a, p);
%!     check_row(vals{comp}, str2double(f{7}), str2double(f{8}), ...
%!               str2double(f{9}), eps_of(T), str2double(f{10}));
%!     counted = counted + 1;
%!   end
%!   assert(counted > 150);
%! end

%!test
%! % Given the melting into-seawater rows in double and single,
%! % when replayed, then each output meets its bound.
%! root = fileparts(fileparts(fileparts(which('test_derivs_replay'))));
%! for name = {'melting.tsv', 'melting_f32.tsv'}
%!   T = 'double'; if ~isempty(strfind(name{1}, '_f32')), T = 'single'; end
%!   rows = read_rows(fullfile(root, 'tests', 'data', name{1}));
%!   counted = 0;
%!   for k = 1:numel(rows)
%!     f = rows{k};
%!     if ~strcmp(f{1}, 'melting_ice_into_seawater'), continue; end
%!     args = cell(1, 5);
%!     for j = 1:5, args{j} = cast(str2double(f{2 + j}), T); end
%!     vals = cell(1, 2);
%!     if strncmp(f{8}, 'InvalidInput', 12)
%!       try
%!         [vals{1:2}] = ricemath.teos10.melting_ice_into_seawater(args{:});
%!       catch err
%!         assert(strcmp(err.identifier, 'ricemath:teos10:invalid_input'));
%!         counted = counted + 1;
%!         continue;
%!       end
%!       error('expected an invalid input error');
%!     end
%!     [vals{1:2}] = ricemath.teos10.melting_ice_into_seawater(args{:});
%!     if strcmp(f{2}, 'sa'), comp = 1; else, comp = 2; end
%!     check_row(vals{comp}, str2double(f{9}), str2double(f{10}), ...
%!               str2double(f{11}), eps_of(T), str2double(f{12}));
%!     counted = counted + 1;
%!   end
%!   assert(counted > 20);
%! end

%!test
%! % Given the freezing first-derivative rows in double and single,
%! % when replayed, then each output meets its bound.
%! root = fileparts(fileparts(fileparts(which('test_derivs_replay'))));
%! for name = {'freezing3.tsv', 'freezing3_f32.tsv'}
%!   T = 'double'; if ~isempty(strfind(name{1}, '_f32')), T = 'single'; end
%!   rows = read_rows(fullfile(root, 'tests', 'data', name{1}));
%!   nd = 0; counted = 0;
%!   for k = 1:numel(rows)
%!     f = rows{k};
%!     if ~strcmp(f{1}, 'ct_freezing_first_derivatives'), continue; end
%!     a1 = cast(str2double(f{2}), T); a2 = cast(str2double(f{3}), T);
%!     comp = mod(nd, 2) + 1; nd = nd + 1;
%!     vals = cell(1, 2);
%!     if strncmp(f{4}, 'InvalidInput', 12)
%!       try
%!         [vals{1:2}] = ricemath.teos10.ct_freezing_first_derivatives(a1, a2);
%!       catch err
%!         assert(strcmp(err.identifier, 'ricemath:teos10:invalid_input'));
%!         counted = counted + 1;
%!         continue;
%!       end
%!       error('expected an invalid input error');
%!     end
%!     [vals{1:2}] = ricemath.teos10.ct_freezing_first_derivatives(a1, a2);
%!     check_row(vals{comp}, str2double(f{5}), str2double(f{6}), ...
%!               str2double(f{7}), eps_of(T), str2double(f{8}));
%!     counted = counted + 1;
%!   end
%!   assert(counted > 40);
%! end
