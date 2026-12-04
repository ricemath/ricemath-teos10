function failures = run_tests()
    % RUN_TESTS Run all test_*.m functions and return the failure count.
    % Copyright (c) 2026 Kevin J. Rice
    files = dir(fullfile(fileparts(mfilename('fullpath')), 'test_*.m'));
    failures = 0;
    for k = 1:numel(files)
        [passed, total] = test(files(k).name(1:end - 2), 'quiet');
        failures = failures + (total - passed) + (total == 0);
    end
    printf('run_tests: %d failure(s)\n', failures);
end
