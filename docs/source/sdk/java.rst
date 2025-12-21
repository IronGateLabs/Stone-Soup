Java Bindings
=============

The Stone Soup Java bindings provide a JNI-based interface to libstonesoup, enabling enterprise Java applications to leverage Stone Soup's tracking capabilities.

Installation
------------

Maven
~~~~~

Add to your ``pom.xml``:

.. code-block:: xml

   <dependencies>
       <dependency>
           <groupId>uk.gov.dstl</groupId>
           <artifactId>stonesoup</artifactId>
           <version>0.1.0</version>
       </dependency>
   </dependencies>

Gradle
~~~~~~

Add to your ``build.gradle``:

.. code-block:: groovy

   dependencies {
       implementation 'uk.gov.dstl:stonesoup:0.1.0'
   }

Building from Source
~~~~~~~~~~~~~~~~~~~~

.. code-block:: bash

   git clone https://github.com/dstl/Stone-Soup.git
   cd Stone-Soup/bindings/java
   mvn clean install

This will:

1. Build the C library (libstonesoup)
2. Generate JNI headers
3. Compile Java sources
4. Run tests
5. Create JAR with native libraries

Quick Start
-----------

Basic Tracking Example
~~~~~~~~~~~~~~~~~~~~~~

.. code-block:: java

   import uk.gov.dstl.stonesoup.*;

   public class BasicTracking {
       public static void main(String[] args) {
           // Create initial state
           double[] stateVector = {0.0, 1.0, 0.0, 0.5};
           State state = new GaussianState(stateVector);

           // Create Kalman filter
           KalmanFilter filter = new KalmanFilter(
               new ConstantVelocityModel(0.1),
               new LinearGaussianMeasurement(new int[]{0, 2})
           );

           // Predict
           State prediction = filter.predict(state, 1.0);
           System.out.println("Prediction: " + prediction);

           // Update with measurement
           double[] measurement = {1.0, 0.5};
           State updated = filter.update(prediction, measurement);
           System.out.println("Updated: " + updated);
       }
   }

Multi-Target Tracking
~~~~~~~~~~~~~~~~~~~~~

.. code-block:: java

   import uk.gov.dstl.stonesoup.*;
   import uk.gov.dstl.stonesoup.dataassociator.*;
   import java.util.*;

   public class MultiTargetTracking {
       public static void main(String[] args) {
           // Create tracker components
           KalmanPredictor predictor = new KalmanPredictor(
               new ConstantVelocityModel(0.1)
           );

           KalmanUpdater updater = new KalmanUpdater(
               new LinearGaussianMeasurement(new int[]{0, 2})
           );

           NearestNeighbour associator = new NearestNeighbour(
               new MahalanobisHypothesiser()
           );

           TrackInitiator initiator = new MultiMeasurementInitiator(
               new GaussianState(new double[]{0, 0, 0, 0})
           );

           TrackDeleter deleter = new DeleteAfterMissed(3);

           // Create tracker
           MultiTargetTracker tracker = new MultiTargetTracker(
               predictor, updater, associator, initiator, deleter
           );

           // Process detections
           List<Detection> detections = Arrays.asList(
               new Detection(new double[]{1.0, 2.0}, 1.0),
               new Detection(new double[]{3.0, 4.0}, 1.0)
           );

           Set<Track> tracks = tracker.track(detections, 1.0);
           System.out.println("Active tracks: " + tracks.size());
       }
   }

API Reference
-------------

Core Classes
~~~~~~~~~~~~

State
^^^^^

Base class for all state representations.

.. code-block:: java

   public abstract class State {
       public abstract double[] getStateVector();
       public abstract Instant getTimestamp();
       public abstract int getDimension();
   }

GaussianState
^^^^^^^^^^^^^

State with Gaussian uncertainty.

.. code-block:: java

   public class GaussianState extends State {
       public GaussianState(double[] stateVector);
       public GaussianState(double[] stateVector, double[][] covariance);
       public GaussianState(double[] stateVector, double[][] covariance, Instant timestamp);

       public double[] getStateVector();
       public double[][] getCovariance();
       public Instant getTimestamp();
       public int getDimension();
   }

ParticleState
^^^^^^^^^^^^^

