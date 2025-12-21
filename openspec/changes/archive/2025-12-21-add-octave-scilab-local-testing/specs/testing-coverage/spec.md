# testing-coverage Specification Delta

## ADDED Requirements

### Requirement: GNU Octave Unit Testing
The system SHALL have unit tests for GNU Octave bindings validating MATLAB MEX compatibility.

#### Scenario: Octave MEX function tests
- **WHEN** Octave test suite is run locally
- **THEN** MEX functions load and execute correctly

#### Scenario: Octave StateVector tests
- **WHEN** Octave tests run StateVector operations
- **THEN** creation, arithmetic, and transformation operations pass

#### Scenario: Octave Kalman filter tests
- **WHEN** Octave tests run Kalman filter operations
- **THEN** predict and update operations produce correct results

#### Scenario: Octave numerical consistency
- **WHEN** same operations run in Octave and Python
- **THEN** results match within floating-point tolerance (1e-10)

### Requirement: Scilab Unit Testing
The system SHALL have unit tests for Scilab bindings validating gateway interface functionality.

#### Scenario: Scilab gateway function tests
- **WHEN** Scilab test suite is run locally
- **THEN** gateway functions load and execute correctly

#### Scenario: Scilab StateVector tests
- **WHEN** Scilab tests run StateVector operations
- **THEN** creation and manipulation operations pass

#### Scenario: Scilab Kalman filter tests
- **WHEN** Scilab tests run Kalman filter operations
- **THEN** predict and update operations produce correct results

#### Scenario: Scilab error handling tests
- **WHEN** Scilab tests pass invalid inputs
- **THEN** descriptive errors are raised without crashes

### Requirement: Local MATLAB-Ecosystem Test Execution
The system SHALL provide documented commands for running Octave and Scilab tests locally.

#### Scenario: Octave local test command
- **WHEN** developer runs `octave --eval "run_tests"` in bindings/matlab
- **THEN** all Octave compatibility tests execute

#### Scenario: Scilab local test command
- **WHEN** developer runs `scilab-cli -nb -e "exec('run_tests.sce'); exit;"` in bindings/scilab
- **THEN** all Scilab tests execute

#### Scenario: Test discovery
- **WHEN** developer reads bindings documentation
- **THEN** local test execution instructions are clearly documented
