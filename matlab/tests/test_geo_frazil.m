function test_geo_frazil()
    % TEST_GEO_FRAZIL Streamfunction and frazil results against tests/data/geo_frazil.tsv.
    % Copyright (c) 2026 Kevin J. Rice
end

%!function rows = reference(name)
%!  root = fileparts(fileparts(fileparts(which('test_geo_frazil'))));
%!  lines = strsplit(strtrim(fileread(fullfile(root, 'tests', 'data', 'geo_frazil.tsv'))), "\n");
%!  keep = lines(strncmp(lines, [name "\t"], numel(name) + 1));
%!  values = cellfun(@(l) str2double(strsplit(l, "\t")(2:end)), keep', 'UniformOutput', false);
%!  rows = cell2mat(values);
%!  assert(~isempty(rows) && all(isfinite(rows(:))));
%!endfunction
%!function near(got, want, rel)
%!  assert(all(abs(got(:) - want(:)) <= rel * max(abs(want(:)), 1e-12)));
%!endfunction
%!test
%! % Given the reference profile, both streamfunctions give one column per bottle.
%! r = reference('geo_strf_dyn_height_trapz');
%! dh = ricemath.teos10.geo_strf_dyn_height_trapz(r(:, 1), r(:, 2)', r(:, 3), 1000);
%! mont = ricemath.teos10.geo_strf_montgomery_trapz(r(:, 1), r(:, 2), r(:, 3), 1000);
%! assert(size(dh), [rows(r) 1]); assert(size(mont), [rows(r) 1]);
%! near(dh, r(:, 4), 1e-10); near(mont, r(:, 5), 1e-10);
%! single_dh = ricemath.teos10.geo_strf_dyn_height_trapz(single(r(:, 1)), r(:, 2), r(:, 3), 1000);
%! assert(class(single_dh), 'single');
%!test
%! % Given reference states, the three-output frazil functions agree with the reference.
%! for name = {'frazil_properties', 'frazil_properties_potential', 'frazil_ratios_adiabatic'}
%!   r = reference(name{1});
%!   [a, b, c] = ricemath.teos10.(name{1})(r(:, 1), r(:, 2), r(:, 3));
%!   near([a b c], r(:, 4:6), 1e-9);
%! end
%! assert(ricemath.teos10.frazil_ratios_adiabatic(r(1, 1), r(1, 2), r(1, 3)), a(1));
%!test
%! % Given invalid inputs, when the error output is asked, then every result is empty.
%! [sa, ct, w, err] = ricemath.teos10.frazil_properties(-1, 0, 0);
%! assert(isempty(sa) && isempty(ct) && isempty(w));
%! assert(err.kind_name, 'invalid_input');
%! [dh, err] = ricemath.teos10.geo_strf_dyn_height_trapz([35 35], [10 9], [10 0], 0);
%! assert(isempty(dh)); assert(err.kind_name, 'invalid_input');
