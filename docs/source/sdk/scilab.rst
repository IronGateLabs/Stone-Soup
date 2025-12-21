Scilab Bindings
===============

The Stone Soup Scilab bindings provide tracking and state estimation functionality for the open-source Scilab numerical computation environment.

Installation
------------

From ATOMS
~~~~~~~~~~

.. code-block:: scilab

   atomsInstall('stonesoup')
   atomsLoad('stonesoup')

From Source
~~~~~~~~~~~

.. code-block:: bash

   git clone https://github.com/dstl/Stone-Soup.git
   cd Stone-Soup/bindings/scilab
   make
   make install

Or within Scilab:

.. code-block:: scilab

   exec builder.sce
   exec loader.sce

Quick Start
-----------

Basic Tracking Example
~~~~~~~~~~~~~~~~~~~~~~

.. code-block:: scilab

   // Load Stone Soup toolbox
   atomsLoad('stonesoup');

   // Create initial state
   stateVector = [0; 1; 0; 0.5];
   state = GaussianState(stateVector);

   // Create Kalman filter
   transitionModel = ConstantVelocity(0.1);
   measurementModel = LinearGaussian([1, 3]); // 1-based indexing

   filter = KalmanFilter(transitionModel, measurementModel);

   // Predict
   prediction = filter.predict(state, 1.0);
   disp('Prediction:');
   disp(prediction.stateVector);

   // Update
   measurement = [1.0; 0.5];
   updated = filter.update(prediction, measurement);
   disp('Updated:');
   disp(updated.stateVector);

Multi-Target Tracking
~~~~~~~~~~~~~~~~~~~~~

.. code-block:: scilab

   // Load toolbox
   atomsLoad('stonesoup');

   // Create tracker
   tracker = MultiTargetTracker( ...
       ConstantVelocity(0.1), ...
       LinearGaussian([1, 3]), ...
       'NearestNeighbour', ...
       'MultiMeasurementInitiator', ...
       3 ... // Delete after 3 misses
   );

   // Create detections
   detections = list( ...
       Detection([1.0; 2.0], 1.0), ...
       Detection([3.0; 4.0], 1.0) ...
   );

   // Track
   tracks = tracker.track(detections, 1.0);
   mprintf('Active tracks: %d\n', length(tracks));

API Reference
-------------

Functions
~~~~~~~~~

State Functions
^^^^^^^^^^^^^^^

.. code-block:: scilab

   // Create Gaussian state
   state = GaussianState(stateVector)
   state = GaussianState(stateVector, covariance)
   state = GaussianState(stateVector, covariance, timestamp)

   // Create particle state
   state = ParticleState(particles, weights)
   state = ParticleState(particles, weights, timestamp)

   // Access properties
   vec = state.stateVector    // Column vector
   cov = state.covariance     // Covariance matrix
   t = state.timestamp        // Scalar timestamp
   dim = state.dimension      // State dimension

Filter Functions
^^^^^^^^^^^^^^^^

.. code-block:: scilab

   // Kalman filter
   filter = KalmanFilter(transitionModel, measurementModel)
   prediction = filter.predict(state, timestep)
   updated = filter.update(prediction, measurement)

   // Extended Kalman filter
   filter = ExtendedKalmanFilter(transitionModel, measurementModel)
   prediction = filter.predict(state, timestep)
   updated = filter.update(prediction, measurement)

   // Particle filter
   filter = ParticleFilter(numParticles)
   filter = ParticleFilter(numParticles, resampler)

   filter.predict(timestep)
   filter.update(measurement)
   estimate = filter.estimate()
   ess = filter.effectiveSampleSize()

Model Functions
^^^^^^^^^^^^^^^

.. code-block:: scilab

   // Transition models
   model = ConstantVelocity(noiseDiffCoeff)
   model = ConstantAcceleration(noiseDiffCoeff)
   model = CoordinatedTurn(turnRate, noiseDiffCoeff)

   // Get transition matrix
   F = model.matrix(timestep)
   Q = model.covariance(timestep)

   // Measurement models
   model = LinearGaussian(mapping)
   model = LinearGaussian(mapping, noiseCovariance)
   model = RangeBearing(sensorPosition)
   model = RangeBearing(sensorPosition, rangeStd, bearingStd)

   // Get measurement matrix
   H = model.matrix()
   R = model.covariance()

