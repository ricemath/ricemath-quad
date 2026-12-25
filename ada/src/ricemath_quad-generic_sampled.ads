with Ricemath_Quad.Generic_Floats;
with Ricemath_Quad.Generic_Types;

--  Port of src/sampled.rs.

generic
   type Real is digits <>;
   with package Types is new Ricemath_Quad.Generic_Types (Real);
   with package Floats is new Ricemath_Quad.Generic_Floats (Real);
package Ricemath_Quad.Generic_Sampled with
    SPARK_Mode => Off --  Float arithmetic is not proved in SPARK.
is
   type Real_Array is array (Positive range <>) of Real;

   --  A value or an error, never an exception.
   type Sample_Result (Ok : Boolean := True) is record
      case Ok is
         when True =>
            Value : Real;

         when False =>
            Failure : Types.Error;
      end case;
   end record;

   --  Formula: sum dx * (y(i) + y(i+1)) / 2. Units: Dx in coordinate units;
   --  value in sample units times coordinate units. One sample gives 0.
   --  Errors: Invalid_Input for no samples, or a non-finite sample or Dx.
   function Trapezoid (Y : Real_Array; Dx : Real) return Sample_Result;

   --  Formula: sum (x(i+1) - x(i)) * (y(i) + y(i+1)) / 2. Units as above.
   --  Errors: Invalid_Input for unequal lengths (checked first), no samples,
   --  or a non-finite coordinate or sample.
   function Trapezoid_X (X, Y : Real_Array) return Sample_Result;

   --  Formula: sum (y0 + 4 y1 + y2) dx / 3; an even count adds
   --  5 dx / 12 y(n) + 2 dx / 3 y(n-1) - dx / 12 y(n-2) (scipy 1.16.3).
   --  Fewer than three samples use Trapezoid. Units as for Trapezoid.
   --  Errors: Invalid_Input as for Trapezoid.
   function Simpson (Y : Real_Array; Dx : Real) return Sample_Result;

   --  The result of a call that fills an output array.
   type Status_Result (Ok : Boolean := True) is record
      case Ok is
         when True =>
            null;

         when False =>
            Failure : Types.Error;
      end case;
   end record;

   --  A value with its standard uncertainty, or an error.
   type Uncertain_Result (Ok : Boolean := True) is record
      case Ok is
         when True =>
            Value       : Real;
            Uncertainty : Real;

         when False =>
            Failure : Types.Error;
      end case;
   end record;

   --  The functions below port the 13 functions of the Rust note
   --  docs/expansion/sampled-data-with-uncertainty-rs.md. An output array
   --  has the length of X (or Y); on an error it holds zeros. Positions
   --  must be finite and rise strictly. Errors: Invalid_Input.

   --  Weight of each sample in the trapezoid area.
   procedure Weights_Trapezoid_X
     (X : Real_Array; Weights : out Real_Array; Status : out Status_Result);

   --  Running trapezoid area; Running (first) is 0.
   procedure Cumulative_Trapezoid_X
     (X, Y    : Real_Array;
      Running : out Real_Array;
      Status  : out Status_Result);

   --  Running trapezoid area at the spacing Dx.
   procedure Cumulative_Trapezoid
     (Y       : Real_Array;
      Dx      : Real;
      Running : out Real_Array;
      Status  : out Status_Result);

   --  Weight of each sample in the Simpson area at uneven positions.
   procedure Weights_Simpson_X
     (X : Real_Array; Weights : out Real_Array; Status : out Status_Result);

   --  Simpson area at uneven positions.
   function Simpson_X (X, Y : Real_Array) return Sample_Result;

   --  Running Simpson area at uneven positions.
   procedure Cumulative_Simpson_X
     (X, Y    : Real_Array;
      Running : out Real_Array;
      Status  : out Status_Result);

   --  Trapezoid weights for the limits A < B inside the positions.
   procedure Weights_Between
     (X       : Real_Array;
      A, B    : Real;
      Weights : out Real_Array;
      Status  : out Status_Result);

   --  Trapezoid area and exact uncertainty from the value uncertainties U_Y.
   function Trapezoid_X_U (X, Y, U_Y : Real_Array) return Uncertain_Result;

   --  Simpson area and uncertainty. Work has the length of X.
   function Simpson_X_U
     (X, Y, U_Y : Real_Array; Work : in out Real_Array)
      return Uncertain_Result;

   --  Sum of weight times value; Cov is the n by n covariance, row by row.
   function Integral_U_Cov
     (Weights, Y, Cov : Real_Array) return Uncertain_Result;

   --  As above with independent U_Y and one fully shared U_Common.
   function Integral_U_With_Common
     (Weights, Y, U_Y : Real_Array; U_Common : Real) return Uncertain_Result;

   --  Trapezoid area with uncertain positions (U_X) and values (U_Y).
   function Trapezoid_XY_U (X, U_X, Y, U_Y : Real_Array) return Uncertain_Result;

   --  Peak area above a straight baseline. I_Start, I_End and N_Base count
   --  from zero as in the Rust code: sample 0 is X (X'First).
   function Peak_Area_With_Baseline
     (X, Y, U_Y : Real_Array; I_Start, I_End, N_Base : Natural)
      return Uncertain_Result;
end Ricemath_Quad.Generic_Sampled;
