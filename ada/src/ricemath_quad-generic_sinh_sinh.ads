with Ricemath_Quad.Generic_Floats;
with Ricemath_Quad.Generic_Types;

--  Port of src/sinh_sinh.rs.

generic
   type Real is digits <>;
   with package Types is new Ricemath_Quad.Generic_Types (Real);
   with package Floats is new Ricemath_Quad.Generic_Floats (Real);
package Ricemath_Quad.Generic_Sinh_Sinh with
    SPARK_Mode => Off --  Float arithmetic is not proved in SPARK.
is
   type Integrand is not null access function (X : Real) return Real;

   --  Integrates F over the whole real line with the sinh-sinh
   --  substitution x = sinh (pi/2 * sinh t), weight
   --  pi/2 * cosh t * cosh (pi/2 * sinh t), on trapezoid levels of step h
   --  that halves. The error estimate is the change between levels.
   --  Units: the value and Abserr have integrand units times x units.
   --  The pi constant is built from a Long_Float.
   --  Errors: Invalid_Input for bad options; Non_Finite_Value when F returns
   --  NaN or infinity. Status: Converged, Evaluation_Limit or Bad_Integrand.
   function Sinh_Sinh
     (F : Integrand; Opts : Types.Options) return Types.Outcome;
end Ricemath_Quad.Generic_Sinh_Sinh;
