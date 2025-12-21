Go Bindings
===========

The Stone Soup Go bindings provide a CGo-based interface to libstonesoup, bringing tracking capabilities to Go applications with idiomatic Go APIs.

Installation
------------

.. code-block:: bash

   go get github.com/dstl/Stone-Soup/bindings/go

Building from Source
~~~~~~~~~~~~~~~~~~~~

.. code-block:: bash

   git clone https://github.com/dstl/Stone-Soup.git
   cd Stone-Soup/bindings/go
   go build ./...
   go test ./...

Quick Start
-----------

Basic Tracking Example
~~~~~~~~~~~~~~~~~~~~~~

.. code-block:: go

   package main

   import (
       "fmt"
       "github.com/dstl/Stone-Soup/bindings/go/stonesoup"
   )

   func main() {
       // Create initial state
       state := stonesoup.NewGaussianState([]float64{0.0, 1.0, 0.0, 0.5})

       // Create Kalman filter
       filter, err := stonesoup.NewKalmanFilter(
           stonesoup.NewConstantVelocity(0.1),
           stonesoup.NewLinearGaussian([]int{0, 2}),
       )
       if err != nil {
           panic(err)
       }
       defer filter.Close()

       // Predict
       prediction, err := filter.Predict(state, 1.0)
       if err != nil {
           panic(err)
       }
       fmt.Printf("Prediction: %v\n", prediction.StateVector())

       // Update
       measurement := []float64{1.0, 0.5}
       updated, err := filter.Update(prediction, measurement)
       if err != nil {
           panic(err)
       }
       fmt.Printf("Updated: %v\n", updated.StateVector())
   }

Multi-Target Tracking
~~~~~~~~~~~~~~~~~~~~~

.. code-block:: go

   package main

   import (
       "fmt"
       "github.com/dstl/Stone-Soup/bindings/go/stonesoup"
   )

   func main() {
       // Create tracker components
       predictor := stonesoup.NewKalmanPredictor(
           stonesoup.NewConstantVelocity(0.1),
       )
       defer predictor.Close()

       updater := stonesoup.NewKalmanUpdater(
           stonesoup.NewLinearGaussian([]int{0, 2}),
       )
       defer updater.Close()

       associator := stonesoup.NewNearestNeighbour(
           stonesoup.NewMahalanobisHypothesiser(),
       )
       defer associator.Close()

       // Create tracker
       tracker := stonesoup.NewMultiTargetTracker(
           predictor,
           updater,
           associator,
           stonesoup.NewMultiMeasurementInitiator(nil),
           stonesoup.NewDeleteAfterMissed(3),
       )
       defer tracker.Close()

       // Process detections
       detections := []stonesoup.Detection{
           stonesoup.NewDetection([]float64{1.0, 2.0}, 1.0),
           stonesoup.NewDetection([]float64{3.0, 4.0}, 1.0),
       }

       tracks, err := tracker.Track(detections, 1.0)
       if err != nil {
           panic(err)
       }
       fmt.Printf("Active tracks: %d\n", len(tracks))
   }

API Reference
-------------

Core Types
~~~~~~~~~~

State Interface
^^^^^^^^^^^^^^^

.. code-block:: go

   type State interface {
       StateVector() []float64
       Timestamp() time.Time
       Dimension() int
       Close()
   }

GaussianState
^^^^^^^^^^^^^

.. code-block:: go

   type GaussianState struct {
       // Private fields
   }

   func NewGaussianState(vector []float64) *GaussianState
   func NewGaussianStateWithCovariance(vector []float64, covar [][]float64) *GaussianState
   func NewGaussianStateWithTime(vector []float64, covar [][]float64, t time.Time) *GaussianState

   func (s *GaussianState) StateVector() []float64
   func (s *GaussianState) Covariance() [][]float64
   func (s *GaussianState) Timestamp() time.Time
   func (s *GaussianState) Dimension() int
   func (s *GaussianState) Close()

ParticleState
^^^^^^^^^^^^^

.. code-block:: go

   type ParticleState struct {
       // Private fields
   }

   func NewParticleState(particles []Particle, weights []float64) *ParticleState

   func (s *ParticleState) StateVector() []float64
   func (s *ParticleState) Particles() []Particle
   func (s *ParticleState) Weights() []float64
   func (s *ParticleState) Mean() []float64
   func (s *ParticleState) Covariance() [][]float64
   func (s *ParticleState) Close()

Filters
~~~~~~~

KalmanFilter
^^^^^^^^^^^^

