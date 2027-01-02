function test_coverage()
    % TEST_COVERAGE Every scalar C function has a MATLAB wrapper or a stated reason.
    % Copyright (c) 2026 Kevin J. Rice
end

%!test
%! % Given the C header, when each scalar name is looked up,
%! % then a wrapper exists or an exception has a reason.
%! root = fileparts(fileparts(fileparts(which('test_coverage'))));
%! header = fileread(fullfile(root, 'capi', 'include', 'ricemath_teos10.h'));
%! toks = regexp(header, 'int32_t rm_teos10_(\w+)\(([^;]*)\);', 'tokens');
%! names = {};
%! for k = 1:numel(toks)
%!   n = toks{k}{1};
%!   % The number forms of this language come with their own task.
%!   if endsWith(n, '_ratio') || endsWith(n, '_i64'), continue; end
%!   if ~endsWith(n, '_f32') && ~isempty(strfind(toks{k}{2}, 'rm_teos10_error_detail'))
%!     names{end+1} = n;
%!   end
%! end
%! % Exceptions: names with no detail argument are not wrapped; reason given.
%! why = 'takes no detail argument; errors are reported by identifier ricemath:teos10:<kind name>';
%! exceptions = struct('name', {'error_kind', 'error_kind_name'}, ...
%!   'reason', {why, why});
%! skip = {exceptions.name};
%! assert(numel(names) > 90);
%! for k = 1:numel(names)
%!   n = names{k};
%!   if any(strcmp(skip, n)), continue; end
%!   wrapper = fullfile(root, 'matlab', 'generated', '+ricemath', '+teos10', [n '.m']);
%!   assert(exist(wrapper, 'file') == 2, ['missing MATLAB wrapper: ' n]);
%! end
