# Proposal: Improve SDK Documentation and Memory/Fuzz Testing

## Summary
Address two critical gaps in the Stone Soup SDK:
1. **Documentation**: Add comprehensive SDK documentation for all language bindings to Sphinx
2. **Memory/Fuzz Testing**: Implement fuzzing and memory safety testing in CI

## Motivation

### Documentation Gap
The Python API is documented in Sphinx, but the multi-language SDK bindings (Rust, Java, Go, Node.js, C++, Ada, MATLAB/Octave, Scilab) lack integrated documentation. Developers using these bindings have no central reference.

Current state:
- Sphinx builds Python docs only
- No API reference for SDK bindings
- No getting started guides for each language
- sphinx-needs configured but not used for SDK requirements

### Memory/Fuzz Testing Gap
The specs define fuzzing and sanitizer requirements, but implementation is incomplete:
- C fuzzing exists locally (`libstonesoup/fuzz/`) but not in CI
- Rust fuzzing is specified but no fuzz targets exist
- AddressSanitizer/UBSan not integrated in CI
- No memory leak detection (Valgrind)

## Scope

### Documentation
- Add SDK documentation section to Sphinx
- Document each binding: installation, quick start, API reference
- Integrate with sphinx-needs for requirement traceability
- Configure Read the Docs for hosting (optional)

### Memory/Fuzz Testing
- Add C fuzzing to CI workflow (5 min PR, 1 hour nightly)
- Create Rust fuzz targets with cargo-fuzz
- Add sanitizer builds (ASan, UBSan) to CI
- Add Valgrind memory leak detection

## Out of Scope
- MATLAB documentation (requires license)
- GPU fuzzing
- Performance fuzzing (covered by benchmarks)

## Affected Specifications
- `testing-coverage`: Add memory safety testing requirements
- `ci-cd`: Add fuzzing and sanitizer CI stages

## Risks
- Medium: Fuzzing may find existing bugs requiring fixes
- Low: Documentation effort is substantial but low risk

## Success Criteria
- All SDK bindings documented in Sphinx
- C and Rust fuzzing running in CI
- Sanitizer builds catch memory errors
- No memory leaks detected by Valgrind
