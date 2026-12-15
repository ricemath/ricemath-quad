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

   --  Fit: f (end +- d) is about Value * (d/Radius)**Power.
   type Tail is record
      Radius : Real := 0.0;
      Value  : Real := 0.0;
      Power  : Real := 0.0;
   end record;

   --  True when Distance is inside the fitted radius (strict).
   function Covers (T : Tail; Distance : Real) return Boolean;

   --  True when the probes are strictly inside (Lo, Hi); units of x.
   function Anchor_Usable (X, Y, Z, Endpoint, Lo, Hi : Real) return Boolean;

   --  Node at T: positions, weight, distance; False when the distance is
   --  zero or the weight is below the smallest normal value.
   --  q = exp (-pi sinh t), distance = half 2q/(1+q),
   --  weight = half 2 pi cosh t q/(1+q)**2.
   function Node
     (Lo, Hi, Half, Pi, T : Real; Left, Right, Weight, Distance : out Real)
      return Boolean;

   --  Fits a tail from f at X, Y, Z. Failed: f gave NaN or infinity at Bad_X.
   procedure Fit
     (F                 : Integrand;
      X, Y, Z, Endpoint : Real;
      Result            : out Tail;
      Failed            : out Boolean;
      Bad_X, Bad_V      : out Real);

   --  Integrates F over [A, B], x = c + h tanh (pi/2 sinh t), on trapezoid
   --  levels of step 1, 1/2, 1/4 and so on; end points are not evaluated.
   --  Units: integrand times x; reversed limits negate; equal limits give 0.
   --  Errors: Invalid_Input (options, limit not finite); Non_Finite_Value.
   --  Status: Converged, or Evaluation_Limit when a level exceeds the budget.
   function Tanh_Sinh
     (F : Integrand; A, B : Real; Opts : Types.Options) return Types.Outcome;
end Ricemath_Quad.Generic_Tanh_Sinh;