State represented by weighted particles.

.. code-block:: java

   public class ParticleState extends State {
       public ParticleState(List<Particle> particles, double[] weights);

       public List<Particle> getParticles();
       public double[] getWeights();
       public double[] getMean();
       public double[][] getCovariance();
   }

Filters
~~~~~~~

KalmanFilter
^^^^^^^^^^^^

Linear Gaussian Bayesian filter.

.. code-block:: java

   public class KalmanFilter {
       public KalmanFilter(TransitionModel transitionModel,
                          MeasurementModel measurementModel);

       public State predict(State state, double timestep);
       public State update(State prediction, double[] measurement);
       public State update(State prediction, Detection detection);
   }

ExtendedKalmanFilter
^^^^^^^^^^^^^^^^^^^^

Nonlinear filter using first-order linearization.

.. code-block:: java

   public class ExtendedKalmanFilter {
       public ExtendedKalmanFilter(NonlinearTransitionModel transitionModel,
                                  NonlinearMeasurementModel measurementModel);

       public State predict(State state, double timestep);
       public State update(State prediction, double[] measurement);
   }

UnscentedKalmanFilter
^^^^^^^^^^^^^^^^^^^^^

Nonlinear filter using unscented transform.

.. code-block:: java

   public class UnscentedKalmanFilter {
       public UnscentedKalmanFilter(NonlinearTransitionModel transitionModel,
                                   NonlinearMeasurementModel measurementModel);
       public UnscentedKalmanFilter(NonlinearTransitionModel transitionModel,
                                   NonlinearMeasurementModel measurementModel,
                                   double alpha, double beta, double kappa);

       public State predict(State state, double timestep);
       public State update(State prediction, double[] measurement);
   }

ParticleFilter
^^^^^^^^^^^^^^

Sequential Monte Carlo filter.

.. code-block:: java

   public class ParticleFilter {
       public ParticleFilter(int numParticles);
       public ParticleFilter(int numParticles, Resampler resampler);

       public void predict(double timestep);
       public void update(double[] measurement);
       public State getEstimate();
       public double getEffectiveSampleSize();
   }

Models
~~~~~~

TransitionModel Interface
^^^^^^^^^^^^^^^^^^^^^^^^^^

.. code-block:: java

   public interface TransitionModel {
       double[][] getMatrix(double timestep);
       double[][] getCovariance(double timestep);
       double[] function(double[] state, double timestep);
   }

Built-in transition models:

.. code-block:: java

   // Constant velocity
   public class ConstantVelocityModel implements TransitionModel {
       public ConstantVelocityModel(double noiseDiffCoeff);
   }

   // Constant acceleration
   public class ConstantAccelerationModel implements TransitionModel {
       public ConstantAccelerationModel(double noiseDiffCoeff);
   }

   // Coordinated turn
   public class CoordinatedTurnModel implements TransitionModel {
       public CoordinatedTurnModel(double turnRate, double noiseDiffCoeff);
   }

MeasurementModel Interface
^^^^^^^^^^^^^^^^^^^^^^^^^^^

.. code-block:: java

   public interface MeasurementModel {
       double[][] getMatrix();
       double[][] getCovariance();
       double[] function(double[] state);
   }

Built-in measurement models:

.. code-block:: java

   // Linear Gaussian measurement
   public class LinearGaussianMeasurement implements MeasurementModel {
       public LinearGaussianMeasurement(int[] mapping);
       public LinearGaussianMeasurement(int[] mapping, double[][] noiseCovariance);
   }

   // Range-bearing measurement
   public class RangeBearingMeasurement implements MeasurementModel {
       public RangeBearingMeasurement(double[] sensorPosition);
       public RangeBearingMeasurement(double[] sensorPosition, double rangeStd, double bearingStd);
   }

Data Association
~~~~~~~~~~~~~~~~

DataAssociator Interface
^^^^^^^^^^^^^^^^^^^^^^^^^

.. code-block:: java

   public interface DataAssociator {
       AssociationSet associate(Collection<Track> tracks,
                               Collection<Detection> detections,
                               double timestamp);
   }

NearestNeighbour
^^^^^^^^^^^^^^^^

