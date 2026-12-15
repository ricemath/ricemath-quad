with Ricemath_Quad.Generic_Floats;
with Ricemath_Quad.Generic_Types;

--  Port of src/adaptive_simpson.rs.

generic
   type Real is digits <>;
   with package Types is new Ricemath_Quad.Generic_Types (Real);
   with package Floats is new Ricemath_Quad.Generic_Floats (Real);
package Ricemath_Quad.Generic_Adaptive_Simpson with
    SPARK_Mode => Off --  Float arithmetic is not proved in SPARK.
is
   type Integrand is not null access function (X : Real) return Real;

   --  Integrates f over the finite interval [A, B] by adaptive Simpson rules
   --  with reused samples. Formula: accept a panel when
   --  |S_left + S_right - S| <= 15 * tol, then add
   --  (S_left + S_right - S) / 15.
   --  Units: A and B are in the units of x; the value has units of f times x.
   --  Errors: Invalid_Input for bad options or a limit that is NaN or
   --  infinite; Non_Finite_Value when f returns NaN or an infinite value.
   --  A = B gives 0 without a call of F.
   function Adaptive_Simpson
     (F : Integrand; A, B : Real; Opts : Types.Options) return Types.Outcome;
end Ricemath_Quad.Generic_Adaptive_Simpson;
