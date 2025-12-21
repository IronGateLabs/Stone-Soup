# Tasks: Improve SDK Documentation and Memory/Fuzz Testing

## Documentation Tasks

### Sphinx SDK Documentation Structure
- [x] Create `docs/source/sdk/` directory for SDK documentation
- [x] Add SDK index page with overview of all bindings
- [x] Configure Sphinx to include SDK section in navigation

### Per-Language Documentation
- [x] Rust bindings: installation, quick start, API reference
- [x] Java bindings: Maven setup, quick start, Javadoc integration
- [x] Go bindings: go get instructions, quick start, godoc links
- [x] Node.js bindings: npm install, quick start, TypeScript types
- [x] C++ bindings: CMake integration, quick start, API reference
- [x] Ada bindings: gprbuild setup, quick start, API reference
- [x] C library: build instructions, API reference, examples
- [x] GNU Octave: installation, MATLAB compatibility notes
- [x] Scilab: ATOMS package, gateway functions

### sphinx-needs Integration
- [x] Define SDK requirement types in conf.py
- [ ] Link SDK requirements to test cases
- [ ] Add traceability matrix for SDK coverage

### Read the Docs (Optional)
- [ ] Create `.readthedocs.yaml` configuration
- [ ] Configure webhook for automatic builds
- [ ] Add documentation badge to README

## Memory/Fuzz Testing Tasks

### C Library Fuzzing CI
- [x] Add fuzzing job to CI workflow
- [x] Configure 5-minute fuzzing for PRs
- [ ] Configure 1-hour fuzzing for nightly builds
- [x] Upload crash artifacts for reproduction
- [ ] Add corpus caching between runs

### Rust Fuzzing
- [x] Create `bindings/rust/fuzz/` directory
- [x] Add fuzz targets for FFI boundary functions
- [x] Configure cargo-fuzz in CI
- [x] Add panic input artifact saving

### Sanitizer Integration
- [x] Add AddressSanitizer build to CI
- [x] Add UndefinedBehaviorSanitizer build to CI
- [x] Configure sanitizer builds for C library tests
- [ ] Configure sanitizer builds for Rust tests

### Memory Leak Detection
- [x] Add Valgrind job to CI workflow
- [x] Run C library tests under Valgrind
- [x] Configure leak detection thresholds
- [x] Add memory report artifacts

## Validation
- [x] Run `openspec validate improve-sdk-docs-and-memory-testing --strict`
- [x] Build documentation locally and verify SDK section
- [x] Run fuzzing locally and verify no crashes
- [x] Run sanitizers locally and verify no errors