.. code-block:: java

   public class NearestNeighbour implements DataAssociator {
       public NearestNeighbour(Hypothesiser hypothesiser);

       public AssociationSet associate(Collection<Track> tracks,
                                      Collection<Detection> detections,
                                      double timestamp);
   }

GlobalNearestNeighbour
^^^^^^^^^^^^^^^^^^^^^^

.. code-block:: java

   public class GlobalNearestNeighbour implements DataAssociator {
       public GlobalNearestNeighbour(Hypothesiser hypothesiser);
       public GlobalNearestNeighbour(Hypothesiser hypothesiser, AssignmentAlgorithm algorithm);

       public AssociationSet associate(Collection<Track> tracks,
                                      Collection<Detection> detections,
                                      double timestamp);
   }

Track Management
~~~~~~~~~~~~~~~~

Track
^^^^^

.. code-block:: java

   public class Track {
       public Track(String id);
       public Track(String id, State initialState);

       public String getId();
       public List<State> getStates();
       public State getCurrentState();
       public void addState(State state);
       public int getMissedDetectionCount();
       public void incrementMissedDetections();
       public void resetMissedDetections();
   }

TrackInitiator Interface
^^^^^^^^^^^^^^^^^^^^^^^^^

.. code-block:: java

   public interface TrackInitiator {
       Set<Track> initiate(Collection<Detection> detections, double timestamp);
   }

MultiMeasurementInitiator
^^^^^^^^^^^^^^^^^^^^^^^^^^

.. code-block:: java

   public class MultiMeasurementInitiator implements TrackInitiator {
       public MultiMeasurementInitiator(State priorState);
       public MultiMeasurementInitiator(State priorState, int minDetections);

       public Set<Track> initiate(Collection<Detection> detections, double timestamp);
   }

TrackDeleter Interface
^^^^^^^^^^^^^^^^^^^^^^

.. code-block:: java

   public interface TrackDeleter {
       Set<Track> checkForDeletion(Collection<Track> tracks);
   }

DeleteAfterMissed
^^^^^^^^^^^^^^^^^

.. code-block:: java

   public class DeleteAfterMissed implements TrackDeleter {
       public DeleteAfterMissed(int threshold);

       public Set<Track> checkForDeletion(Collection<Track> tracks);
   }

Exception Handling
------------------

All operations throw checked exceptions:

.. code-block:: java

   import uk.gov.dstl.stonesoup.exception.*;

   try {
       State prediction = filter.predict(state, timestep);
   } catch (DimensionMismatchException e) {
       System.err.println("Dimension error: " + e.getMessage());
   } catch (SingularMatrixException e) {
       System.err.println("Matrix inversion failed: " + e.getMessage());
   } catch (InvalidParameterException e) {
       System.err.println("Invalid parameter: " + e.getMessage());
   } catch (StoneSoupException e) {
       System.err.println("General error: " + e.getMessage());
   }

Exception types:

- ``StoneSoupException``: Base exception class
- ``DimensionMismatchException``: Dimension incompatibility
- ``SingularMatrixException``: Non-invertible matrix
- ``InvalidParameterException``: Invalid parameter value
- ``NativeLibraryException``: Error in native code

Memory Management
-----------------

The Java bindings use JNI and require proper resource cleanup:

Try-with-Resources
~~~~~~~~~~~~~~~~~~

Implement ``AutoCloseable`` for automatic cleanup:

.. code-block:: java

   try (KalmanFilter filter = new KalmanFilter(transitionModel, measurementModel)) {
       State prediction = filter.predict(state, timestep);
       // filter.close() called automatically
   }

Manual Cleanup
~~~~~~~~~~~~~~

Alternatively, call ``close()`` explicitly:

.. code-block:: java

   KalmanFilter filter = new KalmanFilter(transitionModel, measurementModel);
   try {
       // Use filter
   } finally {
       filter.close();
   }

Thread Safety
-------------

Native Synchronization
~~~~~~~~~~~~~~~~~~~~~~

Use synchronized wrappers for thread-safe access:

.. code-block:: java

   KalmanFilter filter = new KalmanFilter(transitionModel, measurementModel);
   KalmanFilter syncFilter = Collections.synchronizedFilter(filter);

   // Safe for concurrent access
   ExecutorService executor = Executors.newFixedThreadPool(4);
   for (int i = 0; i < 10; i++) {
       executor.submit(() -> {
           State prediction = syncFilter.predict(state, 1.0);
       });
   }

