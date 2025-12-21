# ci-cd Specification Delta

## MODIFIED Requirements

### Requirement: C Library Fuzzing CI
The system SHALL run automated fuzzing on the C library in CI.

#### Scenario: PR fuzzing
- **WHEN** pull request is opened
- **THEN** C library fuzz targets run for 5 minutes with libFuzzer

#### Scenario: Crash detection
- **WHEN** fuzzing finds a crash
- **THEN** crash input is saved as artifact for reproduction

#### Scenario: Sanitizer integration
- **WHEN** fuzzing runs
- **THEN** AddressSanitizer and UndefinedBehaviorSanitizer are enabled

#### Scenario: Corpus caching
- **WHEN** fuzzing completes
- **THEN** corpus is cached for subsequent runs to improve coverage

### Requirement: Rust Fuzzing CI
The system SHALL run automated fuzzing on Rust bindings in CI.

#### Scenario: Rust fuzz targets
- **WHEN** CI pipeline runs
- **THEN** cargo-fuzz runs against FFI boundary code

#### Scenario: Rust panic detection
- **WHEN** fuzzing causes panic
- **THEN** panic input is saved for reproduction

#### Scenario: Rust fuzz corpus
- **WHEN** Rust fuzzing completes
- **THEN** corpus is cached for future runs

## ADDED Requirements

### Requirement: Sanitizer CI Builds
The system SHALL run sanitizer-enabled builds in CI for native code.

#### Scenario: AddressSanitizer C build
- **WHEN** CI runs
- **THEN** C library tests run with -fsanitize=address

#### Scenario: UndefinedBehaviorSanitizer C build
- **WHEN** CI runs
- **THEN** C library tests run with -fsanitize=undefined

#### Scenario: Sanitizer failure handling
- **WHEN** sanitizer detects an error
- **THEN** CI build fails with detailed error report

#### Scenario: Sanitizer artifact collection
- **WHEN** sanitizer error occurs
- **THEN** error log is saved as CI artifact

### Requirement: Valgrind Memory Testing
The system SHALL run Valgrind memory testing on C library in CI.

#### Scenario: Valgrind memcheck execution
- **WHEN** CI memory testing stage runs
- **THEN** C library tests execute under Valgrind memcheck

#### Scenario: Memory leak detection
- **WHEN** Valgrind detects memory leaks
- **THEN** CI build fails with leak report

#### Scenario: Valgrind report artifact
- **WHEN** Valgrind completes
- **THEN** full Valgrind report is available as CI artifact

#### Scenario: Valgrind suppression file
- **WHEN** known false positives exist
- **THEN** suppression file filters expected warnings

### Requirement: SDK Documentation Build
The system SHALL build and validate SDK documentation in CI.

#### Scenario: SDK docs build
- **WHEN** docs stage runs
- **THEN** SDK documentation section builds without errors

#### Scenario: SDK docs link validation
- **WHEN** docs stage runs
- **THEN** broken links in SDK documentation are reported

#### Scenario: SDK docs completeness check
- **WHEN** docs stage runs
- **THEN** warning if any binding lacks documentation
