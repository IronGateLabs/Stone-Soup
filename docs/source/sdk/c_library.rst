C Library (libstonesoup)
========================

The libstonesoup C library is the foundation of the Stone Soup SDK. It provides a C API for all tracking functionality and serves as the basis for all language bindings.

Building
--------

CMake Build
~~~~~~~~~~~

.. code-block:: bash

   git clone https://github.com/dstl/Stone-Soup.git
   cd Stone-Soup/libstonesoup
   mkdir build && cd build
   cmake .. -DCMAKE_BUILD_TYPE=Release
   make -j$(nproc)
   sudo make install

Build Options
~~~~~~~~~~~~~

.. code-block:: bash

   # Enable GPU support (CUDA)
   cmake .. -DENABLE_GPU=ON -DGPU_BACKEND=CUDA

   # Enable GPU support (OpenCL)
   cmake .. -DENABLE_GPU=ON -DGPU_BACKEND=OPENCL

   # Build tests
   cmake .. -DBUILD_TESTS=ON

   # Enable static analysis
   cmake .. -DENABLE_CPPCHECK=ON

   # Build shared and static libraries
   cmake .. -DBUILD_SHARED_LIBS=ON -DBUILD_STATIC_LIBS=ON

   # Custom install prefix
   cmake .. -DCMAKE_INSTALL_PREFIX=/opt/stonesoup

Quick Start
-----------

Basic Example
~~~~~~~~~~~~~

.. code-block:: c

   #include <stonesoup/state.h>
   #include <stonesoup/filter.h>
   #include <stonesoup/models.h>
   #include <stdio.h>

   int main(void) {
       // Create initial state
       double state_vector[] = {0.0, 1.0, 0.0, 0.5};
       ss_gaussian_state_t *state = ss_gaussian_state_create(state_vector, 4, NULL);

       // Create transition and measurement models
       ss_transition_model_t *transition = ss_constant_velocity_create(0.1);
       ss_measurement_model_t *measurement = ss_linear_gaussian_create((int[]){0, 2}, 2, NULL);

       // Create Kalman filter
       ss_kalman_filter_t *filter = ss_kalman_filter_create(transition, measurement);

       // Predict
       ss_gaussian_state_t *prediction = ss_kalman_predict(filter, state, 1.0);
       printf("Prediction: [%f, %f, %f, %f]\n",
              prediction->state_vector[0],
              prediction->state_vector[1],
              prediction->state_vector[2],
              prediction->state_vector[3]);

       // Update
       double measurement_vec[] = {1.0, 0.5};
       ss_gaussian_state_t *updated = ss_kalman_update(filter, prediction, measurement_vec, 2);
       printf("Updated: [%f, %f, %f, %f]\n",
              updated->state_vector[0],
              updated->state_vector[1],
              updated->state_vector[2],
              updated->state_vector[3]);

       // Cleanup
       ss_gaussian_state_free(state);
       ss_gaussian_state_free(prediction);
       ss_gaussian_state_free(updated);
       ss_kalman_filter_free(filter);
       ss_transition_model_free(transition);
       ss_measurement_model_free(measurement);

       return 0;
   }

Compile:

.. code-block:: bash

   gcc -o tracking tracking.c -lstonesoup -lm
   ./tracking

API Reference
-------------

State Types
~~~~~~~~~~~

Gaussian State
^^^^^^^^^^^^^^

.. code-block:: c

   typedef struct {
       double *state_vector;
       size_t dimension;
       double **covariance;
       double timestamp;
   } ss_gaussian_state_t;

   // Create Gaussian state
   ss_gaussian_state_t *ss_gaussian_state_create(
       const double *state_vector,
       size_t dimension,
       const double **covariance
   );

   // Create with timestamp
   ss_gaussian_state_t *ss_gaussian_state_create_with_time(
       const double *state_vector,
       size_t dimension,
       const double **covariance,
       double timestamp
   );

   // Free state
   void ss_gaussian_state_free(ss_gaussian_state_t *state);

   // Copy state
   ss_gaussian_state_t *ss_gaussian_state_copy(const ss_gaussian_state_t *state);

Particle State
^^^^^^^^^^^^^^

.. code-block:: c

   typedef struct {
       double **particles;
       double *weights;
       size_t num_particles;
       size_t dimension;
       double timestamp;
   } ss_particle_state_t;

   // Create particle state
   ss_particle_state_t *ss_particle_state_create(
       const double **particles,
       const double *weights,
       size_t num_particles,
       size_t dimension
   );

   // Free state
   void ss_particle_state_free(ss_particle_state_t *state);

   // Get mean
   double *ss_particle_state_mean(const ss_particle_state_t *state);

   // Get covariance
   double **ss_particle_state_covariance(const ss_particle_state_t *state);

