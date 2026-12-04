function test_errors()
    % TEST_ERRORS Public error forms retain Rust Display text and C detail fields.
    % Copyright (c) 2026 Kevin J. Rice
end

%!test
%! % Given invalid salinity, when two outputs are requested, details replace a throw.
%! [result, err] = ricemath.teos10.rho_t(-1, 10, 0);
%! assert(isempty(result));
%! assert(err.status, 257);
%! assert(err.kind_name, 'invalid_input');
%! assert(err.field, 'sa');
%! assert(err.reason, 'must be finite and at least 0');
%! assert(err.message, 'invalid input sa: must be finite and at least 0');

%!test
%! % Given invalid salinity, when one output is requested, Rust Display text is used.
%! caught = false;
%! try
%!   result = ricemath.teos10.rho_t(-1, 10, 0);
%! catch err
%!   caught = true;
%!   assert(err.identifier, 'ricemath:teos10:invalid_input');
%!   assert(err.message, 'invalid input sa: must be finite and at least 0');
%! end
%! assert(caught);

%!test
%! % Given valid input, when two outputs are requested, the error is empty.
%! [result, err] = ricemath.teos10.rho_t(35, 10, 0);
%! assert(isscalar(result) && isfinite(result));
%! assert(isempty(err));

%!test
%! % Given each fixture error kind/precision, both forms retain status and detail.
%! lines = strsplit(strtrim(fileread(getenv('RICEMATH_TEOS10_RESULTS'))), "\n");
%! seen = zeros(2, 2);
%! for k = 1:numel(lines) - 1
%!   f = strsplit(lines{k}, "\t"); code = str2double(f{6});
%!   if code == 0, continue; end
%!   kind = mod(code, 256); precision = 1 + strcmp(f{2}, 'f32');
%!   assert(any(kind == [1 2]), 'fixture error kind coverage changed');
%!   if seen(precision, kind), continue; end
%!   seen(precision, kind) = 1;
%!   args = hex2num(char(strsplit(f{5}, ',')));
%!   if precision == 2, args = single(args); end
%!   args = num2cell(args);
%!   [result, detail] = ricemath.teos10.(f{3})(args{:});
%!   assert(isempty(result)); assert(detail.status, code);
%!   field = f{8}; if strcmp(field, '-'), field = ''; end
%!   assert(detail.field, field); assert(~isempty(detail.reason));
%!   assert(sort(fieldnames(detail)), ...
%!          sort({'status'; 'kind_name'; 'message'; 'field'; 'reason'}));
%!   if kind == 1
%!     assert(detail.kind_name, 'invalid_input');
%!     expected = ['invalid input ' field ': ' detail.reason];
%!   else
%!     assert(detail.kind_name, 'no_value'); expected = ['no value: ' detail.reason];
%!   end
%!   assert(detail.message, expected);
%!   caught = false;
%!   try
%!     result = ricemath.teos10.(f{3})(args{:});
%!   catch err
%!     caught = true;
%!     assert(err.identifier, ['ricemath:teos10:' detail.kind_name]);
%!     assert(err.message, expected);
%!   end
%!   assert(caught);
%! end
%! assert(seen, ones(2, 2));

%!test
%! % Given an array failure, two outputs discard partial results and preserve position.
%! [result, err] = ricemath.teos10.rho_t([35 -1], 10, 0);
%! assert(isempty(result)); assert(err.status, 257); assert(err.field, 'sa');
%! [result, err] = ricemath.teos10.rho_t(35, 10, -1);
%! assert(isempty(result)); assert(err.status, 769); assert(err.field, 'p');

%!test
%! % Given profile failures, an appended error preserves existing profile outputs.
%! [n2, mid, err] = ricemath.teos10.n_squared_profile([35 -1], [10 9], [0 10], 9.8);
%! assert(isempty(n2) && isempty(mid)); assert(err.kind_name, 'invalid_input');
%! assert(err.field, 'sa2'); assert(err.status, 1);
%! [tu, rr, mid, err] = ricemath.teos10.turner_profile([35 -1], [10 9], [0 10]);
%! assert(isempty(tu) && isempty(rr) && isempty(mid)); assert(err.field, 'sa2');
%! [n2, mid, err] = ricemath.teos10.n_squared_profile([35 35], [10 9], [0 10], 9.8);
%! assert(~isempty(n2) && ~isempty(mid) && isempty(err));
