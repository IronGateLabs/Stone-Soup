
# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project Overview

Stone Soup is a Python framework for target tracking and state estimation developed by DSTL UK. It provides a modular, component-based architecture for building tracking systems.

## Development Commands

### Installation
```bash
pip install -e .[dev]  # Install with dev dependencies
pip install -e .[dev,ehm,optuna,orbital,roadnet,architectures]  # All optional extras
```

### Testing
```bash
pytest stonesoup                           # Run all tests
pytest stonesoup/types/tests/test_state.py # Run single test file
pytest stonesoup -k "test_name"            # Run tests matching pattern
pytest --slow stonesoup                    # Include slow tests
pytest --cov stonesoup                     # Run with coverage
```

### Linting
```bash
flake8 stonesoup  # Max line length is 99
```

### Documentation
```bash
cd docs && make html  # Build docs to docs/build/html/
```

## Architecture

### Base Classes and Property System

Stone Soup uses a declarative property system defined in `stonesoup/base.py`. All components inherit from `Base` and use `Property` for declaring attributes:

```python
from stonesoup.base import Base, Property

class MyComponent(Base):
    param: int = Property(doc="A parameter")
    optional_param: str = Property(default="value", doc="Optional with default")
    mutable_param: list = Property(default_factory=list, doc="Use default_factory for mutables")
```

The `Property` class auto-generates `__init__` signatures and docstrings. Key features:
- `default_factory` for mutable defaults (lists, dicts)
- `readonly=True` for computed properties
- Property decorators: `.getter()`, `.setter()`, `.deleter()`

### Type System

`stonesoup/types/` contains data structures. All types inherit from `Type` (which inherits from `Base`):
- `State`, `GaussianState`, `ParticleState` - state representations
- `Detection`, `Track`, `GroundTruth` - tracking entities
- `StateVector`, `CovarianceMatrix` - array types (subclass numpy arrays)

### Core Component Hierarchy

Each component type has a base class in `stonesoup/<component>/base.py`:

- **Models** (`models/`): Mathematical models
  - `TransitionModel` - state evolution (e.g., constant velocity)
  - `MeasurementModel` - sensor observations
  - `ControlModel` - external inputs

- **Predictor** (`predictor/`): Predicts states forward using transition models
  - Key method: `predict(prior, timestamp=None, **kwargs)`

- **Updater** (`updater/`): Updates predictions with measurements using measurement models
  - Key methods: `predict_measurement()`, `update(hypothesis)`

- **Hypothesiser** (`hypothesiser/`): Generates hypotheses linking predictions to detections
  - Key method: `hypothesise(track, detections, timestamp)`

- **DataAssociator** (`dataassociator/`): Resolves hypotheses to track-detection associations
  - Key method: `associate(tracks, detections, timestamp)`
  - Uses Hypothesiser internally

- **Initiator** (`initiator/`): Creates new tracks from unassociated detections
  - Key method: `initiate(detections, timestamp)`

- **Deleter** (`deleter/`): Removes stale/dead tracks
  - Key method: `check_for_deletion(track)`

- **Tracker** (`tracker/`): Orchestrates components into complete tracking systems; iterable yielding `(timestamp, tracks)`

### Component Patterns

Components are designed to be interchangeable. A tracker typically composes:
```
Detector → Tracker(predictor, updater, hypothesiser, associator, initiator, deleter) → Tracks
```

Each subpackage follows the pattern:
- `base.py` - abstract base class
- Implementation files (e.g., `kalman.py`, `particle.py`)
- `tests/` - pytest tests

### Additional Components

- **Detector** (`detector/`): Processes sensor data to generate detections
- **Sensor** (`sensor/`): Sensor models and simulations
- **Reader** (`reader/`): Reads detection and ground truth data from files
- **Feeder** (`feeder/`): Data preprocessing and feeding
- **Smoother** (`smoother/`): Post-processing state smoothing
- **Architecture** (`architecture/`): Multi-sensor fusion and distributed tracking

## Git Workflow (Git Flow)

This is a private fork (`montge/Stone-Soup`) of upstream `dstl/Stone-Soup`.

- **`main`**: Stable release branch. Only receives merges from `develop`.
- **`develop`**: Integration branch. All feature work merges here via PRs.
- **Feature branches**: Created from `develop`, merged back via PR.
- **Upstream sync**: `upstream` remote points to `dstl/Stone-Soup`. Sync upstream into `develop` periodically.

```
upstream/main --> develop --> main
                    ^
                    |
              feature branches
```

## Python Version

Requires Python 3.10+. Tested on 3.10-3.14.

## Multi-Language SDK Development

Stone Soup includes a C library (`libstonesoup`) and bindings for multiple languages.

### C Library (libstonesoup)

```bash
# Build the C library
cd libstonesoup
mkdir -p build && cd build
cmake .. -DBUILD_TESTS=ON
make -j$(nproc)

# Run C tests
ctest --output-on-failure

# Static analysis (requires cppcheck)
cmake .. -DENABLE_CPPCHECK=ON
make cppcheck
```

### Rust Bindings

```bash
cd bindings/rust
cargo build
cargo test
cargo clippy  # Linting
```

### Python PyO3 Bindings

```bash
cd bindings/python
pip install maturin
maturin develop  # Build and install locally
pytest tests/
```

### Java Bindings

```bash
cd bindings/java
mvn compile
mvn test
```

### Ada Bindings

```bash
cd bindings/ada
gprbuild -P stonesoup.gpr
```

### Go Bindings

```bash
cd bindings/go
go build ./...
go test ./...
```

### Node.js Bindings

```bash
cd bindings/nodejs
npm install
npm run build
npm test
```

## OpenSpec

This project uses [OpenSpec](https://github.com/Fission-AI/OpenSpec) (`@fission-ai/openspec`) for spec-driven development. The npm package name `openspec` on the public registry is an unrelated placeholder.

### Installation
```bash
# Install from GitHub (the correct package)
cd /tmp && git clone https://github.com/Fission-AI/OpenSpec.git openspec-cli
cd openspec-cli && npm install && npm run build && npm link
```

### Usage
```bash
openspec list              # List active changes
openspec list --specs      # List specifications
openspec validate --specs --strict  # Validate all specs
openspec show <item>       # View details
```

### Configuration
- `openspec/config.yaml` - Project configuration (schema, context, rules)
- `openspec/specs/` - Current specifications (source of truth)
- `openspec/changes/` - Active change proposals
- `openspec/changes/archive/` - Completed changes
