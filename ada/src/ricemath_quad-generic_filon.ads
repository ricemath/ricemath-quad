with Ricemath_Quad.Generic_Floats;
with Ricemath_Quad.Generic_Types;

--  Port of src/filon.rs (adaptive Filon-type rule for f (x) sin (omega x)
--  and f (x) cos (omega x) on a finite range).

generic
   type Real is digits <>;
   with package Types is new Ricemath_Quad.Generic_Types (Real);
   with package Floats is new Ricemath_Quad.Generic_Floats (Real);
package Ricemath_Quad.Generic_Filon with
    SPARK_Mode => Off --  Float arithmetic is not proved in SPARK.
is
   type Integrand is not null access function (X : Real) return Real;

   --  Integral of F (x) sin (Omega x) from A to B. A and B are in units of
   --  x, Omega in radians per unit of x; the result and Epsabs have units of
   --  F times x. A, B and Omega must be finite; Omega may be 0 or negative.
   --  Reversed limits negate; equal limits give 0 with no call of F.
   --  Errors: Invalid_Input (options, limits, Omega); Non_Finite_Value.
   --  Status: Converged, Subdivision_Limit (64 deep) or Evaluation_Limit.
   function Filon_Sin
     (F : Integrand; A, B, Omega : Real; Opts : Types.Options)
      return Types.Outcome;

   --  Integral of F (x) cos (Omega x) from A to B; as Filon_Sin.
   function Filon_Cos
     (F : Integrand; A, B, Omega : Real; Opts : Types.Options)
      return Types.Outcome;
end Ricemath_Quad.Generic_Filon;
