with Ricemath_Quad.Generic_Floats;
with Ricemath_Quad.Generic_Gauss;
with Ricemath_Quad.Generic_Kronrod;
with Ricemath_Quad.Generic_Types;

--  Port of src/qags.rs, src/qagi.rs and src/extrapolation.rs (QUADPACK
--  dqagse, dqagie, dqagpe, dqk15i and the epsilon algorithm dqelg).

generic
   type Real is digits <>;
   with package Types is new Ricemath_Quad.Generic_Types (Real);
   with package Floats is new Ricemath_Quad.Generic_Floats (Real);
   with package Gauss is new Ricemath_Quad.Generic_Gauss (Real, Types, Floats);
   with package Kronrod is new
     Ricemath_Quad.Generic_Kronrod (Real, Types, Floats, Gauss);
package Ricemath_Quad.Generic_Qags with
    SPARK_Mode => Off --  Float arithmetic is not proved in SPARK.
is
   --  Integrates F over the finite interval [A, B] with the 21-point
   --  Gauss-Kronrod pair, bisection and Wynn epsilon extrapolation
   --  (QUADPACK dqags). Reversed limits negate the value. Capacity is the
   --  number of segments of the work area (Rust const N).
   --  Units: A and B are in the units of x; the value and epsabs have the
   --  units of f times x; epsrel has no unit.
   --  Errors: Invalid_Input for bad options or a limit that is not finite;
   --  Non_Finite_Value when F returns NaN or an infinite value.
   --  A = B gives 0 and does not call F. The status is Converged,
   --  Subdivision_Limit, Roundoff, Bad_Integrand, No_Convergence, Divergent
   --  or Evaluation_Limit. The error of a callback never crosses the call.
   function Qags
     (F        : Gauss.Integrand;
      A, B     : Real;
      Opts     : Types.Options;
      Capacity : Natural := Default_Capacity) return Types.Outcome;

   --  Integrates F over an infinite or half-infinite interval (QUADPACK
   --  dqagi). Formula: x = bound + (1 - t) / t maps a tail onto (0, 1]; a
   --  whole line sums f (x) and f (-x) with bound 0. A transformed 15-point
   --  rule, bisection and epsilon extrapolation follow. Reversed limits
   --  negate the value.
   --  Units: as for Qags.
   --  Errors: Invalid_Input for bad options, a NaN limit, equal limits or
   --  two finite limits; Non_Finite_Value when F returns NaN or infinity.
   function Qagi
     (F        : Gauss.Integrand;
      A, B     : Real;
      Opts     : Types.Options;
      Capacity : Natural := Default_Capacity) return Types.Outcome;

   --  The break points of Qagp, in the order of integration.
   type Real_Vector is array (Positive range <>) of Real;

   --  Integrates F over [A, B] with break points at known places (QUADPACK
   --  dqagp). Points must lie strictly inside the interval, in the order
   --  from A toward B, and fewer than Capacity. Empty Points call Qags.
   --  Each gap between points starts as one piece of the 21-point pair.
   --  Reversed limits negate the value.
   --  Units: as for Qags.
   --  Errors: Invalid_Input for bad options, a limit that is not finite or
   --  bad Points (reason "points"); Non_Finite_Value when F returns NaN or
   --  infinity.
   function Qagp
     (F        : Gauss.Integrand;
      A, B     : Real;
      Points   : Real_Vector;
      Opts     : Types.Options;
      Capacity : Natural := Default_Capacity) return Types.Outcome;
end Ricemath_Quad.Generic_Qags;