GPU Acceleration
----------------

Enable GPU support in the C library and use GPU-accelerated filters:

.. code-block:: java

   import uk.gov.dstl.stonesoup.gpu.*;

   CudaContext context = new CudaContext();
   GpuParticleFilter filter = new GpuParticleFilter(context, 10000);

   filter.predict(1.0);
   filter.update(measurement);

Testing
-------

Run the test suite:

.. code-block:: bash

   cd bindings/java
   mvn test

Run specific tests:

.. code-block:: bash

   mvn test -Dtest=KalmanFilterTest

Integration with Spring
-----------------------

Bean Configuration
~~~~~~~~~~~~~~~~~~

.. code-block:: java

   import org.springframework.context.annotation.*;
   import uk.gov.dstl.stonesoup.*;

   @Configuration
   public class TrackingConfig {
       @Bean
       public TransitionModel transitionModel() {
           return new ConstantVelocityModel(0.1);
       }

       @Bean
       public MeasurementModel measurementModel() {
           return new LinearGaussianMeasurement(new int[]{0, 2});
       }

       @Bean
       public KalmanFilter kalmanFilter(TransitionModel transitionModel,
                                       MeasurementModel measurementModel) {
           return new KalmanFilter(transitionModel, measurementModel);
       }
   }

Logging
-------

The Java bindings use SLF4J for logging:

.. code-block:: xml

   <!-- Add to pom.xml -->
   <dependency>
       <groupId>org.slf4j</groupId>
       <artifactId>slf4j-api</artifactId>
       <version>2.0.9</version>
   </dependency>
   <dependency>
       <groupId>ch.qos.logback</groupId>
       <artifactId>logback-classic</artifactId>
       <version>1.4.11</version>
   </dependency>

Configure logging in ``logback.xml``:

.. code-block:: xml

   <configuration>
       <appender name="STDOUT" class="ch.qos.logback.core.ConsoleAppender">
           <encoder>
               <pattern>%d{HH:mm:ss.SSS} [%thread] %-5level %logger{36} - %msg%n</pattern>
           </encoder>
       </appender>

       <logger name="uk.gov.dstl.stonesoup" level="DEBUG"/>

       <root level="INFO">
           <appender-ref ref="STDOUT"/>
       </root>
   </configuration>

Examples
--------

Complete examples are in the ``examples/`` directory:

.. code-block:: bash

   cd bindings/java
   mvn exec:java -Dexec.mainClass="uk.gov.dstl.stonesoup.examples.KalmanTracking"
   mvn exec:java -Dexec.mainClass="uk.gov.dstl.stonesoup.examples.MultiTargetTracking"

Performance Tips
----------------

1. **Reuse filter objects**: Creating filters is expensive
2. **Batch processing**: Process multiple measurements together
3. **Use primitive arrays**: Avoid boxing/unboxing overhead
4. **Enable GPU**: For large particle filters (>10,000 particles)
5. **Profile with JProfiler**: Identify JNI overhead

Troubleshooting
---------------

UnsatisfiedLinkError
~~~~~~~~~~~~~~~~~~~~

If native library is not found:

.. code-block:: java

   java.lang.UnsatisfiedLinkError: no stonesoup-jni in java.library.path

Solution:

.. code-block:: bash

   # Set library path
   export LD_LIBRARY_PATH=/usr/local/lib:$LD_LIBRARY_PATH
   # Or add to JVM arguments
   java -Djava.library.path=/usr/local/lib -jar app.jar

OutOfMemoryError
~~~~~~~~~~~~~~~~

Increase JVM heap size:

.. code-block:: bash

   java -Xmx4g -jar app.jar

API Documentation
-----------------

Generate Javadoc:

.. code-block:: bash

   mvn javadoc:javadoc

View at ``target/site/apidocs/index.html``

Contributing
------------

Contributions welcome! Areas for improvement:

- Adding missing API bindings
- Improving exception handling
- Performance optimizations
- Spring Boot starter
- Android support

See the main contributing guide for details.
