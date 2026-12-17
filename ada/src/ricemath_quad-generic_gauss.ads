with Ricemath_Quad.Generic_Floats;
with Ricemath_Quad.Generic_Types;

--  Port of src/gauss.rs.

generic
   type Real is digits <>;
   with package Types is new Ricemath_Quad.Generic_Types (Real);
   with package Floats is new Ricemath_Quad.Generic_Floats (Real);
package Ricemath_Quad.Generic_Gauss with
    SPARK_Mode => Off --  Float arithmetic is not proved in SPARK.
is
   type Integrand is not null access function (X : Real) return Real;

   type Value_Result (Ok : Boolean := True) is record
      case Ok is
         when True =>
            Value : Real;

         when False =>
            Failure : Types.Error;
      end case;
   end record;

   --  Integrates F over [A, B] with the N-point Gauss-Legendre rule.
   --  Formula: with centr = (A + B) / 2 and hlgth = (B - A) / 2 the value is
   --  hlgth * sum (w * (f (centr - hlgth * x) + f (centr + hlgth * x))), and
   --  the node 0 (N odd) counts once. B < A gives the negative value.
   --  Units: A and B are in the units of x; the value has units of f times x.
   --  Errors: Invalid_Input when N has no rule or a limit is not finite;
   --  Non_Finite_Value when F returns NaN or an infinite value.
   --  A = B gives 0 and does not call F. Evaluations: exactly N.
   function Gauss_Legendre
     (F : Integrand; A, B : Real; N : Natural) return Value_Result;

   --  Midpoint of finite limits: 0.5 * (A + B), or 0.5 * A + 0.5 * B when
   --  the sum overflows. Units: the units of x. Errors: none.
   function Midpoint (A, B : Real) return Real;

   --  The error for a limit that is not finite (Rust check_finite_limits).
   function Limits_Error return Types.Error;
end Ricemath_Quad.Generic_Gauss;
