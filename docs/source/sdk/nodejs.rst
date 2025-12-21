Node.js Bindings
================

The Stone Soup Node.js bindings provide a native addon using N-API, bringing tracking capabilities to JavaScript and TypeScript applications.

Installation
------------

.. code-block:: bash

   npm install stonesoup

Or with Yarn:

.. code-block:: bash

   yarn add stonesoup

Building from Source
~~~~~~~~~~~~~~~~~~~~

.. code-block:: bash

   git clone https://github.com/dstl/Stone-Soup.git
   cd Stone-Soup/bindings/nodejs
   npm install
   npm run build
   npm test

Quick Start
-----------

JavaScript Example
~~~~~~~~~~~~~~~~~~

.. code-block:: javascript

   const stonesoup = require('stonesoup');

   // Create initial state
   const state = new stonesoup.GaussianState([0.0, 1.0, 0.0, 0.5]);

   // Create Kalman filter
   const filter = new stonesoup.KalmanFilter(
       new stonesoup.ConstantVelocity(0.1),
       new stonesoup.LinearGaussian([0, 2])
   );

   // Predict
   const prediction = filter.predict(state, 1.0);
   console.log('Prediction:', prediction.stateVector);

   // Update
   const measurement = [1.0, 0.5];
   const updated = filter.update(prediction, measurement);
   console.log('Updated:', updated.stateVector);

TypeScript Example
~~~~~~~~~~~~~~~~~~

.. code-block:: typescript

   import {
       GaussianState,
       KalmanFilter,
       ConstantVelocity,
       LinearGaussian,
       State
   } from 'stonesoup';

   // Type-safe tracking
   const state: GaussianState = new GaussianState([0.0, 1.0, 0.0, 0.5]);

   const filter: KalmanFilter = new KalmanFilter(
       new ConstantVelocity(0.1),
       new LinearGaussian([0, 2])
   );

   const prediction: State = filter.predict(state, 1.0);
   console.log('Prediction:', prediction.stateVector);

   const measurement: number[] = [1.0, 0.5];
   const updated: State = filter.update(prediction, measurement);
   console.log('Updated:', updated.stateVector);

Multi-Target Tracking
~~~~~~~~~~~~~~~~~~~~~

.. code-block:: javascript

   const { MultiTargetTracker, Detection } = require('stonesoup');

   const tracker = new MultiTargetTracker({
       transitionModel: new stonesoup.ConstantVelocity(0.1),
       measurementModel: new stonesoup.LinearGaussian([0, 2]),
       associator: 'nearest-neighbour',
       initiator: { type: 'multi-measurement', minDetections: 2 },
       deleter: { type: 'missed', threshold: 3 }
   });

   // Process detections
   const detections = [
       new Detection([1.0, 2.0], 1.0),
       new Detection([3.0, 4.0], 1.0)
   ];

   const tracks = tracker.track(detections, 1.0);
   console.log(`Active tracks: ${tracks.length}`);

API Reference
-------------

Core Classes
~~~~~~~~~~~~

State
^^^^^

.. code-block:: typescript

   class State {
       readonly stateVector: number[];
       readonly timestamp: Date | null;
       readonly dimension: number;

       constructor(stateVector: number[], timestamp?: Date);
   }

GaussianState
^^^^^^^^^^^^^

.. code-block:: typescript

   class GaussianState extends State {
       readonly covariance: number[][];

       constructor(stateVector: number[], covariance?: number[][], timestamp?: Date);
   }

ParticleState
^^^^^^^^^^^^^

.. code-block:: typescript

   class ParticleState extends State {
       readonly particles: Particle[];
       readonly weights: number[];

       constructor(particles: Particle[], weights: number[], timestamp?: Date);

       mean(): number[];
       covariance(): number[][];
   }

Filters
~~~~~~~

KalmanFilter
^^^^^^^^^^^^

.. code-block:: typescript

   class KalmanFilter {
       constructor(transitionModel: TransitionModel, measurementModel: MeasurementModel);

       predict(state: State, timestep: number): State;
       update(prediction: State, measurement: number[]): State;
   }

ExtendedKalmanFilter
^^^^^^^^^^^^^^^^^^^^

.. code-block:: typescript

   class ExtendedKalmanFilter {
       constructor(
           transitionModel: NonlinearTransitionModel,
           measurementModel: NonlinearMeasurementModel
       );

       predict(state: State, timestep: number): State;
       update(prediction: State, measurement: number[]): State;
   }

ParticleFilter
^^^^^^^^^^^^^^

.. code-block:: typescript

   class ParticleFilter {
       constructor(numParticles: number, resampler?: Resampler);

       predict(timestep: number): void;
       update(measurement: number[]): void;
       estimate(): number[];
       effectiveSampleSize(): number;
   }

Models
~~~~~~

