// run_tests.sce - Run all Scilab unit tests for Stone Soup
//
// This script runs all unit tests for the Stone Soup Scilab bindings.
//
// Usage:
//   scilab-cli -nb -e "exec('run_tests.sce', -1); exit;"
//   OR from within Scilab:
//   exec('run_tests.sce', -1);
//
// Requirements:
//   - Scilab 6.0 or later
//   - libstonesoup must be built and installed
//   - Stone Soup Scilab module must be built via builder.sce

mode(-1);
lines(0);

// Get script directory
tests_path = get_absolute_file_path("run_tests.sce");
bindings_path = strsubst(tests_path, "tests/", "");

mprintf("\n=== Stone Soup Scilab Tests ===\n\n");

// Check Scilab version
[a, b] = getversion("scilab");
if a < 6 then
    error("Stone Soup requires Scilab 6.0 or later. Current version: " + getversion());
end
mprintf("Scilab version: %s\n\n", getversion());

// Load Stone Soup module if loader exists
loader_file = bindings_path + "loader.sce";
if isfile(loader_file) then
    mprintf("Loading Stone Soup module...\n");
    exec(loader_file, -1);
    mprintf("Module loaded successfully\n\n");
else
    mprintf("WARNING: loader.sce not found. Run builder.sce first.\n");
    mprintf("Continuing with tests (may fail)...\n\n");
end

// Find all test files
unit_tests_path = tests_path + "unit_tests/";
test_files = gsort(ls(unit_tests_path + "test_*.tst"), "g", "i");

if size(test_files, "*") == 0 then
    error("No test files found in " + unit_tests_path);
end

mprintf("Found %d test file(s)\n\n", size(test_files, "*"));

// Run each test file
all_passed = %t;
total_tests = 0;
failed_tests = [];

for i = 1:size(test_files, "*")
    test_file = test_files(i);
    test_path = unit_tests_path + test_file;

    mprintf("Running %s...\n", test_file);

    // Capture any errors during test execution
    errcatch(-1, "stop");
    err_msg = "";

    try
        exec(test_path, -1);
        mprintf("  PASSED\n");
        total_tests = total_tests + 1;
    catch
        err_msg = lasterror();
        all_passed = %f;
        failed_tests($+1) = test_file;
        mprintf("  FAILED: %s\n", err_msg);
    end

    errcatch(-1);
    mprintf("\n");
end

// Print summary
mprintf("=== Test Summary ===\n");
mprintf("Total test files: %d\n", size(test_files, "*"));
mprintf("Passed:           %d\n", total_tests);
mprintf("Failed:           %d\n", size(failed_tests, "*"));
mprintf("\n");

if ~all_passed then
    mprintf("Failed tests:\n");
    for i = 1:size(failed_tests, "*")
        mprintf("  - %s\n", failed_tests(i));
    end
    mprintf("\n");
end

if all_passed then
    mprintf("All tests PASSED!\n");
    exit(0);
else
    mprintf("Some tests FAILED!\n");
    exit(1);
end