.. code-block:: go

   type KalmanFilter struct {
       // Private fields
   }

   func NewKalmanFilter(transition TransitionModel, measurement MeasurementModel) (*KalmanFilter, error)

   func (f *KalmanFilter) Predict(state State, timestep float64) (State, error)
   func (f *KalmanFilter) Update(prediction State, measurement []float64) (State, error)
   func (f *KalmanFilter) Close()

ExtendedKalmanFilter
^^^^^^^^^^^^^^^^^^^^

.. code-block:: go

   type ExtendedKalmanFilter struct {
       // Private fields
   }

   func NewExtendedKalmanFilter(
       transition NonlinearTransitionModel,
       measurement NonlinearMeasurementModel,
   ) (*ExtendedKalmanFilter, error)

   func (f *ExtendedKalmanFilter) Predict(state State, timestep float64) (State, error)
   func (f *ExtendedKalmanFilter) Update(prediction State, measurement []float64) (State, error)
   func (f *ExtendedKalmanFilter) Close()

ParticleFilter
^^^^^^^^^^^^^^

.. code-block:: go

   type ParticleFilter struct {
       // Private fields
   }

   func NewParticleFilter(numParticles int) (*ParticleFilter, error)
   func NewParticleFilterWithResampler(numParticles int, resampler Resampler) (*ParticleFilter, error)

   func (f *ParticleFilter) Predict(timestep float64) error
   func (f *ParticleFilter) Update(measurement []float64) error
   func (f *ParticleFilter) Estimate() []float64
   func (f *ParticleFilter) EffectiveSampleSize() float64
   func (f *ParticleFilter) Close()

Models
~~~~~~

TransitionModel Interface
^^^^^^^^^^^^^^^^^^^^^^^^^^

.. code-block:: go

   type TransitionModel interface {
       Matrix(timestep float64) [][]float64
       Covariance(timestep float64) [][]float64
       Function(state []float64, timestep float64) []float64
       Close()
   }

Built-in Models
^^^^^^^^^^^^^^^

.. code-block:: go

   // Constant velocity
   func NewConstantVelocity(noiseDiffCoeff float64) TransitionModel

   // Constant acceleration
   func NewConstantAcceleration(noiseDiffCoeff float64) TransitionModel

   // Coordinated turn
   func NewCoordinatedTurn(turnRate, noiseDiffCoeff float64) TransitionModel

MeasurementModel Interface
^^^^^^^^^^^^^^^^^^^^^^^^^^^

.. code-block:: go

   type MeasurementModel interface {
       Matrix() [][]float64
       Covariance() [][]float64
       Function(state []float64) []float64
       Close()
   }

Built-in Models
^^^^^^^^^^^^^^^

.. code-block:: go

   // Linear Gaussian measurement
   func NewLinearGaussian(mapping []int) MeasurementModel
   func NewLinearGaussianWithNoise(mapping []int, noiseCovar [][]float64) MeasurementModel

   // Range-bearing measurement
   func NewRangeBearing(sensorPos []float64) MeasurementModel
   func NewRangeBearingWithNoise(sensorPos []float64, rangeStd, bearingStd float64) MeasurementModel

Error Handling
--------------

All functions return errors following Go conventions:

.. code-block:: go

   import (
       "errors"
       "fmt"
       "github.com/dstl/Stone-Soup/bindings/go/stonesoup"
   )

   prediction, err := filter.Predict(state, 1.0)
   if err != nil {
       var dimErr *stonesoup.DimensionError
       if errors.As(err, &dimErr) {
           fmt.Printf("Dimension mismatch: expected %d, got %d\n",
               dimErr.Expected, dimErr.Got)
       } else {
           fmt.Printf("Error: %v\n", err)
       }
       return err
   }

Error types:

- ``DimensionError``: Dimension mismatch
- ``SingularMatrixError``: Non-invertible matrix
- ``InvalidParameterError``: Invalid parameter
- ``NullPointerError``: Null pointer from C
- ``AllocationError``: Memory allocation failure

Memory Management
-----------------

Resources must be explicitly closed:

Defer Pattern
~~~~~~~~~~~~~

.. code-block:: go

   filter, err := stonesoup.NewKalmanFilter(transition, measurement)
   if err != nil {
       return err
   }
   defer filter.Close()

   // Use filter
   prediction, err := filter.Predict(state, 1.0)

Resource Pool Pattern
~~~~~~~~~~~~~~~~~~~~~