Filters
~~~~~~~

Kalman Filter
^^^^^^^^^^^^^

.. code-block:: c

   typedef struct ss_kalman_filter ss_kalman_filter_t;

   // Create filter
   ss_kalman_filter_t *ss_kalman_filter_create(
       const ss_transition_model_t *transition,
       const ss_measurement_model_t *measurement
   );

   // Predict
   ss_gaussian_state_t *ss_kalman_predict(
       const ss_kalman_filter_t *filter,
       const ss_gaussian_state_t *state,
       double timestep
   );

   // Update
   ss_gaussian_state_t *ss_kalman_update(
       const ss_kalman_filter_t *filter,
       const ss_gaussian_state_t *prediction,
       const double *measurement,
       size_t measurement_dim
   );

   // Free filter
   void ss_kalman_filter_free(ss_kalman_filter_t *filter);

Extended Kalman Filter
^^^^^^^^^^^^^^^^^^^^^^

.. code-block:: c

   typedef struct ss_extended_kalman_filter ss_extended_kalman_filter_t;

   // Create filter
   ss_extended_kalman_filter_t *ss_extended_kalman_filter_create(
       const ss_nonlinear_transition_model_t *transition,
       const ss_nonlinear_measurement_model_t *measurement
   );

   // Predict
   ss_gaussian_state_t *ss_extended_kalman_predict(
       const ss_extended_kalman_filter_t *filter,
       const ss_gaussian_state_t *state,
       double timestep
   );

   // Update
   ss_gaussian_state_t *ss_extended_kalman_update(
       const ss_extended_kalman_filter_t *filter,
       const ss_gaussian_state_t *prediction,
       const double *measurement,
       size_t measurement_dim
   );

   // Free filter
   void ss_extended_kalman_filter_free(ss_extended_kalman_filter_t *filter);

Particle Filter
^^^^^^^^^^^^^^^

.. code-block:: c

   typedef struct ss_particle_filter ss_particle_filter_t;

   // Create filter
   ss_particle_filter_t *ss_particle_filter_create(size_t num_particles);

   // Create with resampler
   ss_particle_filter_t *ss_particle_filter_create_with_resampler(
       size_t num_particles,
       ss_resampler_t *resampler
   );

   // Predict
   int ss_particle_filter_predict(
       ss_particle_filter_t *filter,
       double timestep
   );

   // Update
   int ss_particle_filter_update(
       ss_particle_filter_t *filter,
       const double *measurement,
       size_t measurement_dim
   );

   // Get estimate
   double *ss_particle_filter_estimate(const ss_particle_filter_t *filter);

   // Get effective sample size
   double ss_particle_filter_ess(const ss_particle_filter_t *filter);

   // Free filter
   void ss_particle_filter_free(ss_particle_filter_t *filter);

Models
~~~~~~

Transition Models
^^^^^^^^^^^^^^^^^

.. code-block:: c

   typedef struct ss_transition_model ss_transition_model_t;

   // Constant velocity
   ss_transition_model_t *ss_constant_velocity_create(double noise_diff_coeff);

   // Constant acceleration
   ss_transition_model_t *ss_constant_acceleration_create(double noise_diff_coeff);

   // Coordinated turn
   ss_transition_model_t *ss_coordinated_turn_create(
       double turn_rate,
       double noise_diff_coeff
   );

   // Get transition matrix
   double **ss_transition_model_matrix(
       const ss_transition_model_t *model,
       double timestep
   );

   // Get process noise covariance
   double **ss_transition_model_covariance(
       const ss_transition_model_t *model,
       double timestep
   );

   // Free model
   void ss_transition_model_free(ss_transition_model_t *model);

Measurement Models
^^^^^^^^^^^^^^^^^^

.. code-block:: c

   typedef struct ss_measurement_model ss_measurement_model_t;

   // Linear Gaussian
   ss_measurement_model_t *ss_linear_gaussian_create(
       const int *mapping,
       size_t mapping_size,
       const double **noise_covariance
   );

   // Range-bearing
   ss_measurement_model_t *ss_range_bearing_create(
       const double *sensor_position,
       size_t position_dim,
       double range_std,
       double bearing_std
   );

   // Get measurement matrix
   double **ss_measurement_model_matrix(const ss_measurement_model_t *model);

   // Get measurement noise covariance
   double **ss_measurement_model_covariance(const ss_measurement_model_t *model);

   // Free model
   void ss_measurement_model_free(ss_measurement_model_t *model);

Data Association
~~~~~~~~~~~~~~~~

