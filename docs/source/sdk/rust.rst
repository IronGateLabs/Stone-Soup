Rust Bindings
=============

The Stone Soup Rust bindings provide a safe, idiomatic Rust interface to the libstonesoup C library, leveraging Rust's zero-cost abstractions and memory safety guarantees.

Installation
------------

Add to your ``Cargo.toml``:

.. code-block:: toml

   [dependencies]
   stonesoup = "0.1"

Or use Cargo:

.. code-block:: bash

   cargo add stonesoup

Building from Source
~~~~~~~~~~~~~~~~~~~~

.. code-block:: bash

   git clone https://github.com/dstl/Stone-Soup.git
   cd Stone-Soup/bindings/rust
   cargo build --release
   cargo test

Quick Start
-----------

Basic Tracking Example
~~~~~~~~~~~~~~~~~~~~~~

.. code-block:: rust

   use stonesoup::{State, KalmanFilter, Prediction};
   use nalgebra::{Vector2, Matrix2};

   fn main() -> Result<(), Box<dyn std::error::Error>> {
       // Create initial state
       let state = State::new(Vector2::new(0.0, 1.0));

       // Create Kalman filter
       let mut filter = KalmanFilter::new(
           Matrix2::identity(),  // Transition matrix
           Matrix2::identity(),  // Process noise
       )?;

       // Predict next state
       let prediction = filter.predict(&state)?;
       println!("Predicted state: {:?}", prediction.mean());

       Ok(())
   }

Particle Filter Example
~~~~~~~~~~~~~~~~~~~~~~~~

.. code-block:: rust

   use stonesoup::{ParticleFilter, Particle};

   fn main() -> Result<(), Box<dyn std::error::Error>> {
       let mut pf = ParticleFilter::new(1000)?; // 1000 particles

       // Add particles
       for _ in 0..1000 {
           pf.add_particle(Particle::random(4))?;
       }

       // Predict and update
       pf.predict(1.0)?; // 1 second timestep

       let measurement = nalgebra::Vector2::new(5.0, 3.0);
       pf.update(&measurement)?;

       println!("Estimated state: {:?}", pf.estimate());

       Ok(())
   }

API Reference
-------------

Core Types
~~~~~~~~~~

State
^^^^^

Represents the state of a tracked object.

.. code-block:: rust

   pub struct State {
       pub state_vector: StateVector,
       pub timestamp: Option<DateTime<Utc>>,
   }

   impl State {
       pub fn new(vector: StateVector) -> Self;
       pub fn with_timestamp(vector: StateVector, time: DateTime<Utc>) -> Self;
   }

GaussianState
^^^^^^^^^^^^^

State with Gaussian uncertainty.

.. code-block:: rust

   pub struct GaussianState {
       pub state_vector: StateVector,
       pub covariance: CovarianceMatrix,
       pub timestamp: Option<DateTime<Utc>>,
   }

ParticleState
^^^^^^^^^^^^^

State represented by weighted particles.

.. code-block:: rust

   pub struct ParticleState {
       pub particles: Vec<Particle>,
       pub weights: Vec<f64>,
       pub timestamp: Option<DateTime<Utc>>,
   }

Filters
~~~~~~~

KalmanFilter
^^^^^^^^^^^^

Linear Gaussian Bayesian filter.

.. code-block:: rust

   pub struct KalmanFilter {
       transition_model: TransitionModel,
       measurement_model: MeasurementModel,
   }

   impl KalmanFilter {
       pub fn new(
           transition: TransitionModel,
           measurement: MeasurementModel,
       ) -> Result<Self>;

       pub fn predict(&mut self, state: &GaussianState) -> Result<GaussianState>;
       pub fn update(
           &mut self,
           prediction: &GaussianState,
           measurement: &Measurement,
       ) -> Result<GaussianState>;
   }

ExtendedKalmanFilter
^^^^^^^^^^^^^^^^^^^^

Nonlinear Bayesian filter using first-order linearization.

