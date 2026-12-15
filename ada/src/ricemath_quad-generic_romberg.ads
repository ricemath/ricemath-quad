with Ricemath_Quad.Generic_Floats;
with Ricemath_Quad.Generic_Types;

--  Port of src/romberg.rs.

generic
   type Real is digits <>;
   with package Types is new Ricemath_Quad.Generic_Types (Real);
   with package Floats is new Ricemath_Quad.Generic_Floats (Real);
package Ricemath_Quad.Generic_Romberg with
    SPARK_Mode => Off --  Float arithmetic is not proved in SPARK.
is
   type Integrand is not null access function (X : Real) return Real;

   --  Integrates F over the finite interval [A, B] with the trapezoid rule
   --  on 2**k intervals (k = 0 .. 19) and the Richardson table
   --  R(k,j) = R(k,j-1) + (R(k,j-1) - R(k-1,j-1)) / (4**j - 1).
   --  The error estimate is |R(k,k) - R(k-1,k-1)|; the status is Converged
   --  when it meets the tolerance at level 5 or later. Steps is the number
   --  of levels. Units: A and B are in the units of x; the value and epsabs
   --  have the units of f times x; epsrel has no unit.
   --  Errors: Invalid_Input for bad options or a limit that is not finite;
   --  Non_Finite_Value when F returns NaN or infinity. A = B gives 0 and
   --  does not call F. Status: Converged, Evaluation_Limit or No_Convergence.
   function Romberg
     (F : Integrand; A, B : Real; Opts : Types.Options) return Types.Outcome;
end Ricemath_Quad.Generic_Romberg;
