# Stone Soup MATLAB/Octave Bindings

MATLAB/GNU Octave bindings for the Stone Soup tracking library.

## Overview

These bindings provide MATLAB-compatible interfaces to Stone Soup's core tracking algorithms. They are compatible with both commercial MATLAB and the free GNU Octave alternative.

## Features

- **Core Types**: `StateVector`, `GaussianState`
- **Kalman Filtering**: `kalman_predict`, `kalman_update`
- **Simulink Library**: Pre-built blocks for system-level tracking (MATLAB only)

## Prerequisites

### For GNU Octave (Recommended for Development)

- GNU Octave 4.0 or later
- Octave development headers (octave-dev on Debian/Ubuntu)
- libstonesoup (C library)
- C++ compiler

### For MATLAB

- MATLAB R2013a or later
- libstonesoup (C library)
- C++ compiler

## Installation

### Step 1: Build libstonesoup

```bash
cd ../../libstonesoup
mkdir -p build && cd build
cmake .. -DBUILD_TESTS=OFF
make -j$(nproc)
sudo make install
sudo ldconfig  # Linux only
```

### Step 2: Build MEX Files (Octave)

```bash
cd bindings/matlab
octave --eval "run('make_octave.m')"
```

### Step 2: Build MEX Files (MATLAB)

```matlab
cd bindings/matlab/mex
run make.m
```

## Usage

### Basic Kalman Filtering Example

```matlab
% Add Stone Soup to path
addpath('path/to/bindings/matlab');

% Create initial state
x = [0; 1; 0; 1];  % [x, vx, y, vy]
P = eye(4);
state = stonesoup.GaussianState(x, P);

% Prediction step
dt = 1.0;
F = [1, dt, 0, 0;
     0, 1, 0, 0;
     0, 0, 1, dt;
     0, 0, 0, 1];
Q = 0.1 * eye(4);
predicted_state = stonesoup.kalman_predict(state, F, Q);

% Update step
z = [1.1; 1.2];  % Position measurement
H = [1, 0, 0, 0;
     0, 0, 1, 0];
R = 0.5 * eye(2);
updated_state = stonesoup.kalman_update(predicted_state, z, H, R);
```

## Testing

### Run All Tests (Octave)

```bash
cd bindings/matlab
octave --eval "run('run_octave_tests.m')"
```

### Run All Tests (MATLAB)

```matlab
cd bindings/matlab
run run_octave_tests.m
```

### Run Individual Test

```matlab
cd bindings/matlab
runtests('tests/test_gaussian_state')
runtests('tests/test_kalman_filter')
```

## Directory Structure

```
bindings/matlab/
├── +stonesoup/           # MATLAB package with Stone Soup functions
│   ├── GaussianState.m
│   ├── kalman_predict.m
│   └── kalman_update.m
├── tests/                # Unit tests
│   ├── test_gaussian_state.m
│   └── test_kalman_filter.m
├── mex/                  # MEX file build scripts
├── demos/                # Example scripts
├── simulink/             # Simulink library (MATLAB only)
├── docs/                 # Additional documentation
├── make_octave.m         # Octave MEX build script
└── run_octave_tests.m    # Test runner script
```

## Octave Compatibility

The bindings are designed to work with both MATLAB and GNU Octave. See `docs/octave-compatibility.md` for details on compatibility considerations.

### Known Limitations

- **Simulink**: Only available in MATLAB (not supported in Octave)
- **MEX Files**: Must be compiled separately for Octave vs MATLAB
- **Graphics**: Some plotting functions may differ between MATLAB and Octave

## Demos

Example scripts are available in the `demos/` directory:

```bash
cd bindings/matlab/demos
octave kalman_tracking_demo.m
```

## Troubleshooting

### MEX Compilation Errors

Ensure libstonesoup is installed and visible to the linker:

```bash
# Check library is installed
ldconfig -p | grep stonesoup

# Set library path if needed
export LD_LIBRARY_PATH=/usr/local/lib:$LD_LIBRARY_PATH
```

### Import Errors in Octave

Ensure the +stonesoup package directory is on your path:

```matlab
addpath('/path/to/bindings/matlab');
```

## Contributing

When adding new bindings:

1. Add the function to `+stonesoup/`
2. Add unit tests to `tests/test_*.m`
3. Update this README
4. Test with both Octave and MATLAB if possible

## License

See the main Stone Soup LICENSE file.
