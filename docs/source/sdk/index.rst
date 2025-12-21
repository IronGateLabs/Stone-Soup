Multi-Language SDK
==================

Stone Soup provides a multi-language SDK through a C library (``libstonesoup``) and bindings for various programming languages. This allows you to use Stone Soup's tracking and state estimation capabilities in your language of choice.

.. contents:: Available Language Bindings
   :local:
   :depth: 1

Overview
--------

The Stone Soup SDK consists of:

1. **libstonesoup**: A C library providing core tracking functionality
2. **Language Bindings**: Foreign Function Interface (FFI) bindings for multiple languages

All bindings interact with the same underlying C library, ensuring consistent behavior across languages.

Architecture
------------

The SDK follows a layered architecture:

.. code-block:: text

    ┌─────────────────────────────────────────────────────┐
    │  Application Code (Rust, Java, Go, Node.js, etc.)  │
    └─────────────────────────────────────────────────────┘
                           ↓
    ┌─────────────────────────────────────────────────────┐
    │         Language Bindings (FFI Wrappers)            │
    └─────────────────────────────────────────────────────┘
                           ↓
    ┌─────────────────────────────────────────────────────┐
    │         libstonesoup (C Library Core)               │
    └─────────────────────────────────────────────────────┘
                           ↓
    ┌─────────────────────────────────────────────────────┐
    │         Stone Soup Python Framework                 │
    └─────────────────────────────────────────────────────┘

Language Bindings
-----------------

.. toctree::
   :maxdepth: 2

   c_library
   rust
   java
   go
   nodejs
   cpp
   ada
   octave
   scilab

Quick Start by Language
------------------------

Choose your language to get started:

- :doc:`rust` - Safe, high-performance tracking with zero-cost abstractions
- :doc:`java` - Enterprise-ready tracking for JVM applications
- :doc:`go` - Concurrent tracking with Go's simplicity
- :doc:`nodejs` - JavaScript/TypeScript tracking for web and Node.js
- :doc:`cpp` - High-performance C++ tracking with modern features
- :doc:`ada` - Safety-critical tracking for Ada applications
- :doc:`c_library` - Direct C API access for maximum control
- :doc:`octave` - MATLAB-compatible tracking in GNU Octave
- :doc:`scilab` - Numerical computation with Scilab integration

Installation Methods
---------------------

Package Managers
~~~~~~~~~~~~~~~~

For languages with package management:

.. code-block:: bash

   # Rust
   cargo add stonesoup

   # Java (Maven)
   # Add to pom.xml: <dependency>...</dependency>

   # Go
   go get github.com/dstl/Stone-Soup/bindings/go

   # Node.js
   npm install stonesoup

   # Octave
   pkg install -forge stonesoup

   # Scilab
   atomsInstall('stonesoup')

Building from Source
~~~~~~~~~~~~~~~~~~~~

All bindings can be built from source. See the language-specific documentation for detailed instructions.

Common Use Cases
----------------

Object Tracking
~~~~~~~~~~~~~~~

Track moving objects (vehicles, aircraft, ships) using various filters:

- Kalman filters for linear Gaussian systems
- Extended Kalman filters for nonlinear systems
- Particle filters for non-Gaussian distributions

Multi-Sensor Fusion
~~~~~~~~~~~~~~~~~~~

Combine data from multiple sensors:

- Radar + optical sensors
- GPS + IMU fusion
- Distributed sensor networks

State Estimation
~~~~~~~~~~~~~~~~

Estimate hidden states from noisy observations:

- Position and velocity estimation
- Attitude estimation
- Trajectory prediction

Performance Considerations
--------------------------

GPU Acceleration
~~~~~~~~~~~~~~~~

The C library supports GPU acceleration through CUDA and OpenCL for:

- Particle filter resampling
- Matrix operations
- Parallel hypothesis generation

See the :doc:`c_library` documentation for GPU configuration.

Memory Management
~~~~~~~~~~~~~~~~~

Each language binding handles memory management differently:

- **Rust**: Zero-copy where possible, RAII for cleanup
- **Java**: Garbage collection with finalizers
- **Go**: Garbage collection with CGo overhead
- **C++**: Smart pointers (``unique_ptr``, ``shared_ptr``)
- **Node.js**: V8 garbage collection with N-API lifecycle

Thread Safety
~~~~~~~~~~~~~

The C library is thread-safe for read operations. Write operations require external synchronization. Language-specific threading models:

- **Rust**: ``Send`` and ``Sync`` traits enforce safety
- **Java**: Synchronized wrappers available
- **Go**: Safe for concurrent goroutines with proper locking
- **C++**: Thread-safe with proper mutex usage

Getting Help
------------

- GitHub Issues: https://github.com/dstl/Stone-Soup/issues
- Gitter Chat: https://gitter.im/dstl/Stone-Soup
- Email: stonesoup@dstl.gov.uk

Contributing
------------

Contributions to the SDK are welcome! See the main :doc:`../contributing` guide for details.

Language-specific contribution areas:

- Adding new bindings for additional languages
- Improving existing binding ergonomics
- Adding language-specific examples and tests
- Performance optimizations

License
-------

Stone Soup and all SDK bindings are released under the MIT License. See the LICENSE file in the repository root.

API Stability
-------------

The C library API is stable and follows semantic versioning. Breaking changes will only occur in major version releases.

Language binding APIs may evolve more rapidly as we improve ergonomics and idiomatic usage patterns.
