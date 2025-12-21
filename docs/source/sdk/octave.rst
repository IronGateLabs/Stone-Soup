GNU Octave Bindings
===================

The Stone Soup GNU Octave bindings provide MATLAB-compatible tracking functionality for numerical computation and visualization.

Installation
------------

From Octave Forge
~~~~~~~~~~~~~~~~~

.. code-block:: octave

   pkg install -forge stonesoup

From Source
~~~~~~~~~~~

.. code-block:: bash

   git clone https://github.com/dstl/Stone-Soup.git
   cd Stone-Soup/bindings/octave
   make
   make install

Or within Octave:

.. code-block:: octave

   pkg install stonesoup-0.1.0.tar.gz

Loading the Package
~~~~~~~~~~~~~~~~~~~

.. code-block:: octave

   pkg load stonesoup

Quick Start
-----------

Basic Tracking Example
~~~~~~~~~~~~~~~~~~~~~~

.. code-block:: octave

   pkg load stonesoup

   % Create initial state
   stateVector = [0; 1; 0; 0.5];
   state = GaussianState(stateVector);

   % Create Kalman filter
   transitionModel = ConstantVelocity(0.1);
   measurementModel = LinearGaussian([1, 3]); % Indices 1 and 3 (1-based)

   filter = KalmanFilter(transitionModel, measurementModel);

   % Predict
   prediction = filter.predict(state, 1.0);
   disp('Prediction:');
   disp(prediction.stateVector);

   % Update
   measurement = [1.0; 0.5];
   updated = filter.update(prediction, measurement);
   disp('Updated:');
   disp(updated.stateVector);

Multi-Target Tracking
~~~~~~~~~~~~~~~~~~~~~

.. code-block:: octave

   pkg load stonesoup

   % Create tracker
   tracker = MultiTargetTracker(...
       'Predictor', KalmanPredictor(ConstantVelocity(0.1)), ...
       'Updater', KalmanUpdater(LinearGaussian([1, 3])), ...
       'Associator', NearestNeighbour(), ...
       'Initiator', MultiMeasurementInitiator(), ...
       'Deleter', DeleteAfterMissed(3) ...
   );

   % Create detections
   detections = {...
       Detection([1.0; 2.0], 1.0), ...
       Detection([3.0; 4.0], 1.0) ...
   };

   % Track
   tracks = tracker.track(detections, 1.0);
   fprintf('Active tracks: %d\n', length(tracks));

API Reference
-------------

Classes
~~~~~~~

State Classes
^^^^^^^^^^^^^

.. code-block:: octave

   % Gaussian state
   state = GaussianState(stateVector)
   state = GaussianState(stateVector, covariance)
   state = GaussianState(stateVector, covariance, timestamp)

   % Particle state
   state = ParticleState(particles, weights)
   state = ParticleState(particles, weights, timestamp)

   % Properties
   state.stateVector    % Column vector
   state.covariance     % Covariance matrix
   state.timestamp      % Scalar timestamp
   state.dimension      % State dimension

Filter Classes
^^^^^^^^^^^^^^

.. code-block:: octave

   % Kalman filter
   filter = KalmanFilter(transitionModel, measurementModel)

   prediction = filter.predict(state, timestep)
   updated = filter.update(prediction, measurement)

   % Extended Kalman filter
   filter = ExtendedKalmanFilter(transitionModel, measurementModel)

   % Unscented Kalman filter
   filter = UnscentedKalmanFilter(transitionModel, measurementModel)
   filter = UnscentedKalmanFilter(transitionModel, measurementModel, alpha, beta, kappa)

   % Particle filter
   filter = ParticleFilter(numParticles)
   filter = ParticleFilter(numParticles, 'Resampler', resampler)

   filter.predict(timestep)
   filter.update(measurement)
   estimate = filter.estimate()

Model Classes
^^^^^^^^^^^^^

.. code-block:: octave

   % Transition models
   model = ConstantVelocity(noiseDiffCoeff)
   model = ConstantAcceleration(noiseDiffCoeff)
   model = CoordinatedTurn(turnRate, noiseDiffCoeff)

   % Measurement models
   model = LinearGaussian(mapping)
   model = LinearGaussian(mapping, noiseCovariance)
   model = RangeBearing(sensorPosition)
   model = RangeBearing(sensorPosition, rangeStd, bearingStd)

Data Association
^^^^^^^^^^^^^^^^

.. code-block:: octave

   % Nearest neighbour
   associator = NearestNeighbour()
   associator = NearestNeighbour('Hypothesiser', MahalanobisHypothesiser())

   % Global nearest neighbour
   associator = GlobalNearestNeighbour()
   associator = GlobalNearestNeighbour('Hypothesiser', MahalanobisHypothesiser())

   % Associate
   associations = associator.associate(tracks, detections, timestamp)

