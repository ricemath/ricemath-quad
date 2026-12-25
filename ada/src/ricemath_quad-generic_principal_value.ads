with Ricemath_Quad.Generic_Floats;
with Ricemath_Quad.Generic_Gauss;
with Ricemath_Quad.Generic_Kronrod;
with Ricemath_Quad.Generic_Qags;
with Ricemath_Quad.Generic_Types;

--  Port of src/principal_value.rs: the Cauchy principal value of the
--  integral of f (x) / (x - c).

generic
   type Real is digits <>;
   with package Types is new Ricemath_Quad.Generic_Types (Real);
   with package Floats is new Ricemath_Quad.Generic_Floats (Real);
   with package Gauss is new Ricemath_Quad.Generic_Gauss (Real, Types, Floats);
   with package Kronrod is new
     Ricemath_Quad.Generic_Kronrod (Real, Types, Floats, Gauss);
   with package Qags_Pkg is new
     Ricemath_Quad.Generic_Qags (Real, Types, Floats, Gauss, Kronrod);
package Ricemath_Quad.Generic_Principal_Value with
    SPARK_Mode => Off --  Float arithmetic is not proved in SPARK.
is
   --  Computes the principal value of the integral of F (x) / (x - C) from
   --  A to B. F is the integrand without the factor 1 / (x - C).
   --  The part of [C - D, C + D], D = min (C - A, B - C), is the integral
   --  from 0 to D of (F (C + t) - F (C - t)) / t; the rest is an ordinary
   --  integral. Both parts use Qags. If C is outside [A, B] the integral is
   --  an ordinary one.
   --  Units: A, B and C are in the units of x; the value and Abserr are in
   --  the units of f times x; Epsrel has no unit. Evaluations counts calls
   --  of F (a difference quotient counts two). The status is the one of the
   --  first part that did not converge.
   --  Errors: Invalid_Input for bad options, a limit or C that is not
   --  finite, A >= B, C = A or C = B; Non_Finite_Value when F is not finite
   --  at C, C - D, C + D or at a point of the rule.
   function Cauchy_Pv
     (F        : Gauss.Integrand;
      A, B, C  : Real;
      Opts     : Types.Options;
      Capacity : Natural := Default_Capacity) return Types.Outcome;

   --  Computes the principal value over the whole line: the integral from 0
   --  to infinity of (F (C + t) - F (C - t)) / t, through Qagi.
   --  Units: as for Cauchy_Pv.
   --  Errors: Invalid_Input for bad options or a C that is not finite;
   --  Non_Finite_Value when F is not finite.
   function Cauchy_Pv_Infinite
     (F        : Gauss.Integrand;
      C        : Real;
      Opts     : Types.Options;
      Capacity : Natural := Default_Capacity) return Types.Outcome;
end Ricemath_Quad.Generic_Principal_Value;
