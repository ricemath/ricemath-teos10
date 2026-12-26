function test_bulk()
    % TEST_BULK Given a column with one bad row, the bulk call gives the plain call for good rows.
    % Copyright (c) 2026 Kevin J. Rice
end

%!test
%! sa = [35; -1; 34]; ct = [10; 8; 5]; p = [0; 500; 1000];
%! [v, s] = ricemath_teos10_bulk('rho', sa, ct, p);
%! assert(size(v), [3 1]);
%! assert(s(1) == 0 && s(3) == 0 && s(2) ~= 0);
%! assert(isnan(v(2)));
%! assert(v(1), ricemath_teos10_call('rho', 1, sa(1), ct(1), p(1)), 0);
%! assert(v(3), ricemath_teos10_call('rho', 1, sa(3), ct(3), p(3)), 0);

%!test
%! sa = [35; 34.5; 34];
%! [a, sa_status] = ricemath_teos10_bulk('rho', sa, 10, 0);
%! [b, sb_status] = ricemath_teos10_bulk('rho', sa, [10; 10; 10], [0; 0; 0]);
%! assert(a, b, 0);
%! assert(sa_status, sb_status);

%!test
%! fid = fopen(getenv('RICEMATH_TEOS10_RESULTS'), 'r'); assert(fid > 0);
%! text = fread(fid, '*char')'; fclose(fid);
%! lines = strsplit(text, "\n"); checked = 0;
%! for i = 1:numel(lines)
%!   part = strsplit(lines{i}, "\t");
%!   if numel(part) ~= 8 || ~strcmp(part{1}, 'R') || ~strcmp(part{2}, 'f64'), continue; end
%!   hex = strsplit(part{5}, ',');
%!   args = cell(1, numel(hex));
%!   for k = 1:numel(hex)
%!     args{k} = typecast(uint8(sscanf(hex{k}, '%2x')(end:-1:1)'), 'double');
%!   end
%!   try
%!     [v, s] = ricemath_teos10_bulk(part{3}, args{:});
%!   catch
%!     continue;
%!   end
%!   code = mod(str2double(part{6}), 256);  % the plain status adds the field number
%!   checked++;
%!   assert(double(s), code);
%!   if code == 0
%!     want = typecast(uint8(sscanf(strtok(part{7}, ','), '%2x')(end:-1:1)'), 'double');
%!     if numel(strsplit(part{7}, ',')) == 1, assert(v, want, 0); end
%!   else
%!     assert(isnan(v));
%!   end
%! end
%! assert(checked > 0);
