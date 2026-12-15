with Ricemath_Quad.Generic_Floats;
with Ricemath_Quad.Generic_Types;

--  Port of src/tanh_sinh.rs.

generic
   type Real is digits <>;
   with package Types is new Ricemath_Quad.Generic_Types (Real);
   with package Floats is new Ricemath_Quad.Generic_Floats (Real);
package Ricemath_Quad.Generic_Tanh_Sinh with
    SPARK_Mode => Off --  Float arithmetic is not proved in SPARK.
is
   type Integrand is not null access function (X : Real) return Real;

   --  An end-point power fit: f (end +- d) is about Value * (d/Radius)**Power.
   type Tail is record
      Radius : Real := 0.0;
      Value  : Real := 0.0;
      Power  : Real := 0.0;
   end record;

   --  True when the distance is inside the fitted radius (strict).
   function Covers (T : Tail; Distance : Real) return Boolean;

   --  True when the three probe points are strictly inside (Lo, Hi) and the
   --  fit applies. Units: the argument units of f.
   function Anchor_Usable
     (X, Y, Z, Endpoint, Lo, Hi : Real) return Boolean;

   --  Node of the trapezoid at parameter T: both node positions, the weight
   --  and the distance from the limit. False when the distance is zero or
   --  the weight is below the smallest normal value.
   --  Formula: q = exp (-pi sinh t), distance = half * 2q / (1 + q),
   --  weight = half * 2 pi cosh t * q / (1 + q)**2.
   function Node
     (Lo, Hi, Half, Pi, T : Real;
      Left, Right, Weight, Distance : out Real) return Boolean;

   --  Fits a tail from f at X, Y, Z (three calls). Failed is True when f
   --  returned NaN or infinity; Bad_X and Bad_V then hold the call.
   procedure Fit
     (F                 : Integrand;
      X, Y, Z, Endpoint : Real;
      Result            : out Tail;
      Failed            : out Boolean;
      Bad_X, Bad_V      : out Real);

   --  Integrates F over [A, B] with x = c + h tanh (pi/2 sinh t), on
   --  trapezoid levels of step 1, 1/2, 1/4 and so on. Neither end point is
   --  evaluated. Units: the value and Abserr have integrand units times x
   --  units; reversed limits negate; equal limits give zero with no call.
   --  The pi constant is built from a Long_Float.
   --  Errors: Invalid_Input for bad options or a limit that is not finite;
   --  Non_Finite_Value when F returns NaN or infinity.
   --  Status: Converged, or Evaluation_Limit when the next level would
   --  exceed the budget.
   function Tanh_Sinh
     (F : Integrand; A, B : Real; Opts : Types.Options) return Types.Outcome;
end Ricemath_Quad.Generic_Tanh_Sinh;
