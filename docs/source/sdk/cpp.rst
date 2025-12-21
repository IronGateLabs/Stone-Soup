C++ Bindings
============

The Stone Soup C++ bindings provide a modern C++17 interface to libstonesoup, offering RAII, templates, and STL integration for high-performance tracking applications.

Installation
------------

CMake Integration
~~~~~~~~~~~~~~~~~

Add to your ``CMakeLists.txt``:

.. code-block:: cmake

   find_package(StoneSoup REQUIRED)

   add_executable(my_tracker main.cpp)
   target_link_libraries(my_tracker StoneSoup::stonesoup)

Building from Source
~~~~~~~~~~~~~~~~~~~~

.. code-block:: bash

   git clone https://github.com/dstl/Stone-Soup.git
   cd Stone-Soup/bindings/cpp
   mkdir build && cd build
   cmake .. -DBUILD_TESTS=ON
   make -j$(nproc)
   make test
   sudo make install

Quick Start
-----------

Basic Tracking Example
~~~~~~~~~~~~~~~~~~~~~~

.. code-block:: cpp

   #include <stonesoup/filter.hpp>
   #include <stonesoup/state.hpp>
   #include <stonesoup/models.hpp>
   #include <iostream>

   int main() {
       using namespace stonesoup;

       // Create initial state
       Eigen::Vector4d stateVector(0.0, 1.0, 0.0, 0.5);
       auto state = std::make_unique<GaussianState>(stateVector);

       // Create Kalman filter
       KalmanFilter filter(
           ConstantVelocity(0.1),
           LinearGaussian({0, 2})
       );

       // Predict
       auto prediction = filter.predict(*state, 1.0);
       std::cout << "Prediction: " << prediction->stateVector().transpose() << std::endl;

       // Update
       Eigen::Vector2d measurement(1.0, 0.5);
       auto updated = filter.update(*prediction, measurement);
       std::cout << "Updated: " << updated->stateVector().transpose() << std::endl;

       return 0;
   }

Multi-Target Tracking
~~~~~~~~~~~~~~~~~~~~~

.. code-block:: cpp

   #include <stonesoup/tracker.hpp>
   #include <stonesoup/detection.hpp>
   #include <vector>

   int main() {
       using namespace stonesoup;

       // Create tracker
       MultiTargetTracker tracker(
           std::make_unique<KalmanPredictor>(ConstantVelocity(0.1)),
           std::make_unique<KalmanUpdater>(LinearGaussian({0, 2})),
           std::make_unique<NearestNeighbour>(MahalanobisHypothesiser()),
           std::make_unique<MultiMeasurementInitiator>(),
           std::make_unique<DeleteAfterMissed>(3)
       );

       // Process detections
       std::vector<Detection> detections = {
           Detection(Eigen::Vector2d(1.0, 2.0), 1.0),
           Detection(Eigen::Vector2d(3.0, 4.0), 1.0)
       };

       auto tracks = tracker.track(detections, 1.0);
       std::cout << "Active tracks: " << tracks.size() << std::endl;

       return 0;
   }

API Reference
-------------

Core Classes
~~~~~~~~~~~~

State Base Class
^^^^^^^^^^^^^^^^

.. code-block:: cpp

   namespace stonesoup {

   class State {
   public:
       virtual ~State() = default;

       virtual Eigen::VectorXd stateVector() const = 0;
       virtual std::optional<std::chrono::system_clock::time_point> timestamp() const = 0;
       virtual size_t dimension() const = 0;
   };

   }

GaussianState
^^^^^^^^^^^^^

.. code-block:: cpp

   class GaussianState : public State {
   public:
       GaussianState(const Eigen::VectorXd& stateVector);
       GaussianState(const Eigen::VectorXd& stateVector,
                     const Eigen::MatrixXd& covariance);
       GaussianState(const Eigen::VectorXd& stateVector,
                     const Eigen::MatrixXd& covariance,
                     std::chrono::system_clock::time_point timestamp);

       Eigen::VectorXd stateVector() const override;
       Eigen::MatrixXd covariance() const;
       std::optional<std::chrono::system_clock::time_point> timestamp() const override;
       size_t dimension() const override;
   };

ParticleState
^^^^^^^^^^^^^

.. code-block:: cpp

   class ParticleState : public State {
   public:
       ParticleState(const std::vector<Particle>& particles,
                     const Eigen::VectorXd& weights);

       Eigen::VectorXd stateVector() const override;
       const std::vector<Particle>& particles() const;
       const Eigen::VectorXd& weights() const;
       Eigen::VectorXd mean() const;
       Eigen::MatrixXd covariance() const;
   };

