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

%!function [sa, ct, p] = stats_inputs(rows)
%!  i = (0:rows - 1)';
%!  sa = 30 + 7 * sin(i / 7); sa(1:37:rows) = -5;
%!  ct = 10 + mod(i, 5); p = zeros(rows, 1);
%!endfunction

%!test
%! % Given failed rows, when the bulk call asks for statistics, then they equal a second pass.
%! [sa, ct, p] = stats_inputs(400);
%! [v, s, st] = ricemath_teos10_bulk('rho', sa, ct, p, 'Limits', [1020 1026], ...
%!                                    'Histogram', [1015 1035 8]);
%! ok = s == 0; good = v(ok); rows = find(ok) - 1;
%! assert(any(~ok));
%! assert(st.summary.count, numel(good));
%! assert(st.summary.failed, sum(~ok));
%! assert(st.summary.mean, mean(good), 1e-12 * abs(mean(good)));
%! assert(st.summary.variance, var(good), 1e-9 * var(good));
%! [mn, imn] = min(good); [mx, imx] = max(good);
%! assert(st.summary.min_value, mn, 0); assert(st.summary.max_value, mx, 0);
%! assert(st.summary.min_row, rows(imn)); assert(st.summary.max_row, rows(imx));
%! assert(st.limits.below, [sum(good < 1020); sum(good < 1026)]);
%! assert(st.limits.below + st.limits.at_or_above, [numel(good); numel(good)]);
%! assert(st.histogram.below, sum(good < 1015));
%! assert(st.histogram.above, sum(good >= 1035));
%! assert(st.histogram.below + sum(st.histogram.counts) + st.histogram.above, numel(good));

%!test
%! % Given present code, when it calls with no statistics, then it gets the same values.
%! [sa, ct, p] = stats_inputs(50);
%! [v1, s1] = ricemath_teos10_bulk('rho', sa, ct, p);
%! [v2, s2, st] = ricemath_teos10_bulk('rho', sa, ct, p, 'Limits', []);
%! assert(v2, v1, 0); assert(s2, s1);
%! assert(st.first_row, 50);

%!test
%! % Given chunks and two parts, when they are joined, then the result equals one call.
%! [sa, ct, p] = stats_inputs(400);
%! groups = mod((1:400)', 3);
%! opts = {'Limits', 1024, 'Histogram', [1015 1035 8]};
%! [~, ~, whole] = ricemath_teos10_bulk('rho', sa, ct, p, opts{:}, 'Groups', groups);
%! cut = 150;
%! r1 = 1:cut; r2 = cut + 1:400;
%! [~, ~, a] = ricemath_teos10_bulk('rho', sa(r1), ct(r1), p(r1), opts{:}, 'Groups', groups);
%! [~, ~, a] = ricemath_teos10_bulk('rho', sa(r2), ct(r2), p(r2), 'Stats', a);
%! assert(a.first_row, 400);
%! assert(a.summary.count, whole.summary.count);
%! assert(a.summary.mean, whole.summary.mean, 1e-12 * abs(whole.summary.mean));
%! assert(a.groups(1).count, whole.groups(1).count);
%! assert(sum([whole.groups.count]), whole.summary.count);
%! [~, ~, p1] = ricemath_teos10_bulk('rho', sa(r1), ct(r1), p(r1), opts{:});
%! [~, ~, p2] = ricemath_teos10_bulk('rho', sa(r2), ct(r2), p(r2), opts{:}, 'FirstRow', cut);
%! [~, ~, one] = ricemath_teos10_bulk('rho', sa, ct, p, opts{:});
%! % Given two summaries, when merged, then they equal the whole run.
%! sm = ricemath_teos10_summary_merge(p1.summary, p2.summary);
%! assert(sm.count, one.summary.count); assert(sm.failed, one.summary.failed);
%! assert(sm.mean, one.summary.mean, 1e-12 * abs(one.summary.mean));
%! assert(sm.m2, one.summary.m2, 1e-9 * one.summary.m2);
%! assert(sm.min_row, one.summary.min_row); assert(sm.max_row, one.summary.max_row);
%! empty = ricemath_teos10_bulk_stats();
%! assert(ricemath_teos10_summary_merge(empty.summary, sm), sm);
%! assert(ricemath_teos10_summary_merge(sm, empty.summary), sm);
%! m = ricemath_teos10_bulk_merge(p1, p2);
%! assert(m.summary.count, one.summary.count); assert(m.summary.failed, one.summary.failed);
%! assert(m.summary.mean, one.summary.mean, 1e-12 * abs(one.summary.mean));
%! assert(m.summary.m2, one.summary.m2, 1e-9 * one.summary.m2);
%! assert(m.summary.min_value, one.summary.min_value, 0);
%! assert(m.summary.max_row, one.summary.max_row);
%! assert(m.limits, one.limits); assert(m.histogram, one.histogram);

%!test
%! % Given empty input, invalid values and unmatched parts, then the behaviour is that of Rust.
%! opts = {'Limits', 1, 'Histogram', [0 1 2]};
%! [~, ~, e] = ricemath_teos10_bulk('rho', zeros(0, 1), 10, 0, opts{:});
%! assert(e.summary.count, 0); assert(isnan(e.summary.mean)); assert(isnan(e.summary.min_value));
%! [~, ~, b] = ricemath_teos10_bulk('rho', [-1; -2; NaN], 10, 0, opts{:});
%! assert(b.summary.count, 0); assert(b.summary.failed, 3); assert(isnan(b.summary.variance));
%! s1 = ricemath_teos10_bulk_stats('Limits', 1); s2 = ricemath_teos10_bulk_stats('Limits', 2);
%! fail('ricemath_teos10_bulk_merge(s1, s2)', 'do not match');
%! fail('ricemath_teos10_bulk_stats(''Histogram'', [0 1 0])', '1 bin');
%! fail('ricemath_teos10_bulk(''rho'', 35, 10, 0, ''Histogram'', [1 1 4])', 'bad histogram');

%!test
%! % Given generated oracle values, when their summaries merge, then a second pass agrees.
%! root = fileparts(fileparts(fileparts(which('test_bulk'))));
%! text = fileread(fullfile(root, 'tests', 'data', 'freezing_air.tsv'));
%! lines = strsplit(text, "\n"); values = []; empty = ricemath_teos10_bulk_stats();
%! merged = empty.summary;
%! for k = 1:numel(lines)
%!   f = strsplit(lines{k}, "\t");
%!   if numel(f) ~= 8 || ~strcmp(f{5}, '-'), continue; end
%!   v = str2double(f{6}); row = numel(values); values(end+1) = v;
%!   one = empty.summary; one.count = 1; one.mean = v;
%!   one.min_row = row; one.max_row = row; one.min_value = v; one.max_value = v;
%!   merged = ricemath_teos10_summary_merge(merged, one);
%! end
%! assert(~isempty(values)); assert(merged.count, numel(values));
%! assert(merged.mean, mean(values), 1e-12);
%! assert(merged.m2, sum((values - mean(values)).^2), 1e-9 * merged.m2);
%! assert(merged.min_value, min(values)); assert(merged.max_value, max(values));
