function failures = run_tests()
    % RUN_TESTS  Run test() on every matlab/tests/test_*.m file and return the failure count.
    %
    %   failures = run_tests()
    %
    % Outputs: failures, the number of failed %!test blocks (0 means green).
    % Errors: none.
    %
    % Copyright (c) 2026 Kevin J. Rice
    files = dir(fullfile(fileparts(mfilename('fullpath')), 'test_*.m'));
    failures = double(isempty(files));
    for k = 1:numel(files)
        [~, base] = fileparts(files(k).name);
        [passed, total] = test(base, 'quiet');
        printf('%s: %d of %d passed\n', base, passed, total);
        failures = failures + (total - passed);
    end
end
