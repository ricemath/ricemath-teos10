function failures = run_tests()
    % RUN_TESTS Run test() on every test_*.m next to this file; return the failure count.
    %   failures = run_tests()
    %
    %   Copyright (c) 2026 Kevin J. Rice
    here = fileparts(mfilename('fullpath'));
    files = dir(fullfile(here, 'test_*.m'));
    failures = 0;
    for k = 1:numel(files)
        [passed, total] = test(files(k).name(1:end - 2), 'quiet');
        failures = failures + (total - passed) + (total == 0);
    end
    printf('run_tests: %d failure(s)\n', failures);
end
