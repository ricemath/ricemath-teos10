function test_docs(document)
    % TEST_DOCS Keep the example, its output, and the API table checked.
    % Copyright (c) 2026 Kevin J. Rice
    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    if nargin == 0
        document = fileread(fullfile(root, 'docs', 'matlab.md'));
    end
    script = fileread(fullfile(root, 'matlab', 'examples', 'example.m'));
    block = regexp(document, '```matlab\n([\s\S]*?)```', 'tokens');
    assert(any(cellfun(@(b) strcmp(b{1}, script), block)), 'example script differs');
    expected = regexp(document, ...
                      '<!-- expected output of matlab/examples/example.m -->\s*```text\n([\s\S]*?)```', ...
                      'tokens', 'once');
    assert(~isempty(expected), 'example output block missing');
    actual = evalc(script);
    want = strsplit(expected{1}, sprintf('\n'));
    got = strsplit(actual, sprintf('\n'));
    for k = 1:max(numel(want), numel(got))
        assert(k <= numel(want) && k <= numel(got), ...
               sprintf('example output line %d missing or extra', k));
        assert(strcmp(want{k}, got{k}), sprintf('example output line %d differs', k));
    end
    names = ricemath.teos10.functions();
    for k = 1:numel(names)
        assert(~isempty(strfind(document, ['`rm_teos10_' names{k} '`'])), ...
               ['undocumented C export: ' names{k}]);
        assert(~isempty(strfind(document, ['ricemath.teos10.' names{k} '('])), ...
               ['undocumented MATLAB call: ' names{k}]);
    end
end

%!test
%! % Given the document, when checked, then script, output and API agree.
%! test_docs();

%!test
%! % Given one changed output line, when checked, then its line is named.
%! root = fileparts(fileparts(fileparts(which('test_docs'))));
%! document = fileread(fullfile(root, 'docs', 'matlab.md'));
%! marker = '<!-- expected output of matlab/examples/example.m -->';
%! start = strfind(document, marker);
%! tail = document(start:end);
%! tail = strrep(tail, 'sa_from_sp:', 'changed:');
%! caught = false;
%! try
%!   test_docs([document(1:start - 1) tail]);
%! catch err
%!   caught = true;
%!   assert(~isempty(strfind(err.message, 'example output line 1 differs')));
%! end
%! assert(caught, 'changed output was accepted');
