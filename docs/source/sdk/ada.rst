Ada Bindings
============

The Stone Soup Ada bindings provide a type-safe interface to libstonesoup for safety-critical applications, leveraging Ada's strong typing, contracts, and runtime checks.

Installation
------------

Building from Source
~~~~~~~~~~~~~~~~~~~~

.. code-block:: bash

   git clone https://github.com/dstl/Stone-Soup.git
   cd Stone-Soup/bindings/ada
   gprbuild -P stonesoup.gpr
   gprinstall -P stonesoup.gpr

GPR Project File
~~~~~~~~~~~~~~~~

Add to your ``myproject.gpr``:

.. code-block:: ada

   with "stonesoup";

   project MyProject is
       for Source_Dirs use ("src");
       for Object_Dir use "obj";
       for Exec_Dir use "bin";
       for Main use ("main.adb");

       package Compiler is
           for Default_Switches ("Ada") use ("-gnat2012", "-O2");
       end Compiler;

       package Linker is
           for Default_Switches ("Ada") use ("-lstonesoup");
       end Linker;
   end MyProject;

Quick Start
-----------

Basic Tracking Example
~~~~~~~~~~~~~~~~~~~~~~

.. code-block:: ada

   with Stone_Soup.State;
   with Stone_Soup.Filters.Kalman;
   with Stone_Soup.Models.Transition;
   with Stone_Soup.Models.Measurement;
   with Ada.Text_IO; use Ada.Text_IO;

   procedure Basic_Tracking is
      use Stone_Soup.State;
      use Stone_Soup.Filters.Kalman;
      use Stone_Soup.Models.Transition;
      use Stone_Soup.Models.Measurement;

      State_Vector : constant State_Vector_Type := (0.0, 1.0, 0.0, 0.5);
      Initial_State : constant Gaussian_State := Create (State_Vector);

      Filter : Kalman_Filter;
      Prediction : Gaussian_State;
      Updated : Gaussian_State;
      Measurement : constant Measurement_Vector := (1.0, 0.5);
   begin
      -- Create filter
      Filter := Create (
         Transition => Constant_Velocity (Noise_Diff_Coeff => 0.1),
         Measurement => Linear_Gaussian (Mapping => (0, 2))
      );

      -- Predict
      Prediction := Predict (Filter, Initial_State, Timestep => 1.0);
      Put_Line ("Prediction: " & Image (Get_State_Vector (Prediction)));

      -- Update
      Updated := Update (Filter, Prediction, Measurement);
      Put_Line ("Updated: " & Image (Get_State_Vector (Updated)));

      -- Cleanup
      Free (Filter);
      Free (Prediction);
      Free (Updated);
   end Basic_Tracking;

Multi-Target Tracking
~~~~~~~~~~~~~~~~~~~~~