.. code-block:: rust

   pub struct ExtendedKalmanFilter {
       transition_model: NonlinearTransitionModel,
       measurement_model: NonlinearMeasurementModel,
   }

   impl ExtendedKalmanFilter {
       pub fn new(
           transition: NonlinearTransitionModel,
           measurement: NonlinearMeasurementModel,
       ) -> Result<Self>;

       pub fn predict(&mut self, state: &GaussianState) -> Result<GaussianState>;
       pub fn update(
           &mut self,
           prediction: &GaussianState,
           measurement: &Measurement,
       ) -> Result<GaussianState>;
   }

ParticleFilter
^^^^^^^^^^^^^^

Sequential Monte Carlo filter.

.. code-block:: rust

   pub struct ParticleFilter {
       num_particles: usize,
       resampler: Box<dyn Resampler>,
   }

   impl ParticleFilter {
       pub fn new(num_particles: usize) -> Result<Self>;
       pub fn with_resampler(
           num_particles: usize,
           resampler: Box<dyn Resampler>,
       ) -> Result<Self>;

       pub fn predict(&mut self, timestep: f64) -> Result<()>;
       pub fn update(&mut self, measurement: &Measurement) -> Result<()>;
       pub fn estimate(&self) -> StateVector;
   }

Models
~~~~~~

TransitionModel
^^^^^^^^^^^^^^^

Describes state evolution over time.

.. code-block:: rust

   pub trait TransitionModel {
       fn matrix(&self, timestep: f64) -> Matrix;
       fn covariance(&self, timestep: f64) -> CovarianceMatrix;
       fn function(&self, state: &StateVector, timestep: f64) -> StateVector;
   }

   // Built-in models
   pub struct ConstantVelocity {
       noise_diff_coeff: f64,
   }

   pub struct ConstantAcceleration {
       noise_diff_coeff: f64,
   }

MeasurementModel
^^^^^^^^^^^^^^^^

Describes sensor observations.

.. code-block:: rust

   pub trait MeasurementModel {
       fn matrix(&self) -> Matrix;
       fn covariance(&self) -> CovarianceMatrix;
       fn function(&self, state: &StateVector) -> StateVector;
   }

   // Built-in models
   pub struct LinearGaussian {
       mapping: Vec<usize>,
       noise_covar: CovarianceMatrix,
   }

Data Association
~~~~~~~~~~~~~~~~

NearestNeighbour
^^^^^^^^^^^^^^^^

Assigns detections to tracks using nearest neighbour.

.. code-block:: rust

   pub struct NearestNeighbour {
       hypothesiser: Box<dyn Hypothesiser>,
   }

   impl NearestNeighbour {
       pub fn new(hypothesiser: Box<dyn Hypothesiser>) -> Self;

       pub fn associate(
           &mut self,
           tracks: &[Track],
           detections: &[Detection],
       ) -> Result<AssociationSet>;
   }

GlobalNearestNeighbour
^^^^^^^^^^^^^^^^^^^^^^

Global optimal assignment using Hungarian algorithm.

.. code-block:: rust

   pub struct GlobalNearestNeighbour {
       hypothesiser: Box<dyn Hypothesiser>,
   }

   impl GlobalNearestNeighbour {
       pub fn new(hypothesiser: Box<dyn Hypothesiser>) -> Self;

       pub fn associate(
           &mut self,
           tracks: &[Track],
           detections: &[Detection],
       ) -> Result<AssociationSet>;
   }

Error Handling
--------------

All fallible operations return ``Result<T, Error>``:

.. code-block:: rust

   use stonesoup::Error;

   match filter.predict(&state) {
       Ok(prediction) => println!("Success: {:?}", prediction),
       Err(Error::InvalidDimension { expected, got }) => {
           eprintln!("Dimension mismatch: expected {}, got {}", expected, got);
       }
       Err(Error::SingularMatrix) => {
           eprintln!("Matrix inversion failed");
       }
       Err(e) => eprintln!("Other error: {}", e),
   }

Error types:

- ``InvalidDimension``: Dimension mismatch
- ``SingularMatrix``: Non-invertible matrix
- ``InvalidParameter``: Invalid parameter value
- ``NullPointer``: Null pointer from C library
- ``AllocationFailed``: Memory allocation failure

Memory Safety
-------------

The Rust bindings ensure memory safety through:

1. **RAII**: Resources are automatically freed when dropped
2. **No manual memory management**: All allocations are handled automatically
3. **Null pointer checks**: FFI calls are checked for null returns
4. **Type safety**: Strong typing prevents misuse

Thread Safety
-------------

Types implement ``Send`` and ``Sync`` where appropriate:

.. code-block:: rust

   // Safe to send between threads
   fn send_filter(filter: KalmanFilter) {
       std::thread::spawn(move || {
           // Use filter in another thread
       });
   }

   // Safe to share between threads with synchronization
   use std::sync::{Arc, Mutex};

   fn share_filter(filter: KalmanFilter) {
       let filter = Arc::new(Mutex::new(filter));
       let filter_clone = Arc::clone(&filter);

       std::thread::spawn(move || {
           let mut f = filter_clone.lock().unwrap();
           // Use filter
       });
   }

GPU Acceleration
----------------

Enable GPU support with the ``gpu`` feature:

.. code-block:: toml

   [dependencies]
   stonesoup = { version = "0.1", features = ["gpu"] }

.. code-block:: rust

   use stonesoup::gpu::{CudaContext, GpuParticleFilter};

   fn main() -> Result<(), Box<dyn std::error::Error>> {
       let ctx = CudaContext::new()?;
       let mut pf = GpuParticleFilter::new(&ctx, 10000)?;

       // Operations run on GPU
       pf.predict(1.0)?;
       pf.update(&measurement)?;

       Ok(())
   }

Features
--------

Optional features can be enabled in ``Cargo.toml``:

.. code-block:: toml

   [dependencies]
   stonesoup = { version = "0.1", features = ["gpu", "serialize"] }

Available features:

- ``gpu``: CUDA/OpenCL GPU acceleration
- ``serialize``: Serde serialization support
- ``parallel``: Rayon parallel processing
- ``plotting``: Plotters-based visualization

Testing
-------

Run the test suite:

.. code-block:: bash

   cargo test

With all features:

.. code-block:: bash

   cargo test --all-features

Run benchmarks:

.. code-block:: bash

   cargo bench

Documentation
-------------

Generate and view API documentation:

.. code-block:: bash

   cargo doc --open

Examples
--------

See the ``examples/`` directory in the Rust bindings:

.. code-block:: bash

   cd bindings/rust
   cargo run --example kalman_tracking
   cargo run --example particle_filter
   cargo run --example multi_target_tracking

Performance Tips
----------------

1. **Use release builds**: ``cargo build --release`` enables optimizations
2. **Pre-allocate**: Reuse filter objects instead of recreating
3. **Batch operations**: Process multiple measurements together
4. **GPU for large particle counts**: Use GPU acceleration for >10,000 particles
5. **Profile first**: Use ``cargo flamegraph`` to identify bottlenecks

Troubleshooting
---------------

Linker Errors
~~~~~~~~~~~~~

If you encounter linker errors, ensure libstonesoup is installed:

.. code-block:: bash

   # Build and install C library
   cd libstonesoup/build
   cmake .. && make && sudo make install

Missing Dependencies
~~~~~~~~~~~~~~~~~~~~

Install required system dependencies:

.. code-block:: bash

   # Ubuntu/Debian
   sudo apt-get install libopenblas-dev liblapack-dev

   # macOS
   brew install openblas lapack

Contributing
------------

Contributions are welcome! Areas for improvement:

- Adding missing API bindings
- Improving error messages
- Adding examples and benchmarks
- Performance optimizations
- Documentation improvements

See the main contributing guide for details on submitting pull requests.

API Documentation
-----------------

Full API documentation is available at: https://docs.rs/stonesoup