TransitionModel Interface
^^^^^^^^^^^^^^^^^^^^^^^^^^

.. code-block:: typescript

   interface TransitionModel {
       matrix(timestep: number): number[][];
       covariance(timestep: number): number[][];
       function(state: number[], timestep: number): number[];
   }

Built-in Models
^^^^^^^^^^^^^^^

.. code-block:: typescript

   class ConstantVelocity implements TransitionModel {
       constructor(noiseDiffCoeff: number);
   }

   class ConstantAcceleration implements TransitionModel {
       constructor(noiseDiffCoeff: number);
   }

   class CoordinatedTurn implements TransitionModel {
       constructor(turnRate: number, noiseDiffCoeff: number);
   }

MeasurementModel Interface
^^^^^^^^^^^^^^^^^^^^^^^^^^^

.. code-block:: typescript

   interface MeasurementModel {
       matrix(): number[][];
       covariance(): number[][];
       function(state: number[]): number[];
   }

Built-in Models
^^^^^^^^^^^^^^^

.. code-block:: typescript

   class LinearGaussian implements MeasurementModel {
       constructor(mapping: number[], noiseCovariance?: number[][]);
   }

   class RangeBearing implements MeasurementModel {
       constructor(sensorPosition: number[], rangeStd?: number, bearingStd?: number);
   }

Error Handling
--------------

Errors are thrown as standard JavaScript errors:

.. code-block:: javascript

   try {
       const prediction = filter.predict(state, timestep);
   } catch (err) {
       if (err.name === 'DimensionError') {
           console.error(`Dimension mismatch: ${err.message}`);
       } else if (err.name === 'SingularMatrixError') {
           console.error('Matrix inversion failed');
       } else {
           console.error(`Error: ${err.message}`);
       }
   }

TypeScript:

.. code-block:: typescript

   import { DimensionError, SingularMatrixError } from 'stonesoup';

   try {
       const prediction = filter.predict(state, timestep);
   } catch (err) {
       if (err instanceof DimensionError) {
           console.error(`Expected ${err.expected}, got ${err.got}`);
       } else if (err instanceof SingularMatrixError) {
           console.error('Matrix inversion failed');
       } else {
           throw err;
       }
   }

Memory Management
-----------------

Automatic Cleanup
~~~~~~~~~~~~~~~~~

Native resources are automatically cleaned up by V8 garbage collector:

.. code-block:: javascript

   function processTracking() {
       const filter = new stonesoup.KalmanFilter(transition, measurement);
       // filter automatically cleaned when out of scope
   }

Manual Cleanup (Optional)
~~~~~~~~~~~~~~~~~~~~~~~~~~

For explicit control:

.. code-block:: javascript

   const filter = new stonesoup.KalmanFilter(transition, measurement);
   try {
       // Use filter
   } finally {
       filter.dispose(); // Explicit cleanup
   }

Promise-Based API
-----------------

Async operations for long-running computations:

.. code-block:: javascript

   const stonesoup = require('stonesoup');

   async function trackAsync() {
       const filter = new stonesoup.KalmanFilter(transition, measurement);

       // Non-blocking prediction
       const prediction = await filter.predictAsync(state, 1.0);
       console.log('Prediction:', prediction.stateVector);

       const updated = await filter.updateAsync(prediction, measurement);
       console.log('Updated:', updated.stateVector);
   }

   trackAsync().catch(console.error);

Worker Threads
--------------

Use worker threads for CPU-intensive tracking:

.. code-block:: javascript

   const { Worker } = require('worker_threads');

   // tracking-worker.js
   const { parentPort } = require('worker_threads');
   const stonesoup = require('stonesoup');

   parentPort.on('message', ({ state, measurement, timestep }) => {
       const filter = new stonesoup.KalmanFilter(
           new stonesoup.ConstantVelocity(0.1),
           new stonesoup.LinearGaussian([0, 2])
       );

       const prediction = filter.predict(state, timestep);
       const updated = filter.update(prediction, measurement);

       parentPort.postMessage(updated);
   });

   // main.js
   const worker = new Worker('./tracking-worker.js');

   worker.on('message', (updated) => {
       console.log('Updated state:', updated);
   });

   worker.postMessage({
       state: new stonesoup.GaussianState([0, 1, 0, 0.5]),
       measurement: [1.0, 0.5],
       timestep: 1.0
   });

GPU Acceleration
----------------

.. code-block:: javascript

   const { gpu } = require('stonesoup');

   const context = gpu.createCudaContext();
   const filter = new gpu.GpuParticleFilter(context, 10000);

   filter.predict(1.0);
   filter.update(measurement);

   const estimate = filter.estimate();
   console.log('Estimate:', estimate);

Testing
-------

Jest
~~~~