.. code-block:: c

   typedef struct ss_data_associator ss_data_associator_t;

   // Nearest neighbour
   ss_data_associator_t *ss_nearest_neighbour_create(
       ss_hypothesiser_t *hypothesiser
   );

   // Global nearest neighbour
   ss_data_associator_t *ss_global_nearest_neighbour_create(
       ss_hypothesiser_t *hypothesiser
   );

   // Associate tracks to detections
   ss_association_set_t *ss_data_associator_associate(
       ss_data_associator_t *associator,
       const ss_track_t **tracks,
       size_t num_tracks,
       const ss_detection_t **detections,
       size_t num_detections,
       double timestamp
   );

   // Free associator
   void ss_data_associator_free(ss_data_associator_t *associator);

Error Handling
--------------

Return Codes
~~~~~~~~~~~~

.. code-block:: c

   typedef enum {
       SS_SUCCESS = 0,
       SS_ERROR_NULL_POINTER = -1,
       SS_ERROR_DIMENSION_MISMATCH = -2,
       SS_ERROR_SINGULAR_MATRIX = -3,
       SS_ERROR_INVALID_PARAMETER = -4,
       SS_ERROR_ALLOCATION_FAILED = -5,
       SS_ERROR_NOT_IMPLEMENTED = -6
   } ss_error_t;

Error Checking
~~~~~~~~~~~~~~

.. code-block:: c

   #include <stonesoup/error.h>

   int main(void) {
       ss_kalman_filter_t *filter;
       ss_gaussian_state_t *prediction;
       int err;

       filter = ss_kalman_filter_create(transition, measurement);
       if (filter == NULL) {
           fprintf(stderr, "Failed to create filter: %s\n",
                   ss_error_string(ss_get_last_error()));
           return 1;
       }

       prediction = ss_kalman_predict(filter, state, 1.0);
       if (prediction == NULL) {
           err = ss_get_last_error();
           fprintf(stderr, "Prediction failed: %s\n", ss_error_string(err));
           ss_kalman_filter_free(filter);
           return 1;
       }

       // Success
       ss_gaussian_state_free(prediction);
       ss_kalman_filter_free(filter);
       return 0;
   }

Error Functions
~~~~~~~~~~~~~~~

.. code-block:: c

   // Get last error code
   ss_error_t ss_get_last_error(void);

   // Clear last error
   void ss_clear_error(void);

   // Get error string
   const char *ss_error_string(ss_error_t error);

Memory Management
-----------------

All allocated objects must be freed:

.. code-block:: c

   // States
   void ss_gaussian_state_free(ss_gaussian_state_t *state);
   void ss_particle_state_free(ss_particle_state_t *state);

   // Filters
   void ss_kalman_filter_free(ss_kalman_filter_t *filter);
   void ss_extended_kalman_filter_free(ss_extended_kalman_filter_t *filter);
   void ss_particle_filter_free(ss_particle_filter_t *filter);

   // Models
   void ss_transition_model_free(ss_transition_model_t *model);
   void ss_measurement_model_free(ss_measurement_model_t *model);

   // Data association
   void ss_data_associator_free(ss_data_associator_t *associator);
   void ss_association_set_free(ss_association_set_t *associations);

   // Tracks and detections
   void ss_track_free(ss_track_t *track);
   void ss_detection_free(ss_detection_t *detection);

Custom Allocators
~~~~~~~~~~~~~~~~~

.. code-block:: c

   typedef void *(*ss_malloc_func_t)(size_t size);
   typedef void (*ss_free_func_t)(void *ptr);

   // Set custom allocator
   void ss_set_allocator(ss_malloc_func_t malloc_func, ss_free_func_t free_func);

   // Reset to default allocator
   void ss_reset_allocator(void);

Thread Safety
-------------

The library is thread-safe for read operations. Write operations require external synchronization.

Thread-Safe Usage
~~~~~~~~~~~~~~~~~

.. code-block:: c

   #include <pthread.h>
   #include <stonesoup/filter.h>

   typedef struct {
       ss_kalman_filter_t *filter;
       pthread_mutex_t mutex;
   } thread_safe_filter_t;

   thread_safe_filter_t *create_thread_safe_filter(
       const ss_transition_model_t *transition,
       const ss_measurement_model_t *measurement
   ) {
       thread_safe_filter_t *tf = malloc(sizeof(thread_safe_filter_t));
       tf->filter = ss_kalman_filter_create(transition, measurement);
       pthread_mutex_init(&tf->mutex, NULL);
       return tf;
   }

   ss_gaussian_state_t *thread_safe_predict(
       thread_safe_filter_t *tf,
       const ss_gaussian_state_t *state,
       double timestep
   ) {
       pthread_mutex_lock(&tf->mutex);
       ss_gaussian_state_t *result = ss_kalman_predict(tf->filter, state, timestep);
       pthread_mutex_unlock(&tf->mutex);
       return result;
   }

   void free_thread_safe_filter(thread_safe_filter_t *tf) {
       ss_kalman_filter_free(tf->filter);
       pthread_mutex_destroy(&tf->mutex);
       free(tf);
   }