Filters
~~~~~~~

KalmanFilter
^^^^^^^^^^^^

.. code-block:: cpp

   class KalmanFilter {
   public:
       KalmanFilter(TransitionModel transitionModel,
                   MeasurementModel measurementModel);

       std::unique_ptr<State> predict(const State& state, double timestep);
       std::unique_ptr<State> update(const State& prediction,
                                     const Eigen::VectorXd& measurement);

       const TransitionModel& transitionModel() const;
       const MeasurementModel& measurementModel() const;
   };

ExtendedKalmanFilter
^^^^^^^^^^^^^^^^^^^^

.. code-block:: cpp

   class ExtendedKalmanFilter {
   public:
       ExtendedKalmanFilter(NonlinearTransitionModel transitionModel,
                           NonlinearMeasurementModel measurementModel);

       std::unique_ptr<State> predict(const State& state, double timestep);
       std::unique_ptr<State> update(const State& prediction,
                                     const Eigen::VectorXd& measurement);
   };

ParticleFilter
^^^^^^^^^^^^^^

.. code-block:: cpp

   class ParticleFilter {
   public:
       explicit ParticleFilter(size_t numParticles);
       ParticleFilter(size_t numParticles, std::unique_ptr<Resampler> resampler);

       void predict(double timestep);
       void update(const Eigen::VectorXd& measurement);
       Eigen::VectorXd estimate() const;
       double effectiveSampleSize() const;

   private:
       size_t numParticles_;
       std::unique_ptr<Resampler> resampler_;
   };

Models
~~~~~~

TransitionModel
^^^^^^^^^^^^^^^

.. code-block:: cpp

   class TransitionModel {
   public:
       virtual ~TransitionModel() = default;

       virtual Eigen::MatrixXd matrix(double timestep) const = 0;
       virtual Eigen::MatrixXd covariance(double timestep) const = 0;
       virtual Eigen::VectorXd function(const Eigen::VectorXd& state,
                                       double timestep) const = 0;
   };

Built-in Models
^^^^^^^^^^^^^^^

.. code-block:: cpp

   class ConstantVelocity : public TransitionModel {
   public:
       explicit ConstantVelocity(double noiseDiffCoeff);

       Eigen::MatrixXd matrix(double timestep) const override;
       Eigen::MatrixXd covariance(double timestep) const override;
       Eigen::VectorXd function(const Eigen::VectorXd& state,
                               double timestep) const override;
   };

   class ConstantAcceleration : public TransitionModel {
   public:
       explicit ConstantAcceleration(double noiseDiffCoeff);
   };

   class CoordinatedTurn : public TransitionModel {
   public:
       CoordinatedTurn(double turnRate, double noiseDiffCoeff);
   };

MeasurementModel
^^^^^^^^^^^^^^^^

.. code-block:: cpp

   class MeasurementModel {
   public:
       virtual ~MeasurementModel() = default;

       virtual Eigen::MatrixXd matrix() const = 0;
       virtual Eigen::MatrixXd covariance() const = 0;
       virtual Eigen::VectorXd function(const Eigen::VectorXd& state) const = 0;
   };

Built-in Models
^^^^^^^^^^^^^^^

.. code-block:: cpp

   class LinearGaussian : public MeasurementModel {
   public:
       explicit LinearGaussian(const std::vector<size_t>& mapping);
       LinearGaussian(const std::vector<size_t>& mapping,
                     const Eigen::MatrixXd& noiseCovariance);

       Eigen::MatrixXd matrix() const override;
       Eigen::MatrixXd covariance() const override;
       Eigen::VectorXd function(const Eigen::VectorXd& state) const override;
   };

   class RangeBearing : public MeasurementModel {
   public:
       explicit RangeBearing(const Eigen::VectorXd& sensorPosition);
       RangeBearing(const Eigen::VectorXd& sensorPosition,
                   double rangeStd, double bearingStd);
   };

Error Handling
--------------

Exceptions
~~~~~~~~~~

.. code-block:: cpp

   #include <stonesoup/exceptions.hpp>

   try {
       auto prediction = filter.predict(state, 1.0);
   } catch (const DimensionError& e) {
       std::cerr << "Dimension mismatch: expected " << e.expected()
                 << ", got " << e.got() << std::endl;
   } catch (const SingularMatrixError& e) {
       std::cerr << "Matrix inversion failed: " << e.what() << std::endl;
   } catch (const StoneSoupError& e) {
       std::cerr << "Error: " << e.what() << std::endl;
   }

Exception hierarchy:

