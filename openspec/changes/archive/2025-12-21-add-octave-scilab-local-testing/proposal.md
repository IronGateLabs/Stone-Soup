# Proposal: Add Octave and Scilab Local Testing

## Summary
Add formal testing requirements for GNU Octave and Scilab bindings to the testing-coverage specification. This enables local test coverage for MATLAB-compatible bindings without requiring MATLAB licenses.

## Motivation
The multi-lang-bindings spec defines requirements for MATLAB, GNU Octave, and Scilab bindings, and the CI workflow already runs Octave and Scilab tests. However, the testing-coverage spec does not include these bindings in its unit testing requirements. This creates a gap where:

1. Tests exist but aren't formally specified
2. Local development lacks clear testing guidance
3. Coverage requirements don't account for these bindings

Since MATLAB requires commercial licenses not available in CI, GNU Octave provides a free, compatible alternative for testing MATLAB MEX files locally. Scilab has its own gateway interface that should also be tested.

## Scope
- Add GNU Octave unit testing requirements to testing-coverage spec
- Add Scilab unit testing requirements to testing-coverage spec
- Focus on local testing capabilities (CI coverage already exists but is best-effort)
- Document local testing setup and execution

## Out of Scope
- MATLAB license procurement or CI integration
- Simulink testing (requires MATLAB)
- Coverage percentage enforcement for Octave/Scilab (optional/best-effort in CI)

## Affected Specifications
- `testing-coverage`: Add unit testing requirements for Octave and Scilab

## Risks
- Low: Octave/Scilab may not be installed on all developer machines
- Mitigation: Make local tests discoverable but not mandatory for basic development

## Success Criteria
- testing-coverage spec includes Octave and Scilab unit test requirements
- Local test commands documented and functional
- Tests validate core functionality (StateVector, Kalman operations)