.. code-block:: go

   type FilterPool struct {
       filters chan *stonesoup.KalmanFilter
   }

   func NewFilterPool(size int) (*FilterPool, error) {
       pool := &FilterPool{
           filters: make(chan *stonesoup.KalmanFilter, size),
       }
       for i := 0; i < size; i++ {
           filter, err := stonesoup.NewKalmanFilter(transition, measurement)
           if err != nil {
               return nil, err
           }
           pool.filters <- filter
       }
       return pool, nil
   }

   func (p *FilterPool) Get() *stonesoup.KalmanFilter {
       return <-p.filters
   }

   func (p *FilterPool) Put(filter *stonesoup.KalmanFilter) {
       p.filters <- filter
   }

   func (p *FilterPool) Close() {
       close(p.filters)
       for filter := range p.filters {
           filter.Close()
       }
   }

Goroutine Safety
----------------

CGo Considerations
~~~~~~~~~~~~~~~~~~

The bindings are safe for concurrent use from multiple goroutines, but be aware of CGo performance implications:

.. code-block:: go

   // Safe but may have CGo overhead
   var wg sync.WaitGroup
   for i := 0; i < 10; i++ {
       wg.Add(1)
       go func() {
           defer wg.Done()
           filter, _ := stonesoup.NewKalmanFilter(transition, measurement)
           defer filter.Close()
           prediction, _ := filter.Predict(state, 1.0)
       }()
   }
   wg.Wait()

Mutex Protection
~~~~~~~~~~~~~~~~

.. code-block:: go

   type SafeFilter struct {
       filter *stonesoup.KalmanFilter
       mu     sync.Mutex
   }

   func (sf *SafeFilter) Predict(state stonesoup.State, timestep float64) (stonesoup.State, error) {
       sf.mu.Lock()
       defer sf.mu.Unlock()
       return sf.filter.Predict(state, timestep)
   }

GPU Acceleration
----------------

.. code-block:: go

   import "github.com/dstl/Stone-Soup/bindings/go/stonesoup/gpu"

   ctx, err := gpu.NewCudaContext()
   if err != nil {
       panic(err)
   }
   defer ctx.Close()

   filter, err := gpu.NewGpuParticleFilter(ctx, 10000)
   if err != nil {
       panic(err)
   }
   defer filter.Close()

   filter.Predict(1.0)
   filter.Update(measurement)

Testing
-------

Run tests:

.. code-block:: bash

   go test ./...

With race detector:

.. code-block:: bash

   go test -race ./...

With coverage:

.. code-block:: bash

   go test -cover ./...
   go test -coverprofile=coverage.out ./...
   go tool cover -html=coverage.out

Benchmarks
~~~~~~~~~~

Run benchmarks:

.. code-block:: bash

   go test -bench=. ./...

Profile CPU usage:

.. code-block:: bash

   go test -bench=. -cpuprofile=cpu.prof ./...
   go tool pprof cpu.prof

Examples
--------

See the ``examples/`` directory:

.. code-block:: bash

   cd bindings/go/examples
   go run kalman_tracking.go
   go run particle_filter.go
   go run multi_target_tracking.go

Performance Tips
----------------

1. **Minimize CGo calls**: Batch operations when possible
2. **Reuse objects**: Pool filter objects to avoid allocation
3. **Use worker pools**: Limit concurrent CGo calls
4. **Profile with pprof**: Identify CGo overhead
5. **Consider GOMAXPROCS**: May need tuning for CGo-heavy code

Troubleshooting
---------------

CGo Errors
~~~~~~~~~~

If you encounter CGo build errors:

.. code-block:: bash

   # Ensure CGO_ENABLED is set
   export CGO_ENABLED=1

   # Set library paths
   export CGO_CFLAGS="-I/usr/local/include"
   export CGO_LDFLAGS="-L/usr/local/lib -lstonesoup"

Missing libstonesoup
~~~~~~~~~~~~~~~~~~~~

.. code-block:: bash

   # Build and install C library first
   cd libstonesoup/build
   cmake .. && make && sudo make install

   # Update library cache (Linux)
   sudo ldconfig

godoc Documentation
-------------------

View local documentation:

.. code-block:: bash

   godoc -http=:6060

Then navigate to http://localhost:6060/pkg/github.com/dstl/Stone-Soup/bindings/go/stonesoup/

Contributing
------------

Contributions welcome! Areas for improvement:

- Reducing CGo overhead
- Adding more idiomatic Go patterns
- Performance optimizations
- Better error handling
- More examples

See the main contributing guide for details.