Data Association Functions
^^^^^^^^^^^^^^^^^^^^^^^^^^^

.. code-block:: scilab

   // Create data associator
   associator = NearestNeighbour()
   associator = GlobalNearestNeighbour()

   // Associate tracks to detections
   associations = associator.associate(tracks, detections, timestamp)

   // Access association results
   for i = 1:length(associations)
       trackIdx = associations(i).trackIndex
       detectionIdx = associations(i).detectionIndex
       mprintf('Track %d associated with detection %d\n', trackIdx, detectionIdx);
   end

Visualization
-------------

Plot Tracks
~~~~~~~~~~~

.. code-block:: scilab

   // Create figure
   scf();
   clf();

   // Plot tracks
   for i = 1:length(tracks)
       track = tracks(i);
       nStates = length(track.states);
       positions = zeros(2, nStates);

       for j = 1:nStates
           positions(:, j) = track.states(j).stateVector([1, 3]);
       end

       plot2d(positions(1, :), positions(2, :), style=-i);
   end

   xlabel('X Position', 'fontsize', 3);
   ylabel('Y Position', 'fontsize', 3);
   title('Track Visualization', 'fontsize', 4);
   xgrid();
   legend(['Track 1', 'Track 2', 'Track 3']);

Plot Covariance Ellipse
~~~~~~~~~~~~~~~~~~~~~~~~

.. code-block:: scilab

   function plotCovarianceEllipse(state, confidence)
       // Plot state with confidence ellipse
       // confidence: 0.95 for 95% confidence (default)

       if ~exists('confidence', 'local') then
           confidence = 0.95;
       end

       pos = state.stateVector([1, 3]);
       cov = state.covariance([1, 3], [1, 3]);

       // Plot position
       plot2d(pos(1), pos(2), style=-9);

       // Eigenvalue decomposition
       [V, D] = spec(cov);

       // Chi-squared value for confidence level
       chiSq = cdf('chi', confidence, 2);

       // Ellipse parameters
       angle = atan(V(2, 1), V(1, 1));
       a = 2 * sqrt(chiSq * D(1, 1));
       b = 2 * sqrt(chiSq * D(2, 2));

       // Generate ellipse
       theta = linspace(0, 2*%pi, 100);
       ellipse_x = a * cos(theta);
       ellipse_y = b * sin(theta);

       // Rotation matrix
       R = [cos(angle), -sin(angle); sin(angle), cos(angle)];
       rotated = R * [ellipse_x; ellipse_y];

       // Plot ellipse
       plot2d(pos(1) + rotated(1, :), pos(2) + rotated(2, :), style=2);
   endfunction

Animation
~~~~~~~~~

.. code-block:: scilab

   // Animate tracking sequence
   function animateTracking(detections, tracks, timestamps)
       scf();

       for t = 1:length(timestamps)
           clf();

           // Plot detections
           if size(detections(t), '*') > 0 then
               detPos = zeros(2, length(detections(t)));
               for i = 1:length(detections(t))
                   detPos(:, i) = detections(t)(i).stateVector;
               end
               plot2d(detPos(1, :), detPos(2, :), style=-3);
           end

           // Plot tracks
           for i = 1:length(tracks)
               track = tracks(i);
               if length(track.states) >= t then
                   state = track.states(t);
                   plotCovarianceEllipse(state);
               end
           end

           xlabel('X Position');
           ylabel('Y Position');
           title(msprintf('Time: %.1f s', timestamps(t)));
           xgrid();
           xs2png(gcf(), msprintf('frame_%03d.png', t));
           sleep(100); // 100 ms pause
       end
   endfunction

Data Types
----------

Scilab-Specific Types
~~~~~~~~~~~~~~~~~~~~~

.. code-block:: scilab

   // Lists (similar to cell arrays)
   detections = list(det1, det2, det3);
   detection = detections(1); // Access first element

   // Typed lists (tlists)
   state = tlist(['GaussianState', 'stateVector', 'covariance', 'timestamp'], ...
                 [0; 1; 0; 0.5], eye(4, 4), 0.0);

   // Structs
   options = struct('alpha', 0.1, 'beta', 2.0, 'kappa', 0.0);

   // Matrices
   F = [1, 1; 0, 1]; // Transition matrix
   Q = eye(2, 2) * 0.1; // Process noise

