function failures = run_tests()
    % RUN_TESTS Run the MATLAB/Octave binding tests and return the failure count.
    % Usage: failures = run_tests(); inputs: none; output: failed test count.
    % Copyright (c) 2026 Kevin J. Rice
    files = dir(fullfile(fileparts(mfilename('fullpath')), 'test_*.m'));
    failures = double(isempty(files));
    for k = 1:numel(files)
        [passed, total] = test(fullfile(files(k).folder, files(k).name), 'quiet');
        failures = failures + max(1, total) - passed;
    end
end
