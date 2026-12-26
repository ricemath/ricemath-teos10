function test_uncertain()
    % TEST_UNCERTAIN Scalar structs with value and std_dev give the reference gradient.
    % Copyright (c) 2026 Kevin J. Rice
end

%!function rows = reference_rows()
%!  root = fileparts(fileparts(fileparts(which('test_uncertain'))));
%!  lines = strsplit(fileread(fullfile(root, 'tests', 'data', 'uncertain_reference.tsv')), "\n");
%!  rows = {};
%!  for k = 1:numel(lines)
%!    if isempty(lines{k}) || lines{k}(1) == '#' || strncmp(lines{k}, 'function', 8)
%!      continue
%!    end
%!    f = strsplit(lines{k}, "\t");
%!    rows{end + 1} = {strrep(f{1}, 'sw:', ''), str2double(f(2:4)), ...
%!                     str2double(f(5)), str2double(f(6:8))};
%!  end
%!endfunction

%!test
%! % Given the reference rows, when called with structs, value, std_dev and gradient agree.
%! rows = reference_rows();
%! checked = 0;
%! for k = 1:numel(rows)
%!   name = ['ricemath.teos10.' rows{k}{1}]; x = rows{k}{2}; v = rows{k}{3}; d = rows{k}{4};
%!   lead = {};
%!   if strncmp(rows{k}{1}, 'gibbs_ice_', 10)
%!     orders = sscanf(rows{k}{1}(11:end), '%d_%d');
%!     lead = {orders(1), orders(2)}; name = 'ricemath.teos10.gibbs_ice'; n = 2;
%!   else
%!     n = nargin(name);
%!   end
%!   u = 0.001 * (2:n + 1);
%!   args = cell(1, n);
%!   for i = 1:n
%!     args{i} = struct('value', x(i), 'std_dev', u(i));
%!   end
%!   lastwarn('');
%!   r = feval(name, lead{:}, args{:});
%!   noted = ~isempty(lastwarn());
%!   xs = num2cell(x(1:n));
%!   plain = feval(name, lead{:}, xs{:});
%!   assert(r.value, plain);
%!   assert(r.value, v, 1e-9 * max(1, abs(v)));
%!   assert(r.gradient, d(1:n), 1e-9 * max(1, max(abs(d))));
%!   if ~noted
%!     assert(r.std_dev, sqrt(sum((d(1:n) .* u) .^ 2)), 1e-9 * max(1, r.std_dev));
%!   end
%!   checked++;
%! end
%! assert(checked > 100);

%!test
%! % Given a plain number mixed with a struct and a std_dev of 0, the result is exact.
%! r = ricemath.teos10.rho_t(struct('value', 35, 'std_dev', 0), 10, 100);
%! assert(r.std_dev, 0);
%! assert(r.value, ricemath.teos10.rho_t(35, 10, 100));
%! assert(isstruct(r.unavailable));

%!test
%! % Given an input within 2 std_dev of its limit, the call warns with near_limit.
%! lastwarn('');
%! r = ricemath.teos10.rho_t(struct('value', 0.5, 'std_dev', 1), 10, 100);
%! [msg, id] = lastwarn();
%! assert(id, 'ricemath:teos10:near_limit');
%! assert(~isempty(strfind(msg, 'sa')));
%! assert(isfinite(r.value));

%!error <std_dev> ricemath.teos10.rho_t(struct('value', 35, 'std_dev', -1), 10, 100)
%!error <std_dev> ricemath.teos10.rho_t(struct('value', 35, 'std_dev', Inf), 10, 100)
%!error <std_dev> ricemath.teos10.rho_t(struct('value', 35, 'std_dev', NaN), 10, 100)
%!error <array of structs> ricemath.teos10.rho_t(struct('value', {35, 36}, 'std_dev', 0.1), 10, 100)
%!error <invalid input> ricemath.teos10.rho_t(struct('value', -1, 'std_dev', 0.1), 10, 100)

%!test
%! % Given a plain call, nothing changes: type and error forms stay the same.
%! assert(isa(ricemath.teos10.rho_t(35, 10, 100), 'double'));
%! assert(isa(ricemath.teos10.rho_t(single(35), 10, 100), 'single'));
%! [result, err] = ricemath.teos10.rho_t(-1, 10, 0);
%! assert(isempty(result)); assert(err.kind_name, 'invalid_input');