Visualization
-------------

Plot Tracks
~~~~~~~~~~~

.. code-block:: octave

   pkg load stonesoup

   % Create and run tracker
   tracker = MultiTargetTracker(...);
   tracks = tracker.track(detections, timestamp);

   % Plot tracks
   figure;
   hold on;
   for i = 1:length(tracks)
       track = tracks{i};
       positions = zeros(2, length(track.states));
       for j = 1:length(track.states)
           positions(:, j) = track.states{j}.stateVector([1, 3]);
       end
       plot(positions(1, :), positions(2, :), '-o');
   end
   xlabel('X Position');
   ylabel('Y Position');
   title('Track Visualization');
   grid on;
   hold off;

Plot Uncertainty
~~~~~~~~~~~~~~~~

.. code-block:: octave

   % Plot state with covariance ellipse
   function plotStateWithUncertainty(state)
       pos = state.stateVector([1, 3]);
       cov = state.covariance([1, 3], [1, 3]);

       % Plot position
       plot(pos(1), pos(2), 'ro', 'MarkerSize', 10);

       % Plot 95% confidence ellipse
       [V, D] = eig(cov);
       angle = atan2(V(2, 1), V(1, 1));
       a = 2 * sqrt(5.991 * D(1, 1)); % 95% confidence
       b = 2 * sqrt(5.991 * D(2, 2));

       theta = linspace(0, 2*pi, 100);
       ellipse_x = a * cos(theta);
       ellipse_y = b * sin(theta);

       R = [cos(angle), -sin(angle); sin(angle), cos(angle)];
       rotated = R * [ellipse_x; ellipse_y];

       plot(pos(1) + rotated(1, :), pos(2) + rotated(2, :), 'b-');
   end

Animation
~~~~~~~~~

.. code-block:: octave

   % Animate tracking over time
   figure;
   for t = 1:length(timestamps)
       clf;
       hold on;

       % Plot detections
       for i = 1:length(detections{t})
           det = detections{t}{i};
           plot(det.stateVector(1), det.stateVector(2), 'kx', 'MarkerSize', 10);
       end

       % Plot tracks
       for i = 1:length(tracks)
           track = tracks{i};
           if length(track.states) >= t
               state = track.states{t};
               plotStateWithUncertainty(state);
           end
       end

       xlabel('X Position');
       ylabel('Y Position');
       title(sprintf('Time: %.1f s', timestamps(t)));
       grid on;
       axis equal;
       xlim([-10, 10]);
       ylim([-10, 10]);
       drawnow;
       pause(0.1);
   end

MATLAB Compatibility
--------------------

Differences from MATLAB
~~~~~~~~~~~~~~~~~~~~~~~~

The Octave bindings are designed to be MATLAB-compatible with minor differences:

.. code-block:: octave

   % Octave uses 1-based indexing like MATLAB
   mapping = [1, 3]; % First and third elements

   % Cell arrays work the same
   detections = {det1, det2, det3};

   % Structs work the same
   options = struct('alpha', 0.1, 'beta', 2.0);

MATLAB Users
~~~~~~~~~~~~

MATLAB users can use the Octave bindings with minimal changes:

.. code-block:: matlab

   % Add to MATLAB path
   addpath('/path/to/stonesoup/octave');

   % Use exactly as in Octave
   state = GaussianState([0; 1; 0; 0.5]);
   filter = KalmanFilter(ConstantVelocity(0.1), LinearGaussian([1, 3]));

Performance
-----------

Vectorization
~~~~~~~~~~~~~

Use vectorized operations for best performance:

.. code-block:: octave

   % Slow: Loop
   predictions = cell(1, length(states));
   for i = 1:length(states)
       predictions{i} = filter.predict(states{i}, 1.0);
   end

   % Fast: Vectorized
   predictions = cellfun(@(s) filter.predict(s, 1.0), states, 'UniformOutput', false);

JIT Compilation
~~~~~~~~~~~~~~~

.. code-block:: octave

   % Enable JIT compiler for better performance
   jit_enable(true);

   % Run tracking
   tracks = tracker.track(detections, timestamps);

Error Handling
--------------

Try-Catch
~~~~~~~~~

.. code-block:: octave

   try
       prediction = filter.predict(state, timestep);
   catch err
       switch err.identifier
           case 'StoneSoup:DimensionError'
               fprintf('Dimension mismatch: %s\n', err.message);
           case 'StoneSoup:SingularMatrix'
               fprintf('Matrix inversion failed\n');
           otherwise
               fprintf('Error: %s\n', err.message);
       end
   end

Input Validation
~~~~~~~~~~~~~~~~

.. code-block:: octave

   function validateState(state)
       if ~isa(state, 'GaussianState')
           error('StoneSoup:InvalidType', 'Expected GaussianState');
       end

       if state.dimension < 1
           error('StoneSoup:InvalidDimension', 'Dimension must be positive');
       end
   end

