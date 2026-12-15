with Ricemath_Quad.Generic_Floats;
with Ricemath_Quad.Generic_Types;

--  Port of src/exp_sinh.rs.

generic
   type Real is digits <>;
   with package Types is new Ricemath_Quad.Generic_Types (Real);
   with package Floats is new Ricemath_Quad.Generic_Floats (Real);
package Ricemath_Quad.Generic_Exp_Sinh with
    SPARK_Mode => Off --  Float arithmetic is not proved in SPARK.
is
   type Integrand is not null access function (X : Real) return Real;

   --  Integrates over exactly one infinite limit with the exp-sinh
   --  substitution x = end + d * exp (pi/2 * sinh t), weight
   --  pi/2 * cosh t * exp (pi/2 * sinh t), on trapezoid levels of step h
   --  that halves. The error estimate is the change between levels.
   --  Units: the value and Abserr have integrand units times x units;
   --  B < A negates. The pi constant is built from a Long_Float.
   --  Errors: Invalid_Input for bad options, a NaN limit, or not exactly
   --  one infinite limit; Non_Finite_Value when f returns NaN or infinity.
   function Exp_Sinh
     (F : Integrand; A, B : Real; Opts : Types.Options) return Types.Outcome;
end Ricemath_Quad.Generic_Exp_Sinh;