.. code-block:: cpp

   class StoneSoupError : public std::runtime_error { };
   class DimensionError : public StoneSoupError { };
   class SingularMatrixError : public StoneSoupError { };
   class InvalidParameterError : public StoneSoupError { };
   class AllocationError : public StoneSoupError { };

Expected/Optional Pattern
~~~~~~~~~~~~~~~~~~~~~~~~~~

For non-exceptional errors:

.. code-block:: cpp

   #include <stonesoup/result.hpp>

   Result<State> tryPredict(const KalmanFilter& filter,
                           const State& state,
                           double timestep) {
       try {
           return filter.predict(state, timestep);
       } catch (const StoneSoupError& e) {
           return Error(e.what());
       }
   }

   auto result = tryPredict(filter, state, 1.0);
   if (result) {
       auto prediction = result.value();
   } else {
       std::cerr << "Error: " << result.error() << std::endl;
   }

Memory Management
-----------------

RAII
~~~~

All resources are managed using RAII:

.. code-block:: cpp

   void processTracking() {
       KalmanFilter filter(transitionModel, measurementModel);
       // filter automatically cleaned up when out of scope
   }

Smart Pointers
~~~~~~~~~~~~~~

.. code-block:: cpp

   // Unique ownership
   std::unique_ptr<State> prediction = filter.predict(state, 1.0);

   // Shared ownership
   std::shared_ptr<TransitionModel> model =
       std::make_shared<ConstantVelocity>(0.1);

   KalmanFilter filter1(model, measurementModel);
   KalmanFilter filter2(model, measurementModel); // Shares model

Move Semantics
~~~~~~~~~~~~~~

.. code-block:: cpp

   // Efficient move instead of copy
   KalmanFilter createFilter() {
       return KalmanFilter(ConstantVelocity(0.1), LinearGaussian({0, 2}));
   }

   KalmanFilter filter = createFilter(); // Moved, not copied

Thread Safety
-------------

Thread-Safe Wrappers
~~~~~~~~~~~~~~~~~~~~

.. code-block:: cpp

   #include <stonesoup/thread_safe.hpp>
   #include <mutex>
   #include <thread>

   template<typename Filter>
   class ThreadSafeFilter {
   public:
       explicit ThreadSafeFilter(Filter filter)
           : filter_(std::move(filter)) {}

       std::unique_ptr<State> predict(const State& state, double timestep) {
           std::lock_guard<std::mutex> lock(mutex_);
           return filter_.predict(state, timestep);
       }

       std::unique_ptr<State> update(const State& prediction,
                                     const Eigen::VectorXd& measurement) {
           std::lock_guard<std::mutex> lock(mutex_);
           return filter_.update(prediction, measurement);
       }

   private:
       Filter filter_;
       mutable std::mutex mutex_;
   };

Parallel Processing
~~~~~~~~~~~~~~~~~~~

.. code-block:: cpp

   #include <stonesoup/parallel.hpp>
   #include <execution>
   #include <vector>

   std::vector<Detection> detections = /* ... */;
   std::vector<std::unique_ptr<State>> predictions;

   std::transform(
       std::execution::par,
       detections.begin(), detections.end(),
       std::back_inserter(predictions),
       [&](const Detection& det) {
           KalmanFilter filter(transitionModel, measurementModel);
           return filter.predict(det.state(), 1.0);
       }
   );

GPU Acceleration
----------------

CUDA Support
~~~~~~~~~~~~

.. code-block:: cpp

   #include <stonesoup/gpu/cuda.hpp>

   int main() {
       stonesoup::gpu::CudaContext context;
       stonesoup::gpu::GpuParticleFilter filter(context, 10000);

       filter.predict(1.0);
       filter.update(measurement);

       auto estimate = filter.estimate();
       std::cout << "Estimate: " << estimate.transpose() << std::endl;

       return 0;
   }

OpenCL Support
~~~~~~~~~~~~~~

.. code-block:: cpp

   #include <stonesoup/gpu/opencl.hpp>

   stonesoup::gpu::OpenCLContext context;
   stonesoup::gpu::GpuParticleFilter filter(context, 10000);

Templates and Generic Programming
----------------------------------

Generic Filters
~~~~~~~~~~~~~~~

.. code-block:: cpp

   template<typename TransitionModelT, typename MeasurementModelT>
   class GenericKalmanFilter {
   public:
       GenericKalmanFilter(TransitionModelT transition,
                          MeasurementModelT measurement)
           : transition_(std::move(transition)),
             measurement_(std::move(measurement)) {}

       template<typename StateT>
       auto predict(const StateT& state, double timestep) {
           return transition_.apply(state, timestep);
       }

   private:
       TransitionModelT transition_;
       MeasurementModelT measurement_;
   };

