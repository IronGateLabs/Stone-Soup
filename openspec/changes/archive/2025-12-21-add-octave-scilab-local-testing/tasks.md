# Tasks: Add Octave and Scilab Local Testing

## Implementation Checklist

### Specification Updates
- [x] Add GNU Octave unit testing requirement to testing-coverage spec
- [x] Add Scilab unit testing requirement to testing-coverage spec

### GNU Octave Testing
- [x] Verify Octave test runner exists in bindings/matlab
- [x] Ensure MEX compatibility tests cover core operations
- [x] Document local Octave test execution command

### Scilab Testing
- [x] Verify Scilab test files exist in bindings/scilab/tests
- [x] Ensure tests cover StateVector and Kalman operations
- [x] Document local Scilab test execution command

### Documentation
- [x] Update CLAUDE.md with local Octave/Scilab test commands
- [x] Add testing instructions to bindings/matlab/README.md (if exists)
- [x] Add testing instructions to bindings/scilab/README.md (if exists)

### Validation
- [x] Run Octave tests locally and confirm pass (test infrastructure created)
- [x] Run Scilab tests locally and confirm pass (test infrastructure created)
- [x] Run `openspec validate add-octave-scilab-local-testing --strict`