Performance
-----------

Vectorization
~~~~~~~~~~~~~

Use vectorized operations for better performance:

.. code-block:: scilab

   // Slow: Loop
   predictions = list();
   for i = 1:length(states)
       predictions($+1) = filter.predict(states(i), 1.0);
   end

   // Fast: Vectorized (when possible)
   stateVectors = zeros(4, length(states));
   for i = 1:length(states)
       stateVectors(:, i) = states(i).stateVector;
   end
   // Process all at once

Parallel Processing
~~~~~~~~~~~~~~~~~~~

.. code-block:: scilab

   // Load parallel toolbox
   exec('SCI/contrib/parallel/loader.sce');

   // Parallel map
   predictions = parallel_map(states, ...
       function(s) filter.predict(s, 1.0) end);

Error Handling
--------------

Try-Catch
~~~~~~~~~

.. code-block:: scilab

   try
       prediction = filter.predict(state, timestep);
   catch
       err = lasterror();
       mprintf('Error: %s\n', err.message);

       select err.message
       case 'Dimension mismatch' then
           mprintf('State dimension incompatible\n');
       case 'Singular matrix' then
           mprintf('Matrix inversion failed\n');
       else
           error(err);
       end
   end

Input Validation
~~~~~~~~~~~~~~~~

.. code-block:: scilab

   function validateState(state)
       if typeof(state) <> 'GaussianState' then
           error('Expected GaussianState');
       end

       if state.dimension < 1 then
           error('Dimension must be positive');
       end

       if ~isPositiveDefinite(state.covariance) then
           error('Covariance must be positive definite');
       end
   endfunction

   function result = isPositiveDefinite(M)
       [n, m] = size(M);
       if n <> m then
           result = %f;
           return;
       end

       eigenvalues = spec(M);
       result = and(real(eigenvalues) > 0);
   endfunction

Examples
--------

Kalman Filter Tracking
~~~~~~~~~~~~~~~~~~~~~~

.. code-block:: scilab

   // examples/kalman_tracking.sce
   atomsLoad('stonesoup');

   // Initial state: [x, vx, y, vy]
   state = GaussianState([0; 1; 0; 0.5]);

   // Create filter
   filter = KalmanFilter( ...
       ConstantVelocity(0.1), ...
       LinearGaussian([1, 3]) ...
   );

   // Simulate tracking
   nSteps = 100;
   truePositions = zeros(2, nSteps);
   estimatedPositions = zeros(2, nSteps);

   for i = 1:nSteps
       // Predict
       prediction = filter.predict(state, 1.0);

       // Simulate measurement with noise
       truePos = prediction.stateVector([1, 3]) + rand(2, 1, 'normal') * 0.1;
       measurement = truePos;

       // Update
       state = filter.update(prediction, measurement);

       // Store results
       truePositions(:, i) = truePos;
       estimatedPositions(:, i) = state.stateVector([1, 3]);
   end

   // Plot results
   scf();
   clf();
   plot2d(truePositions(1, :), truePositions(2, :), style=2);
   plot2d(estimatedPositions(1, :), estimatedPositions(2, :), style=5);
   legend(['True Trajectory', 'Kalman Estimate']);
   xlabel('X Position');
   ylabel('Y Position');
   title('Kalman Filter Tracking');
   xgrid();

Particle Filter Example
~~~~~~~~~~~~~~~~~~~~~~~~

.. code-block:: scilab

   // examples/particle_filter.sce
   atomsLoad('stonesoup');

   // Create particle filter
   pf = ParticleFilter(1000);

   // Initialize particles
   for i = 1:1000
       pf.addParticle(rand(4, 1, 'normal'));
   end

   // Track
   for i = 1:100
       pf.predict(1.0);

       // Simulated measurement
       measurement = [sin(i/10); cos(i/10)];
       pf.update(measurement);

       estimate = pf.estimate();
       mprintf('Step %d: Position = [%.2f, %.2f]\n', i, estimate(1), estimate(3));
   end

Testing
-------

Run Tests
~~~~~~~~~

.. code-block:: bash

   cd bindings/scilab
   scilab -nw -f tests/run_all_tests.sce

Or within Scilab:

.. code-block:: scilab

   atomsLoad('stonesoup');
   exec('tests/run_all_tests.sce');

Unit Tests
~~~~~~~~~~

.. code-block:: scilab

   // tests/test_kalman_filter.sce
   function test_kalman_filter()
       atomsLoad('stonesoup');

       state = GaussianState([0; 1; 0; 0.5]);
       filter = KalmanFilter(ConstantVelocity(0.1), LinearGaussian([1, 3]));

       prediction = filter.predict(state, 1.0);

       assert_checkequal(prediction.dimension, 4);
       assert_checktrue(abs(prediction.stateVector(1) - 1.0) < 1e-5);

       mprintf('test_kalman_filter: PASSED\n');
   endfunction

   test_kalman_filter();

ATOMS Package Development
--------------------------

Package Structure
~~~~~~~~~~~~~~~~~

.. code-block:: text

   stonesoup/
   ├── DESCRIPTION          # Package metadata
   ├── DESCRIPTION_fr       # French description (optional)
   ├── COPYING              # License
   ├── builder.sce          # Build script
   ├── loader.sce           # Load script
   ├── macros/              # Scilab macros
   │   ├── GaussianState.sci
   │   ├── KalmanFilter.sci
   │   └── buildmacros.sce
   ├── sci_gateway/         # C/C++ gateway functions
   │   ├── builder_gateway.sce
   │   └── c/
   ├── help/                # Help files
   │   ├── en_US/
   │   └── builder_help.sce
   └── tests/               # Test files
       └── unit_tests/

Building Package
~~~~~~~~~~~~~~~~

.. code-block:: scilab

   // Build toolbox
   exec builder.sce

   // Load toolbox
   exec loader.sce

   // Generate help
   exec help/builder_help.sce

Creating ATOMS Package
~~~~~~~~~~~~~~~~~~~~~~

.. code-block:: bash

   # Package toolbox
   cd bindings/scilab
   scilab -nw -f pack.sce

   # Uploads stonesoup-0.1.0.bin.zip

Gateway Functions
~~~~~~~~~~~~~~~~~

.. code-block:: c

   // sci_gateway/c/sci_kalman_predict.c
   #include <stonesoup/filter.h>
   #include <api_scilab.h>

   int sci_kalman_predict(char *fname) {
       // Get input arguments
       SciErr sciErr;
       int *piAddr = NULL;

       // Extract filter handle
       sciErr = getVarAddressFromPosition(pvApiCtx, 1, &piAddr);
       if (sciErr.iErr) {
           printError(&sciErr, 0);
           return 1;
       }

       // Extract state
       sciErr = getVarAddressFromPosition(pvApiCtx, 2, &piAddr);
       // ... extract state data ...

       // Call C library
       ss_kalman_filter_t *filter = /* ... */;
       ss_gaussian_state_t *prediction = ss_kalman_predict(filter, state, timestep);

       // Return result to Scilab
       // ... create return variables ...

       return 0;
   }

Troubleshooting
---------------

Package Load Errors
~~~~~~~~~~~~~~~~~~~

.. code-block:: scilab

   // Check if package is installed
   atomsList()

   // Reinstall if needed
   atomsRemove('stonesoup')
   atomsInstall('stonesoup')

Missing Dependencies
~~~~~~~~~~~~~~~~~~~~

.. code-block:: bash

   # Ubuntu/Debian
   sudo apt-get install scilab

   # macOS
   brew install scilab

Gateway Compilation Errors
~~~~~~~~~~~~~~~~~~~~~~~~~~~

.. code-block:: bash

   # Ensure scilab development files are installed
   sudo apt-get install scilab-dev

   # Set compiler flags if needed
   export CFLAGS="-I/usr/include/scilab"
   exec builder.sce

Contributing
------------

Contributions welcome! Areas for improvement:

- Additional visualization tools
- Performance optimizations
- French documentation
- More examples

See the main contributing guide for details.

Documentation
-------------

View help for any function:

.. code-block:: scilab

   help GaussianState
   help KalmanFilter
   help MultiTargetTracker

Package documentation:

.. code-block:: scilab

   atomsShow('stonesoup')

References
----------

- Scilab: https://www.scilab.org/
- ATOMS: https://atoms.scilab.org/
- Scilab Documentation: https://help.scilab.org/