Concepts (C++20)
~~~~~~~~~~~~~~~~

.. code-block:: cpp

   #include <concepts>

   template<typename T>
   concept StateType = requires(T state) {
       { state.stateVector() } -> std::convertible_to<Eigen::VectorXd>;
       { state.dimension() } -> std::convertible_to<size_t>;
   };

   template<StateType S>
   void processState(const S& state) {
       auto vec = state.stateVector();
       // ...
   }

Testing
-------

Google Test
~~~~~~~~~~~

.. code-block:: cpp

   #include <gtest/gtest.h>
   #include <stonesoup/filter.hpp>

   class KalmanFilterTest : public ::testing::Test {
   protected:
       void SetUp() override {
           filter_ = std::make_unique<stonesoup::KalmanFilter>(
               stonesoup::ConstantVelocity(0.1),
               stonesoup::LinearGaussian(std::vector<size_t>{0, 2})
           );
       }

       std::unique_ptr<stonesoup::KalmanFilter> filter_;
   };

   TEST_F(KalmanFilterTest, PredictCorrectly) {
       Eigen::Vector4d stateVector(0.0, 1.0, 0.0, 0.5);
       stonesoup::GaussianState state(stateVector);

       auto prediction = filter_->predict(state, 1.0);

       ASSERT_EQ(prediction->dimension(), 4);
       EXPECT_NEAR(prediction->stateVector()[0], 1.0, 1e-5);
   }

Run tests:

.. code-block:: bash

   cd build
   ctest --output-on-failure

Benchmarking
~~~~~~~~~~~~

.. code-block:: cpp

   #include <benchmark/benchmark.h>
   #include <stonesoup/filter.hpp>

   static void BM_KalmanPredict(benchmark::State& state) {
       stonesoup::KalmanFilter filter(
           stonesoup::ConstantVelocity(0.1),
           stonesoup::LinearGaussian({0, 2})
       );

       Eigen::Vector4d stateVector(0.0, 1.0, 0.0, 0.5);
       stonesoup::GaussianState gaussianState(stateVector);

       for (auto _ : state) {
           auto prediction = filter.predict(gaussianState, 1.0);
           benchmark::DoNotOptimize(prediction);
       }
   }

   BENCHMARK(BM_KalmanPredict);
   BENCHMARK_MAIN();

CMake Integration
-----------------

Find Package
~~~~~~~~~~~~

.. code-block:: cmake

   cmake_minimum_required(VERSION 3.15)
   project(MyTracker)

   set(CMAKE_CXX_STANDARD 17)
   set(CMAKE_CXX_STANDARD_REQUIRED ON)

   find_package(StoneSoup REQUIRED)
   find_package(Eigen3 REQUIRED)

   add_executable(my_tracker main.cpp)
   target_link_libraries(my_tracker
       StoneSoup::stonesoup
       Eigen3::Eigen
   )

FetchContent
~~~~~~~~~~~~

.. code-block:: cmake

   include(FetchContent)

   FetchContent_Declare(
       stonesoup
       GIT_REPOSITORY https://github.com/dstl/Stone-Soup.git
       GIT_TAG        main
   )

   FetchContent_MakeAvailable(stonesoup)

   add_executable(my_tracker main.cpp)
   target_link_libraries(my_tracker stonesoup)

Examples
--------

See the ``examples/`` directory:

.. code-block:: bash

   cd bindings/cpp/build
   ./examples/kalman_tracking
   ./examples/particle_filter
   ./examples/multi_target_tracking

Performance Tips
----------------

1. **Use move semantics**: Avoid unnecessary copies
2. **Reserve container capacity**: Pre-allocate vectors
3. **Use Eigen efficiently**: Leverage expression templates
4. **Enable compiler optimizations**: ``-O3 -march=native``
5. **Profile with perf**: ``perf record ./app && perf report``

Troubleshooting
---------------

Linker Errors
~~~~~~~~~~~~~

.. code-block:: bash

   # Ensure library is installed
   sudo ldconfig

   # Or set LD_LIBRARY_PATH
   export LD_LIBRARY_PATH=/usr/local/lib:$LD_LIBRARY_PATH

Missing Eigen
~~~~~~~~~~~~~

.. code-block:: bash

   # Ubuntu/Debian
   sudo apt-get install libeigen3-dev

   # macOS
   brew install eigen

Contributing
------------

Contributions welcome! Areas for improvement:

- Modern C++ features (C++20/23)
- Performance optimizations
- Better template support
- More examples

See the main contributing guide for details.