.. code-block:: ada

   with Stone_Soup.Tracker;
   with Stone_Soup.Detection;
   with Ada.Containers.Vectors;

   procedure Multi_Target_Tracking is
      use Stone_Soup.Tracker;
      use Stone_Soup.Detection;

      package Detection_Vectors is new Ada.Containers.Vectors
         (Index_Type => Natural,
          Element_Type => Detection_Type);

      Tracker : Multi_Target_Tracker;
      Detections : Detection_Vectors.Vector;
      Tracks : Track_Set;
   begin
      -- Create tracker
      Tracker := Create (
         Predictor => Kalman_Predictor'(/* ... */),
         Updater => Kalman_Updater'(/* ... */),
         Associator => Nearest_Neighbour'(/* ... */),
         Initiator => Multi_Measurement_Initiator'(/* ... */),
         Deleter => Delete_After_Missed'(Threshold => 3)
      );

      -- Add detections
      Detections.Append (Create (State_Vector => (1.0, 2.0), Timestamp => 1.0));
      Detections.Append (Create (State_Vector => (3.0, 4.0), Timestamp => 1.0));

      -- Process
      Tracks := Track (Tracker, Detections, Timestamp => 1.0);
      Put_Line ("Active tracks:" & Natural'Image (Length (Tracks)));

      Free (Tracker);
   end Multi_Target_Tracking;

API Reference
-------------

Package Structure
~~~~~~~~~~~~~~~~~

.. code-block:: ada

   Stone_Soup
   ├── State                 -- State representations
   ├── Filters              -- Filtering algorithms
   │   ├── Kalman
   │   ├── Extended_Kalman
   │   └── Particle
   ├── Models               -- Transition and measurement models
   │   ├── Transition
   │   └── Measurement
   ├── Detection            -- Detection types
   ├── Track                -- Track management
   ├── Data_Association     -- Data association algorithms
   └── Tracker              -- Complete tracking systems

State Package
~~~~~~~~~~~~~

.. code-block:: ada

   package Stone_Soup.State is
      type State_Vector_Type is array (Positive range <>) of Float;

      type State is tagged private;
      type Gaussian_State is new State with private;
      type Particle_State is new State with private;

      function Create (Vector : State_Vector_Type) return Gaussian_State;
      function Create (
         Vector : State_Vector_Type;
         Covariance : Covariance_Matrix
      ) return Gaussian_State;

      function Get_State_Vector (S : State'Class) return State_Vector_Type;
      function Get_Timestamp (S : State'Class) return Ada.Calendar.Time;
      function Get_Dimension (S : State'Class) return Natural;

      procedure Free (S : in out State'Class);
   end Stone_Soup.State;

Kalman Filter Package
~~~~~~~~~~~~~~~~~~~~~

.. code-block:: ada

   package Stone_Soup.Filters.Kalman is
      type Kalman_Filter is tagged private;

      function Create (
         Transition : Transition_Model;
         Measurement : Measurement_Model
      ) return Kalman_Filter;

      function Predict (
         Filter : Kalman_Filter;
         State : Gaussian_State;
         Timestep : Duration
      ) return Gaussian_State
         with Pre => Is_Valid (State),
              Post => Is_Valid (Predict'Result);

      function Update (
         Filter : Kalman_Filter;
         Prediction : Gaussian_State;
         Measurement : Measurement_Vector
      ) return Gaussian_State
         with Pre => Is_Valid (Prediction) and then
                     Measurement'Length = Get_Measurement_Dimension (Filter),
              Post => Is_Valid (Update'Result);

      procedure Free (Filter : in out Kalman_Filter);

   private
      type Kalman_Filter is tagged record
         Handle : System.Address;
      end record;
   end Stone_Soup.Filters.Kalman;

Particle Filter Package
~~~~~~~~~~~~~~~~~~~~~~~~

.. code-block:: ada

   package Stone_Soup.Filters.Particle is
      type Particle_Filter is tagged private;

      function Create (
         Num_Particles : Positive
      ) return Particle_Filter;

      function Create (
         Num_Particles : Positive;
         Resampler : Resampler_Type
      ) return Particle_Filter;

      procedure Predict (
         Filter : in out Particle_Filter;
         Timestep : Duration
      ) with Pre => Is_Initialized (Filter);

      procedure Update (
         Filter : in out Particle_Filter;
         Measurement : Measurement_Vector
      ) with Pre => Is_Initialized (Filter);

      function Estimate (Filter : Particle_Filter) return State_Vector_Type
         with Pre => Is_Initialized (Filter);

      procedure Free (Filter : in out Particle_Filter);
   end Stone_Soup.Filters.Particle;

Transition Models
~~~~~~~~~~~~~~~~~

.. code-block:: ada

   package Stone_Soup.Models.Transition is
      type Transition_Model is interface;

      function Get_Matrix (
         Model : Transition_Model;
         Timestep : Duration
      ) return Matrix is abstract;

      function Get_Covariance (
         Model : Transition_Model;
         Timestep : Duration
      ) return Covariance_Matrix is abstract;

      -- Built-in models
      type Constant_Velocity is new Transition_Model with private;
      type Constant_Acceleration is new Transition_Model with private;

      function Constant_Velocity (
         Noise_Diff_Coeff : Float
      ) return Constant_Velocity;

      function Constant_Acceleration (
         Noise_Diff_Coeff : Float
      ) return Constant_Acceleration;
   end Stone_Soup.Models.Transition;

Error Handling
--------------

Exceptions
~~~~~~~~~~

.. code-block:: ada

   package Stone_Soup.Exceptions is
      Stone_Soup_Error : exception;
      Dimension_Error : exception;
      Singular_Matrix_Error : exception;
      Invalid_Parameter_Error : exception;
      Allocation_Error : exception;
   end Stone_Soup.Exceptions;

Exception Handling
~~~~~~~~~~~~~~~~~~

.. code-block:: ada

   with Stone_Soup.Exceptions; use Stone_Soup.Exceptions;
   with Ada.Exceptions;

   procedure Safe_Tracking is
      Filter : Kalman_Filter;
      Prediction : Gaussian_State;
   begin
      Filter := Create (Transition, Measurement);

      begin
         Prediction := Predict (Filter, State, 1.0);
      exception
         when E : Dimension_Error =>
            Put_Line ("Dimension mismatch: " & Ada.Exceptions.Exception_Message (E));
         when E : Singular_Matrix_Error =>
            Put_Line ("Matrix inversion failed");
         when E : Stone_Soup_Error =>
            Put_Line ("Error: " & Ada.Exceptions.Exception_Message (E));
      end;

      Free (Filter);
   end Safe_Tracking;

Contracts and Validation
-------------------------

Preconditions and Postconditions
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

.. code-block:: ada

   function Predict (
      Filter : Kalman_Filter;
      State : Gaussian_State;
      Timestep : Duration
   ) return Gaussian_State
      with Pre => Is_Valid (State) and then
                  Timestep > 0.0 and then
                  Is_Compatible (Filter, State),
           Post => Is_Valid (Predict'Result) and then
                   Get_Dimension (Predict'Result) = Get_Dimension (State);

Type Invariants
~~~~~~~~~~~~~~~

.. code-block:: ada

   type Gaussian_State is new State with private
      with Type_Invariant => Is_Valid (Gaussian_State);

   function Is_Valid (S : Gaussian_State) return Boolean is
      (Get_Dimension (S) > 0 and then
       Is_Positive_Definite (Get_Covariance (S)));

Memory Management
-----------------

Controlled Types
~~~~~~~~~~~~~~~~

.. code-block:: ada

   with Ada.Finalization;

   package Stone_Soup.State is
      type Gaussian_State is new Ada.Finalization.Controlled with private;

      overriding procedure Initialize (S : in out Gaussian_State);
      overriding procedure Adjust (S : in out Gaussian_State);
      overriding procedure Finalize (S : in out Gaussian_State);
   end Stone_Soup.State;

Automatic cleanup:

.. code-block:: ada

   procedure Process_Tracking is
      State : Gaussian_State := Create ((0.0, 1.0, 0.0, 0.5));
   begin
      -- Use state
      null;
      -- Automatic cleanup when State goes out of scope
   end Process_Tracking;

Storage Pools
~~~~~~~~~~~~~

.. code-block:: ada

   with System.Storage_Pools;
   with System.Storage_Elements;

   package Stone_Soup.Memory is
      type Tracking_Pool is new System.Storage_Pools.Root_Storage_Pool with private;

      overriding procedure Allocate (
         Pool : in out Tracking_Pool;
         Storage_Address : out System.Address;
         Size_In_Storage_Elements : System.Storage_Elements.Storage_Count;
         Alignment : System.Storage_Elements.Storage_Count
      );

      overriding procedure Deallocate (
         Pool : in out Tracking_Pool;
         Storage_Address : System.Address;
         Size_In_Storage_Elements : System.Storage_Elements.Storage_Count;
         Alignment : System.Storage_Elements.Storage_Count
      );
   end Stone_Soup.Memory;

Task Safety
-----------

Protected Objects
~~~~~~~~~~~~~~~~~

.. code-block:: ada

   protected type Protected_Filter is
      procedure Predict (
         State : Gaussian_State;
         Timestep : Duration;
         Result : out Gaussian_State
      );

      procedure Update (
         Prediction : Gaussian_State;
         Measurement : Measurement_Vector;
         Result : out Gaussian_State
      );

   private
      Filter : Kalman_Filter;
   end Protected_Filter;

   protected body Protected_Filter is
      procedure Predict (
         State : Gaussian_State;
         Timestep : Duration;
         Result : out Gaussian_State
      ) is
      begin
         Result := Filters.Kalman.Predict (Filter, State, Timestep);
      end Predict;

      procedure Update (
         Prediction : Gaussian_State;
         Measurement : Measurement_Vector;
         Result : out Gaussian_State
      ) is
      begin
         Result := Filters.Kalman.Update (Filter, Prediction, Measurement);
      end Update;
   end Protected_Filter;

Task-Based Processing
~~~~~~~~~~~~~~~~~~~~~~

.. code-block:: ada

   task type Tracking_Task is
      entry Start (Initial_State : Gaussian_State);
      entry Get_Result (Result : out Gaussian_State);
   end Tracking_Task;

   task body Tracking_Task is
      State : Gaussian_State;
      Filter : Kalman_Filter;
   begin
      accept Start (Initial_State : Gaussian_State) do
         State := Initial_State;
      end Start;

      Filter := Create (Transition, Measurement);
      State := Predict (Filter, State, 1.0);

      accept Get_Result (Result : out Gaussian_State) do
         Result := State;
      end Get_Result;

      Free (Filter);
   end Tracking_Task;

Testing
-------

AUnit Framework
~~~~~~~~~~~~~~~

.. code-block:: ada

   with AUnit.Test_Cases;
   with AUnit.Assertions; use AUnit.Assertions;

   package body Kalman_Filter_Tests is
      procedure Test_Predict (T : in out Test_Case) is
         Filter : Kalman_Filter;
         State : constant Gaussian_State := Create ((0.0, 1.0, 0.0, 0.5));
         Prediction : Gaussian_State;
      begin
         Filter := Create (
            Constant_Velocity (0.1),
            Linear_Gaussian ((0, 2))
         );

         Prediction := Predict (Filter, State, 1.0);

         Assert (Get_Dimension (Prediction) = 4, "Dimension should be 4");
         Assert (abs (Get_State_Vector (Prediction)(1) - 1.0) < 1.0e-5,
                "X position should be ~1.0");

         Free (Filter);
         Free (Prediction);
      end Test_Predict;
   end Kalman_Filter_Tests;

Run tests:

.. code-block:: bash

   gprbuild -P stonesoup_tests.gpr
   ./bin/test_runner

Examples
--------

See the ``examples/`` directory:

.. code-block:: bash

   cd bindings/ada
   gprbuild -P examples/examples.gpr
   ./bin/kalman_tracking
   ./bin/particle_filter
   ./bin/multi_target_tracking

SPARK Verification
------------------

SPARK Subset
~~~~~~~~~~~~

For formal verification, use SPARK subset:

.. code-block:: ada

   package Stone_Soup.State.SPARK
      with SPARK_Mode => On
   is
      type State_Vector_Type is array (Positive range <>) of Float;

      function Create (Vector : State_Vector_Type) return Gaussian_State
         with Pre => Vector'Length > 0,
              Post => Get_Dimension (Create'Result) = Vector'Length;

      function Get_State_Vector (S : Gaussian_State) return State_Vector_Type
         with Post => Get_State_Vector'Result'Length = Get_Dimension (S);
   end Stone_Soup.State.SPARK;

Run GNATprove:

.. code-block:: bash

   gnatprove -P stonesoup.gpr --level=2

Safety-Critical Profiles
------------------------

Ravenscar Profile
~~~~~~~~~~~~~~~~~

.. code-block:: ada

   pragma Profile (Ravenscar);

   with Stone_Soup.Filters.Kalman;

   procedure Safety_Critical_Tracking is
      Filter : Stone_Soup.Filters.Kalman.Kalman_Filter;
      -- No dynamic allocation, bounded execution time
   begin
      -- Initialize with static configuration
      Filter := Stone_Soup.Filters.Kalman.Create_Static (/* ... */);

      -- Deterministic processing
      loop
         -- Process detections with bounded time
         null;
      end loop;
   end Safety_Critical_Tracking;

Troubleshooting
---------------

Linker Errors
~~~~~~~~~~~~~

.. code-block:: bash

   # Ensure libstonesoup is installed
   export LD_LIBRARY_PATH=/usr/local/lib:$LD_LIBRARY_PATH

   # Or use static linking
   gprbuild -P stonesoup.gpr -largs -static

Missing GNAT
~~~~~~~~~~~~

.. code-block:: bash

   # Ubuntu/Debian
   sudo apt-get install gnat gprbuild

   # Or use GNAT Community Edition
   # Download from https://www.adacore.com/download

Contributing
------------

Contributions welcome! Areas for improvement:

- SPARK formal verification coverage
- Ravenscar profile support
- Ada 2022 features
- More examples

See the main contributing guide for details.

API Documentation
-----------------

Generate documentation:

.. code-block:: bash

   gnatdoc -P stonesoup.gpr

View at ``doc/html/index.html``
