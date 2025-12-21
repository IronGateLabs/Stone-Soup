%% run_octave_tests - Run all Octave/MATLAB tests for Stone Soup
%
% This script runs all unit tests for the Stone Soup MATLAB/Octave bindings.
% Tests use the MATLAB unit testing framework (functiontests).
%
% Usage:
%   octave --eval "run('run_octave_tests.m')"
%
% Requirements:
%   - GNU Octave 4.0+ or MATLAB R2013a+
%   - libstonesoup must be built and installed
%   - For Octave: MEX files should be compiled via make_octave.m

function run_octave_tests()
    % Add paths
    script_dir = fileparts(mfilename('fullpath'));
    addpath(script_dir);
    addpath(fullfile(script_dir, '+stonesoup'));
    addpath(fullfile(script_dir, 'tests'));

    fprintf('\n=== Stone Soup Octave/MATLAB Tests ===\n\n');

    % Check if we're running in Octave
    is_octave = exist('OCTAVE_VERSION', 'builtin') ~= 0;
    if is_octave
        fprintf('Running in GNU Octave %s\n\n', OCTAVE_VERSION);
    else
        fprintf('Running in MATLAB %s\n\n', version);
    end

    % Find all test files
    test_dir = fullfile(script_dir, 'tests');
    test_files = dir(fullfile(test_dir, 'test_*.m'));

    if isempty(test_files)
        error('No test files found in %s', test_dir);
    end

    fprintf('Found %d test file(s)\n\n', length(test_files));

    % Run each test file
    all_passed = true;
    total_tests = 0;
    total_passed = 0;
    total_failed = 0;

    for i = 1:length(test_files)
        test_name = test_files(i).name(1:end-2);  % Remove .m extension
        fprintf('Running %s...\n', test_name);

        try
            % Run tests using functiontests
            results = runtests(test_name);

            % Count results
            passed = sum([results.Passed]);
            failed = sum([results.Failed]);
            total = length(results);

            total_tests = total_tests + total;
            total_passed = total_passed + passed;
            total_failed = total_failed + failed;

            if failed > 0
                all_passed = false;
                fprintf('  FAILED: %d/%d tests passed\n', passed, total);
            else
                fprintf('  PASSED: %d/%d tests passed\n', passed, total);
            end
        catch err
            all_passed = false;
            total_failed = total_failed + 1;
            fprintf('  ERROR: %s\n', err.message);
        end
        fprintf('\n');
    end

    % Print summary
    fprintf('=== Test Summary ===\n');
    fprintf('Total tests: %d\n', total_tests);
    fprintf('Passed:      %d\n', total_passed);
    fprintf('Failed:      %d\n', total_failed);
    fprintf('\n');

    if all_passed
        fprintf('All tests PASSED!\n');
        exit(0);
    else
        fprintf('Some tests FAILED!\n');
        exit(1);
    end
end

% Auto-run when executed as script
if ~exist('test_run_octave_tests_executed', 'var')
    test_run_octave_tests_executed = true;
    run_octave_tests();
end