.. code-block:: javascript

   // tracking.test.js
   const stonesoup = require('stonesoup');

   describe('KalmanFilter', () => {
       let filter;

       beforeEach(() => {
           filter = new stonesoup.KalmanFilter(
               new stonesoup.ConstantVelocity(0.1),
               new stonesoup.LinearGaussian([0, 2])
           );
       });

       test('predicts state correctly', () => {
           const state = new stonesoup.GaussianState([0, 1, 0, 0.5]);
           const prediction = filter.predict(state, 1.0);

           expect(prediction.stateVector).toHaveLength(4);
           expect(prediction.stateVector[0]).toBeCloseTo(1.0, 5);
       });
   });

Run tests:

.. code-block:: bash

   npm test

Mocha
~~~~~

.. code-block:: javascript

   // tracking.spec.js
   const { expect } = require('chai');
   const stonesoup = require('stonesoup');

   describe('KalmanFilter', () => {
       it('should predict state correctly', () => {
           const filter = new stonesoup.KalmanFilter(
               new stonesoup.ConstantVelocity(0.1),
               new stonesoup.LinearGaussian([0, 2])
           );

           const state = new stonesoup.GaussianState([0, 1, 0, 0.5]);
           const prediction = filter.predict(state, 1.0);

           expect(prediction.stateVector).to.have.lengthOf(4);
           expect(prediction.stateVector[0]).to.be.closeTo(1.0, 0.00001);
       });
   });

TypeScript Support
------------------

Type Definitions
~~~~~~~~~~~~~~~~

Full TypeScript definitions are included:

.. code-block:: bash

   npm install stonesoup
   # Types automatically available

Custom types:

.. code-block:: typescript

   import { State, GaussianState, ParticleState } from 'stonesoup';

   type StateType = State | GaussianState | ParticleState;

   function processState(state: StateType): void {
       console.log('State vector:', state.stateVector);

       if (state instanceof GaussianState) {
           console.log('Covariance:', state.covariance);
       }
   }

tsconfig.json
~~~~~~~~~~~~~

.. code-block:: json

   {
       "compilerOptions": {
           "target": "ES2020",
           "module": "commonjs",
           "lib": ["ES2020"],
           "types": ["node", "stonesoup"],
           "esModuleInterop": true,
           "strict": true
       }
   }

Examples
--------

See the ``examples/`` directory:

.. code-block:: bash

   cd bindings/nodejs/examples
   node kalman-tracking.js
   node particle-filter.js
   node multi-target-tracking.js
   ts-node typescript-example.ts

React Integration
-----------------

.. code-block:: typescript

   import React, { useState, useEffect } from 'react';
   import { KalmanFilter, GaussianState, ConstantVelocity, LinearGaussian } from 'stonesoup';

   const TrackingComponent: React.FC = () => {
       const [state, setState] = useState<GaussianState | null>(null);

       useEffect(() => {
           const filter = new KalmanFilter(
               new ConstantVelocity(0.1),
               new LinearGaussian([0, 2])
           );

           const initialState = new GaussianState([0, 1, 0, 0.5]);
           const prediction = filter.predict(initialState, 1.0);

           setState(prediction as GaussianState);

           return () => {
               filter.dispose(); // Cleanup
           };
       }, []);

       return (
           <div>
               <h2>Tracking State</h2>
               {state && <pre>{JSON.stringify(state.stateVector, null, 2)}</pre>}
           </div>
       );
   };

Performance Tips
----------------

1. **Reuse objects**: Avoid creating filters repeatedly
2. **Use worker threads**: Offload heavy computations
3. **Batch operations**: Process multiple measurements together
4. **Profile with Node.js profiler**: ``node --prof app.js``
5. **Consider C++ addons**: For extreme performance needs

Troubleshooting
---------------

Installation Issues
~~~~~~~~~~~~~~~~~~~

If npm install fails:

.. code-block:: bash

   # Ensure node-gyp dependencies are installed
   # Ubuntu/Debian
   sudo apt-get install python3 make g++

   # macOS
   xcode-select --install

   # Windows
   npm install --global windows-build-tools

Missing libstonesoup
~~~~~~~~~~~~~~~~~~~~

.. code-block:: bash

   # Build and install C library first
   cd libstonesoup/build
   cmake .. && make && sudo make install

Debugging
---------

Enable debug logging:

.. code-block:: bash

   export NODE_DEBUG=stonesoup
   node app.js

Use debugger:

.. code-block:: bash

   node --inspect-brk app.js

Contributing
------------

Contributions welcome! Areas for improvement:

- Adding missing API bindings
- TypeScript type improvements
- Performance optimizations
- React/Vue/Angular examples
- Better error messages

See the main contributing guide for details.

API Documentation
-----------------

Full API docs available at: https://stonesoup.readthedocs.io/en/latest/sdk/nodejs.html
