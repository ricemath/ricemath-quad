with Ricemath_Quad.Generic_Floats;
with Ricemath_Quad.Generic_Gauss;
with Ricemath_Quad.Generic_Kronrod;
with Ricemath_Quad.Generic_Types;

--  Port of src/qag.rs.

generic
   type Real is digits <>;
   with package Types is new Ricemath_Quad.Generic_Types (Real);
   with package Floats is new Ricemath_Quad.Generic_Floats (Real);
   with package Gauss is new Ricemath_Quad.Generic_Gauss (Real, Types, Floats);
   with package Kronrod is new
     Ricemath_Quad.Generic_Kronrod (Real, Types, Floats, Gauss);
package Ricemath_Quad.Generic_Qag with
    SPARK_Mode => Off --  Float arithmetic is not proved in SPARK.
is
   --  Integrates F over the finite interval [A, B] (QUADPACK dqage with the
   --  checks of dqag and the selection of dqpsrt). Formula: bisect the
   --  segment with the largest error, apply the pair P to both halves, and
   --  stop when the sum of the errors is at most max (epsabs, epsrel * |V|).
   --  Capacity is the number of segments of the work area (Rust const N).
   --  Units: A and B are in the units of x; the value and epsabs have the
   --  units of f times x; epsrel has no unit.
   --  Errors: Invalid_Input for bad options or a limit that is not finite;
   --  Non_Finite_Value when F returns NaN or an infinite value.
   --  A = B gives 0 and does not call F. The status is Converged,
   --  Subdivision_Limit, Roundoff, Bad_Integrand or Evaluation_Limit.
   function Qag
     (F        : Gauss.Integrand;
      A, B     : Real;
      P        : Kronrod.Pair_Id;
      Opts     : Types.Options;
      Capacity : Natural := Default_Capacity) return Types.Outcome;
end Ricemath_Quad.Generic_Qag;
