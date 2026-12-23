function test_freezing_air()
    % TEST_FREEZING_AIR Replay the independent air freezing reference rows.
    % Copyright (c) 2026 Kevin J. Rice
    % Given each precision's reference rows, values meet the Rust bound and errors name inputs.
    root = fileparts(fileparts(fileparts(which('test_freezing_air'))));
    for single_precision = [false true]
        suffix = '';
        epsilon = 2^-52;
        if single_precision
            suffix = '_f32';
            epsilon = 2^-23;
        end
        path = fullfile(root, 'tests', 'data', ['freezing_air' suffix '.tsv']);
        lines = strsplit(strtrim(fileread(path)), "\n");
        rows = 0;
        for i = 1:numel(lines)
            if strncmp(lines{i}, '#', 1) || strncmp(lines{i}, 'function', 8)
                continue
            end
            f = strsplit(lines{i}, "\t");
            args = num2cell(str2double(f(2:4)));
            if single_precision
                args = cellfun(@single, args, 'UniformOutput', false);
            end
            [got, err] = ricemath.teos10.(f{1})(args{:});
            if strcmp(f{5}, '-')
                assert(isempty(err));
                bound = str2double(f{8}) * epsilon * str2double(f{7});
                assert(abs(double(got) - str2double(f{6})) <= bound);
            else
                assert(isempty(got));
                assert(err.kind_name, 'invalid_input');
                assert(err.field, strrep(f{5}, 'InvalidInput:', ''));
            end
            rows = rows + 1;
        end
        assert(rows, 110);
    end
end

%!test
%! % Given each precision reference file, all values and named errors agree.
%! test_freezing_air();
