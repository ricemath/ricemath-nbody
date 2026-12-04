function failures = run_tests()
    % RUN_TESTS  Run test() on every matlab/tests/test_*.m file and return the failure count.
    %
    %   failures = run_tests()
    %
    % Outputs: failures, the number of failed %!test blocks (0 means green).
    % Errors: none.
    %
    % Copyright (c) 2026 Kevin J. Rice
    here = fileparts(mfilename('fullpath'));
    files = dir(fullfile(here, 'test_*.m'));
    failures = 0;
    for k = 1:numel(files)
        [~, base] = fileparts(files(k).name);
        [passed, total] = test(base, 'quiet');
        printf('%s: %d of %d passed\n', base, passed, total);
        failures = failures + (total - passed);
    end
    if isempty(files)
        failures = 1;
        disp('no test_*.m file found');
    end
end