GPU Acceleration
----------------

CUDA Support
~~~~~~~~~~~~

.. code-block:: c

   #include <stonesoup/gpu/cuda.h>

   int main(void) {
       ss_cuda_context_t *ctx;
       ss_gpu_particle_filter_t *filter;

       // Create CUDA context
       ctx = ss_cuda_context_create(0); // Device 0
       if (ctx == NULL) {
           fprintf(stderr, "Failed to create CUDA context\n");
           return 1;
       }

       // Create GPU particle filter
       filter = ss_gpu_particle_filter_create(ctx, 10000);

       // Use filter (operations run on GPU)
       ss_gpu_particle_filter_predict(filter, 1.0);
       ss_gpu_particle_filter_update(filter, measurement, 2);

       double *estimate = ss_gpu_particle_filter_estimate(filter);

       // Cleanup
       ss_gpu_particle_filter_free(filter);
       ss_cuda_context_free(ctx);

       return 0;
   }

OpenCL Support
~~~~~~~~~~~~~~

.. code-block:: c

   #include <stonesoup/gpu/opencl.h>

   int main(void) {
       ss_opencl_context_t *ctx;
       ss_gpu_particle_filter_t *filter;

       // Create OpenCL context
       ctx = ss_opencl_context_create(CL_DEVICE_TYPE_GPU);
       if (ctx == NULL) {
           fprintf(stderr, "Failed to create OpenCL context\n");
           return 1;
       }

       // Create GPU particle filter
       filter = ss_gpu_particle_filter_create(ctx, 10000);

       // Use filter
       ss_gpu_particle_filter_predict(filter, 1.0);
       ss_gpu_particle_filter_update(filter, measurement, 2);

       // Cleanup
       ss_gpu_particle_filter_free(filter);
       ss_opencl_context_free(ctx);

       return 0;
   }

Testing
-------

Run Tests
~~~~~~~~~

.. code-block:: bash

   cd libstonesoup/build
   ctest --output-on-failure

Memory Testing
~~~~~~~~~~~~~~

.. code-block:: bash

   # Valgrind
   valgrind --leak-check=full --show-leak-kinds=all ./bin/test_kalman

   # AddressSanitizer
   cmake .. -DCMAKE_C_FLAGS="-fsanitize=address -g"
   make && ./bin/test_kalman

Fuzzing
~~~~~~~

.. code-block:: bash

   # Build with fuzzing enabled
   cmake .. -DENABLE_FUZZING=ON -DCMAKE_C_COMPILER=clang
   make

   # Run fuzzer
   ./fuzz/fuzz_kalman_filter

Integration
-----------

pkg-config
~~~~~~~~~~

.. code-block:: bash

   # Get compile flags
   pkg-config --cflags stonesoup

   # Get link flags
   pkg-config --libs stonesoup

   # Use in Makefile
   CFLAGS += $(shell pkg-config --cflags stonesoup)
   LDFLAGS += $(shell pkg-config --libs stonesoup)

CMake
~~~~~

.. code-block:: cmake

   find_package(StoneSoup REQUIRED)

   add_executable(my_tracker main.c)
   target_link_libraries(my_tracker StoneSoup::stonesoup)

Examples
--------

See the ``examples/`` directory:

.. code-block:: bash

   cd libstonesoup/build
   make examples
   ./examples/kalman_tracking
   ./examples/particle_filter
   ./examples/multi_target_tracking

Performance Tips
----------------

1. **Reuse objects**: Avoid repeated allocation/deallocation
2. **Pre-allocate matrices**: Use provided allocation functions
3. **Use GPU for large problems**: Particle filters with >10,000 particles
4. **Profile with valgrind/perf**: Identify bottlenecks
5. **Enable optimizations**: ``-O3 -march=native``

Troubleshooting
---------------

Linker Errors
~~~~~~~~~~~~~

.. code-block:: bash

   # Update library cache
   sudo ldconfig

   # Or set LD_LIBRARY_PATH
   export LD_LIBRARY_PATH=/usr/local/lib:$LD_LIBRARY_PATH

Missing Dependencies
~~~~~~~~~~~~~~~~~~~~

.. code-block:: bash

   # Ubuntu/Debian
   sudo apt-get install libopenblas-dev liblapack-dev

   # macOS
   brew install openblas lapack

Contributing
------------

Contributions welcome! Areas for improvement:

- Performance optimizations
- Additional algorithms
- Better GPU support
- Documentation improvements

See the main contributing guide for details.

API Documentation
-----------------

Full API documentation is generated with Doxygen:

.. code-block:: bash

   cd libstonesoup/build
   make docs

View at ``docs/html/index.html``