Examples
--------

Kalman Filter Example
~~~~~~~~~~~~~~~~~~~~~

.. code-block:: octave

   % examples/kalman_tracking.m
   pkg load stonesoup

   % Initial state: [x, vx, y, vy]
   state = GaussianState([0; 1; 0; 0.5]);

   % Create filter
   filter = KalmanFilter(...
       ConstantVelocity(0.1), ...
       LinearGaussian([1, 3]) ...
   );

   % Simulate tracking
   true_positions = zeros(2, 100);
   estimated_positions = zeros(2, 100);

   for i = 1:100
       % Predict
       prediction = filter.predict(state, 1.0);

       % Simulate measurement
       true_pos = prediction.stateVector([1, 3]) + randn(2, 1) * 0.1;
       measurement = true_pos;

       % Update
       state = filter.update(prediction, measurement);

       % Store results
       true_positions(:, i) = true_pos;
       estimated_positions(:, i) = state.stateVector([1, 3]);
   end

   % Plot results
   figure;
   plot(true_positions(1, :), true_positions(2, :), 'b-', 'DisplayName', 'True');
   hold on;
   plot(estimated_positions(1, :), estimated_positions(2, :), 'r-', 'DisplayName', 'Estimated');
   legend;
   xlabel('X Position');
   ylabel('Y Position');
   title('Kalman Filter Tracking');
   grid on;

Particle Filter Example
~~~~~~~~~~~~~~~~~~~~~~~~

.. code-block:: octave

   % examples/particle_filter.m
   pkg load stonesoup

   % Create particle filter
   pf = ParticleFilter(1000);

   % Initialize particles
   for i = 1:1000
       pf.addParticle(randn(4, 1));
   end

   % Track
   for i = 1:100
       pf.predict(1.0);
       pf.update(measurement);

       estimate = pf.estimate();
       fprintf('Step %d: Position = [%.2f, %.2f]\n', i, estimate(1), estimate(3));
   end

Testing
-------

Run Tests
~~~~~~~~~

.. code-block:: bash

   cd bindings/octave
   octave --eval "pkg load stonesoup; runtests tests/"

Or within Octave:

.. code-block:: octave

   pkg load stonesoup
   runtests tests/

Unit Tests
~~~~~~~~~~

.. code-block:: octave

   % tests/test_kalman_filter.m
   function test_kalman_filter()
       pkg load stonesoup

       state = GaussianState([0; 1; 0; 0.5]);
       filter = KalmanFilter(ConstantVelocity(0.1), LinearGaussian([1, 3]));

       prediction = filter.predict(state, 1.0);

       assert(prediction.dimension == 4);
       assert(abs(prediction.stateVector(1) - 1.0) < 1e-5);

       disp('test_kalman_filter: PASSED');
   end

Package Development
-------------------

Building from Source
~~~~~~~~~~~~~~~~~~~~

.. code-block:: bash

   cd bindings/octave
   make clean
   make
   make test
   make install

Creating Package
~~~~~~~~~~~~~~~~

.. code-block:: bash

   # Create package tarball
   make package

   # Installs to stonesoup-0.1.0.tar.gz

Package Structure
~~~~~~~~~~~~~~~~~

.. code-block:: text

   stonesoup/
   ├── DESCRIPTION          # Package metadata
   ├── INDEX                # Function index
   ├── COPYING              # License
   ├── inst/                # Installed files
   │   ├── @GaussianState/  # Class directory
   │   ├── @KalmanFilter/   # Class directory
   │   └── ...
   └── src/                 # C/C++ source (MEX files)

Troubleshooting
---------------

Package Load Errors
~~~~~~~~~~~~~~~~~~~

.. code-block:: octave

   % Check if package is installed
   pkg list

   % Reinstall if needed
   pkg uninstall stonesoup
   pkg install -forge stonesoup

Missing Dependencies
~~~~~~~~~~~~~~~~~~~~

.. code-block:: bash

   # Ubuntu/Debian
   sudo apt-get install octave liboctave-dev

   # macOS
   brew install octave

MEX Compilation Errors
~~~~~~~~~~~~~~~~~~~~~~

.. code-block:: bash

   # Ensure mkoctfile is available
   which mkoctfile

   # Set compiler flags if needed
   export CXXFLAGS="-std=c++17 -O3"
   make

Contributing
------------

Contributions welcome! Areas for improvement:

- Additional visualization functions
- Performance optimizations
- MATLAB compatibility testing
- More examples

See the main contributing guide for details.

Documentation
-------------

View help for any function:

.. code-block:: octave

   help GaussianState
   help KalmanFilter
   help MultiTargetTracker

Package documentation:

.. code-block:: octave

   pkg describe stonesoup
